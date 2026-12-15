//! Legacy and modern iOS clients. Only the UIKit adapter depends on Apple frameworks.
#![cfg_attr(not(target_os = "ios"), allow(dead_code))]
use anime_sama::{Client, Error, Host, Quality, Season, Title};
use std::sync::LazyLock;
use url::Url;

mod theme;
#[cfg(target_os = "ios")]
mod ui;

static CLIENT: LazyLock<Client> = LazyLock::new(Client::default);

#[derive(Clone)]
enum Action {
    Home,
    Search(String, u32),
    Details(String, Option<Url>),
    Episodes(Url),
    Play(Url, usize),
    Save(String, String),
    #[cfg(feature = "modern")]
    Glass,
    Appearance,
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
    Video(Url),
}

fn title(t: Title) -> Row {
    Row(
        t.name,
        t.release.unwrap_or_else(|| t.languages.join(" · ")),
        Action::Details(t.slug, t.image),
    )
}

fn fetch(action: Action) -> Result<Output, Error> {
    let page = match action {
        Action::Home => {
            let home = CLIENT.home()?;
            Page(
                "Anime-Sama".into(),
                home.featured
                    .into_iter()
                    .chain(home.episodes)
                    .map(title)
                    .collect(),
            )
        }
        Action::Search(query, page) => {
            let result = CLIENT.search(&query, page)?;
            let mut rows: Vec<_> = result.titles.into_iter().map(title).collect();
            if result.has_next {
                rows.push(Row(
                    "Page suivante".into(),
                    String::new(),
                    Action::Search(query.clone(), page + 1),
                ));
            }
            Page(format!("Recherche · {query}"), rows)
        }
        Action::Details(slug, _) => {
            let details = CLIENT.details(&slug)?;
            let mut rows = vec![Row(
                String::new(),
                details.metadata,
                Action::Save(slug, details.name.clone()),
            )];
            rows.extend(details.seasons.into_iter().map(|s| {
                Row(
                    s.label.clone(),
                    "Voir les épisodes".into(),
                    Action::Episodes(s.url().clone()),
                )
            }));
            Page(details.name, rows)
        }
        Action::Episodes(url) => {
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
                        Action::Episodes(s.url().clone()),
                    )
                })
                .collect();
            for (i, label) in eps.labels.iter().enumerate() {
                let hosts = eps.hosts(i).map(Host::name).collect::<Vec<_>>();
                let (hint, action) = if hosts.is_empty() {
                    ("Indisponible".into(), Action::None)
                } else {
                    (hosts.join(" · "), Action::Play(url.clone(), i))
                };
                rows.push(Row(format!("Épisode {label}"), hint, action));
            }
            Page(format!("Épisodes · {}", season.label), rows)
        }
        Action::Play(url, index) => {
            let eps = CLIENT.episodes(&Season::from_catalogue_url(url)?)?;
            for host in [Host::Uqload, Host::Vidmoly] {
                if eps.hosts(index).any(|h| h == host)
                    && let Ok(stream) = CLIENT.stream_from(&eps, index, host, Quality::Auto)
                    && stream.scheme() == "https"
                {
                    return Ok(Output::Video(stream));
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
                    .unwrap()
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
            .find(|r| matches!(&r.2,Action::Details(s,_) if s=="naruto"))
            .unwrap();
        let Output::Page(Page(_, seasons)) = fetch(hit.2.clone()).unwrap() else {
            panic!()
        };
        let Output::Page(Page(_, episodes)) = fetch(seasons[1].2.clone()).unwrap() else {
            panic!()
        };
        let episode = episodes
            .iter()
            .find(|r| matches!(r.2, Action::Play(_, 0)))
            .unwrap();
        assert!(matches!(fetch(episode.2.clone()),Ok(Output::Video(url)) if url.scheme()=="https"));
    }
}

#[cfg(feature = "modern")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Material {
    Unsupported,
    Opaque,
    Reduced,
    Glass,
}

#[cfg(feature = "modern")]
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

#[cfg(all(test, feature = "modern"))]
#[test]
fn glass_requires_native_support_and_respects_accessibility() {
    assert_eq!(material(false, Some(true), false), Material::Unsupported);
    assert_eq!(material(true, None, false), Material::Glass);
    assert_eq!(material(true, Some(false), false), Material::Opaque);
    assert_eq!(material(true, Some(true), true), Material::Reduced);
    assert_eq!(material(true, Some(true), false), Material::Glass);
}
