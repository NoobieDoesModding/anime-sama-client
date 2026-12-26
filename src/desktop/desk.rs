use super::*;
use anime_sama::offline::Item;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub columns: HashMap<String, usize>,
    pub folders: Vec<String>,
    pub notes: HashMap<String, String>,
    pub sketches: HashMap<String, Vec<Vec<[f32; 2]>>>,
    pub bookmarks: HashMap<String, usize>,
    pub archived: HashSet<String>,
    pub heights: [u16; 3],
    pub order: [usize; 3],
    pub split: f32,
    pub crops: HashMap<String, f32>,
    pub bento: String,
    pub rtl: bool,
    pub magazine: Vec<usize>,
    pub hidden: [bool; 6],
    pub widgets: [bool; 3],
    pub sizes: [u16; 3],
    pub positions: HashMap<String, [f32; 2]>,
    pub chapter_ids: HashMap<String, String>,
    pub marked: Vec<anime_sama::manga::Manga>,
    pub progress: HashMap<String, String>,
}

#[derive(Default)]
pub struct Desk {
    pub prefs: Preferences,
    pub dirty: bool,
    pub error: Option<String>,
    pub saved: Vec<Title>,
    pub history: Vec<library::Entry>,
    pub local: Vec<Item>,
    pub releases: Vec<Title>,
    pub status: HashMap<String, usize>,
    pub command: Option<Command>,
    pub info: Option<(String, Load<Details>)>,
    pub chapters: Option<(String, Load<Vec<anime_sama::manga::Chapter>>)>,
    pub episodes: Option<(url::Url, Load<anime_sama::Episodes>)>,
    pub queue: Vec<Title>,
    pub mini: bool,
    pub resume_manga: Option<anime_sama::manga::Manga>,
    pub comparisons: HashMap<String, Load<Details>>,
    pub free: Option<u64>,
    pub stamp: Option<(usize, usize, usize, usize, usize)>,
    pub last_seen: u64,
    pub blocked: bool,
}

pub enum Command {
    Open(Title, bool),
    Toggle(Title),
    Status(Title, usize),
    Chapter(
        anime_sama::manga::Manga,
        Vec<anime_sama::manga::Chapter>,
        usize,
    ),
    Local(Item),
    Go(Section),
}

impl Desk {
    pub fn mark(
        &mut self,
        m: &anime_sama::manga::Manga,
        ch: &anime_sama::manga::Chapter,
        i: usize,
    ) {
        let key = format!("manga/{}", m.id);
        self.prefs.marked.retain(|v| v.id != m.id);
        self.prefs.marked.insert(0, m.clone());
        self.prefs.chapter_ids.insert(key.clone(), ch.id.clone());
        self.prefs.bookmarks.insert(key.clone(), i);
        self.prefs
            .progress
            .insert(key, format!("{} · {}", m.title, ch.number));
        self.dirty = true;
    }
    pub fn load(&mut self) {
        let Ok(dir) = watchlist::data_dir() else {
            return;
        };
        let path = dir.join("layouts.json");
        match std::fs::read(path) {
            Ok(raw) => match serde_json::from_slice::<Preferences>(&raw) {
                Ok(p) => self.prefs = p,
                Err(_) => self.blocked = true,
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => self.blocked = true,
        }
        if self.blocked {
            self.error = Some("layouts.json illisible / Cannot read layouts.json".into());
        }
        if self.prefs.heights.contains(&0) {
            self.prefs.heights = [140, 170, 140];
        }
        if self.prefs.sizes.contains(&0) {
            self.prefs.sizes = [170; 3];
        }
        if self.prefs.order.iter().copied().collect::<HashSet<_>>() != HashSet::from([0, 1, 2]) {
            self.prefs.order = [0, 1, 2];
        }
        if self.prefs.magazine.iter().copied().collect::<HashSet<_>>() != (0..6).collect()
            || self.prefs.magazine.len() != 6
        {
            self.prefs.magazine = (0..6).collect();
        }
        if self.prefs.split == 0. {
            self.prefs.split = 0.55;
        }
        self.last_seen = std::fs::read_to_string(dir.join("layout-visit.txt"))
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or_default();
        let _ = std::fs::write(
            dir.join("layout-visit.txt"),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs()
                .to_string(),
        );
    }
    pub fn save(&mut self) {
        if self.blocked || !std::mem::take(&mut self.dirty) {
            return;
        }
        let result = (|| -> std::io::Result<()> {
            let dir = watchlist::data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let mut f = tempfile::NamedTempFile::new_in(&dir)?;
            serde_json::to_writer(&mut f, &self.prefs)?;
            f.persist(dir.join("layouts.json")).map_err(|e| e.error)?;
            Ok(())
        })();
        self.error = result.err().map(|e| e.to_string());
    }
    pub fn latest(&self, slug: &str) -> Option<&library::Entry> {
        self.history.iter().find(|e| e.title.slug == slug)
    }
    pub fn offline(&self, slug: &str) -> bool {
        self.local
            .iter()
            .any(|e| e.path.split('/').nth(2) == Some(slug))
    }
    pub fn seconds(&self, t: &Title) -> u32 {
        self.history
            .iter()
            .find(|e| {
                e.title.slug == t.slug
                    && t.release
                        .as_ref()
                        .is_none_or(|r| r.ends_with(&format!(" {}", e.episode)))
                    && t.release_url
                        .as_ref()
                        .is_none_or(|u| u.path() == e.season.path())
            })
            .map_or(0, |e| e.duration.max(0.) as u32)
    }
}

impl App {
    pub(super) fn sync_desk(&mut self) {
        let d = &mut self.art.desk;
        let saved = self
            .watchlist
            .as_ref()
            .map_or(&[][..], |w| w.titles.as_slice());
        let lib = &self.player.library;
        let local = &self.player.downloads.items;
        let releases = if let Load::Ready(home) = &self.home {
            home.episodes.as_slice()
        } else {
            &[]
        };
        let stamp = (
            saved.len(),
            lib.history.len(),
            local.len(),
            releases.len(),
            lib.statuses.len(),
        );
        if d.stamp != Some(stamp)
            || d.history.first().map(|e| (e.time, e.seconds))
                != lib.history.first().map(|e| (e.time, e.seconds))
        {
            d.saved = saved.to_vec();
            d.history.clone_from(&lib.history);
            d.local.clone_from(local);
            d.releases = releases.to_vec();
            d.status = lib
                .statuses
                .iter()
                .map(|(t, i)| (t.slug.clone(), *i))
                .collect();
            d.free = watchlist::data_dir()
                .ok()
                .and_then(|p| anime_sama::offline::free_space(&p).ok());
            d.stamp = Some(stamp);
        }
    }
    pub(super) fn desk_actions(&mut self, ui: &mut Ui) {
        self.art.desk.save();
        if self.art.desk.mini {
            let recent = self
                .art
                .desk
                .history
                .iter()
                .filter(|e| !e.finished && !e.episode.starts_with("Chapitre "))
                .take(3)
                .map(|e| (e.title.clone(), e.episode.clone()))
                .collect::<Vec<_>>();
            let mut open = true;
            let mut resume = None;
            ui.ctx().show_viewport_immediate(
                ViewportId::from_hash_of("mini-resume"),
                ViewportBuilder::default()
                    .with_title("Anime-Sama")
                    .with_inner_size([340., 182.])
                    .with_always_on_top(),
                |ui, _| {
                    if ui.input(|i| i.viewport().close_requested()) {
                        open = false;
                    }
                    CentralPanel::default().show(ui, |ui| {
                        if recent.is_empty() {
                            ui.label("Aucune lecture / No history");
                        }
                        for (t, episode) in &recent {
                            if ui
                                .add_sized(
                                    [ui.available_width(), 34.],
                                    Button::new(format!("▶  {} · {}", t.name, episode)).truncate(),
                                )
                                .clicked()
                            {
                                resume = Some(t.clone());
                            }
                        }
                        if ui.button("×").clicked() {
                            open = false;
                        }
                    });
                },
            );
            self.art.desk.mini = open;
            if let Some(t) = resume {
                self.art.desk.command = Some(Command::Open(t, true));
            }
        }
        let Some(command) = self.art.desk.command.take() else {
            return;
        };
        let ctx = ui.ctx();
        match command {
            Command::Open(t, quick) => {
                self.select(ctx, t);
                self.player.quick = quick;
            }
            Command::Toggle(t) => {
                if let Ok(list) = &mut self.watchlist {
                    self.error = list.toggle(&t).err().map(|e| e.to_string());
                }
            }
            Command::Status(t, i) => {
                self.error = self
                    .player
                    .library
                    .set(&t, Some(i))
                    .err()
                    .map(|e| e.to_string());
                self.art.desk.stamp = None;
            }
            Command::Chapter(manga, chapters, i) => {
                self.art.desk.mark(&manga, &chapters[i], i);
                self.art.desk.save();
                let reader = reader::Reader::new(ctx, &self.client, &chapters[i], i);
                self.manga_detail = Some(MangaDetail {
                    manga,
                    chapters: Load::Ready(chapters),
                    reader: Some(reader),
                });
            }
            Command::Local(item) => self.player.open_local(ui, item),
            Command::Go(s) => self.navigate(s),
        }
    }
}
