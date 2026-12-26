use super::*;
use anime_sama::transfers::{Queue, Ticket};
use anime_sama::{
    Quality, Season,
    offline::{self, Item},
};
use std::path::PathBuf;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Pending {
    name: String,
    path: String,
    index: Option<usize>,
    quality: Quality,
}

impl Pending {
    fn season(&self) -> Option<Season> {
        let mut url = anime_sama::site();
        url.set_path(&self.path);
        Season::from_catalogue_url(url).ok()
    }
}

pub struct Downloads {
    pending: Option<Pending>,
    root: Option<PathBuf>,
    pub(super) items: Vec<Item>,
    queue: Option<Queue>,
    jobs: std::collections::VecDeque<Arc<Ticket>>,
    scan: Option<mpsc::Receiver<(Vec<Item>, Option<Pending>, u64)>>,
    free: u64,
    meter: anime_sama::animation::Spring,
    done: Option<std::time::Instant>,
    status: String,
}

impl Downloads {
    pub fn new() -> Self {
        let mut d = Self {
            pending: None,
            root: watchlist::data_dir().ok().map(|p| p.join("Downloads")),
            items: vec![],
            queue: Queue::new().ok(),
            jobs: Default::default(),
            scan: None,
            free: 0,
            meter: Default::default(),
            done: None,
            status: String::new(),
        };
        d.reload();
        d
    }

    fn reload(&mut self) {
        let Some(root) = &self.root else {
            self.status = "Stockage indisponible".into();
            return;
        };
        let root = root.clone();
        let (tx, rx) = mpsc::channel();
        self.scan = Some(rx);
        thread::spawn(move || {
            let pending = std::fs::read(root.join("pending.json"))
                .ok()
                .and_then(|b| serde_json::from_slice(&b).ok());
            let items = offline::library(&root).unwrap_or_default();
            let free = offline::free_space(&root).unwrap_or_default();
            let _ = tx.send((items, pending, free));
        });
    }

    pub fn local(&self, season: &Season, index: usize, label: &str) -> Option<PathBuf> {
        self.items
            .iter()
            .find(|i| i.path == season.url().path() && i.index == index && i.episode == label)?
            .local(self.root.as_ref()?)
    }

    pub fn poll(&mut self, ctx: &Context) {
        if let Some(rx) = &self.scan {
            match rx.try_recv() {
                Ok((items, pending, free)) => {
                    self.items = items;
                    self.pending = pending;
                    self.free = free;
                    self.scan = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => self.scan = None,
                _ => ctx.request_repaint_after(std::time::Duration::from_millis(80)),
            }
        }
        while let Some(message) = self.jobs.front().and_then(|t| t.result()) {
            let t = self.jobs.pop_front().unwrap();
            self.done = (t.fraction() >= 1.).then(std::time::Instant::now);
            self.status = message;
            self.meter = Default::default();
            self.reload();
        }
        if let Some(job) = self.jobs.front() {
            let target = job.fraction();
            self.meter.step(target, ctx.input(|i| i.stable_dt));
            if self.meter.value != target {
                ctx.request_repaint();
            }
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }

    pub fn drawer(&self, ctx: &Context) {
        let recent = self.done.map(|d| d.elapsed().as_secs_f32()).unwrap_or(10.);
        if self.jobs.is_empty() && recent > 2.5 {
            return;
        }
        let heading = if self.jobs.is_empty() {
            "✓ Hors ligne".to_owned()
        } else {
            format!(
                "Téléchargements · {} · {:.0} %",
                self.jobs.len(),
                self.meter.value.clamp(0., 1.) * 100.
            )
        };
        Window::new(heading)
            .id(Id::new("offline-drawer"))
            .default_open(false)
            .default_width(290.)
            .default_pos(pos2(20., 80.))
            .resizable(false)
            .show(ctx, |ui| {
                if self.jobs.is_empty() {
                    ui.colored_label(Color32::LIGHT_GREEN, &self.status);
                }
                ScrollArea::vertical().max_height(280.).show(ui, |ui| {
                    for (n, t) in self.jobs.iter().enumerate() {
                        ui.push_id(n, |ui| {
                            ui.label(&t.name);
                            if n == 0 {
                                ui.add(
                                    ProgressBar::new(self.meter.value.clamp(0., 1.))
                                        .show_percentage()
                                        .animate(!t.paused()),
                                );
                                ui.label(format!("{:.2} Mio/s · ≈ {} s", t.speed(), t.eta()));
                            }
                            ui.horizontal(|ui| {
                                if ui
                                    .button(if t.paused() { "Reprendre" } else { "Pause" })
                                    .clicked()
                                {
                                    t.pause(!t.paused());
                                }
                                if ui.button("Annuler").clicked() {
                                    t.cancel();
                                }
                            });
                        });
                    }
                });
            });
        if recent < 2.5 {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }

    pub fn episode_bar(&self, ui: &mut Ui, season: &Season, i: usize) {
        if let Some(t) = self.jobs.front()
            && t.path == season.url().path()
            && t.episode() == i
        {
            let v =
                super::view::spring(ui, ui.id().with(("transfer", i)), t.episode_fraction(), 0.);
            ui.add(
                ProgressBar::new(v.clamp(0., 1.))
                    .desired_width(140.)
                    .show_percentage()
                    .animate(!t.paused()),
            );
        }
    }

    pub fn button(
        &mut self,
        ui: &mut Ui,
        client: &Client,
        season: &Season,
        name: &str,
        index: Option<usize>,
        quality: Quality,
    ) {
        let path = season.url().path();
        if let Some(i) = index
            && self
                .items
                .iter()
                .any(|item| item.path == path && item.index == i)
        {
            let t = super::view::spring(ui, ui.id().with(("done", i)), 1., 0.);
            ui.label(
                RichText::new("✓ Hors ligne")
                    .color(Color32::LIGHT_GREEN)
                    .size(12. + 4. * t),
            );
            return;
        }
        if let Some(n) = self
            .jobs
            .iter()
            .position(|t| t.index == index && t.path == path)
        {
            if n == 0 {
                ui.add(
                    ProgressBar::new(self.meter.value.clamp(0., 1.))
                        .desired_width(148.)
                        .show_percentage(),
                );
            } else {
                ui.label(format!("En attente · {}", n + 1));
            }
            return;
        }
        let label = if index.is_some() {
            tr(ui, "Télécharger l’épisode", "Download episode")
        } else {
            tr(ui, "Télécharger la saison", "Download season")
        };
        if !ui
            .add_enabled(self.can_start(), Button::new(label))
            .clicked()
        {
            return;
        }
        self.start(ui, client, season, name, index, quality);
    }

    pub(super) fn can_start(&self) -> bool {
        self.queue.is_some() && self.jobs.len() < 32 && self.root.is_some()
    }
    pub(super) fn status_text(&self) -> &str {
        &self.status
    }

    pub(super) fn start(
        &mut self,
        ui: &Ui,
        client: &Client,
        season: &Season,
        name: &str,
        index: Option<usize>,
        quality: Quality,
    ) {
        let Some(root) = self.root.clone() else {
            return;
        };
        if self
            .jobs
            .iter()
            .any(|t| t.index == index && t.path == season.url().path())
        {
            return;
        }
        let Some(queue) = &self.queue else {
            return;
        };
        match queue.submit(client, root, season.clone(), name.into(), index, quality) {
            Ok(job) => {
                self.jobs.push_back(job);
                self.status = tr(ui, "Ajouté à la file", "Queued").into();
                ui.ctx().request_repaint();
            }
            Err(e) => self.status = e.to_string(),
        }
    }

    pub fn status(&self, ui: &mut Ui) {
        if !self.status.is_empty() {
            ui.label(&self.status);
        }
    }

    pub fn show(&mut self, ui: &mut Ui, client: &Client) -> Option<Item> {
        if ui.button(tr(ui, "Actualiser", "Refresh")).clicked() {
            self.reload();
        }
        if let Some(root) = &self.root
            && self.free > 0
        {
            ui.label(format!(
                "{:.1} {} · {}",
                self.free as f64 / 1073741824.,
                tr(ui, "Gio libres", "GiB free"),
                root.display()
            ));
        }
        self.status(ui);
        if self.jobs.is_empty()
            && let Some(job) = self.pending.clone()
            && let Some(season) = job.season()
        {
            ui.horizontal_wrapped(|ui| {
                ui.label(&job.name);
                if ui
                    .button(tr(ui, "Reprendre le téléchargement", "Resume download"))
                    .clicked()
                {
                    self.start(ui, client, &season, &job.name, job.index, job.quality);
                }
            });
        }
        ui.add_space(12.);
        if self.items.is_empty() {
            ui.label(tr(
                ui,
                "Télécharge un épisode ou une saison depuis sa fiche.",
                "Download an episode or a season from its details page.",
            ));
        }
        for item in &self.items {
            let season = item
                .path
                .trim_end_matches('/')
                .split('/')
                .skip(3)
                .collect::<Vec<_>>()
                .join(" · ");
            let label = format!(
                "▶   {}   /   {}   /   {} {}",
                item.name,
                season,
                tr(ui, "Épisode", "Episode"),
                item.episode
            );
            if ui
                .add_sized([ui.available_width(), 44.], Button::new(label).truncate())
                .clicked()
            {
                return Some(item.clone());
            }
        }
        None
    }
}
