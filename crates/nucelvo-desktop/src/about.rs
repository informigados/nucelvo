use std::{io::Read, thread, time::Duration};

use semver::Version;
use serde::Deserialize;
use slint::{ComponentHandle, SharedString};

use crate::MainWindow;

#[cfg(all(windows, target_arch = "x86_64"))]
#[path = "update_windows.rs"]
mod update_windows;

const REPOSITORY: &str = "https://github.com/informigados/nucelvo";
const RELEASES_API: &str = "https://api.github.com/repos/informigados/nucelvo/releases?per_page=20";
const RESPONSE_LIMIT: u64 = 512 * 1024;
const CURRENT: &str = env!("CARGO_PKG_VERSION");

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    #[cfg(all(windows, target_arch = "x86_64"))]
    #[serde(default)]
    assets: Vec<update_windows::Asset>,
}

struct Offer {
    version: Version,
    #[cfg(all(windows, target_arch = "x86_64"))]
    installer: Option<update_windows::Installer>,
}

fn newer_release(releases: &[Release], current: &Version) -> (bool, Option<Version>) {
    // Preview builds accept GitHub previews. Stable builds stay on the stable channel.
    let include_preview = current.major == 0 || !current.pre.is_empty();
    let newest = releases
        .iter()
        .filter(|release| !release.draft && (include_preview || !release.prerelease))
        .filter_map(|release| Version::parse(release.tag_name.strip_prefix('v')?).ok())
        .filter(|version| version.build.is_empty() && (include_preview || version.pre.is_empty()))
        .max();
    (
        newest.is_some(),
        newest.filter(|version| version.cmp_precedence(current).is_gt()),
    )
}

fn check() -> Result<Option<Offer>, ()> {
    let client = reqwest::blocking::Client::builder()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(4))
        .timeout(Duration::from_secs(10))
        .user_agent(concat!("Nucelvo/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|_| ())?;
    let current = Version::parse(CURRENT).map_err(|_| ())?;
    check_api(&client, &current).or_else(|_| check_latest_release_page(&client, &current))
}

fn check_api(client: &reqwest::blocking::Client, current: &Version) -> Result<Option<Offer>, ()> {
    let response = client
        .get(RELEASES_API)
        .header("Accept", "application/vnd.github+json")
        .send()
        .map_err(|_| ())?;
    if !response.status().is_success() {
        return Err(());
    }
    let mut data = Vec::new();
    response
        .take(RESPONSE_LIMIT + 1)
        .read_to_end(&mut data)
        .map_err(|_| ())?;
    if data.len() as u64 > RESPONSE_LIMIT {
        return Err(());
    }
    let releases: Vec<Release> = serde_json::from_slice(&data).map_err(|_| ())?;
    offer_from_releases(&releases, current)
}

fn offer_from_releases(releases: &[Release], current: &Version) -> Result<Option<Offer>, ()> {
    let (found, newer) = newer_release(releases, current);
    found
        .then(|| {
            newer.map(|version| {
                #[cfg(all(windows, target_arch = "x86_64"))]
                let installer = releases
                    .iter()
                    .find(|release| !release.draft && release.tag_name == format!("v{version}"))
                    .and_then(|release| {
                        update_windows::Installer::from_assets(&version, &release.assets)
                    });
                Offer {
                    version,
                    #[cfg(all(windows, target_arch = "x86_64"))]
                    installer,
                }
            })
        })
        .ok_or(())
}

fn check_latest_release_page(
    client: &reqwest::blocking::Client,
    current: &Version,
) -> Result<Option<Offer>, ()> {
    let endpoint = format!("{REPOSITORY}/releases/latest");
    let response = client.get(&endpoint).send().map_err(|_| ())?;
    if !response.status().is_redirection() {
        return Err(());
    }
    let location = response
        .headers()
        .get(reqwest::header::LOCATION)
        .and_then(|value| value.to_str().ok())
        .ok_or(())?;
    manual_release_offer(location, current)
}

fn manual_release_offer(location: &str, current: &Version) -> Result<Option<Offer>, ()> {
    let repository = reqwest::Url::parse(REPOSITORY).map_err(|_| ())?;
    let target = repository.join(location).map_err(|_| ())?;
    if target.origin() != repository.origin()
        || !target.username().is_empty()
        || target.password().is_some()
        || target.query().is_some()
        || target.fragment().is_some()
    {
        return Err(());
    }
    let prefix = format!("{}/releases/tag/v", repository.path());
    let tag = target.path().strip_prefix(&prefix).ok_or(())?;
    let version = Version::parse(tag).map_err(|_| ())?;
    if !version.pre.is_empty() || !version.build.is_empty() {
        return Err(());
    }
    Ok(version.cmp_precedence(current).is_gt().then_some(Offer {
        version,
        #[cfg(all(windows, target_arch = "x86_64"))]
        installer: None,
    }))
}

pub fn bind(window: &MainWindow) {
    window.set_app_version(CURRENT.into());
    window.set_copyright_year(
        chrono::Datelike::year(&chrono::Local::now())
            .to_string()
            .into(),
    );
    #[cfg(all(windows, target_arch = "x86_64"))]
    let updater = update_windows::bind(window);
    let weak = window.as_weak();
    window.on_check_updates(move || {
        let Some(window) = weak.upgrade() else { return };
        if window.get_update_state() == 1 || matches!(window.get_update_download_state(), 1 | 3) {
            return;
        }
        window.set_update_download_state(0);
        window.set_update_installable(false);
        #[cfg(all(windows, target_arch = "x86_64"))]
        updater.lock().unwrap().clear();
        window.set_update_state(1);
        window.set_update_version(SharedString::default());
        let weak = window.as_weak();
        #[cfg(all(windows, target_arch = "x86_64"))]
        let updater = updater.clone();
        if thread::Builder::new()
            .name("check-updates".into())
            .spawn(move || {
                let outcome = check();
                let _ = weak.upgrade_in_event_loop(move |window| match outcome {
                    Ok(Some(offer)) => {
                        window.set_update_version(offer.version.to_string().into());
                        #[cfg(all(windows, target_arch = "x86_64"))]
                        if let Some(installer) = offer.installer
                            && update_windows::is_installed()
                        {
                            updater.lock().unwrap().offer(installer);
                            window.set_update_installable(true);
                        }
                        window.set_update_state(3);
                    }
                    Ok(None) => window.set_update_state(2),
                    Err(()) => window.set_update_state(4),
                });
            })
            .is_err()
        {
            window.set_update_state(4);
        }
    });

    let weak = window.as_weak();
    window.on_about_link(move |link| {
        let Some(window) = weak.upgrade() else { return };
        let url = match link {
            0 => "https://github.com/informigados/".into(),
            1 => "https://github.com/alexbritodev".into(),
            2 => "https://informigados.com.br/".into(),
            3 => REPOSITORY.into(),
            4 => match Version::parse(window.get_update_version().as_str()) {
                Ok(version) => format!("{REPOSITORY}/releases/tag/v{version}"),
                Err(_) => return,
            },
            5 => format!("{REPOSITORY}/releases"),
            _ => return,
        };
        window.set_about_link_failed(false);
        let weak = window.as_weak();
        if thread::Builder::new()
            .name("open-about-link".into())
            .spawn(move || {
                if webbrowser::open(&url).is_err() {
                    let _ = weak.upgrade_in_event_loop(|window| window.set_about_link_failed(true));
                }
            })
            .is_err()
        {
            window.set_about_link_failed(true);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_comparison_respects_versions_drafts_and_release_channel() {
        let releases = serde_json::from_str::<Vec<Release>>(
            r#"[
            {"tag_name":"v2.0.0","draft":true,"prerelease":false},
            {"tag_name":"v0.9.0","draft":false,"prerelease":true},
            {"tag_name":"v0.10.0","draft":false,"prerelease":true},
            {"tag_name":"nightly","draft":false,"prerelease":false},
            {"tag_name":"v1.1.0-rc.1","draft":false,"prerelease":true},
            {"tag_name":"v1.0.0","draft":false,"prerelease":false}
        ]"#,
        )
        .unwrap();
        let version = |text| Version::parse(text).unwrap();
        assert_eq!(
            newer_release(&releases[1..3], &version("0.4.0")),
            (true, Some(version("0.10.0")))
        );
        assert_eq!(newer_release(&releases, &version("1.0.0")), (true, None));
        assert_eq!(
            newer_release(&releases, &version("1.0.0-beta.1")),
            (true, Some(version("1.1.0-rc.1")))
        );
        assert_eq!(
            newer_release(&releases[..1], &version("0.4.0")),
            (false, None)
        );
    }

    #[test]
    fn a_stable_release_can_be_offered_to_the_published_preview() {
        let releases = serde_json::from_value::<Vec<Release>>(serde_json::json!([
            {"tag_name":"v0.7.2","draft":false,"prerelease":true},
            {"tag_name":"v1.0.0","draft":false,"prerelease":false,"assets":[{
                "name":"nucelvo-1.0.0-windows-x64-setup.exe",
                "state":"uploaded","size":1234,
                "digest":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
            }]}
        ]))
        .unwrap();
        let offer = offer_from_releases(&releases, &Version::new(0, 7, 2))
            .unwrap()
            .unwrap();
        assert_eq!(offer.version, Version::new(1, 0, 0));
        #[cfg(all(windows, target_arch = "x86_64"))]
        assert!(offer.installer.is_some());
    }

    #[test]
    fn fallback_only_offers_manual_updates_from_the_official_stable_tag() {
        let current = Version::new(0, 7, 2);
        let official = "/informigados/nucelvo/releases/tag/v1.0.0";
        let offer = manual_release_offer(official, &current).unwrap().unwrap();
        assert_eq!(offer.version, Version::new(1, 0, 0));
        #[cfg(all(windows, target_arch = "x86_64"))]
        assert!(offer.installer.is_none());
        assert!(
            manual_release_offer(official, &offer.version)
                .unwrap()
                .is_none()
        );
        for destination in [
            "/informigados/nucelvo/releases",
            "/informigados/nucelvo/releases/tag/v1.0.0-rc.1",
            "/informigados/nucelvo/releases/tag/v1.0.0?other",
            "https://github.com/unrelated/nucelvo/releases/tag/v1.0.0",
            "https://example.com/informigados/nucelvo/releases/tag/v1.0.0",
        ] {
            assert!(manual_release_offer(destination, &current).is_err());
        }
    }
}
