use super::*;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Clone, Serialize, Deserialize)]
pub struct Entry {
    pub title: Title,
    pub season: url::Url,
    pub episode: String,
    pub seconds: f64,
    pub duration: f64,
    pub finished: bool,
}

impl Entry {
    pub fn resume(&self) -> f64 {
        if self.finished { 0. } else { self.seconds }
    }
}

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Default)]
pub struct Library {
    db: Option<Connection>,
    pub history: Vec<Entry>,
    statuses: Vec<(Title, usize)>,
    pub error: Option<String>,
    tab: usize,
}

fn labels(ui: &Ui) -> [&'static str; 6] {
    [
        tr(ui, "À regarder", "Plan to watch"),
        tr(ui, "En cours", "Watching"),
        tr(ui, "En pause", "On hold"),
        tr(ui, "Terminé", "Completed"),
        tr(ui, "Abandonné", "Dropped"),
        tr(ui, "Favoris", "Favourites"),
    ]
}

impl Library {
    pub fn open() -> Self {
        let mut lib = Self::default();
        if let Err(e) = lib.init() {
            lib.error = Some(e.to_string());
        }
        lib
    }

    fn init(&mut self) -> Result<()> {
        let dir = watchlist::data_dir()?;
        std::fs::create_dir_all(&dir)?;
        self.connect(Connection::open(dir.join("library.sqlite3"))?)
    }

    fn connect(&mut self, db: Connection) -> Result<()> {
        db.busy_timeout(Duration::from_millis(150))?;
        db.execute_batch("PRAGMA synchronous=FULL;
            CREATE TABLE IF NOT EXISTS progress(season TEXT, episode TEXT, data TEXT NOT NULL, UNIQUE(season,episode));
            CREATE TABLE IF NOT EXISTS series(slug TEXT PRIMARY KEY, title TEXT NOT NULL, status INTEGER NOT NULL);")?;
        {
            let mut query = db.prepare("SELECT data FROM progress ORDER BY rowid DESC")?;
            for raw in query.query_map([], |r| r.get::<_, String>(0))? {
                self.history.push(serde_json::from_str(&raw?)?);
            }
            let mut query = db.prepare("SELECT title,status FROM series ORDER BY rowid DESC")?;
            for row in
                query.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, usize>(1)?)))?
            {
                let (json, status) = row?;
                self.statuses.push((serde_json::from_str(&json)?, status));
            }
        }
        self.db = Some(db);
        Ok(())
    }

    fn status(&self, slug: &str) -> Option<usize> {
        self.statuses
            .iter()
            .find(|(t, _)| t.slug == slug)
            .map(|(_, i)| *i)
    }

    fn set(&mut self, t: &Title, status: Option<usize>) -> Result<()> {
        let db = self.db.as_ref().ok_or("SQLite")?;
        if let Some(i) = status {
            db.execute(
                "INSERT OR REPLACE INTO series VALUES(?,?,?)",
                params![t.slug, serde_json::to_string(t)?, i],
            )?;
        } else {
            db.execute("DELETE FROM series WHERE slug=?", [&t.slug])?;
        }
        self.statuses.retain(|(old, _)| old.slug != t.slug);
        if let Some(i) = status {
            self.statuses.insert(0, (t.clone(), i));
        }
        Ok(())
    }

    pub fn save(&mut self, entry: Entry) -> Result<()> {
        self.db.as_ref().ok_or("SQLite")?.execute(
            "INSERT OR REPLACE INTO progress VALUES(?,?,?)",
            params![
                entry.season.as_str(),
                entry.episode,
                serde_json::to_string(&entry)?
            ],
        )?;
        let auto = matches!(self.status(&entry.title.slug), None | Some(0));
        self.history
            .retain(|old| old.season != entry.season || old.episode != entry.episode);
        self.history.insert(0, entry);
        if auto {
            self.set(&self.history[0].title.clone(), Some(1))?;
        }
        Ok(())
    }

    pub fn editor(&mut self, ui: &mut Ui, t: &Title) {
        let old = self.status(&t.slug);
        let mut status = old;
        let names = labels(ui);
        let none = tr(ui, "Sans statut", "No status");
        ui.horizontal(|ui| {
            ui.label(tr(ui, "Statut", "Status"));
            ComboBox::from_id_salt("status")
                .width(145.)
                .selected_text(old.and_then(|i| names.get(i)).copied().unwrap_or(none))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut status, None, none);
                    for (i, name) in names.into_iter().enumerate() {
                        ui.selectable_value(&mut status, Some(i), name);
                    }
                });
        });
        if old != status
            && let Err(e) = self.set(t, status)
        {
            self.error = Some(e.to_string());
        }
    }

    pub fn history_selected(&self) -> bool {
        self.tab == 1
    }
    pub fn list(&mut self, ui: &mut Ui, art: &mut Artwork, saved: &[Title]) -> Option<Title> {
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.tab, 0, tr(ui, "Ma sélection", "Saved"));
            ui.selectable_value(&mut self.tab, 1, tr(ui, "Historique", "History"));
            for (i, name) in labels(ui).into_iter().enumerate() {
                ui.selectable_value(&mut self.tab, i + 2, name);
            }
        });
        ui.add_space(12.);
        if self.tab == 1 {
            return self.recent(ui, art, false);
        }
        let filtered;
        let titles = if self.tab == 0 {
            saved
        } else {
            filtered = self
                .statuses
                .iter()
                .filter(|(_, i)| *i + 2 == self.tab)
                .map(|(t, _)| t.clone())
                .collect::<Vec<_>>();
            &filtered
        };
        if titles.is_empty() {
            ui.label(tr(
                ui,
                "Aucun titre dans cette catégorie.",
                "No titles in this category.",
            ));
            return None;
        }
        view::grid(ui, art, titles)
    }

    pub fn recent(&self, ui: &mut Ui, art: &mut Artwork, home: bool) -> Option<Title> {
        let mut seen = std::collections::HashSet::new();
        let mut shown = 0;
        for (i, e) in self.history.iter().enumerate() {
            if home
                && (!seen.insert(&e.title.slug)
                    || e.finished
                    || matches!(self.status(&e.title.slug), Some(2..=4)))
            {
                continue;
            }
            if shown == 0 && home {
                ui.label(
                    RichText::new(tr(ui, "Reprendre la lecture", "Continue watching"))
                        .font(view::bold(21.)),
                );
                ui.add_space(6.);
            }
            let c = colors(ui);
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 74.), Sense::hover());
            shown += 1;
            if ui.is_rect_visible(r) {
                let resp = ui
                    .interact(r, ui.id().with(("history", i)), Sense::click())
                    .on_hover_cursor(CursorIcon::PointingHand);
                let p = ui.painter();
                p.rect_filled(
                    r,
                    12,
                    if resp.hovered() {
                        c.selected
                    } else {
                        c.surface
                    },
                );
                let cover = Rect::from_min_size(r.min + vec2(8., 7.), vec2(104., 59.));
                art.show(ui, e.title.image.as_ref(), cover, 7);
                let line =
                    Rect::from_min_size(r.min + vec2(128., 12.), vec2(r.width() - 184., 23.));
                view::caption(ui, line, &e.title.name, view::bold(17.), c.ink, 1);
                let path = e
                    .season
                    .path()
                    .trim_end_matches('/')
                    .split('/')
                    .skip(3)
                    .collect::<Vec<_>>()
                    .join(" · ");
                let mark = if e.finished {
                    tr(ui, "Vu", "Watched").into()
                } else {
                    player::timestamp(e.seconds)
                };
                view::caption(
                    ui,
                    line.translate(vec2(0., 26.)),
                    &format!("{path}   ·   Ep. {}   ·   {mark}", e.episode),
                    FontId::proportional(14.),
                    c.muted,
                    1,
                );
                p.text(
                    r.right_center() - vec2(27., 0.),
                    Align2::CENTER_CENTER,
                    "▶",
                    view::bold(17.),
                    c.accent,
                );
                if e.duration > 0. {
                    let mut bar = Rect::from_min_size(
                        cover.left_bottom() - vec2(0., 4.),
                        vec2(cover.width(), 4.),
                    );
                    p.rect_filled(bar, 2, c.panel);
                    bar.set_width(bar.width() * (e.seconds / e.duration).clamp(0., 1.) as f32);
                    p.rect_filled(bar, 2, c.accent);
                }
                if resp.clicked() {
                    let mut t = e.title.clone();
                    t.release_url = Some(e.season.clone());
                    t.release = Some(format!("Épisode {}", e.episode));
                    return Some(t);
                }
            }
            if home && shown == 2 {
                break;
            }
        }
        if shown > 0 {
            ui.add_space(16.);
        } else if !home {
            ui.label(tr(ui, "Aucun épisode visionné.", "No episodes watched."));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn progress_survives_restart_and_keeps_manual_status() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("library.sqlite3");
        let open = || {
            let mut l = Library::default();
            l.connect(Connection::open(&path).unwrap()).unwrap();
            l
        };
        let mut l = open();
        let mut e = Entry {
            title: Title {
                name: "Demo".into(),
                slug: "demo".into(),
                image: None,
                formats: vec![],
                genres: vec![],
                languages: vec![],
                release: None,
                release_url: None,
            },
            season: "https://anime-sama.tv/catalogue/demo/saison1/vostfr/"
                .parse()
                .unwrap(),
            episode: "1".into(),
            seconds: 11.,
            duration: 60.,
            finished: false,
        };
        l.save(e.clone()).unwrap();
        assert_eq!(l.status("demo"), Some(1));
        l.set(&e.title, Some(5)).unwrap();
        e.seconds = 28.;
        l.save(e.clone()).unwrap();
        e.episode = "2".into();
        e.finished = true;
        l.save(e).unwrap();
        drop(l);
        let l = open();
        assert_eq!(l.status("demo"), Some(5));
        assert_eq!(l.history.len(), 2);
        assert_eq!(l.history[0].resume(), 0.);
        assert_eq!(l.history[1].resume(), 28.);
    }
}
