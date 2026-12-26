//! Download finite, unencrypted HLS transport streams. Never persist signed URLs.
use crate::transfers::Control;
use crate::{Client, Quality, Season, site};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    time::Duration,
};
use url::Url;

const MIB: u64 = 1024 * 1024;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Item {
    pub name: String,
    pub path: String,
    pub episode: String,
    pub index: usize,
}

impl Item {
    pub fn season(&self) -> io::Result<Season> {
        let mut url = site();
        url.set_path(&self.path);
        Season::from_catalogue_url(url).map_err(io::Error::other)
    }

    pub fn dir(&self, root: &Path) -> PathBuf {
        let key = format!("{}\n{}\n{}", self.path, self.index, self.episode);
        root.join(format!("{:x}", Sha256::digest(key)))
    }

    pub fn local(&self, root: &Path) -> Option<PathBuf> {
        let path = self.dir(root).join("index.m3u8");
        path.is_file().then_some(path)
    }
}

pub fn library(root: &Path) -> io::Result<Vec<Item>> {
    fs::create_dir_all(root)?;
    let mut list = Vec::new();
    for file in fs::read_dir(root)? {
        let file = file?;
        if !file.file_type()?.is_dir() {
            continue;
        }
        let Ok(raw) = fs::read(file.path().join("episode.json")) else {
            continue;
        };
        let Ok(item) = serde_json::from_slice::<Item>(&raw) else {
            continue;
        };
        if item.dir(root) == file.path() && item.season().is_ok() && item.local(root).is_some() {
            list.push(item);
        }
    }
    list.sort_by(|a, b| (&a.name, &a.path, a.index).cmp(&(&b.name, &b.path, b.index)));
    Ok(list)
}

#[cfg(windows)]
pub fn free_space(dir: &Path) -> io::Result<u64> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetDiskFreeSpaceExW(
            path: *const u16,
            available: *mut u64,
            total: *mut u64,
            free: *mut u64,
        ) -> i32;
    }
    let path: Vec<u16> = dir.as_os_str().encode_wide().chain([0]).collect();
    let mut available = 0;
    // The path is NUL terminated. Only the caller's available byte count is requested.
    if unsafe {
        GetDiskFreeSpaceExW(
            path.as_ptr(),
            &mut available,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(available)
}

#[cfg(unix)]
pub fn free_space(dir: &Path) -> io::Result<u64> {
    use std::os::unix::ffi::OsStrExt;
    let path = std::ffi::CString::new(dir.as_os_str().as_bytes())?;
    let mut info = std::mem::MaybeUninit::<libc::statvfs>::uninit();
    // statvfs initializes the output on success.
    if unsafe { libc::statvfs(path.as_ptr(), info.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let info = unsafe { info.assume_init() };
    Ok((info.f_bavail as u64).saturating_mul(info.f_frsize as u64))
}

struct Media {
    urls: Vec<Url>,
    manifest: String,
    identity: String,
}

fn media(base: &Url, text: &str) -> io::Result<Media> {
    let bad = || io::Error::other("HLS incompatible · MPEG-TS non chiffré requis");
    let mut urls = vec![];
    let mut duration = None;
    let mut max = 1u32;
    let mut body = String::new();
    let mut identity = Sha256::new();
    let mut end = false;
    let mut lines = text.lines().map(str::trim).filter(|s| !s.is_empty());
    if lines.next() != Some("#EXTM3U") {
        return Err(bad());
    }
    for line in lines {
        if let Some(value) = line.strip_prefix("#EXTINF:") {
            let d = value
                .split(',')
                .next()
                .unwrap()
                .parse::<f64>()
                .map_err(|_| bad())?;
            if !d.is_finite() || d <= 0. || d > 120. || duration.is_some() || end {
                return Err(bad());
            }
            max = max.max(d.ceil() as u32);
            duration = Some(d);
        } else if line == "#EXT-X-ENDLIST" {
            end = true;
        } else if line == "#EXT-X-DISCONTINUITY" {
            body.push_str("#EXT-X-DISCONTINUITY\n");
        } else if [
            "#EXT-X-KEY:",
            "#EXT-X-SESSION-KEY:",
            "#EXT-X-MAP:",
            "#EXT-X-BYTERANGE:",
            "#EXT-X-STREAM-INF:",
            "#EXT-X-GAP",
        ]
        .iter()
        .any(|tag| line.starts_with(tag))
        {
            return Err(bad());
        } else if !line.starts_with('#') {
            let d = duration.take().ok_or_else(bad)?;
            let url = base.join(line).map_err(|_| bad())?;
            if end
                || urls.len() >= 10000
                || url.scheme() != "https"
                || url.origin() != base.origin()
                || !url.username().is_empty()
                || url.password().is_some()
            {
                return Err(bad());
            }
            identity.update(format!(
                "{}{}\n",
                url.origin().ascii_serialization(),
                url.path()
            ));
            body.push_str(&format!("#EXTINF:{d},\n{}.ts\n", urls.len()));
            urls.push(url);
        }
    }
    if !end || urls.is_empty() || duration.is_some() {
        return Err(bad());
    }
    identity.update(&body);
    Ok(Media {
        urls,
        identity: format!("{:x}", identity.finalize()),
        manifest: format!(
            "#EXTM3U\n#EXT-X-VERSION:3\n#EXT-X-TARGETDURATION:{max}\n{body}#EXT-X-ENDLIST\n"
        ),
    })
}

fn publish(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let part = path.with_extension("part");
    let mut file = io::BufWriter::with_capacity(65536, fs::File::create(&part)?);
    file.write_all(bytes)?;
    file.flush()?;
    file.get_ref().sync_all()?;
    drop(file);
    fs::rename(part, path)
}

fn space(dir: &Path, required: u64) -> io::Result<()> {
    let available = free_space(dir)?;
    if available < required.saturating_add(32 * MIB) {
        return Err(io::Error::other(format!(
            "Espace insuffisant · {} Mio nécessaires + 32 Mio de réserve, {} Mio libres",
            required.div_ceil(MIB),
            available / MIB
        )));
    }
    Ok(())
}

fn store(
    dir: &Path,
    item: &Item,
    media: &Media,
    remaining: usize,
    mut fetch: impl FnMut(&Url) -> io::Result<Vec<u8>>,
    progress: &mut impl FnMut(String, usize, usize, u64),
) -> io::Result<()> {
    let parts = dir.join(&media.identity);
    fs::create_dir_all(&parts)?;
    let count = media.urls.len();
    let mut estimated = 0;
    let mut missing = 0;
    for i in 0..count {
        if !parts.join(format!("{i}.ts")).is_file() {
            missing += 1;
        }
    }
    for (i, url) in media.urls.iter().enumerate() {
        let file = parts.join(format!("{i}.ts"));
        if file.is_file() {
            continue;
        }
        let data = fetch(url)?;
        if data.is_empty() || data.len() % 188 != 0 || !data.chunks_exact(188).all(|p| p[0] == 0x47)
        {
            return Err(io::Error::other("Segment MPEG-TS invalide"));
        }
        let len = data.len() as u64;
        if estimated == 0 {
            estimated = len.saturating_mul((missing + remaining * count) as u64);
            space(dir, estimated)?;
        }
        space(dir, len)?;
        publish(&file, &data)?;
        progress(
            format!(
                "{} · Ép. {} · {}/{} · ≈ {} Mio",
                item.name,
                item.episode,
                i + 1,
                count,
                estimated.div_ceil(MIB)
            ),
            i + 1,
            count,
            len,
        );
    }
    let manifest = media
        .manifest
        .lines()
        .map(|line| {
            if line.ends_with(".ts") {
                format!("{}/{line}\n", media.identity)
            } else {
                format!("{line}\n")
            }
        })
        .collect::<String>();
    if !dir.join("episode.json").exists() {
        publish(&dir.join("episode.json"), &serde_json::to_vec(item)?)?;
    }
    publish(&dir.join("index.m3u8"), manifest.as_bytes())
}

impl Client {
    fn offline_bytes(&self, url: &Url, limit: u64, ctl: &Control) -> io::Result<Vec<u8>> {
        let mut last = String::new();
        for delay in [0, 2, 5, 10, 20] {
            for _ in 0..delay * 10 {
                ctl.checkpoint()?;
                std::thread::sleep(Duration::from_millis(100));
            }
            ctl.checkpoint()?;
            match self
                .0
                .get(url.as_str())
                .call()
                .and_then(|mut r| r.body_mut().with_config().limit(limit).read_to_vec())
            {
                Ok(data) => return Ok(data),
                Err(e) => last = e.to_string(),
            }
        }
        Err(io::Error::other(format!(
            "Connexion interrompue · relancer pour reprendre ({last})"
        )))
    }

    /// Resolve fresh tokens for a new job. Reuse complete segments after a restart.
    pub fn download(
        &self,
        root: &Path,
        season: &Season,
        name: &str,
        index: Option<usize>,
        quality: Quality,
        progress: impl FnMut(String),
    ) -> io::Result<usize> {
        self.controlled(
            root,
            season,
            name,
            index,
            quality,
            progress,
            &Control::default(),
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn controlled(
        &self,
        root: &Path,
        season: &Season,
        name: &str,
        index: Option<usize>,
        quality: Quality,
        mut progress: impl FnMut(String),
        ctl: &Control,
    ) -> io::Result<usize> {
        static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _guard = LOCK
            .try_lock()
            .map_err(|_| io::Error::other("Téléchargement déjà en cours"))?;
        fs::create_dir_all(root)?;
        space(root, 0)?;
        let eps = self.episodes(season).map_err(io::Error::other)?;
        let mut queue = Vec::new();
        let mut unavailable = 0;
        for (i, label) in eps.labels.iter().enumerate() {
            if index.is_some_and(|n| n != i) {
                continue;
            }
            let item = Item {
                name: name.into(),
                path: season.url().path().into(),
                episode: label.clone(),
                index: i,
            };
            if item.local(root).is_some() {
                continue;
            }
            if eps.available(i) {
                queue.push(item);
            } else {
                unavailable += 1;
            }
        }
        if index.is_some_and(|i| i >= eps.labels.len()) {
            return Err(io::Error::other("Épisode inconnu"));
        }
        let started = std::time::Instant::now();
        let mut bytes = 0;
        let mut downloaded = 0.;
        for (n, item) in queue.iter().enumerate() {
            ctl.checkpoint()?;
            ctl.begin(item.index);
            progress(format!(
                "{} · Épisode {} · {}/{}",
                name,
                item.episode,
                n + 1,
                queue.len()
            ));
            let mut selected = None;
            for host in eps.hosts(item.index) {
                let Ok(url) = self.stream_from(&eps, item.index, host, quality) else {
                    continue;
                };
                let bytes = self.offline_bytes(&url, MIB, ctl)?;
                if let Ok(list) = media(&url, &String::from_utf8_lossy(&bytes)) {
                    selected = Some(list);
                    break;
                }
            }
            let list = selected.ok_or_else(|| io::Error::other("Aucune source HLS compatible"))?;
            store(
                &item.dir(root),
                item,
                &list,
                queue.len() - n - 1,
                |url| {
                    let data = self.offline_bytes(url, 32 * MIB, ctl)?;
                    ctl.checkpoint()?;
                    Ok(data)
                },
                &mut |text, i, count, len| {
                    bytes += len;
                    downloaded += 1. / count as f32;
                    ctl.report(
                        n,
                        queue.len(),
                        i as f32 / count as f32,
                        bytes,
                        started,
                        downloaded,
                    );
                    progress(text);
                },
            )?;
        }
        if unavailable > 0 {
            return Err(io::Error::other(format!(
                "{unavailable} épisode(s) sans source"
            )));
        }
        Ok(queue.len())
    }
}
#[cfg(all(test, feature = "desktop"))]
mod tests {
    use super::*;
    const LIST: &str = "#EXTM3U\n#EXTINF:2,\na.ts?sig=one\n#EXTINF:2,\nb.ts\n#EXT-X-ENDLIST\n";
    fn item() -> Item {
        Item {
            name: "Test".into(),
            path: "/catalogue/test/s1/vf/".into(),
            index: 2,
            episode: "3".into(),
        }
    }
    #[test]
    fn rejects_live_encrypted_or_external_media() {
        let base = Url::parse("https://cdn.example/show/index.m3u8").unwrap();
        for bad in [
            LIST.replace("#EXT-X-ENDLIST", ""),
            LIST.replace("a.ts", "https://other.example/a.ts"),
            LIST.replace("#EXTINF:2,", "#EXT-X-KEY:METHOD=AES-128\n#EXTINF:2,"),
            LIST.replace("b.ts", "file:///tmp/b.ts"),
        ] {
            assert!(media(&base, &bad).is_err());
        }
    }
    #[test]
    fn interrupted_job_resumes_without_exposing_partial_media_or_tokens() {
        let root = tempfile::tempdir().unwrap();
        let base = Url::parse("https://cdn.example/show/index.m3u8").unwrap();
        let plan = media(&base, LIST).unwrap();
        let item = item();
        let dir = item.dir(root.path());
        let ts = vec![0x47; 188];
        assert!(
            store(
                &dir,
                &item,
                &plan,
                0,
                |url| if url.path().ends_with("b.ts") {
                    Err(io::Error::other("offline"))
                } else {
                    Ok(ts.clone())
                },
                &mut |_, _, _, _| {}
            )
            .is_err()
        );
        assert!(library(root.path()).unwrap().is_empty());
        let retry = media(&base, &LIST.replace("sig=one", "sig=two")).unwrap();
        store(
            &dir,
            &item,
            &retry,
            0,
            |url| {
                assert!(url.path().ends_with("b.ts"));
                Ok(ts.clone())
            },
            &mut |_, _, _, _| {},
        )
        .unwrap();
        assert_eq!(library(root.path()).unwrap().len(), 1);
        let local = fs::read_to_string(item.local(root.path()).unwrap()).unwrap();
        assert!(!local.contains("sig=") && !local.contains("https:"));
        assert_eq!(
            local
                .lines()
                .filter(|s| s.ends_with(".ts") && dir.join(s).is_file())
                .count(),
            2
        );
        assert!(space(root.path(), u64::MAX).is_err());
    }
    #[test]
    #[ignore = "requires local FFmpeg with libx264"]
    fn ffmpeg_decodes_saved_episode_without_network() {
        use std::process::Command;
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        assert!(
            Command::new("ffmpeg")
                .current_dir(root)
                .args([
                    "-v",
                    "error",
                    "-f",
                    "lavfi",
                    "-i",
                    "testsrc2=size=160x90:rate=24:duration=3",
                    "-f",
                    "lavfi",
                    "-i",
                    "sine=duration=3",
                    "-c:v",
                    "libx264",
                    "-g",
                    "24",
                    "-c:a",
                    "aac",
                    "-hls_time",
                    "1",
                    "-hls_playlist_type",
                    "vod",
                    "in.m3u8"
                ])
                .status()
                .unwrap()
                .success()
        );
        let plan = media(
            &Url::parse("https://cdn.example/in.m3u8").unwrap(),
            &fs::read_to_string(root.join("in.m3u8")).unwrap(),
        )
        .unwrap();
        let item = item();
        store(
            &item.dir(root),
            &item,
            &plan,
            0,
            |url| fs::read(root.join(&url.path()[1..])),
            &mut |_, _, _, _| {},
        )
        .unwrap();
        assert!(
            Command::new("ffmpeg")
                .args([
                    "-v",
                    "error",
                    "-xerror",
                    "-protocol_whitelist",
                    "file",
                    "-i"
                ])
                .arg(item.local(root).unwrap())
                .args(["-f", "null", "-"])
                .status()
                .unwrap()
                .success()
        );
    }
}
