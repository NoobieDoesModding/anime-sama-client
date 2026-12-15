//! JNI boundary. Only public catalogue data crosses into saved UI state.
//! Episode tokens and mirror IDs stay in Rust and are refreshed for every play.
use anime_sama::{Client, Error, Quality, Season};
use jni::{
    JNIEnv,
    objects::{JClass, JString},
    sys::jbyteArray,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::LazyLock;
use url::Url;

static CLIENT: LazyLock<Client> = LazyLock::new(Client::default);

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
enum Request {
    Home,
    Search {
        query: String,
        page: u32,
    },
    Details {
        slug: String,
        release: Option<Url>,
    },
    Episodes {
        url: Url,
    },
    Stream {
        url: Url,
        episode: usize,
        host: String,
        quality: String,
    },
    Artwork {
        url: Url,
    },
}

fn options(items: &[Season]) -> Vec<Value> {
    items
        .iter()
        .map(|s| json!({"label": s.label, "url": s.url()}))
        .collect()
}

fn run(req: Request) -> Result<Vec<u8>, Error> {
    let result = match req {
        Request::Home => {
            let home = CLIENT.home()?;
            json!({"featured":home.featured, "episodes":home.episodes, "scans":home.scans,
                "classics":home.classics, "gems":home.gems, "new_titles":home.new_titles})
        }
        Request::Search { query, page } => {
            let p = CLIENT.search(&query, page)?;
            json!({"titles":p.titles,"has_next":p.has_next})
        }
        Request::Details { slug, release } => {
            let d = CLIENT.details(&slug)?;
            let initial = release.as_ref().and_then(|u| {
                d.seasons
                    .iter()
                    .enumerate()
                    .find_map(|(i, s)| s.for_release(u).map(|v| json!({"index":i,"url":v.url()})))
            });
            json!({"name":d.name,"metadata":d.metadata,"synopsis":d.synopsis,
                "genres":d.genres,"seasons":options(&d.seasons),"initial":initial})
        }
        Request::Episodes { url } => {
            let s = Season::from_catalogue_url(url)?;
            let episodes = CLIENT.episodes(&s)?;
            let hosts: Vec<Vec<_>> = (0..episodes.labels.len())
                .map(|i| episodes.hosts(i).map(|h| h.name()).collect())
                .collect();
            json!({"labels":episodes.labels,"hosts":hosts,"languages":options(&episodes.languages),
                "language":s.label})
        }
        Request::Stream {
            url,
            episode,
            host,
            quality,
        } => {
            let s = Season::from_catalogue_url(url)?;
            let episodes = CLIENT.episodes(&s)?;
            let mirror = episodes
                .hosts(episode)
                .find(|h| h.name() == host)
                .ok_or(Error::Unavailable)?;
            let quality = match quality.as_str() {
                "hd" => Quality::Hd,
                "auto" => Quality::Auto,
                _ => Quality::Eco,
            };
            let stream = CLIENT.stream_from(&episodes, episode, mirror, quality)?;
            json!({"url":stream})
        }
        Request::Artwork { url } => return CLIENT.artwork(&url),
    };
    Ok(result.to_string().into_bytes())
}

fn request(input: &str) -> Result<Vec<u8>, &'static str> {
    let req = serde_json::from_str(input).map_err(|_| "Paramètres invalides.")?;
    run(req).map_err(|e| match e {
        Error::Http(_) => "Connexion impossible. Vérifie le réseau puis réessaie.",
        Error::Markup(_) => "Page illisible. Le site a peut-être changé.",
        Error::Unavailable => "Vidéo indisponible. Essaie une autre source ou une autre langue.",
        _ => "Adresse ou page invalide.",
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_fr_animesama_mobile_Api_request(
    mut env: JNIEnv,
    _class: JClass,
    input: JString,
) -> jbyteArray {
    let Ok(input) = env.get_string(&input) else {
        return std::ptr::null_mut();
    };
    let input: String = input.into();
    match std::panic::catch_unwind(|| request(&input)).unwrap_or(Err("Erreur du client.")) {
        Ok(data) => env
            .byte_array_from_slice(&data)
            .map(|v| v.into_raw())
            .unwrap_or_default(),
        Err(message) => {
            let _ = env.throw_new("java/io/IOException", message);
            std::ptr::null_mut()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_requests_before_network_access() {
        for input in [
            r#"{"op":"search","query":"x","page":0}"#,
            r#"{"op":"details","slug":"../x"}"#,
            r#"{"op":"artwork","url":"https://example.com/img/test.png"}"#,
            r#"{"op":"episodes","url":"https://evil.example/catalogue/a/s/vf/"}"#,
            r#"{"op":"episodes","url":"https://anime-sama.tv/api/lien.php"}"#,
            r#"{"op":"episodes","url":"https://anime-sama.tv/catalogue/a/s/vf/?q=1"}"#,
            r#"{"op":"stream","episode":-1}"#,
        ] {
            assert!(request(input).is_err());
        }
    }

    #[test]
    fn restores_language() {
        let s = Season::from_catalogue_url(
            Url::parse("https://anime-sama.tv/catalogue/a/s1/vostfr/").unwrap(),
        )
        .unwrap();
        assert_eq!(s.label, "VOSTFR");
        assert_eq!(
            options(&[s])[0]["url"],
            "https://anime-sama.tv/catalogue/a/s1/vostfr/"
        );
    }

    #[test]
    #[ignore = "contacts Anime-Sama and a media host"]
    fn live_android() {
        let call = |input: Value| -> Value {
            serde_json::from_slice(&request(&input.to_string()).unwrap()).unwrap()
        };
        let home = call(json!({"op":"home"}));
        assert!(home["episodes"][0]["name"].is_string());
        let search = call(json!({"op":"search","query":"blue box","page":1}));
        assert!(search["titles"][0]["slug"].is_string());
        let detail = call(json!({"op":"details","slug":"blue-box"}));
        let url = &detail["seasons"][0]["url"];
        let eps = call(json!({"op":"episodes","url":url}));
        let stream = call(
            json!({"op":"stream","url":url,"episode":0,"host":eps["hosts"][0][0],"quality":"eco"}),
        );
        assert!(stream["url"].as_str().unwrap().contains(".m3u8"));
    }
}
