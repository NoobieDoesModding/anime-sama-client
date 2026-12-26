use super::*;
use anime_sama::history::{self, Visit};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::path::Path;
use std::time::Duration;

#[derive(Clone, Serialize, Deserialize)]
pub struct Entry {
    pub title: Title,
    pub season: url::Url,
    pub episode: String,
    pub seconds: f64,
    pub duration: f64,
    pub finished: bool,
    #[serde(default)]
    pub index: Option<usize>,
    #[serde(default)]
    pub time: u64,
    #[serde(default)]
    pub kind: String,
}

impl Entry {
    // Desktop history stores absolute URLs. Replay only their catalogue path on the active site.
    pub fn current_season(&self) -> url::Url {
        let mut url = anime_sama::site();
        url.set_path(self.season.path());
        url
    }

    pub fn visit(&self) -> Visit {
        Visit {
            name: self.title.name.clone(),
            image: self.title.image.clone(),
            season: self.season.clone(),
            kind: if self.kind.is_empty() {
                self.season
                    .path()
                    .split('/')
                    .nth(3)
                    .unwrap_or_default()
                    .into()
            } else {
                self.kind.clone()
            },
            episode: self.episode.clone(),
            index: self
                .index
                .unwrap_or_else(|| self.episode.parse::<usize>().unwrap_or(1).saturating_sub(1)),
            time: self.time,
        }
    }

    pub fn resume(&self) -> f64 {
        if self.finished { 0. } else { self.seconds }
    }
}

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Default)]
pub struct Library {
    db: Option<Connection>,
    pub history: Vec<Entry>,
    pub(super) statuses: Vec<(Title, usize)>,
    pub error: Option<String>,
    tab: usize,
    file: String,
    notice: String,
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

    pub(super) fn set(&mut self, t: &Title, status: Option<usize>) -> Result<()> {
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

    pub fn import(&mut self, path: &Path) -> Result<usize> {
        let mut bytes = Vec::new();
        std::fs::File::open(path)?
            .take(history::MAX_BYTES as u64 + 1)
            .read_to_end(&mut bytes)?;
        let visits = history::parse(&bytes)?;
        let tx = self.db.as_mut().ok_or("SQLite")?.transaction()?;
        // Reserve older row IDs so imports never displace local playback.
        let mut id: i64 =
            tx.query_row("SELECT COALESCE(MIN(rowid), 1) FROM progress", [], |row| {
                row.get(0)
            })?;
        let mut added = vec![];
        for v in visits {
            let item = Entry {
                title: v.title(),
                season: v.season,
                episode: v.episode,
                index: Some(v.index),
                time: v.time,
                kind: v.kind,
                seconds: 0.,
                duration: 0.,
                finished: false,
            };
            id = id.checked_sub(1).ok_or("SQLite")?;
            let inserted = tx.execute(
                "INSERT INTO progress(rowid,season,episode,data) VALUES(?,?,?,?)
                 ON CONFLICT(season,episode) DO NOTHING",
                params![
                    id,
                    item.season.as_str(),
                    item.episode,
                    serde_json::to_string(&item)?
                ],
            )?;
            if inserted == 1 {
                added.push(item);
            }
        }
        tx.commit()?;
        let count = added.len();
        self.history.extend(added);
        Ok(count)
    }

    pub fn export(&self, path: &Path) -> Result<usize> {
        let db = self.db.as_ref().ok_or("SQLite")?;
        let visits: Vec<_> = self.history.iter().map(Entry::visit).collect();
        let mut backup = history::backup(&visits);
        backup["_exportedAt"] = db
            .query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ','now')", [], |r| {
                r.get::<_, String>(0)
            })?
            .into();
        let bytes = serde_json::to_vec_pretty(&backup)?;
        history::parse(&bytes)?;
        let mut temp = tempfile::NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))?;
        temp.write_all(&bytes)?;
        temp.as_file().sync_all()?;
        temp.persist_noclobber(path).map_err(|e| e.error)?;
        Ok(visits.len())
    }

    fn transfer(&mut self, ui: &mut Ui) {
        if let Some(path) = ui.input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone())) {
            self.file = path.to_string_lossy().into_owned();
            self.notice.clear();
        }
        ui.label(tr(ui,"Dépose une sauvegarde Anime-Sama ou saisis le chemin du fichier JSON. Seul l’historique est importé.","Drop an Anime-Sama backup or enter the JSON file path. Only history is imported."));
        ui.horizontal_wrapped(|ui| {
            if ui
                .add(
                    TextEdit::singleline(&mut self.file)
                        .hint_text("historique.json")
                        .desired_width(300.),
                )
                .changed()
            {
                self.notice.clear();
            }
            let path = Path::new(self.file.trim().trim_matches('"'));
            let enabled = !path.as_os_str().is_empty();
            let import = ui
                .add_enabled(enabled, Button::new(tr(ui, "Importer", "Import")))
                .clicked();
            let export = ui
                .add_enabled(enabled, Button::new(tr(ui, "Exporter", "Export")))
                .clicked();
            if import {
                let path = path.to_owned();
                self.notice = match self.import(&path) {
                    Ok(n) => format!("{} {n}", tr(ui, "Entrées ajoutées ·", "Entries added ·")),
                    Err(err) => format!("{} · {err}", tr(ui, "Import impossible", "Import failed")),
                };
            } else if export {
                self.notice = match self.export(path) {
                    Ok(n) => format!(
                        "{} {n}",
                        tr(ui, "Entrées exportées ·", "Entries exported ·")
                    ),
                    Err(err) => format!("{} · {err}", tr(ui, "Export impossible", "Export failed")),
                };
            }
        });
        if !self.notice.is_empty() {
            ui.label(&self.notice);
        }
        ui.add_space(10.);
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
            self.transfer(ui);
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
                && (e.episode.starts_with("Chapitre ")
                    || !seen.insert(&e.title.slug)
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
                } else if e.seconds == 0. {
                    tr(ui, "Importé", "Imported").into()
                } else {
                    player::timestamp(e.seconds)
                };
                let episode = if e.episode.starts_with("Chapitre ") {
                    e.episode.clone()
                } else {
                    format!("Ep. {}", e.episode)
                };
                view::caption(
                    ui,
                    line.translate(vec2(0., 26.)),
                    &format!("{path}   ·   {episode}   ·   {mark}"),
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
                    t.release_url = Some(e.current_season());
                    t.release = Some(e.visit().label());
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
            index: Some(0),
            time: 1,
            kind: "Saison 1".into(),
        };
        l.save(e.clone()).unwrap();
        assert_eq!(l.status("demo"), Some(1));
        l.set(&e.title, Some(5)).unwrap();
        e.seconds = 28.;
        l.save(e.clone()).unwrap();
        e.episode = "2".into();
        e.index = Some(1);
        e.time = 2;
        e.finished = true;
        l.save(e).unwrap();
        drop(l);
        let l = open();
        assert_eq!(l.status("demo"), Some(5));
        assert_eq!(l.history.len(), 2);
        assert_eq!(l.history[0].resume(), 0.);
        assert_eq!(l.history[1].resume(), 28.);
        let backup = dir.path().join("history.json");
        assert_eq!(l.export(&backup).unwrap(), 2);
        assert!(l.export(&backup).is_err());
        let mut imported = Library::default();
        imported
            .connect(Connection::open_in_memory().unwrap())
            .unwrap();
        imported.save(l.history[1].clone()).unwrap();
        assert_eq!(imported.import(&backup).unwrap(), 1);
        assert_eq!(imported.import(&backup).unwrap(), 0);
        assert_eq!(imported.history[0].resume(), 28.);
        assert_eq!(imported.history[1].episode, "2");
    }
}
