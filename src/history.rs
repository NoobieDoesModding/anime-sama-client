//! Anime-Sama v1 backups contain parallel JSON arrays encoded as strings.
//! Only catalogue coordinates are retained. Playback URLs are short-lived.
use crate::{SITE, Season, Title, is_artwork};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::{collections::HashSet, io, time::SystemTime};
use url::Url;

pub const MAX_BYTES: usize = 8 * 1024 * 1024;
pub const LIMIT: usize = 500;

#[derive(Clone, Debug)]
pub struct Visit {
    pub name: String,
    pub image: Option<Url>,
    pub season: Url,
    pub kind: String,
    pub episode: String,
    pub index: usize,
    pub time: u64,
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

impl Visit {
    pub fn chapter(&self) -> bool {
        self.episode.starts_with("Chapitre ")
            || self.season.path().split('/').nth(3) == Some("scan")
    }

    pub fn label(&self) -> String {
        if self.chapter() {
            self.episode.clone()
        } else {
            format!("Épisode {}", self.episode)
        }
    }

    pub fn title(&self) -> Title {
        Title {
            name: self.name.clone(),
            image: self.image.clone(),
            slug: self
                .season
                .path()
                .split('/')
                .nth(2)
                .unwrap_or_default()
                .into(),
            languages: vec![self.language()],
            release: Some(self.label()),
            release_url: Some(self.season.clone()),
            formats: vec![],
            genres: vec![],
        }
    }

    pub fn language(&self) -> String {
        self.season
            .path()
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or_default()
            .to_uppercase()
    }

    pub fn subtitle(&self) -> String {
        format!("{} · {} · {}", self.label(), self.language(), self.kind)
    }

    // Labels and offsets are distinct (e.g. episode 207 at index zero).
    pub fn locate(&self, labels: &[String]) -> Option<usize> {
        if labels.get(self.index) == Some(&self.episode) {
            Some(self.index)
        } else {
            labels
                .iter()
                .position(|label| label == &self.episode)
                .or_else(|| {
                    (self.index < labels.len()
                        && labels
                            .iter()
                            .enumerate()
                            .all(|(i, l)| l == &(i + 1).to_string()))
                    .then_some(self.index)
                })
        }
    }
}

/// Newest first, one entry per episode within a season and language.
pub fn record(history: &mut Vec<Visit>, visit: Visit) {
    history.retain(|v| v.season != visit.season || v.episode != visit.episode);
    history.insert(0, visit);
    history.truncate(LIMIT);
}

/// Preserve local entries when merging a site backup on a mobile device.
pub fn merge(items: &mut Vec<Visit>, incoming: Vec<Visit>) -> usize {
    let count = items.len();
    for row in incoming {
        if items.len() >= LIMIT {
            break;
        }
        if !items
            .iter()
            .any(|e| e.season == row.season && e.episode == row.episode)
        {
            items.push(row);
        }
    }
    items.sort_by_key(|v| std::cmp::Reverse(v.time));
    items.len() - count
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "Historique Anime-Sama invalide")
}

fn column<T: DeserializeOwned>(data: &Value, key: &str) -> io::Result<Vec<T>> {
    let raw = data[key].as_str().ok_or_else(invalid)?;
    Ok(serde_json::from_str(raw)?)
}

pub fn parse(bytes: &[u8]) -> io::Result<Vec<Visit>> {
    if bytes.len() > MAX_BYTES {
        return Err(invalid());
    }
    let root: Value = serde_json::from_slice(bytes)?;
    if root["_app"] != "anime-sama"
        || root["_type"] != "sauvegarde-bibliotheque"
        || root["_version"] != 1
        || !root["_categories"]
            .as_array()
            .is_some_and(|cats| cats.iter().any(|c| c == "histo"))
    {
        return Err(invalid());
    }
    let d = &root["data"];
    let paths = column::<String>(d, "histoUrl")?;
    let names = column::<String>(d, "histoNom")?;
    let images = column::<String>(d, "histoImg")?;
    let kinds = column::<String>(d, "histoType")?;
    let languages = column::<String>(d, "histoLang")?;
    let episodes = column::<String>(d, "histoEp")?;
    let indices = column::<usize>(d, "histoNum")?;
    let times = column::<u64>(d, "histoT")?;
    if paths.len() > 20000
        || [
            names.len(),
            images.len(),
            kinds.len(),
            languages.len(),
            episodes.len(),
            indices.len(),
            times.len(),
        ]
        .iter()
        .any(|&n| n != paths.len())
    {
        return Err(invalid());
    }
    let mut visits = Vec::new();
    for (i, path) in paths.iter().enumerate().rev() {
        let url = Url::parse(SITE)
            .unwrap()
            .join(path)
            .map_err(|_| invalid())?;
        let season = Season::from_catalogue_url(url.clone()).map_err(|_| invalid())?;
        let label = episodes[i].trim();
        let episode = label
            .strip_prefix("Episode ")
            .or_else(|| label.strip_prefix("Épisode "))
            .unwrap_or(label)
            .trim();
        if path != url.path()
            || !languages[i].eq_ignore_ascii_case(&season.label)
            || names[i].trim().is_empty()
            || episode.is_empty()
            || indices[i] >= 100000
            || [names[i].as_str(), episode, &kinds[i], path]
                .iter()
                .any(|v| v.len() > 1024 || v.chars().any(char::is_control))
        {
            return Err(invalid());
        }
        visits.push(Visit {
            name: names[i].clone(),
            image: Url::parse(&images[i]).ok().filter(is_artwork),
            season: url,
            kind: kinds[i].clone(),
            episode: episode.into(),
            index: indices[i],
            time: times[i],
        });
    }
    visits.sort_by_key(|v| std::cmp::Reverse(v.time));
    let mut seen = HashSet::new();
    visits.retain(|v| seen.insert((v.season.clone(), v.episode.clone())));
    Ok(visits)
}

pub fn backup(visits: &[Visit]) -> Value {
    // Web storage is oldest first. Reproduce its nested string encoding.
    let mut data = json!({});
    let keys = [
        "histoNom",
        "histoUrl",
        "histoImg",
        "histoType",
        "histoLang",
        "histoEp",
        "histoNum",
        "histoT",
    ];
    let mut columns = keys.map(|_| Vec::new());
    for v in visits.iter().rev() {
        let path = v.season.path();
        let label = if v.chapter() {
            v.episode.clone()
        } else {
            format!("Episode {}", v.episode)
        };
        let fields = [
            json!(v.name),
            json!(path),
            json!(v.image.as_ref().map_or("", Url::as_str)),
            json!(v.kind),
            json!(v.language()),
            json!(label),
            json!(v.index),
            json!(v.time),
        ];
        for (col, field) in columns.iter_mut().zip(fields) {
            col.push(field);
        }
        let key = if v.chapter() { "Chap" } else { "Ep" };
        data[format!("saved{key}Nb{path}")] = json!(v.index.to_string());
        data[format!("saved{key}Name{path}")] = json!(label);
    }
    for (key, col) in keys.into_iter().zip(columns) {
        data[key] = json!(Value::Array(col).to_string());
    }
    json!({"_app":"anime-sama","_type":"sauvegarde-bibliotheque","_version":1,"_categories":["histo"],"data":data})
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Visit {
        Visit {
            name: "Démo".into(),
            image: None,
            season: "https://anime-sama.tv/catalogue/demo/saga4/vf/"
                .parse()
                .unwrap(),
            kind: "Saga 4".into(),
            episode: "207".into(),
            index: 0,
            time: 42,
        }
    }
    #[test]
    fn keeps_languages_offsets_and_order() {
        let mut history = vec![];
        record(&mut history, sample());
        let mut v = sample();
        v.season = v.season.join("../vostfr/").unwrap();
        v.time += 1;
        record(&mut history, v.clone());
        record(&mut history, v);
        let json = backup(&history);
        assert_eq!(json["data"]["histoNum"], "[0,0]");
        let restored = parse(json.to_string().as_bytes()).unwrap();
        assert_eq!(restored.len(), 2);
        assert_eq!(restored[0].language(), "VOSTFR");
        assert_eq!(restored[1].episode, "207");
        assert_eq!(restored[1].locate(&["1".into(), "2".into()]), Some(0));
        assert_eq!(restored[1].locate(&["206".into(), "207".into()]), Some(1));
    }
    #[test]
    fn mixed_backup_keeps_chapters_separate_from_video() {
        let bytes = include_bytes!("../examples/history.json");
        let items = parse(bytes).unwrap();
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].index, 1);
        assert!(items[1].chapter());
        let original: Value = serde_json::from_slice(bytes).unwrap();
        let exported = backup(&items);
        for (name, column) in original["data"].as_object().unwrap() {
            assert_eq!(column, &exported["data"][name]);
        }
        let mut merged = items[..1].to_vec();
        assert_eq!(merge(&mut merged, items.clone()), 2);
        assert_eq!(merge(&mut merged, items), 0);
    }

    #[test]
    fn rejects_misaligned_or_unsafe_data() {
        for (key, value) in [
            ("histoT", "[]"),
            ("histoUrl", r#"["https://example.org/catalogue/a/b/vf/"]"#),
            ("histoUrl", r#"["/catalogue/a/b/vf/?token=xyz"]"#),
            ("histoLang", r#"["VO"]"#),
        ] {
            let mut j = backup(&[sample()]);
            j["data"][key] = json!(value);
            assert!(parse(j.to_string().as_bytes()).is_err());
        }
    }
}
