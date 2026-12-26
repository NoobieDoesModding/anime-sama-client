//! The mobile catalogue model contains no UIKit objects. Each shelf owns its
//! titles so opening another page cannot change what an old card points to.
use super::*;
use std::sync::Arc;

#[derive(Clone)]
pub(super) struct Card {
    pub slug: String,
    pub name: String,
    pub hint: String,
    pub image: Option<Url>,
    pub scan: Option<Url>,
}

impl Card {
    pub fn details(&self) -> Action {
        Action::Details(self.slug.clone(), self.image.clone())
    }
    fn from_title(t: Title, kind: &str) -> Self {
        let hint = if kind == "À l’affiche" && !t.genres.is_empty() {
            t.genres
                .iter()
                .take(3)
                .cloned()
                .collect::<Vec<_>>()
                .join("  /  ")
        } else {
            t.release.filter(|s| !s.is_empty()).unwrap_or_else(|| {
                if t.languages.is_empty() {
                    t.formats.join(" · ")
                } else {
                    t.languages.join(" / ")
                }
            })
        };
        let scan = t.release_url.filter(|u| {
            kind == "Derniers scans"
                && u.scheme() == "https"
                && u.origin() == anime_sama::site().origin()
                && u.path().starts_with("/catalogue/")
        });
        Self {
            slug: t.slug,
            name: t.name,
            hint,
            image: t.image,
            scan,
        }
    }
}

#[derive(Clone)]
pub(super) enum Panel {
    Featured(Arc<[Card]>, usize),
    Shelf(Arc<[Card]>),
    Pair(Arc<[Card]>),
    Banner(Option<Url>),
    Themes(Vec<(u8, String)>),
}

fn panel(name: &str, panel: Panel) -> Row {
    Row(name.to_owned(), String::new(), Action::Panel(panel))
}

pub(super) fn gallery() -> Page {
    let Page(title, options) = theme::gallery();
    let mut options = options
        .into_iter()
        .filter_map(|row| match row.2 {
            Action::Theme(id) => Some((id, row.0)),
            _ => None,
        })
        .peekable();
    let mut rows = vec![];
    while options.peek().is_some() {
        rows.push(panel("", Panel::Themes(options.by_ref().take(2).collect())));
    }
    Page(title, rows)
}

pub(super) fn home(home: anime_sama::Home) -> Page {
    let mut rows = vec![];
    for (name, titles) in [
        ("À l’affiche", home.featured),
        ("Derniers épisodes", home.episodes),
        ("Pépites à voir", home.gems),
        ("Classiques", home.classics),
        ("Nouveautés", home.new_titles),
        ("Derniers scans", home.scans),
    ] {
        if titles.is_empty() {
            continue;
        }
        let cards = titles
            .into_iter()
            .map(|t| Card::from_title(t, name))
            .collect();
        let kind = if name == "À l’affiche" {
            Panel::Featured(cards, 0)
        } else {
            Panel::Shelf(cards)
        };
        rows.push(panel(name, kind));
    }
    Page("Anime-Sama".into(), rows)
}

pub(super) fn grid(cards: impl IntoIterator<Item = Card>) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut items = cards.into_iter().peekable();
    while items.peek().is_some() {
        rows.push(panel("", Panel::Pair(items.by_ref().take(2).collect())));
    }
    rows
}

pub(super) fn titles(titles: Vec<Title>) -> Vec<Row> {
    grid(titles.into_iter().map(|t| Card::from_title(t, "")))
}

pub(super) fn advance(row: &mut Row) {
    if let Action::Panel(Panel::Featured(items, index)) = &mut row.2
        && !items.is_empty()
    {
        *index = (*index + 1) % items.len();
    }
}

pub(super) fn reverse(row: &mut Row) {
    if let Action::Panel(Panel::Featured(items, index)) = &mut row.2
        && !items.is_empty()
    {
        *index = (*index + items.len() - 1) % items.len();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gallery_keeps_every_theme_including_automatic() {
        let p = gallery();
        let available = theme::gallery().1;
        let expected = available
            .into_iter()
            .map(|row| match row.2 {
                Action::Theme(id) => id,
                _ => panic!("unexpected theme entry"),
            })
            .collect::<Vec<_>>();
        assert_eq!(expected.first(), Some(&theme::AUTO));
        assert_eq!(p.1.len(), expected.len().div_ceil(2));
        for (row, group) in p.1.into_iter().zip(expected.chunks(2)) {
            let Action::Panel(Panel::Themes(pair)) = row.2 else {
                panic!()
            };
            assert!(pair.into_iter().map(|(id, _)| id).eq(group.iter().copied()));
        }
    }

    fn sample(name: &str) -> Title {
        Title {
            name: name.into(),
            slug: name.into(),
            image: None,
            formats: vec!["Anime".into()],
            genres: vec!["Action".into()],
            languages: vec!["VOSTFR".into()],
            release: None,
            release_url: None,
        }
    }

    #[test]
    fn discovery_skips_empty_shelves_and_cycles_features() {
        let mut p = home(anime_sama::Home {
            featured: vec![sample("a"), sample("b")],
            episodes: vec![sample("c")],
            scans: vec![],
            classics: vec![],
            gems: vec![sample("d")],
            new_titles: vec![],
        });
        assert_eq!(
            p.1.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(),
            ["À l’affiche", "Derniers épisodes", "Pépites à voir"]
        );
        for name in ["a", "b", "a"] {
            let Action::Panel(Panel::Featured(items, i)) = &p.1[0].2 else {
                panic!()
            };
            assert_eq!(items[*i].name, name);
            assert_eq!(items[*i].hint, "Action");
            advance(&mut p.1[0]);
        }
    }

    #[test]
    fn grid_preserves_order_and_last_single_card() {
        let rows = titles(vec![sample("a"), sample("b"), sample("c")]);
        assert_eq!(rows.len(), 2);
        let Action::Panel(Panel::Pair(items)) = &rows[1].2 else {
            panic!()
        };
        assert_eq!(items.len(), 1);
        assert!(matches!(items[0].details(),Action::Details(s,_) if s=="c"));
        assert!(titles(vec![]).is_empty());
    }
}
