//! iOS 16+ client. Only the UIKit adapter depends on Apple frameworks.
#![cfg_attr(not(target_os = "ios"), allow(dead_code))]
use anime_sama::history::Visit;
use anime_sama::{Client, Error, Host, Quality, Season, Title};
use std::sync::LazyLock;
use url::Url;

mod catalogue;
mod local;
mod theme;
#[cfg(target_os = "ios")]
mod ui;

static TRANSFERS: LazyLock<std::sync::Mutex<anime_sama::transfers::Mobile>> =
    LazyLock::new(Default::default);
static CLIENT: LazyLock<Client> = LazyLock::new(Client::default);

#[derive(Clone)]
enum Action {
    Home,
    Offline,
    Transfer(u64, &'static str),
    Download(Url, String, Option<usize>),
    Manga,
    MangaChapters(String),
    Panel(catalogue::Panel),
    Search(String, u32),
    Details(String, Option<Url>),
    Episodes(Url, String, String),
    Play(Box<Visit>),
    Chapter(Url),
    History,
    ImportHistory,
    ExportHistory,
    Save(String, String),
    Glass,
    Appearance,
    Site,
    SaveSite,
    ResetSite,
    Theme(u8),
    OpenUpdates,
    CheckUpdates,
    ToggleUpdates,
    DownloadUpdate,
    Back,
    None,
}

struct Row(String, String, Action);
struct Page(String, Vec<Row>);
enum Output {
    Page(Page),
    Video(Url, Box<Visit>),
}

fn offline_root() -> Result<std::path::PathBuf, Error> {
    let home = std::env::var_os("HOME").ok_or(Error::Unavailable)?;
    Ok(std::path::PathBuf::from(home).join("Library/Application Support/Downloads"))
}

fn fetch(action: Action) -> Result<Output, Error> {
    let page = match action {
        Action::Home => catalogue::home(CLIENT.home()?),
        Action::Transfer(id, cmd) => {
            TRANSFERS
                .lock()
                .map_err(|_| Error::Unavailable)?
                .current(cmd, id);
            return fetch(Action::Offline);
        }
        Action::Offline => {
            let root = offline_root()?;
            let items = anime_sama::offline::library(&root).map_err(|_| Error::Unavailable)?;
            let mut rows = vec![];
            {
                let mut queue = TRANSFERS.lock().map_err(|_| Error::Unavailable)?;
                if let Some((id, t, count)) = queue.current("", 0) {
                    rows.push(Row(
                        format!("{} · {:.0} %", t.name, t.fraction() * 100.),
                        format!(
                            "{count} en file · {:.2} Mio/s · ≈ {} s · Actualiser",
                            t.speed(),
                            t.eta()
                        ),
                        Action::Offline,
                    ));
                    let (label, cmd) = if t.paused() {
                        ("Reprendre", "resume")
                    } else {
                        ("Pause", "pause")
                    };
                    rows.push(Row(label.into(), t.name.clone(), Action::Transfer(id, cmd)));
                    rows.push(Row(
                        "Annuler".into(),
                        t.name.clone(),
                        Action::Transfer(id, "cancel"),
                    ));
                } else if !queue.message.is_empty() {
                    rows.push(Row(
                        queue.message.clone(),
                        "Actualiser".into(),
                        Action::Offline,
                    ));
                }
            }
            for item in items {
                let season = item.season().map_err(|_| Error::Slug)?;
                let kind = item.path.split('/').nth(3).unwrap_or_default().to_owned();
                rows.push(Row(
                    format!("{} · Ép. {}", item.name, item.episode),
                    format!("{kind} · {}", season.label),
                    Action::Play(Box::new(Visit {
                        name: item.name,
                        episode: item.episode,
                        index: item.index,
                        kind,
                        image: None,
                        season: season.url().clone(),
                        time: 0,
                    })),
                ));
            }
            if rows.is_empty() {
                rows.push(Row(
                    "Aucun téléchargement".into(),
                    "Choisis une saison depuis sa fiche.".into(),
                    Action::None,
                ));
            }
            Page("Hors ligne".into(), rows)
        }
        Action::Download(url, name, index) => {
            let season = Season::from_catalogue_url(url)?;
            TRANSFERS
                .lock()
                .map_err(|_| Error::Unavailable)?
                .enqueue(&CLIENT, offline_root()?, season, name, index)
                .map_err(|_| Error::Unavailable)?;
            return fetch(Action::Offline);
        }
        Action::Manga => {
            let mangas = anime_sama::manga::search("", 1)?;
            let rows = mangas
                .into_iter()
                .map(|manga| {
                    Row(
                        manga.title,
                        "Voir les chapitres MangaDex".into(),
                        Action::MangaChapters(manga.id),
                    )
                })
                .collect();
            Page("Mangas".into(), rows)
        }
        Action::MangaChapters(manga) => {
            let chapters = anime_sama::manga::chapters(&manga)?;
            let rows = chapters
                .into_iter()
                .take(100)
                .map(|chapter| {
                    let number = if chapter.number == "?" {
                        "Chapitre".into()
                    } else {
                        format!("Chapitre {}", chapter.number)
                    };
                    Row(
                        number,
                        chapter.language,
                        Action::Chapter(
                            Url::parse(&format!("https://mangadex.org/chapter/{}", chapter.id))
                                .unwrap(),
                        ),
                    )
                })
                .collect();
            Page("Mangas · Chapitres".into(), rows)
        }
        Action::Search(query, page) => {
            let result = CLIENT.search(&query, page)?;
            let mut rows = catalogue::titles(result.titles);
            if result.has_next {
                rows.push(Row(
                    "Page suivante".into(),
                    String::new(),
                    Action::Search(query.clone(), page + 1),
                ));
            }
            let heading = if query.is_empty() {
                "Catalogue".into()
            } else {
                format!("Recherche · {query}")
            };
            Page(heading, rows)
        }
        Action::Details(slug, image) => {
            let details = CLIENT.details(&slug)?;
            let mut rows = vec![
                Row(
                    details.name.clone(),
                    details.genres.join("  /  "),
                    Action::Panel(catalogue::Panel::Banner(image)),
                ),
                Row(
                    String::new(),
                    details.metadata,
                    Action::Save(slug, details.name.clone()),
                ),
            ];
            if !details.synopsis.is_empty() {
                rows.push(Row("Synopsis".into(), details.synopsis, Action::None));
            }
            rows.extend(details.seasons.into_iter().map(|s| {
                Row(
                    s.label.clone(),
                    "Voir les épisodes".into(),
                    Action::Episodes(s.url().clone(), details.name.clone(), s.label.clone()),
                )
            }));
            Page(details.name, rows)
        }
        Action::Episodes(url, name, kind) => {
            let season = Season::from_catalogue_url(url.clone())?;
            let eps = CLIENT.episodes(&season)?;
            let mut rows: Vec<_> = eps
                .languages
                .iter()
                .filter(|s| s.url() != &url)
                .map(|s| {
                    Row(
                        format!("Langue · {}", s.label),
                        String::new(),
                        Action::Episodes(s.url().clone(), name.clone(), kind.clone()),
                    )
                })
                .collect();
            rows.push(Row(
                "Télécharger la saison".into(),
                kind.clone(),
                Action::Download(url.clone(), name.clone(), None),
            ));
            for (i, label) in eps.labels.iter().enumerate() {
                let hosts = eps.hosts(i).map(Host::name).collect::<Vec<_>>();
                let (hint, action) = if hosts.is_empty() {
                    ("Indisponible".into(), Action::None)
                } else {
                    (
                        hosts.join(" · "),
                        Action::Play(Box::new(Visit {
                            name: name.clone(),
                            image: None,
                            season: url.clone(),
                            kind: kind.clone(),
                            episode: label.clone(),
                            index: i,
                            time: 0,
                        })),
                    )
                };
                rows.push(Row(format!("Épisode {label}"), hint, action));
                if !hosts.is_empty() {
                    rows.push(Row(
                        format!("Télécharger l’épisode {label}"),
                        String::new(),
                        Action::Download(url.clone(), name.clone(), Some(i)),
                    ));
                }
            }
            Page(format!("Épisodes · {}", season.label), rows)
        }
        Action::Play(visit) => {
            let cached = anime_sama::offline::Item {
                name: visit.name.clone(),
                path: visit.season.path().into(),
                episode: visit.episode.clone(),
                index: visit.index,
            };
            if let Ok(root) = offline_root()
                && let Some(file) = cached.local(&root)
            {
                let url = local::start(file).map_err(|_| Error::Unavailable)?;
                return Ok(Output::Video(url, visit));
            }
            let eps = CLIENT.episodes(&Season::from_catalogue_url(visit.season.clone())?)?;
            let index = visit.locate(&eps.labels).ok_or(Error::Unavailable)?;
            for host in [Host::Uqload, Host::Vidmoly] {
                if eps.hosts(index).any(|h| h == host)
                    && let Ok(stream) = CLIENT.stream_from(&eps, index, host, Quality::Auto)
                    && stream.scheme() == "https"
                {
                    return Ok(Output::Video(stream, visit));
                }
            }
            return Err(Error::Unavailable);
        }
        _ => return Err(Error::Unavailable),
    };
    Ok(Output::Page(page))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_foreign_season() {
        assert!(
            fetch(Action::Episodes(
                "https://example.org/catalogue/a/saison1/vf/"
                    .parse()
                    .unwrap(),
                String::new(),
                String::new()
            ))
            .is_err()
        );
    }
    #[test]
    #[ignore = "Uses Anime-Sama and a media host"]
    fn browse_to_hls() {
        let Output::Page(Page(_, hits)) = fetch(Action::Search("naruto".into(), 1)).unwrap() else {
            panic!()
        };
        let hit = hits
            .iter()
            .find_map(|r| {
                let Action::Panel(catalogue::Panel::Pair(cards)) = &r.2 else {
                    return None;
                };
                cards
                    .iter()
                    .find(|c| c.slug == "naruto")
                    .map(catalogue::Card::details)
            })
            .unwrap();
        let Output::Page(Page(_, seasons)) = fetch(hit).unwrap() else {
            panic!()
        };
        let Output::Page(Page(_, episodes)) = fetch(
            seasons
                .iter()
                .find(|r| matches!(r.2, Action::Episodes(..)))
                .unwrap()
                .2
                .clone(),
        )
        .unwrap() else {
            panic!()
        };
        let episode = episodes
            .iter()
            .find(|r| matches!(&r.2, Action::Play(v) if v.index==0))
            .unwrap();
        assert!(
            matches!(fetch(episode.2.clone()),Ok(Output::Video(url,_)) if url.scheme()=="https")
        );
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Material {
    Unsupported,
    Opaque,
    Reduced,
    Glass,
}

fn material(available: bool, preferred: Option<bool>, reduce_transparency: bool) -> Material {
    if !available {
        Material::Unsupported
    } else if reduce_transparency {
        Material::Reduced
    } else if preferred.unwrap_or(true) {
        Material::Glass
    } else {
        Material::Opaque
    }
}

#[cfg(test)]
#[test]
fn glass_requires_native_support_and_respects_accessibility() {
    assert_eq!(material(false, Some(true), false), Material::Unsupported);
    assert_eq!(material(true, None, false), Material::Glass);
    assert_eq!(material(true, Some(false), false), Material::Opaque);
    assert_eq!(material(true, Some(true), true), Material::Reduced);
    assert_eq!(material(true, Some(true), false), Material::Glass);
}
