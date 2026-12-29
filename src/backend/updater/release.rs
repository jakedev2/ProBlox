use super::version::Version;
use crate::backend::req_agent::api_agent;
use anyhow::Context;
use serde::Deserialize;

const RELEASES_URL: &str = if cfg!(windows) {
    "https://api.github.com/repos/jakedev2/ProBlox/releases?per_page=30"
} else {
    "https://api.github.com/repos/XylarBloxHQ/XylarBlox/releases?per_page=30"
};
const PACKAGE_SUFFIX: &str = if cfg!(windows) {
    "-Windows-x64.exe"
} else {
    "-x86_64.AppImage"
};
const CHECKSUMS_NAME: &str = "SHA256SUMS";

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvailableUpdate {
    pub version: String,
    pub file_name: String,
    pub url: String,
    pub checksums_url: Option<String>,
}

pub fn newest_after(current: &str) -> anyhow::Result<Option<AvailableUpdate>> {
    let releases: Vec<GithubRelease> = api_agent()
        .get(RELEASES_URL)
        .call()
        .and_then(|mut response| response.body_mut().read_json())
        .context("GitHub didn't answer about new XylarBlox releases")?;
    Ok(newest_in(releases, current))
}

pub fn download_checksums(url: &str) -> anyhow::Result<String> {
    api_agent()
        .get(url)
        .call()
        .and_then(|mut response| response.body_mut().read_to_string())
        .context("Fetching the release's checksums failed")
}

fn newest_in(releases: Vec<GithubRelease>, current: &str) -> Option<AvailableUpdate> {
    let current = Version::parse(current)?;
    let include_prereleases = current.is_prerelease();

    releases
        .into_iter()
        .filter(|release| !release.draft && (include_prereleases || !release.prerelease))
        .filter_map(|release| {
            let version = Version::parse(&release.tag_name).filter(|version| *version > current)?;
            Some((version, update_of(release)?))
        })
        .max_by(|(a, _), (b, _)| a.cmp(b))
        .map(|(_, update)| update)
}

fn update_of(release: GithubRelease) -> Option<AvailableUpdate> {
    let checksums_url = release
        .assets
        .iter()
        .find(|asset| asset.name == CHECKSUMS_NAME)
        .map(|asset| asset.browser_download_url.clone());
    let package = release
        .assets
        .into_iter()
        .find(|asset| asset.name.ends_with(PACKAGE_SUFFIX))?;

    Some(AvailableUpdate {
        version: release.tag_name.trim_start_matches('v').to_owned(),
        file_name: package.name,
        url: package.browser_download_url,
        checksums_url,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(tag: &str, prerelease: bool, draft: bool, with_package: bool) -> GithubRelease {
        let mut assets = vec![GithubAsset {
            name: CHECKSUMS_NAME.to_owned(),
            browser_download_url: format!("https://example/{tag}/SHA256SUMS"),
        }];
        if with_package {
            assets.push(GithubAsset {
                name: format!("XylarBlox-{tag}{PACKAGE_SUFFIX}"),
                browser_download_url: format!("https://example/{tag}/app"),
            });
        }
        GithubRelease {
            tag_name: tag.to_owned(),
            draft,
            prerelease,
            assets,
        }
    }

    #[test]
    fn alpha_users_follow_prereleases_and_pick_the_highest() {
        let releases = vec![
            release("v0.50.0-alpha.1", true, false, true),
            release("v0.50.0-alpha.3", true, false, true),
            release("v0.50.0-alpha.2", true, false, true),
        ];
        let update = newest_in(releases, "0.50.0-alpha.1").unwrap();
        assert_eq!(update.version, "0.50.0-alpha.3");
        assert_eq!(
            update.file_name,
            format!("XylarBlox-v0.50.0-alpha.3{PACKAGE_SUFFIX}")
        );
        assert_eq!(
            update.checksums_url.as_deref(),
            Some("https://example/v0.50.0-alpha.3/SHA256SUMS")
        );
    }

    #[test]
    fn stable_users_skip_prereleases_drafts_and_releases_without_a_package() {
        let releases = vec![
            release("v0.51.0-alpha.1", true, false, true),
            release("v0.52.0", false, true, true),
            release("v0.53.0", false, false, false),
            release("v0.49.0", false, false, true),
        ];
        assert_eq!(newest_in(releases, "0.50.0"), None);
    }

    #[test]
    #[cfg(windows)]
    fn windows_offers_the_installer_and_skips_zip_only_releases() {
        let mut older = release("v0.55.0", false, false, false);
        older.assets.push(GithubAsset {
            name: "XylarBlox-v0.55.0-Windows-x64.exe".into(),
            browser_download_url: "https://example/installer.exe".into(),
        });
        let mut newer = release("v0.56.0", false, false, false);
        newer.assets.push(GithubAsset {
            name: "XylarBlox-v0.56.0-Windows-x64.zip".into(),
            browser_download_url: "https://example/archive.zip".into(),
        });
        let update = newest_in(vec![older, newer], "0.54.4").unwrap();
        assert_eq!(update.url, "https://example/installer.exe");
    }

    #[test]
    fn nothing_newer_means_no_update() {
        let releases = vec![release("v0.50.0-alpha.2", true, false, true)];
        assert_eq!(newest_in(releases, "0.50.0-alpha.2"), None);
    }

    #[test]
    fn a_stable_release_beats_the_alpha_it_follows() {
        let releases = vec![release("v0.50.0", false, false, true)];
        assert_eq!(
            newest_in(releases, "0.50.0-alpha.9").unwrap().version,
            "0.50.0"
        );
    }
}
