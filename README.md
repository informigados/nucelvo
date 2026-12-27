<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/nucelvo-logo-dark.svg">
    <img src="assets/brand/nucelvo-logo-light.svg" alt="Nucelvo" width="264">
  </picture>
</h1>

**See what's inside your PC and how it's running.** Nucelvo is a free, open-source desktop app for hardware inventory, live sensor monitoring, and diagnostic reports. Core monitoring works offline and requires no account.

[![Rust](docs/assets/rust.svg)](Cargo.toml)
[![License: MIT](docs/assets/license.svg)](LICENSE)
[![DeepWiki](docs/assets/deepwiki.svg)](https://deepwiki.com/informigados/nucelvo)

[Download for Windows](#-download-for-windows) · [Run from source](#-run-from-source) · [Contribute](#-contribute) · [Ask a question](https://github.com/informigados/nucelvo/discussions)

**Availability:** Nucelvo 1.0.0 is packaged for Windows 11 x64 as an installer and portable ZIP. Ubuntu 24.04 source builds were previously tested under X11 and Wayland. See [platform and sensor coverage](docs/compatibility.md).

## 📥 Download for Windows

[Windows x64 installer](https://github.com/informigados/nucelvo/releases/download/v1.0.0/nucelvo-1.0.0-windows-x64-setup.exe) · [Portable ZIP](https://github.com/informigados/nucelvo/releases/download/v1.0.0/nucelvo-1.0.0-windows-x64-portable.zip) · [Release notes](https://github.com/informigados/nucelvo/releases/tag/v1.0.0)

The installer runs for the current user. For the portable edition, extract the ZIP and open `nucelvo.exe`. Installed Windows x64 copies can check for updates from **About**.

To upgrade an installed 0.7.2 copy, use **About → Check for updates**. If GitHub's API is unavailable, download the [1.0.0 setup](https://github.com/informigados/nucelvo/releases/tag/v1.0.0), verify its checksum, close Nucelvo and run setup over the existing installation. For portable copies, extract the new ZIP into a separate directory.

<details>
<summary>Verify the download and read about SmartScreen</summary>

Run this command in PowerShell from the download folder and compare the output with the [published SHA256SUMS](https://github.com/informigados/nucelvo/releases/download/v1.0.0/SHA256SUMS).

```powershell
Get-FileHash .\nucelvo-1.0.0-windows-x64-setup.exe -Algorithm SHA256
```

### Microsoft Defender SmartScreen

The Windows installer is unsigned, so Windows may display a reputation warning. [Microsoft Edge SmartScreen documentation](https://learn.microsoft.com/en-us/deployedge/microsoft-edge-security-smartscreen)

</details>

## 🖥️ What you can do

![Nucelvo 1.0.0 Overview in English with live readings, a CPU usage chart, and the hardware summary](docs/images/overview.webp)

- **Identify components.** Open component details from the hardware summary and search or copy fields about your CPU, RAM, motherboard, GPU, drives, and network adapters.
- **Follow live readings.** Compare two compatible sensors on the same scale. View session statistics and up to 15 minutes of history, or record a longer session directly to CSV.
- **Review drive and memory health.** See supported SMART data such as power-on hours, SSD endurance used, and drive alerts. Review recorded Windows memory diagnostic results or Linux EDAC error counters when available.
- **Share diagnostic reports.** Export JSON, TXT, CSV, or standalone HTML. The default **Share-safe** option omits serial numbers, volume names, and volume paths.
- **Make it yours.** Use light or dark mode and switch between English and Brazilian Portuguese.

## 🚀 Run from source

Install [Rust with rustup](https://rustup.rs/). This project pins its toolchain in [rust-toolchain.toml](rust-toolchain.toml).

**Windows 11 x64** · Install the MSVC C++ build tools and Windows SDK.

**Ubuntu 24.04 x86_64** · Install the build and desktop dependencies.

```sh
sudo apt-get update
sudo apt-get install build-essential pkg-config libfontconfig1-dev libxkbcommon-dev \
  libxkbcommon-x11-0 libx11-xcb1 libxcursor1 libxi6
```

The Linux file chooser uses the desktop portal, with Zenity as a fallback. Install `zenity` if your desktop lacks a file chooser portal and `xdg-utils` to use **Open folder**.

Clone the repository and run the desktop app:

```sh
git clone https://github.com/informigados/nucelvo.git
cd nucelvo
cargo run --locked
```

## 🤝 Contribute

- Pick a [good first issue](https://github.com/informigados/nucelvo/contribute) and follow the [contribution guide](CONTRIBUTING.md) to build and test your changes.
- Open [Discussions](https://github.com/informigados/nucelvo/discussions) for questions or to share hardware compatibility feedback. Use the [issue chooser](https://github.com/informigados/nucelvo/issues/new/choose) for bugs, feature requests, or accessibility barriers.

If Nucelvo helps you, star the repository so you can find it again.

## 📚 Project resources

| Resource | What it covers |
| --- | --- |
| [Compatibility](docs/compatibility.md) | Platform support and hardware coverage |
| [1.0.0 roadmap](docs/roadmap-1.0.md) | Competitor comparison and follow-up validation in Brazilian Portuguese |
| [Changelog](CHANGELOG.md) | Changes by release |
| [Contributing](CONTRIBUTING.md) | Development checks, bug reports, and pull requests |
| [Code of conduct](CODE_OF_CONDUCT.md) | Community behavior and moderation |
| [Accessibility](ACCESSIBILITY.md) | Supported workflows and how to report barriers |
| [Security policy](SECURITY.md) | How to report a vulnerability privately |
| [Translations](translations/README.md) | Updating and reviewing language catalogs |

## 👥 Authors

- [Alex Brito](https://github.com/alexbritodev)
- [INformigados](https://github.com/informigados)

<a id="-license-and-credits"></a>
## 📄 License

Nucelvo’s source code is licensed under the [MIT License](LICENSE). The desktop interface uses Slint under its Royalty-free License 2.0. See the [license and third-party notices](THIRD_PARTY_NOTICES.md) and [brand assets](assets/brand/README.md).

<a href="https://slint.dev/">
  <img src="assets/brand/made-with-slint.png" alt="Made with Slint" width="148">
</a>
