"""Verify a Windows x64 package upgrade with isolated installer registration."""

import argparse
import hashlib
import os
from pathlib import Path
import re
import subprocess
import tempfile
import time
import uuid
import winreg
import zipfile

ROOT = Path(__file__).resolve().parents[1]
PAYLOAD = ("nucelvo.exe", "LICENSE", "THIRD_PARTY_NOTICES.md", "THIRD_PARTY_LICENSES.txt")
REGISTRY_PREFIX = r"Software\Microsoft\Windows\CurrentVersion\Uninstall"
PRODUCT_KEY = REGISTRY_PREFIX + r"\Nucelvo"
INSTALL_DIR = r"$LOCALAPPDATA\Programs\Nucelvo"


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def verified_payload(packages, version, destination):
    stem = f"nucelvo-{version}-windows-x64"
    files = [packages / f"{stem}-setup.exe", packages / f"{stem}-portable.zip"]
    manifest = dict(
        (name, checksum)
        for checksum, name in (
            line.split(maxsplit=1)
            for line in (packages / "SHA256SUMS").read_text(encoding="ascii").splitlines()
            if line.strip()
        )
    )
    for file in files:
        if digest(file) != manifest.get(file.name):
            raise RuntimeError(f"Checksum mismatch for {file.name}")
    destination.mkdir()
    with zipfile.ZipFile(files[1]) as archive:
        if sorted(archive.namelist()) != sorted(PAYLOAD):
            raise RuntimeError("Unexpected portable archive entries")
        for name in PAYLOAD:
            (destination / name).write_bytes(archive.read(name))


def isolated_setup(makensis, work, version, recipe, payload, name):
    registration = REGISTRY_PREFIX + "\\" + name
    if recipe.count(PRODUCT_KEY) != 1 or recipe.count(INSTALL_DIR) != 1 or "Nucelvo.lnk" not in recipe:
        raise RuntimeError("Unable to isolate the installer recipe")
    recipe = recipe.replace(PRODUCT_KEY, registration)
    recipe = recipe.replace("Nucelvo.lnk", name + ".lnk")
    recipe = recipe.replace(INSTALL_DIR, str(work / "Installed Nucelvo"))
    script = work / f"setup-{version}.nsi"
    script.write_text(recipe, encoding="utf-8")
    setup = work / f"setup-{version}.exe"
    subprocess.run(
        [str(makensis), "/V2", "/INPUTCHARSET", "UTF8", f"/DNUCELVO_INSTALLER={setup}",
         f"/DNUCELVO_PAYLOAD={payload}", f"/DNUCELVO_ICON={ROOT / 'assets/brand/nucelvo-icon.ico'}",
         f"/DNUCELVO_VERSION={version}", f"/DNUCELVO_FILE_VERSION={version.split('-')[0]}.0",
         str(script)],
        cwd=ROOT, check=True, timeout=90,
    )
    return setup


def registration(path):
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, path, 0, winreg.KEY_READ | winreg.KEY_WOW64_64KEY) as key:
            return tuple(winreg.QueryValueEx(key, value)[0] for value in ("DisplayVersion", "InstallLocation"))
    except FileNotFoundError:
        return None


def shortcut_target(shortcut):
    env = dict(os.environ, NUCELVO_QA_SHORTCUT=shortcut)
    result = subprocess.run(
        ["powershell.exe", "-NoProfile", "-Command",
         "$shell = New-Object -ComObject WScript.Shell; "
         "$link = Join-Path ($shell.SpecialFolders.Item('Programs')) $env:NUCELVO_QA_SHORTCUT; "
         "if (Test-Path -LiteralPath $link) { $shell.CreateShortcut($link).TargetPath }"],
        env=env, capture_output=True, text=True, check=True, timeout=15,
    )
    return result.stdout.strip()


def launch(command, timeout=45):
    subprocess.run([str(part) for part in command], cwd=ROOT, check=True, timeout=timeout)


def check_install(install, registration_key, version, payload):
    if registration(registration_key) != (version, str(install)):
        raise RuntimeError(f"Unexpected installer registration for {version}")
    if digest(install / "nucelvo.exe") != digest(payload / "nucelvo.exe"):
        raise RuntimeError(f"The installed executable differs from {version}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline")
    parser.add_argument("candidate")
    parser.add_argument("--makensis", required=True, type=Path)
    args = parser.parse_args()
    if any(not re.fullmatch(r"\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?", version)
           for version in (args.baseline, args.candidate)):
        parser.error("Expected two package versions")
    packages = ROOT / "dist/windows-x64"
    previous_registration = registration(PRODUCT_KEY)
    name = "Nucelvo QA " + uuid.uuid4().hex
    registration_key = REGISTRY_PREFIX + "\\" + name
    baseline_recipe = subprocess.check_output(
        ["git", "show", f"v{args.baseline}:packaging/windows/Nucelvo.nsi"], cwd=ROOT
    ).decode("utf-8")
    candidate_recipe = (ROOT / "packaging/windows/Nucelvo.nsi").read_text(encoding="utf-8")
    with tempfile.TemporaryDirectory(prefix="nucelvo-upgrade-") as temporary:
        work = Path(temporary)
        install = work / "Installed Nucelvo"
        baseline_payload = work / "baseline"
        candidate_payload = work / "candidate"
        verified_payload(packages / args.baseline, args.baseline, baseline_payload)
        verified_payload(packages / args.candidate, args.candidate, candidate_payload)
        baseline = isolated_setup(args.makensis.resolve(), work, args.baseline, baseline_recipe, baseline_payload, name)
        candidate = isolated_setup(args.makensis.resolve(), work, args.candidate, candidate_recipe, candidate_payload, name)
        uninstaller = install / "Uninstall.exe"
        expected_target = os.path.normcase(str(install / "nucelvo.exe"))
        report = install / "saved-report.txt"
        try:
            launch([baseline, "/S"])
            check_install(install, registration_key, args.baseline, baseline_payload)
            report.write_text("Nucelvo upgrade test report", encoding="utf-8")
            report_hash = digest(report)
            launch([candidate, "/S"])
            check_install(install, registration_key, args.candidate, candidate_payload)
            if os.path.normcase(shortcut_target(name + ".lnk")) != expected_target:
                raise RuntimeError("The Start menu shortcut points to a different executable")
            launch([install / "nucelvo.exe", "--smoke-test", "--require-logical-cpu"])
            if digest(report) != report_hash:
                raise RuntimeError("The upgrade modified the saved report")
        finally:
            if uninstaller.is_file():
                launch([uninstaller, "/S"])
                deadline = time.monotonic() + 15
                while registration(registration_key) is not None and time.monotonic() < deadline:
                    time.sleep(0.1)
                if registration(registration_key) is not None:
                    raise RuntimeError("The test registration remains after uninstall")
        if (install / "nucelvo.exe").exists() or shortcut_target(name + ".lnk"):
            raise RuntimeError("Uninstall left the executable or shortcut")
        if digest(report) != report_hash:
            raise RuntimeError("Uninstall modified the saved report")
    if registration(PRODUCT_KEY) != previous_registration:
        raise RuntimeError("The original Nucelvo registration changed during the test")
    print(f"Verified upgrade {args.baseline} -> {args.candidate}, launch, Start menu shortcut, uninstall, and report preservation.")


if __name__ == "__main__":
    main()
