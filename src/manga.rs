use serde::{Deserialize, Serialize};
use url::Url;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manga {
    pub id: String,
    pub title: String,
    pub cover: Option<Url>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chapter {
    pub id: String,
    pub number: String,
    pub title: Option<String>,
    pub language: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MangaPage {
    pub page: usize,
    pub url: Url,
}

#[derive(Debug, Deserialize)]
struct Collection<T> {
    data: Vec<T>,
}

#[derive(Debug, Deserialize)]
struct MangaData {
    id: String,
    attributes: MangaAttributes,
    relationships: Option<Vec<Relationship>>,
}

#[derive(Debug, Deserialize)]
struct MangaAttributes {
    title: serde_json::Map<String, serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct Relationship {
    #[serde(rename = "type")]
    kind: String,
    attributes: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct ChapterData {
    id: String,
    attributes: ChapterAttributes,
}

#[derive(Debug, Deserialize)]
struct ChapterAttributes {
    chapter: Option<String>,
    title: Option<String>,
    #[serde(rename = "translatedLanguage")]
    translated_language: Option<String>,
    #[serde(rename = "externalUrl")]
    external_url: Option<String>,
    pages: Option<u32>,
}

fn get<T: for<'de> Deserialize<'de>>(url: &str) -> Result<T, super::Error> {
    // Reuse the configured TLS provider on Android and iOS.
    static API: std::sync::LazyLock<super::Client> =
        std::sync::LazyLock::new(super::Client::default);
    let mut response = API.0.get(url).call()?;
    let text = response.body_mut().read_to_string()?;
    serde_json::from_str(&text).map_err(|_| super::Error::Markup("Invalid MangaDex JSON"))
}

fn localized_title(attributes: &MangaAttributes) -> String {
    for key in ["en", "fr", "ja"] {
        if let Some(value) = attributes.title.get(key).and_then(|v| v.as_str()) {
            return value.to_string();
        }
    }
    attributes
        .title
        .values()
        .find_map(|v| v.as_str())
        .unwrap_or("Sans titre")
        .to_string()
}

fn cover(data: &MangaData) -> Option<Url> {
    let file = data
        .relationships
        .as_ref()?
        .iter()
        .find_map(|relationship| {
            if relationship.kind != "cover_art" {
                return None;
            }
            relationship.attributes.as_ref()?.get("fileName")?.as_str()
        })?;
    Url::parse(&format!(
        "https://uploads.mangadex.org/covers/{}/{}.256.jpg",
        data.id, file
    ))
    .ok()
}

pub fn search(query: &str, page: u32) -> Result<Vec<Manga>, super::Error> {
    let page = page.max(1);
    let mut url = format!(
        "https://api.mangadex.org/manga?limit=20&offset={}&includes[]=cover_art&availableTranslatedLanguage[]=fr",
        (page - 1) * 20
    );
    if !query.trim().is_empty() {
        url.push_str("&title=");
        url.push_str(&urlencoding(query.trim()));
    }
    let collection: Collection<MangaData> = get(&url)?;
    Ok(collection
        .data
        .into_iter()
        .map(|data| Manga {
            id: data.id.clone(),
            title: localized_title(&data.attributes),
            cover: cover(&data),
        })
        .collect())
}

pub fn chapters(manga_id: &str) -> Result<Vec<Chapter>, super::Error> {
    if manga_id.is_empty() || !manga_id.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
        return Err(super::Error::Slug);
    }
    let url = format!(
        "https://api.mangadex.org/manga/{}/feed?limit=100&translatedLanguage[]=fr&translatedLanguage[]=en&order[chapter]=desc&includes[]=scanlation_group",
        manga_id
    );
    let collection: Collection<ChapterData> = get(&url)?;
    Ok(collection
        .data
        .into_iter()
        .filter(|data| data.attributes.external_url.is_none() && data.attributes.pages != Some(0))
        .map(|data| {
            let attributes = data.attributes;
            Chapter {
                id: data.id,
                number: attributes.chapter.unwrap_or_else(|| "?".into()),
                title: attributes.title,
                language: attributes
                    .translated_language
                    .unwrap_or_else(|| "und".into()),
            }
        })
        .collect())
}

#[derive(Debug, Deserialize)]
struct AtHome {
    #[serde(rename = "baseUrl")]
    base_url: String,
    chapter: AtHomeChapter,
}

#[derive(Debug, Deserialize)]
struct AtHomeChapter {
    hash: String,
    data: Vec<String>,
    #[serde(default, rename = "dataSaver")]
    data_saver: Vec<String>,
}

pub fn pages(chapter_id: &str) -> Result<Vec<MangaPage>, super::Error> {
    if chapter_id.is_empty()
        || !chapter_id
            .chars()
            .all(|c| c.is_ascii_hexdigit() || c == '-')
    {
        return Err(super::Error::Slug);
    }
    let response: AtHome = get(&format!(
        "https://api.mangadex.org/at-home/server/{chapter_id}?forcePort443=true"
    ))?;
    let saver = cfg!(target_os = "android")
        && !response.chapter.data_saver.is_empty()
        && response.chapter.data_saver.len() == response.chapter.data.len();
    let (path, files) = if saver {
        ("data-saver", &response.chapter.data_saver)
    } else {
        ("data", &response.chapter.data)
    };
    Ok(files
        .iter()
        .enumerate()
        .filter_map(|(page, file)| {
            Url::parse(&format!(
                "{}/{path}/{}/{}",
                response.base_url, response.chapter.hash, file
            ))
            .ok()
            .map(|url| MangaPage { page, url })
        })
        .collect())
}

fn urlencoding(value: &str) -> String {
    value
        .bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
                (byte as char).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}
