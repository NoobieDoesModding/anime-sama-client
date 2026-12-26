//! Parse the data published by the season and player pages without executing scripts.
use super::{Client, Error, absolute, css, site, valid_slug};
use regex::Regex;
use scraper::Html;
use std::sync::LazyLock;
use url::Url;

#[derive(Clone, Debug)]
pub struct Season {
    pub label: String,
    url: Url,
}

impl Season {
    /// Restore a season selected by a native UI. Only catalogue routes are valid.
    pub fn from_catalogue_url(url: Url) -> Result<Self, Error> {
        let parts: Vec<_> = url.path().trim_end_matches('/').split('/').collect();
        if url.origin() != site().origin()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
            || !url.path().ends_with('/')
            || !matches!(parts.as_slice(), ["", "catalogue", title, season, lang]
                if valid_slug(title) && valid_slug(season) && valid_slug(lang))
        {
            return Err(Error::Slug);
        }
        Ok(Self {
            label: parts[4].to_uppercase(),
            url,
        })
    }

    /// Match a recent release to this season without accepting an arbitrary host.
    pub fn for_release(&self, url: &Url) -> Option<Self> {
        let path = url.path().trim_end_matches('/');
        let (prefix, code) = path.rsplit_once('/')?;
        if url.origin() != self.url.origin()
            || prefix != self.url.path().trim_end_matches('/').rsplit_once('/')?.0
            || !valid_slug(code)
        {
            return None;
        }
        Some(Self {
            label: self.label.clone(),
            url: self.url.join(&format!("../{code}/")).ok()?,
        })
    }

    pub fn url(&self) -> &Url {
        &self.url
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Host {
    Uqload,
    Vidmoly,
}

impl Host {
    pub fn name(self) -> &'static str {
        match self {
            Self::Uqload => "Uqload",
            Self::Vidmoly => "Vidmoly",
        }
    }
    fn matches(self, domain: &str) -> bool {
        match self {
            Self::Uqload => domain == "uqload.vc",
            Self::Vidmoly => vidmoly(domain),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Quality {
    Eco,
    Auto,
    Hd,
}

pub struct Episodes {
    pub labels: Vec<String>,
    pub languages: Vec<Season>,
    page: Url,
    token: String,
    sources: Vec<Vec<(Host, u64)>>,
}

impl Episodes {
    /// Local entries contain no expiring stream credentials.
    pub fn local(labels: Vec<String>, season: &Season) -> Self {
        Self { labels, languages: vec![], page: season.url().clone(), token: String::new(), sources: vec![] }
    }

    pub fn available(&self, index: usize) -> bool {
        self.hosts(index).next().is_some()
    }

    pub fn hosts(&self, index: usize) -> impl Iterator<Item = Host> + '_ {
        self.sources
            .get(index)
            .into_iter()
            .flatten()
            .map(|(host, _)| *host)
    }
}

pub(super) fn seasons(doc: &Html, slug: &str) -> Vec<Season> {
    static SEASON: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r#"(?m)^\s*panneauAnime\(\s*["']([^"\n]*?)["']\s*,\s*["']([\w.-]+)/([\w-]+)/?["']"#,
        )
        .unwrap()
    });
    static COMMENTS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?s)/\*.*?\*/|<!--.*?-->").unwrap());
    let mut list = Vec::new();
    for script in doc.select(&css("script:not([src])")) {
        let body = script.inner_html();
        if !body.contains("panneauAnime") {
            continue;
        }
        for m in SEASON.captures_iter(&COMMENTS.replace_all(&body, "")) {
            if valid_slug(&m[2])
                && valid_slug(&m[3])
                && let Some(url) = absolute(&format!("/catalogue/{slug}/{}/{}/", &m[2], &m[3]))
                && !list.iter().any(|s: &Season| s.url == url)
            {
                list.push(Season {
                    label: m[1].trim().to_owned(),
                    url,
                });
            }
        }
    }
    list
}

fn variable<'a>(script: &'a str, key: &str) -> Option<&'a str> {
    script.lines().find_map(|line| {
        let (name, value) = line.trim().strip_prefix("var ")?.split_once('=')?;
        (name.trim() == key).then(|| value.trim().trim_end_matches(';'))
    })
}

fn episode_labels(doc: &Html, count: usize) -> Vec<String> {
    static LABEL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
        r#"(?m)^\s*(?:creerListe\(\s*(\d+)\s*,\s*(\d+)|finirListe\(\s*(\d+)|newSPF?\(\s*["']?([^"')]+))"#).unwrap()
    });
    let mut labels = Vec::new();
    for el in doc.select(&css("script:not([src])")) {
        let script = el.inner_html();
        if !script.contains("resetListe()") {
            continue;
        }
        let mut current = Vec::new();
        for m in LABEL.captures_iter(&script) {
            if let Some(special) = m.get(4) {
                current.push(special.as_str().to_string());
            } else {
                let start = m
                    .get(1)
                    .or_else(|| m.get(3))
                    .and_then(|v| v.as_str().parse::<usize>().ok())
                    .unwrap_or(1);
                let end = m
                    .get(2)
                    .and_then(|v| v.as_str().parse().ok())
                    .unwrap_or(usize::MAX);
                current.extend(
                    (start..=end)
                        .take(count.saturating_sub(current.len()))
                        .map(|i| i.to_string()),
                );
            }
        }
        if current.len() == count {
            labels = current;
        }
    }
    if labels.is_empty() {
        labels = (1..=count).map(|i| i.to_string()).collect();
    }
    labels
}

fn vidmoly(host: &str) -> bool {
    matches!(
        host,
        "ansembed.net" | "vidmoly.to" | "vidmoly.net" | "vidmoly.biz"
    )
}

fn episodes(doc: &Html, page: &Url) -> Result<Episodes, Error> {
    let script = doc
        .select(&css("script[data-source=bdd]"))
        .next()
        .ok_or(Error::Markup("episode data"))?
        .inner_html();
    let token: String = serde_json::from_str(variable(&script, "epsJeton").unwrap_or(""))
        .map_err(|_| Error::Markup("episode data"))?;
    let meta: serde_json::Value = serde_json::from_str(variable(&script, "epsMeta").unwrap_or(""))
        .map_err(|_| Error::Markup("episode hosts"))?;
    let mut sources = Vec::new();
    for n in 1..=20 {
        let Some(raw) = variable(&script, &format!("eps{n}")) else {
            continue;
        };
        let Ok(entries) = serde_json::from_str::<Vec<serde_json::Value>>(raw) else {
            continue;
        };
        sources.resize_with(sources.len().max(entries.len()), Vec::new);
        for (index, entry) in entries.iter().enumerate() {
            if let Some(id) = entry.as_str().and_then(|v| v.strip_prefix("lien:"))
                && let Some(domain) = meta[id][0].as_str()
                && let Some(host) = [Host::Uqload, Host::Vidmoly]
                    .into_iter()
                    .find(|h| h.matches(domain))
                && let Ok(id) = id.parse()
                && !sources[index].iter().any(|(h, _)| *h == host)
            {
                sources[index].push((host, id));
            }
        }
    }
    if sources.is_empty() {
        return Err(Error::Unavailable);
    }
    let languages = doc
        .select(&css(".ct-langues a.ct-langue"))
        .filter_map(|a| {
            let code = a.attr("href")?.trim_end_matches('/').rsplit('/').next()?;
            if !valid_slug(code) {
                return None;
            }
            Some(Season {
                label: code.to_uppercase(),
                url: page.join(&format!("../{code}/")).ok()?,
            })
        })
        .collect();
    Ok(Episodes {
        labels: episode_labels(doc, sources.len()),
        languages,
        token,
        sources,
        page: page.clone(),
    })
}

fn media_url(body: &str) -> Result<Url, Error> {
    static SOURCE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"sources\s*:\s*\[\s*\{\s*["']?file["']?\s*:\s*["'](https://[^"'\s]+)["']"#)
            .unwrap()
    });
    SOURCE
        .captures_iter(body)
        .filter_map(|m| absolute(&m[1]))
        .find(|url| {
            url.path().ends_with(".m3u8")
                && url.host_str().is_some_and(|host| {
                    host.ends_with(".vmptp.online") || host.ends_with(".vmpx.online")
                })
        })
        .ok_or(Error::Unavailable)
}

// Uqload publishes the playlist in a dictionary-encoded player config.
// Read only the first source field. Never execute scripts from a media host.
fn uqload_url(html: &str) -> Result<Url, Error> {
    static TOKENS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?-u:\b[a-z0-9_]+\b)").unwrap());
    for block in html.split("return p}('").skip(1) {
        let Some((packed, rest)) = block.split_once("',36,") else {
            continue;
        };
        let Some((_, dict)) = rest.split_once(",'") else {
            continue;
        };
        let Some((dict, _)) = dict.split_once("'.split('|')") else {
            continue;
        };
        let Some((_, value)) = packed.split_once(":[{") else {
            continue;
        };
        let Some((_, value)) = value.split_once(":\"") else {
            continue;
        };
        let Some((raw, _)) = value.split_once('"') else {
            continue;
        };
        if raw.len() > 4096 || dict.len() > 128 * 1024 {
            continue;
        }
        let words: Vec<_> = dict.split('|').take(4096).collect();
        let mut expanded = String::new();
        let mut last = 0;
        for token in TOKENS.find_iter(raw) {
            expanded.push_str(&raw[last..token.start()]);
            let word = usize::from_str_radix(token.as_str(), 36)
                .ok()
                .and_then(|n| words.get(n).copied())
                .filter(|v| !v.is_empty())
                .unwrap_or(token.as_str());
            if expanded.len() + word.len() > 8192 {
                return Err(Error::Unavailable);
            }
            expanded.push_str(word);
            last = token.end();
        }
        expanded.push_str(&raw[last..]);
        if expanded.starts_with("https://")
            && let Some(url) = absolute(&expanded)
            && url.host_str().is_some_and(|h| h.ends_with(".uqload.vc"))
            && url.path().ends_with(".m3u8")
        {
            return Ok(url);
        }
    }
    Err(Error::Unavailable)
}

// Leave separate audio groups to the HLS demuxer.
fn variant(master: &Url, playlist: &str, quality: Quality) -> Option<Url> {
    let mut lines = playlist.lines().map(str::trim).filter(|s| !s.is_empty());
    if lines.next()? != "#EXTM3U" || playlist.contains("#EXT-X-MEDIA:") {
        return None;
    }
    let mut variants = Vec::new();
    while let Some(line) = lines.next() {
        let Some(info) = line.strip_prefix("#EXT-X-STREAM-INF:") else {
            continue;
        };
        let Some(rate) = info.split(',').find_map(|s| {
            s.trim()
                .strip_prefix("BANDWIDTH=")
                .and_then(|v| v.parse::<u64>().ok())
        }) else {
            continue;
        };
        let uri = lines.next()?;
        if !uri.starts_with('#')
            && let Ok(url) = master.join(uri)
            && url.origin() == master.origin()
            && url.username().is_empty()
            && url.password().is_none()
            && url.path().ends_with(".m3u8")
        {
            let height = info.split(',').find_map(|s| {
                s.trim()
                    .strip_prefix("RESOLUTION=")
                    .and_then(|v| v.split_once('x'))
                    .and_then(|(_, h)| h.parse::<u32>().ok())
            });
            variants.push((rate, height, url));
        }
    }
    variants.sort_by_key(|v| v.0);
    let pick = match quality {
        Quality::Eco => variants.first(),
        Quality::Hd => variants.last(),
        Quality::Auto => variants
            .iter()
            .rev()
            .find(|(rate, h, _)| *rate <= 2_500_000 && h.is_none_or(|v| v <= 720))
            .or_else(|| variants.first()),
    };
    pick.map(|v| v.2.clone())
}

impl Client {
    pub fn stream_eco(&self, episodes: &Episodes, index: usize) -> Result<Url, Error> {
        let host = episodes.hosts(index).next().ok_or(Error::Unavailable)?;
        self.stream_from(episodes, index, host, Quality::Eco)
    }

    pub fn stream_from(
        &self,
        episodes: &Episodes,
        index: usize,
        host: Host,
        quality: Quality,
    ) -> Result<Url, Error> {
        let master = self.master(episodes, index, host)?;
        let text = self
            .0
            .get(master.as_str())
            .call()?
            .body_mut()
            .with_config()
            .limit(512 * 1024)
            .read_to_string()?;
        if !text.trim_start().starts_with("#EXTM3U") {
            return Err(Error::Unavailable);
        }
        Ok(variant(&master, &text, quality).unwrap_or(master))
    }

    pub fn episodes(&self, season: &Season) -> Result<Episodes, Error> {
        episodes(&self.document(season.url.as_str())?, &season.url)
    }

    /// Resolve a short-lived HLS playlist only when the viewer requests playback.
    pub fn stream(&self, episodes: &Episodes, index: usize) -> Result<Url, Error> {
        let host = episodes.hosts(index).next().ok_or(Error::Unavailable)?;
        self.master(episodes, index, host)
    }

    fn master(&self, episodes: &Episodes, index: usize, host: Host) -> Result<Url, Error> {
        let id = episodes
            .sources
            .get(index)
            .and_then(|v| v.iter().find(|(h, _)| *h == host))
            .map(|(_, id)| *id)
            .ok_or(Error::Unavailable)?;
        let mut endpoint = absolute("/api/lien.php").unwrap();
        if episodes.page.origin() != endpoint.origin() {
            return Err(Error::Unavailable);
        }
        endpoint
            .query_pairs_mut()
            .append_pair("j", &episodes.token)
            .append_pair("l", &id.to_string());
        let response = self
            .0
            .get(endpoint.as_str())
            .header("Referer", episodes.page.as_str())
            .call()?
            .body_mut()
            .with_config()
            .limit(32 * 1024)
            .read_to_string()?;
        let data: serde_json::Value =
            serde_json::from_str(&response).map_err(|_| Error::Unavailable)?;
        let embed = data["u"]
            .as_str()
            .and_then(absolute)
            .filter(|url| url.host_str().is_some_and(|h| host.matches(h)))
            .ok_or(Error::Unavailable)?;
        let html = self
            .0
            .get(embed.as_str())
            .header("Referer", site().as_str())
            .call()?
            .body_mut()
            .with_config()
            .limit(2 * 1024 * 1024)
            .read_to_string()?;
        match host {
            Host::Vidmoly => media_url(&html),
            Host::Uqload => uqload_url(&html),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn eco_picks_lowest_same_origin_video_and_keeps_signature() {
        let master = Url::parse("https://a.vmptp.online/p/main.m3u8").unwrap();
        let list = "#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=5000000\nhd.m3u8\n#EXT-X-STREAM-INF:BANDWIDTH=1\nhttps://other.invalid/file.m3u8\n#EXT-X-STREAM-INF:AVERAGE-BANDWIDTH=300,BANDWIDTH=400000\nlight.m3u8?key=abc";
        assert_eq!(
            variant(&master, list, Quality::Eco).unwrap().as_str(),
            "https://a.vmptp.online/p/light.m3u8?key=abc"
        );
        assert!(
            variant(
                &master,
                &format!("{list}\n#EXT-X-MEDIA:TYPE=AUDIO"),
                Quality::Eco
            )
            .is_none()
        );
        assert!(variant(&master, "#EXTM3U\n#EXTINF:4\nsegment.ts", Quality::Eco).is_none());
    }
    #[test]
    fn uqload_reads_only_secure_media_hosts() {
        let sample = r#"return p}('x({4:[{3:"0://1.2/5.6"}]})',36,7,'https|s1|uqload.vc|file|sources|playlist|m3u8'.split('|'))"#;
        assert_eq!(
            uqload_url(sample).unwrap().as_str(),
            "https://s1.uqload.vc/playlist.m3u8"
        );
        assert!(uqload_url(&sample.replace("uqload.vc", "evil.example")).is_err());
    }

    #[test]
    fn selects_quality_by_bitrate_and_resolution() {
        let url = Url::parse("https://s1.uqload.vc/v/index.m3u8").unwrap();
        let list = "#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=2000000,RESOLUTION=1920x1080\nhi.m3u8\n#EXT-X-STREAM-INF:BANDWIDTH=400000\nlo.m3u8\n#EXT-X-STREAM-INF:BANDWIDTH=1200000,RESOLUTION=1280x720\nmid.m3u8";
        for (q, name) in [
            (Quality::Auto, "mid"),
            (Quality::Eco, "lo"),
            (Quality::Hd, "hi"),
        ] {
            assert_eq!(
                variant(&url, list, q).unwrap().path(),
                format!("/v/{name}.m3u8")
            );
        }
    }

    #[test]
    fn only_list_active_seasons() {
        let doc = Html::parse_document(
            r#"<script>
            /* panneauAnime("Example","nom"); */
            panneauAnime("First", "saison1/vostfr");
            // panneauAnime("Removed", "saison2/vf");
            panneauAnime("Bad", "../vf");
            panneauScan("Scans", "scan/vf");
            </script>"#,
        );
        let list = seasons(&doc, "a");
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].url.path(), "/catalogue/a/saison1/vostfr/");
    }

    #[test]
    fn aligns_mirrors_with_episode_numbers() {
        let doc = Html::parse_document(
            r#"<script data-source="bdd">var eps1 = ["lien:20","lien:22",null];
            var eps2 = ["lien:21","",null];
            var epsMeta = {"20":["unsupported"],"21":["ansembed.net"],"22":["vidmoly.net"]};
            var epsJeton = "sample";
            </script><script>resetListe();
            creerListe(62, 64);
            </script><div class="ct-langues"><a class="ct-langue" href="../vf">VF</a></div>"#,
        );
        let episodes = episodes(&doc, &absolute("/catalogue/a/saison2/vostfr/").unwrap()).unwrap();
        assert_eq!(
            episodes.sources,
            [vec![(Host::Vidmoly, 21)], vec![(Host::Vidmoly, 22)], vec![]]
        );
        assert_eq!(episodes.labels, ["62", "63", "64"]);
        assert_eq!(episodes.languages[0].url.path(), "/catalogue/a/saison2/vf/");
    }

    #[test]
    fn restricts_playback_to_supported_https_playlists() {
        assert!(media_url("sources: [{file: 'https://test.vmptp.online/a.m3u8?t=123'}]").is_ok());
        assert!(media_url("sources: [{file: 'https://evil.example/a.m3u8'}]").is_err());
        assert!(media_url("sources: [{file: 'file:///etc/passwd'}]").is_err());
    }

    #[test]
    #[ignore = "contacts Anime-Sama and Vidmoly"]
    fn live_stream() {
        let client = Client::default();
        let d = client.details("blue-box").unwrap();
        let eps = client.episodes(&d.seasons[0]).unwrap();
        assert!(client.stream(&eps, 0).unwrap().path().ends_with(".m3u8"));
        for host in eps.hosts(0) {
            assert!(
                client
                    .stream_from(&eps, 0, host, Quality::Auto)
                    .unwrap()
                    .path()
                    .ends_with(".m3u8")
            );
        }
    }
}
