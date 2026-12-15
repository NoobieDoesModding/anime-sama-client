//! Update discovery is shared by the desktop, JNI and UIKit clients.
use super::Client;
use semver::Version;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    io::{self, Read, Write},
    time::Duration,
};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const RELEASES: &str = "https://github.com/NoobieDoesModding/anime-sama-client/releases";
const API: &str =
    "https://api.github.com/repos/NoobieDoesModding/anime-sama-client/releases?per_page=100";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edition {
    Linux,
    Windows,
    Windows7,
    Android,
    Ios10,
    Ios16,
}
impl Edition {
    pub fn file(self) -> &'static str {
        match self {
            Self::Linux => "anime-sama",
            Self::Windows => "Anime-Sama-Windows-x64.zip",
            Self::Windows7 => "Anime-Sama-Windows-7-x64-update.zip",
            Self::Android => "Anime-Sama-Android.apk",
            Self::Ios10 => "Anime-Sama-iOS10-arm64-unsigned.ipa",
            Self::Ios16 => "Anime-Sama-iOS16-arm64-unsigned.ipa",
        }
    }
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct Release {
    pub tag: String,
    pub notes: String,
    pub page: String,
    pub url: String,
    pub size: u64,
    pub sha256: String,
}

fn version(tag: &str) -> Option<Version> {
    // Historical Beta-N tags belong to the initial 0.2.0 beta line.
    if let Some(n) = tag.to_ascii_lowercase().strip_prefix("beta-") {
        return Version::parse(&format!("0.2.0-beta.{}", n.parse::<u32>().ok()?)).ok();
    }
    Version::parse(tag.strip_prefix('v').unwrap_or(tag)).ok()
}

fn select(data: &Value, edition: Edition, local: &Version) -> io::Result<Option<Release>> {
    let releases = data
        .as_array()
        .ok_or_else(|| io::Error::other("GitHub metadata"))?;
    let mut best = None;
    let mut highest = local.clone();
    for r in releases {
        let Some(tag) = r["tag_name"].as_str() else {
            continue;
        };
        let Some(v) = version(tag) else { continue };
        if r["draft"] != false
            || !v.cmp_precedence(&highest).is_gt()
            || (local.pre.is_empty() && (!v.pre.is_empty() || r["prerelease"] != false))
        {
            continue;
        }
        let Some(assets) = r["assets"].as_array() else {
            continue;
        };
        let find = |name| {
            assets
                .iter()
                .find(|a| a["name"] == name && a["state"] == "uploaded")
        };
        // Older releases bundle libmpv. Only the executable is needed on Windows 7.
        let asset = find(edition.file()).or_else(|| {
            if edition == Edition::Windows7 {
                find("Anime-Sama-Windows-7-x64-experimental.zip")
            } else {
                None
            }
        });
        let Some(asset) = asset else { continue };
        highest = v;
        let name = asset["name"].as_str().unwrap();
        let url = format!("{RELEASES}/download/{tag}/{name}");
        let hash = asset["digest"]
            .as_str()
            .and_then(|s| s.strip_prefix("sha256:"))
            .unwrap_or_default();
        let size = asset["size"].as_u64().unwrap_or_default();
        if asset["browser_download_url"] != url
            || hash.len() != 64
            || !hash.bytes().all(|b| b.is_ascii_hexdigit())
            || !(1..=256 * 1024 * 1024).contains(&size)
        {
            best = Some(Err(io::Error::other("Invalid GitHub asset metadata")));
            continue;
        }
        best = Some(Ok(Release {
            tag: tag.to_owned(),
            page: format!("{RELEASES}/tag/{tag}"),
            url,
            size,
            sha256: hash.to_ascii_lowercase(),
            notes: r["body"]
                .as_str()
                .unwrap_or_default()
                .chars()
                .take(1200)
                .collect(),
        }));
    }
    best.transpose()
}
fn catalog() -> io::Result<Value> {
    let mut response = Client::default()
        .0
        .get(API)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(io::Error::other)?;
    if response.status() != 200 {
        return Err(io::Error::other("GitHub API unavailable"));
    }
    let data = response
        .body_mut()
        .with_config()
        .limit(8 * 1024 * 1024)
        .read_to_vec()
        .map_err(io::Error::other)?;
    Ok(serde_json::from_slice(&data)?)
}
pub fn check(edition: Edition) -> io::Result<Option<Release>> {
    select(&catalog()?, edition, &Version::parse(VERSION).unwrap())
}

fn trusted(address: &str) -> bool {
    url::Url::parse(address).is_ok_and(|url| {
        url.scheme() == "https"
            && url.username().is_empty()
            && url.password().is_none()
            && url.port().is_none()
            && matches!(
                url.host_str(),
                Some(
                    "github.com"
                        | "release-assets.githubusercontent.com"
                        | "objects.githubusercontent.com"
                )
            )
    })
}

impl Release {
    /// The caller must stage this file until size and SHA-256 both match.
    pub fn download(&self, out: impl Write, progress: impl FnMut(u64)) -> io::Result<()> {
        let agent = Client::with_timeout(Duration::from_secs(300)).0;
        let mut address = self.url.clone();
        for _ in 0..5 {
            if !trusted(&address) {
                return Err(io::Error::other("Untrusted update host"));
            }
            let mut response = agent
                .get(&address)
                .header("Accept-Encoding", "identity")
                .call()
                .map_err(io::Error::other)?;
            if response.status().is_redirection() {
                address = response
                    .headers()
                    .get("location")
                    .and_then(|h| h.to_str().ok())
                    .ok_or_else(|| io::Error::other("Invalid redirect"))?
                    .to_owned();
                continue;
            }
            if response.status() != 200 {
                return Err(io::Error::other("Download unavailable"));
            }
            return self.copy_verified(response.body_mut().as_reader(), out, progress);
        }
        Err(io::Error::other("Too many redirects"))
    }
    fn copy_verified(
        &self,
        mut input: impl Read,
        mut out: impl Write,
        mut progress: impl FnMut(u64),
    ) -> io::Result<()> {
        let mut bytes = 0;
        let mut digest = Sha256::new();
        let mut chunk = [0; 32768];
        loop {
            let count = input.read(&mut chunk)?;
            if count == 0 {
                break;
            }
            bytes += count as u64;
            if bytes > self.size {
                return Err(io::Error::other("Oversized download"));
            }
            digest.update(&chunk[..count]);
            out.write_all(&chunk[..count])?;
            progress(bytes);
        }
        if bytes != self.size || format!("{:x}", digest.finalize()) != self.sha256 {
            return Err(io::Error::other("SHA-256 mismatch"));
        }
        out.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn release(tag: &str, edition: Edition) -> Value {
        let name = edition.file();
        json!({"tag_name":tag,"draft":false,"prerelease":tag.starts_with("Beta"),"assets":[{"state":"uploaded","size":3,"name":name,"browser_download_url":format!("{RELEASES}/download/{tag}/{name}"),"digest":format!("sha256:{:x}",Sha256::digest(b"abc"))}]})
    }
    #[test]
    fn channels_and_platforms() {
        use Edition::*;
        let mut draft = release("v5.0.0", Windows7);
        draft["draft"] = json!(true);
        let all = json!([
            release("Beta-10", Windows7),
            release("Beta-2", Windows7),
            release("v3.0.0", Windows),
            draft
        ]);
        assert_eq!(
            select(&all, Windows7, &version("Beta-2").unwrap())
                .unwrap()
                .unwrap()
                .tag,
            "Beta-10"
        );
        assert!(
            select(&all, Windows7, &version("0.1.0").unwrap())
                .unwrap()
                .is_none()
        );
        assert!(
            select(&all, Ios10, &version("Beta-1").unwrap())
                .unwrap()
                .is_none()
        );
        assert!(
            select(&all, Windows, &version("3.0.0").unwrap())
                .unwrap()
                .is_none()
        );
        assert!(version("v0.2.0").unwrap() > version("Beta-10").unwrap());
    }
    #[test]
    fn rejects_tampered_files() {
        let mut data = json!([release("v1.0.0", Edition::Linux)]);
        let local = version("Beta-1").unwrap();
        let r = select(&data, Edition::Linux, &local).unwrap().unwrap();
        for bytes in ["", "ab", "abc", "xyz", "abcd"] {
            assert_eq!(
                r.copy_verified(bytes.as_bytes(), io::sink(), |_| {})
                    .is_ok(),
                bytes == "abc"
            );
        }
        data[0]["assets"][0]["digest"] = Value::Null;
        assert!(select(&data, Edition::Linux, &local).is_err());
        data.as_array_mut()
            .unwrap()
            .push(release("v1.0.1", Edition::Linux));
        assert_eq!(
            select(&data, Edition::Linux, &local).unwrap().unwrap().tag,
            "v1.0.1"
        );
        assert!(!trusted("https://github.com.example.org/file"));
    }
    #[test]
    #[ignore = "Contacts GitHub and verifies the public Beta-1 Android download without executing it"]
    fn github_download() {
        let item = catalog()
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["tag_name"] == "Beta-1")
            .unwrap()
            .clone();
        let r = select(
            &json!([item]),
            Edition::Android,
            &version("Beta-0").unwrap(),
        )
        .unwrap()
        .unwrap();
        r.download(io::sink(), |_| {}).unwrap();
    }
}
