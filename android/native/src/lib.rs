//! JNI boundary. Only public catalogue data crosses into saved UI state.
//! Episode tokens and mirror IDs stay in Rust and are refreshed for every play.
use anime_sama::skip::{AutoSkip, Episode};
use anime_sama::updates::Release;
use anime_sama::{Client, Error, Quality, Season};
use jni::{
    JNIEnv,
    objects::{JClass, JObject, JString, JValue},
    sys::jbyteArray,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::{LazyLock, Mutex};

static OFFER: Mutex<Option<Release>> = Mutex::new(None);
use url::Url;

static TRANSFERS: LazyLock<Mutex<anime_sama::transfers::Mobile>> = LazyLock::new(Default::default);

#[unsafe(no_mangle)]
pub extern "system" fn Java_fr_animesama_mobile_Api_spring(
    _: JNIEnv,
    _: JClass,
    value: f32,
    velocity: f32,
    target: f32,
    dt: f32,
) -> i64 {
    let mut spring = anime_sama::animation::Spring { value, velocity };
    spring.step(target, dt);
    ((spring.value.to_bits() as i64) << 32) | (spring.velocity.to_bits() as i64)
}

static CLIENT: LazyLock<Client> = LazyLock::new(Client::default);

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
enum Request {
    History {
        current: String,
        import: Option<String>,
        play: Option<Played>,
    },
    Updates,
    Transfer {
        command: String,
        id: u64,
    },
    Download {
        root: String,
        url: Url,
        name: String,
        index: Option<usize>,
    },
    Offline {
        root: String,
    },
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
    #[serde(rename = "manga_search")]
    MangaSearch {
        query: String,
        page: u32,
    },
    #[serde(rename = "manga_chapters")]
    MangaChapters {
        manga: String,
    },
    #[serde(rename = "manga_pages")]
    MangaPages {
        chapter: String,
    },
}

#[derive(Deserialize)]
struct Played {
    name: String,
    image: Option<Url>,
    url: Url,
    kind: String,
    episode: String,
    index: usize,
}

fn history(current: String, import: Option<String>, play: Option<Played>) -> Result<Value, Error> {
    use anime_sama::history::{self, Visit};
    let read = |s: &str| history::parse(s.as_bytes()).map_err(|_| Error::Markup("history"));
    let mut items = if current.is_empty() {
        vec![]
    } else {
        read(&current)?
    };
    let mut added = 0;
    if let Some(data) = import {
        added = history::merge(&mut items, read(&data)?);
    }
    if let Some(p) = play {
        Season::from_catalogue_url(p.url.clone())?;
        history::record(
            &mut items,
            Visit {
                name: p.name,
                image: p.image,
                season: p.url,
                kind: p.kind,
                episode: p.episode,
                index: p.index,
                time: history::now(),
            },
        );
    }
    let backup = history::backup(&items).to_string();
    let titles = read(&backup)?
        .into_iter()
        .map(|v| {
            let mut title = json!(v.title());
            title["release"] = json!(v.subtitle());
            title["history_index"] = json!(v.index);
            title["history_label"] = json!(v.episode);
            title["chapter"] = json!(v.chapter());
            title
        })
        .collect::<Vec<_>>();
    Ok(json!({"backup":backup,"titles":titles,"added":added}))
}

fn options(items: &[Season]) -> Vec<Value> {
    items
        .iter()
        .map(|s| json!({"label": s.label, "url": s.url()}))
        .collect()
}

fn run(req: Request) -> Result<Vec<u8>, Error> {
    let result = match req {
        Request::History {
            current,
            import,
            play,
        } => history(current, import, play)?,
        Request::Download {
            root,
            url,
            name,
            index,
        } => {
            let season = Season::from_catalogue_url(url)?;
            let mut queue = TRANSFERS.lock().map_err(|_| Error::Unavailable)?;
            queue
                .enqueue(&CLIENT, root.into(), season, name, index)
                .map_err(|_| Error::Unavailable)?;
            json!({"queued":true})
        }
        Request::Transfer { command, id } => {
            let mut queue = TRANSFERS.lock().map_err(|_| Error::Unavailable)?;
            if let Some((key, t, count)) = queue.current(&command, id) {
                json!({"id":key,"name":t.name,"path":t.path,"index":t.episode(),"count":count,
                    "paused":t.paused(),"progress":t.fraction(),"part":t.episode_fraction(),"speed":t.speed(),"eta":t.eta()})
            } else {
                json!({"message":queue.message})
            }
        }
        Request::Offline { root } => {
            let dir = std::path::Path::new(&root);
            match anime_sama::offline::library(dir) {
                Ok(items) => {
                    let entries: Vec<_> = items.iter().filter_map(|item| {
                        let path = item.local(dir)?;
                        let file = Url::from_file_path(path).ok()?;
                        Some(json!({"name":item.name, "episode":item.episode, "index":item.index,
                            "url":item.season().ok()?.url(), "file":file, "kind":item.path.split('/').nth(3)}))
                    }).collect();
                    json!({"items":entries})
                }
                Err(e) => json!({"message":e.to_string()}),
            }
        }
        Request::Updates => {
            use anime_sama::updates::{Edition, check};
            match check(Edition::Android) {
                Ok(release) => {
                    let result = json!({"release":release});
                    *OFFER.lock().unwrap_or_else(|e| e.into_inner()) = release;
                    result
                }
                Err(_) => json!({"error":"Impossible de vérifier les versions sur GitHub."}),
            }
        }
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
            let skip = Episode::from_labels(&s, &episodes.labels, episode);
            json!({"url":stream, "skip":skip})
        }
        Request::Artwork { url } => return CLIENT.artwork(&url),
        Request::MangaSearch { query, page } => {
            json!({"titles": anime_sama::manga::search(&query, page)?})
        }
        Request::MangaChapters { manga } => {
            json!({"chapters": anime_sama::manga::chapters(&manga)?})
        }
        Request::MangaPages { chapter } => {
            json!({"pages": anime_sama::manga::pages(&chapter)?})
        }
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
pub extern "system" fn Java_fr_animesama_mobile_Api_setSite(
    mut env: JNIEnv,
    _class: JClass,
    input: JString,
) -> jni::sys::jstring {
    let Ok(value) = env.get_string(&input) else {
        return std::ptr::null_mut();
    };
    let value: String = value.into();
    let Some(url) = anime_sama::set_site(&value) else {
        return std::ptr::null_mut();
    };
    env.new_string(url.as_str())
        .map(|s| s.into_raw())
        .unwrap_or_default()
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

// Use only the GitHub metadata already verified for the displayed offer.
// JNI passes a digest, a private staging file and a progress listener, never a URL.
#[unsafe(no_mangle)]
pub extern "system" fn Java_fr_animesama_mobile_Api_downloadUpdate(
    mut env: JNIEnv,
    _class: JClass,
    digest: JString,
    path: JString,
    callback: JObject,
) {
    let Ok(digest) = env.get_string(&digest) else {
        return;
    };
    let digest: String = digest.into();
    let Ok(path) = env.get_string(&path) else {
        return;
    };
    let path: String = path.into();
    let offer = OFFER.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let Some(release) = offer.filter(|r| r.sha256 == digest) else {
        let _ = env.throw_new(
            "java/io/IOException",
            "Relance la vérification des mises à jour.",
        );
        return;
    };
    let mut previous = 0;
    let result = std::fs::File::create(path).and_then(|mut file| {
        release.download(&mut file, |bytes| {
            let percent = (100 * bytes / release.size) as i32;
            if percent != previous && !env.exception_check().unwrap_or(true) {
                previous = percent;
                let _ = env.call_method(&callback, "progress", "(I)V", &[JValue::Int(percent)]);
            }
        })?;
        file.sync_all()
    });
    if result.is_err() && !env.exception_check().unwrap_or(true) {
        let _ = env.throw_new(
            "java/io/IOException",
            "Téléchargement ou vérification de l’APK impossible.",
        );
    }
}

// PlayerActivity calls these on the Android main thread. The numeric handle
// keeps separate activities isolated without passing Rust pointers through JNI.
thread_local! {
    static SKIPS: std::cell::RefCell<std::collections::BTreeMap<i64,AutoSkip>> = const {std::cell::RefCell::new(std::collections::BTreeMap::new())};
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_fr_animesama_mobile_Api_beginSkip(
    _: JNIEnv,
    _: JClass,
    mal: i32,
    number: i32,
    intro: jni::sys::jboolean,
    outro: jni::sys::jboolean,
) -> i64 {
    if mal <= 0 || number <= 0 || (intro == 0 && outro == 0) {
        return 0;
    }
    let episode = Episode {
        mal: mal as u32,
        number: number as u32,
    };
    SKIPS.with_borrow_mut(|sessions| {
        let id = sessions.keys().next_back().copied().unwrap_or_default() + 1;
        sessions.insert(id, AutoSkip::new(Some(episode), intro != 0, outro != 0));
        id
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_fr_animesama_mobile_Api_skipTarget(
    _: JNIEnv,
    _: JClass,
    id: i64,
    position: i64,
    duration: i64,
) -> i64 {
    SKIPS.with_borrow_mut(|sessions| {
        let Some(track) = sessions.get_mut(&id) else {
            return -1;
        };
        if let Some(target) = track.tick(position as f64 / 1000., duration as f64 / 1000.) {
            return (target * 1000.).round() as i64;
        }
        if track.active() { 0 } else { -1 }
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_fr_animesama_mobile_Api_endSkip(_: JNIEnv, _: JClass, id: i64) {
    SKIPS.with_borrow_mut(|sessions| {
        sessions.remove(&id);
    });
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
    fn history_import_and_replay_keep_the_same_episode() {
        let play = json!({"name":"Démo","kind":"Saga 4","episode":"207","index":0,
            "url":"https://anime-sama.tv/catalogue/demo/s4/vf/"});
        let run = |current: &str, import: Value, play: Value| -> Value {
            let input = json!({"op":"history","current":current,"import":import,"play":play});
            serde_json::from_slice(&request(&input.to_string()).unwrap()).unwrap()
        };
        let first = run("", Value::Null, play.clone());
        let copy = run("", first["backup"].clone(), Value::Null);
        assert_eq!(copy["added"], 1);
        let replay = run(copy["backup"].as_str().unwrap(), Value::Null, play);
        assert_eq!(replay["titles"].as_array().unwrap().len(), 1);
        assert_eq!(replay["titles"][0]["history_label"], "207");
        assert_eq!(replay["titles"][0]["history_index"], 0);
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
