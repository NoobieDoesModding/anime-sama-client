use super::video::Video;
use super::*;
use anime_sama::skip::{AutoSkip, Episode};
use anime_sama::{Episodes, Host, Quality, Season};
use std::collections::VecDeque;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use url::Url;

struct Selection {
    season: usize,
    language: Season,
    episodes: Load<Arc<Episodes>>,
    index: usize,
    preferred_episode: Option<String>,
}

enum Playback {
    Resolving(Load<Url>),
    Playing(Instant),
    Failed(String),
}

fn plan(hosts: &[Host], source: Option<Host>, quality: Quality) -> VecDeque<(Host, Quality)> {
    let mut attempts = VecDeque::new();
    for host in [Host::Uqload, Host::Vidmoly] {
        if hosts.contains(&host) && source.is_none_or(|selected| selected == host) {
            attempts.push_back((host, quality));
            if quality == Quality::Auto {
                attempts.push_back((host, Quality::Eco));
            }
        }
    }
    attempts
}

fn quality_name(ui: &Ui, quality: Quality) -> &'static str {
    match quality {
        Quality::Eco => tr(ui, "Éco", "Eco"),
        Quality::Hd => "HD",
        Quality::Auto => "Auto",
    }
}

pub struct Player {
    engine: Result<Video, String>,
    source: Option<Host>,
    quality: Quality,
    attempts: VecDeque<(Host, Quality)>,
    current: Option<(Host, Quality)>,
    controls: Controls,
    credits: AutoSkip,
    selection: Option<Selection>,
    playback: Option<Playback>,
    title: Option<Title>,
    pub library: library::Library,
    pub quick: bool,
    saved_at: Option<Instant>,
}

impl Player {
    pub fn new(cc: &eframe::CreationContext<'_>, muted: bool) -> Self {
        Self {
            engine: Video::new(cc, muted),
            source: None,
            quality: Quality::Auto,
            attempts: VecDeque::new(),
            current: None,
            controls: Controls::default(),
            credits: AutoSkip::default(),
            selection: None,
            playback: None,
            title: None,
            library: library::Library::open(),
            quick: false,
            saved_at: None,
        }
    }

    pub fn active(&self) -> bool {
        self.playback.is_some()
    }
    pub fn reset(&mut self) {
        self.quick = false;
        self.selection = None;
    }
    pub fn release_frame(&mut self) {
        if let Ok(engine) = &mut self.engine {
            engine.release();
        }
    }

    fn load_season(&mut self, ctx: &Context, client: &Client, season: usize, language: Season) {
        let target = language.clone();
        let episodes = Load::start(ctx, client, move |c| c.episodes(&target).map(Arc::new));
        self.selection = Some(Selection {
            season,
            language,
            episodes,
            index: 0,
            preferred_episode: None,
        });
    }

    fn play(&mut self, ctx: &Context, client: &Client, index: usize, resume: f64) {
        let Some(s) = &mut self.selection else { return };
        let Load::Ready(episodes) = &s.episodes else {
            return;
        };
        if !episodes.available(index) {
            return;
        }
        s.index = index;
        let settings = ctx.data(|d| {
            d.get_temp::<Settings>(Id::new("preferences"))
                .unwrap_or_default()
        });
        self.credits = AutoSkip::new(
            Episode::from_labels(&s.language, &episodes.labels, index),
            settings.skip_intro,
            settings.skip_outro,
        );
        let hosts: Vec<_> = episodes.hosts(index).collect();
        if self.source.is_some_and(|host| !hosts.contains(&host)) {
            self.source = None;
        }
        self.attempts = plan(&hosts, self.source, self.quality);
        self.try_next(ctx, client, resume);
    }

    fn try_next(&mut self, ctx: &Context, client: &Client, resume: f64) {
        let Some(s) = &self.selection else { return };
        let Load::Ready(episodes) = &s.episodes else {
            return;
        };
        let Some((host, quality)) = self.attempts.pop_front() else {
            return;
        };
        self.current = Some((host, quality));
        let index = s.index;
        let episodes = Arc::clone(episodes);
        if let Ok(engine) = &mut self.engine {
            engine.stop();
        }
        self.saved_at = None;
        self.controls = Controls {
            position: resume,
            ..Controls::default()
        };
        self.playback = Some(Playback::Resolving(Load::start(ctx, client, move |c| {
            c.stream_from(&episodes, index, host, quality)
        })));
        ctx.request_repaint();
    }

    pub fn picker(&mut self, ui: &mut Ui, client: &Client, item: &Title, seasons: &[Season]) {
        if seasons.is_empty() {
            return;
        }
        if self.selection.is_none() {
            self.title = Some(item.clone());
            let mut selected = item.clone();
            if selected.release_url.is_none()
                && let Some(last) = self
                    .library
                    .history
                    .iter()
                    .find(|e| e.title.slug == item.slug && !e.episode.starts_with("Chapitre "))
            {
                selected.release_url = Some(last.season.clone());
                selected.release = Some(format!("Épisode {}", last.episode));
            }
            let item = &selected;
            let start = seasons
                .iter()
                .position(|season| {
                    item.release_url.as_ref().is_some_and(|url| {
                        url.path().split('/').nth(3) == season.url().path().split('/').nth(3)
                    })
                })
                .unwrap_or(0);
            let initial = item
                .release_url
                .as_ref()
                .and_then(|url| seasons[start].for_release(url))
                .unwrap_or_else(|| seasons[start].clone());
            if item.release_url.as_ref() != Some(initial.url()) || item.release.is_none() {
                self.quick = false;
            }
            self.load_season(ui.ctx(), client, start, initial);
            if let Some(selection) = &mut self.selection {
                selection.preferred_episode = item.release.as_deref().and_then(|release| {
                    let (_, number) = release.rsplit_once("pisode ")?;
                    Some(number.trim().to_string())
                });
            }
        }
        let s = self.selection.as_mut().unwrap();
        s.episodes.poll(ui);
        if let Load::Ready(episodes) = &s.episodes
            && let Some(label) = s.preferred_episode.take()
        {
            let entry = self
                .library
                .history
                .iter()
                .find(|e| e.season == *s.language.url() && e.episode == label);
            if let Some(index) = entry
                .and_then(|e| e.visit().locate(&episodes.labels))
                .or_else(|| episodes.labels.iter().position(|v| *v == label))
            {
                s.index = index;
            } else {
                self.quick = false;
            }
        }
        if let Load::Ready(eps) = &s.episodes
            && !eps.available(s.index)
        {
            self.quick = false;
        }
        let mut resume = 0.;
        let mut season = s.season;
        let mut language = None;
        let mut start = None;
        let narrow = ui.available_width() < 505.;
        let layout = if narrow {
            Layout::top_down(Align::Min)
        } else {
            Layout::left_to_right(Align::Min)
        };
        ui.with_layout(layout, |ui| {
            ComboBox::from_id_salt("season")
                .width(ui.available_width().min(220.))
                .truncate()
                .selected_text(&seasons[season].label)
                .show_ui(ui, |ui| {
                    for (i, option) in seasons.iter().enumerate() {
                        ui.selectable_value(&mut season, i, &option.label);
                    }
                });
            if let Load::Ready(episodes) = &s.episodes {
                let code = s
                    .language
                    .url()
                    .path()
                    .trim_end_matches('/')
                    .rsplit('/')
                    .next()
                    .unwrap_or("")
                    .to_uppercase();
                ui.horizontal_top(|ui| {
                    if !episodes.languages.is_empty() {
                        ComboBox::from_id_salt("language")
                            .width(110.)
                            .selected_text(&code)
                            .show_ui(ui, |ui| {
                                for option in &episodes.languages {
                                    if ui
                                        .selectable_label(option.label == code, &option.label)
                                        .clicked()
                                    {
                                        language = Some(option.clone());
                                    }
                                }
                            });
                    }
                    ComboBox::from_id_salt("episode")
                        .width(140.)
                        .truncate()
                        .selected_text(format!(
                            "{} {}",
                            tr(ui, "Épisode", "Episode"),
                            episodes.labels[s.index]
                        ))
                        .show_ui(ui, |ui| {
                            for (i, label) in episodes.labels.iter().enumerate() {
                                ui.selectable_value(
                                    &mut s.index,
                                    i,
                                    format!("{} {label}", tr(ui, "Épisode", "Episode")),
                                );
                            }
                        });
                });
            }
        });
        ui.add_space(8.);
        if let Load::Ready(episodes) = &s.episodes {
            if let Err(message) = &self.engine {
                ui.colored_label(
                    Color32::LIGHT_RED,
                    format!(
                        "{} · {message}",
                        tr(ui, "Lecteur indisponible", "Player unavailable")
                    ),
                );
            } else if episodes.available(s.index) {
                if let Some(entry) = self.library.history.iter().find(|e| {
                    e.season == *s.language.url() && e.episode == episodes.labels[s.index]
                }) {
                    resume = entry.resume();
                }
                if self.quick {
                    start = Some(s.index);
                }
                self.quick = false;
                if resume > 0. {
                    ui.horizontal(|ui| {
                        ui.label(format!(
                            "{} {}",
                            tr(ui, "Reprendre à", "Resume at"),
                            timestamp(resume)
                        ));
                        if ui.button(tr(ui, "Du début", "Restart")).clicked() {
                            resume = 0.;
                            start = Some(s.index);
                        }
                    });
                }
                let controls = |ui: &mut Ui| {
                    if ui
                        .add(
                            Button::new(
                                RichText::new(tr(ui, "▶   Lecture", "▶   Play"))
                                    .font(view::bold(17.))
                                    .color(Color32::WHITE),
                            )
                            .fill(colors(ui).banner)
                            .min_size(vec2(122., 40.)),
                        )
                        .clicked()
                    {
                        start = Some(s.index);
                    }
                    if self
                        .source
                        .is_some_and(|host| !episodes.hosts(s.index).any(|h| h == host))
                    {
                        self.source = None;
                    }
                    ui.horizontal(|ui| {
                        ui.label(tr(ui, "Serveur", "Server"));
                        ComboBox::from_id_salt("server")
                            .width(98.)
                            .selected_text(self.source.map_or("Auto", Host::name))
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.source, None, "Auto");
                                for host in episodes.hosts(s.index) {
                                    ui.selectable_value(&mut self.source, Some(host), host.name());
                                }
                            });
                    });
                    ui.horizontal(|ui| {
                        ui.label(tr(ui, "Qualité", "Quality"));
                        for q in [Quality::Auto, Quality::Eco, Quality::Hd] {
                            ui.selectable_value(&mut self.quality, q, quality_name(ui, q))
                                .on_hover_text(match q {
                                    Quality::Auto => tr(
                                        ui,
                                        "Vise 720p, puis réduit le débit si la lecture se bloque.",
                                        "Targets 720p and lowers the bitrate if playback stalls.",
                                    ),
                                    Quality::Eco => tr(
                                        ui,
                                        "Débit minimal disponible et rendu limité à 720p",
                                        "Lowest available bitrate, rendering capped at 720p",
                                    ),
                                    Quality::Hd => tr(
                                        ui,
                                        "Meilleure qualité disponible, plus exigeante",
                                        "Best available quality, higher resource use",
                                    ),
                                });
                        }
                    });
                };
                if ui.available_width() < 565. {
                    ui.vertical(controls);
                } else {
                    ui.horizontal(controls);
                }
            } else {
                ui.label(tr(
                    ui,
                    "Épisode indisponible. Essaie une autre langue.",
                    "Episode unavailable. Try another language.",
                ));
            }
        } else if view::status(ui, &s.episodes) {
            language = Some(s.language.clone());
        }
        if season != s.season {
            language = Some(seasons[season].clone());
        }
        if let Some(mut target) = language {
            target.label = seasons[season].label.clone();
            let previous = match &s.episodes {
                Load::Ready(eps) if s.season == season => Some(eps.labels[s.index].clone()),
                _ => None,
            };
            self.load_season(ui.ctx(), client, season, target);
            if let Some(selection) = &mut self.selection {
                selection.preferred_episode = previous;
            }
        } else if let Some(index) = start {
            self.play(ui.ctx(), client, index, resume);
        }
    }

    pub fn season_url(&self) -> Option<String> {
        self.selection
            .as_ref()
            .map(|s| s.language.url().to_string())
    }

    pub fn flush(&mut self) {
        if !self.active() || !self.controls.started || self.controls.position <= 0. {
            return;
        }
        let (Some(t), Some(s)) = (&self.title, &self.selection) else {
            return;
        };
        let Load::Ready(eps) = &s.episodes else {
            return;
        };
        self.saved_at = Some(Instant::now());
        let entry = library::Entry {
            title: t.clone(),
            season: s.language.url().clone(),
            episode: eps.labels[s.index].clone(),
            seconds: self.controls.position,
            duration: self.controls.duration,
            finished: self.controls.ended,
            index: Some(s.index),
            time: anime_sama::history::now(),
            kind: s.language.label.clone(),
        };
        if let Err(e) = self.library.save(entry) {
            self.library.error = Some(e.to_string());
        }
    }

    fn leave(&mut self, ctx: &Context) {
        if let Ok(engine) = &mut self.engine {
            engine.stop();
        }
        self.playback = None;
        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
    }

    pub fn show(&mut self, ui: &mut Ui, client: &Client) {
        let Some(s) = &self.selection else { return };
        let Load::Ready(eps) = &s.episodes else {
            return;
        };
        let index = s.index;
        let mut back = ui.input(|i| i.key_pressed(Key::Escape));
        let mut go = None;
        let was_paused = self.controls.paused;
        let was_ended = self.controls.ended;
        let Ok(engine) = &mut self.engine else { return };
        let Some((host, quality)) = self.current else {
            return;
        };
        let eco = quality != Quality::Hd;
        let screen = ui.max_rect();
        if let Some(Playback::Resolving(request)) = &mut self.playback {
            engine.release();
            request.poll(ui);
            match request {
                Load::Ready(url) => {
                    self.playback = Some(
                        match engine.load(
                            url.as_str(),
                            eco,
                            self.controls.position,
                            prefs(ui).disk_cache,
                        ) {
                            Ok(()) => Playback::Playing(Instant::now()),
                            Err(e) => Playback::Failed(e.to_string()),
                        },
                    );
                }
                Load::Failed(message) => {
                    // A broken playlist cannot be repaired by picking a different bitrate.
                    self.attempts.retain(|(next, _)| *next != host);
                    self.playback = Some(Playback::Failed(message.clone()));
                }
                Load::Waiting(_) => {
                    message(ui, tr(ui, "Ouverture de l’épisode…", "Opening episode…"));
                }
            }
        }
        if let Some(Playback::Playing(since)) = self.playback {
            self.controls.update(ui, engine.mpv(), &mut self.credits);
            if !self.controls.started
                && since.elapsed()
                    > Duration::from_secs(if self.attempts.is_empty() { 30 } else { 12 })
            {
                engine.stop();
                self.playback = Some(Playback::Failed(
                    tr(ui, "Le flux ne démarre pas.", "The stream did not start.").into(),
                ));
            } else if let Err(e) = engine.paint(ui, screen, eco) {
                engine.stop();
                self.playback = Some(Playback::Failed(e));
            } else {
                if self.attempts.is_empty() && self.controls.stalled() {
                    let center = screen.center();
                    let retry = Rect::from_center_size(center, vec2(216., 46.));
                    let mut overlay = ui.new_child(UiBuilder::new().max_rect(retry));
                    if overlay
                        .add_sized(
                            retry.size(),
                            Button::new(format!(
                                "{} {}",
                                tr(ui, "Relancer à", "Retry at"),
                                timestamp(self.controls.position)
                            )),
                        )
                        .clicked()
                    {
                        go = Some(index);
                    }
                } else if (self.controls.buffering && !self.controls.paused)
                    || !self.controls.started
                {
                    message(ui, tr(ui, "Mise en mémoire tampon…", "Buffering…"));
                }
                self.controls.bar(ui, engine.mpv());
            }
        }
        if self.controls.visible() || !matches!(self.playback, Some(Playback::Playing(_))) {
            Frame::NONE
                .fill(Color32::from_black_alpha(205))
                .inner_margin(Margin::symmetric(16, 10))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        back |= ui.button(tr(ui, "‹   Retour", "‹   Back")).clicked();
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add_enabled(
                                    eps.available(index + 1),
                                    Button::new(tr(ui, "Suivant  ›", "Next  ›")),
                                )
                                .clicked()
                            {
                                go = Some(index + 1);
                            }
                            if ui
                                .add_enabled(
                                    index > 0 && eps.available(index - 1),
                                    Button::new(tr(ui, "‹  Précédent", "‹  Previous")),
                                )
                                .clicked()
                            {
                                go = Some(index - 1);
                            }
                            ui.add(
                                Label::new(
                                    RichText::new(format!(
                                        "{}    /    {} {}    /    {} · {}",
                                        self.title.as_ref().map_or("", |t| t.name.as_str()),
                                        tr(ui, "Épisode", "Episode"),
                                        eps.labels[index],
                                        host.name(),
                                        quality_name(ui, quality)
                                    ))
                                    .color(Color32::WHITE)
                                    .font(view::bold(16.)),
                                )
                                .truncate(),
                            );
                        });
                    });
                });
        }
        if self.attempts.is_empty()
            && let Some(Playback::Failed(reason)) = &self.playback
        {
            ui.add_space(60.);
            ui.vertical_centered(|ui| {
                ui.colored_label(Color32::WHITE, reason);
                if ui.button(tr(ui, "Réessayer", "Retry")).clicked() {
                    go = Some(index);
                }
                if ui
                    .button(tr(ui, "Ouvrir sur Anime-Sama ↗", "Open on Anime-Sama ↗"))
                    .clicked()
                    && let Err(e) = webbrowser::open(s.language.url().as_str())
                {
                    ui.colored_label(Color32::WHITE, e.to_string());
                }
            });
        }
        let ended = self.controls.ended && !was_ended;
        if ended && prefs(ui).autoplay && go.is_none() && eps.available(index + 1) {
            go = Some(index + 1);
        }
        let fallback = !self.attempts.is_empty()
            && (matches!(self.playback, Some(Playback::Failed(_))) || self.controls.stalled());
        if back
            || go.is_some()
            || fallback
            || ended
            || (self.controls.paused && !was_paused)
            || (!self.controls.paused
                && self
                    .saved_at
                    .is_none_or(|t| t.elapsed() >= Duration::from_secs(10)))
        {
            self.flush();
        }
        if back {
            self.leave(ui.ctx());
        } else if let Some(i) = go {
            let resume = if i == index {
                self.controls.position
            } else {
                0.
            };
            self.play(ui.ctx(), client, i, resume);
        } else if fallback {
            self.try_next(ui.ctx(), client, self.controls.position);
        }
    }
}

fn message(ui: &Ui, text: &str) {
    let center = ui.max_rect().center();
    ui.painter().rect_filled(
        Rect::from_center_size(center, vec2(256., 48.)),
        14,
        Color32::from_black_alpha(180),
    );
    ui.painter().text(
        center,
        Align2::CENTER_CENTER,
        text,
        view::bold(18.),
        Color32::WHITE,
    );
}

#[derive(Default)]
struct Controls {
    sampled: Option<Instant>,
    activity: Option<Instant>,
    last_progress: Option<Instant>,
    started: bool,
    ended: bool,
    paused: bool,
    muted: bool,
    buffering: bool,
    position: f64,
    duration: f64,
    volume: f64,
    dragging: Option<f64>,
    stats: Option<String>,
}

pub(super) fn timestamp(seconds: f64) -> String {
    let n = seconds as u64;
    format!("{:02}:{:02}", n / 60, n % 60)
}

impl Controls {
    fn stalled(&self) -> bool {
        self.started
            && !self.paused
            && (self.duration == 0. || self.position < self.duration - 0.5)
            && self.dragging.is_none()
            && self
                .last_progress
                .is_some_and(|t| t.elapsed() >= Duration::from_secs(8))
    }

    fn visible(&self) -> bool {
        !self.started
            || self.buffering
            || self.paused
            || self.dragging.is_some()
            || self
                .activity
                .is_some_and(|t| t.elapsed() < Duration::from_millis(2400))
    }

    fn update(&mut self, ui: &Ui, mpv: &libmpv2::Mpv, credits: &mut AutoSkip) {
        let active = ui.input(|i| {
            i.pointer.delta() != Vec2::ZERO
                || i.pointer.any_down()
                || i.events
                    .iter()
                    .any(|e| matches!(e, Event::Key { pressed: true, .. }))
        });
        if active || self.activity.is_none() {
            self.activity = Some(Instant::now());
        }
        if self
            .sampled
            .is_none_or(|t| t.elapsed() >= Duration::from_millis(250))
        {
            self.sampled = Some(Instant::now());
            if let Ok(pos) = mpv.get_property::<f64>("time-pos") {
                if !self.started || (self.position - pos).abs() > 0.01 {
                    self.last_progress = Some(Instant::now());
                }
                self.position = pos;
                self.started = true;
            }
            if self.duration == 0. {
                self.duration = mpv.get_property("duration").unwrap_or(0.);
            }
            self.ended = self.started && mpv.get_property("eof-reached").unwrap_or(false);
            self.paused = mpv.get_property("pause").unwrap_or(false);
            self.buffering = mpv.get_property("paused-for-cache").unwrap_or(false);
            if self.started
                && !self.ended
                && !self.paused
                && !self.buffering
                && credits.active()
                && let Some(target) = credits.tick(self.position, self.duration)
                && mpv
                    .command("seek", &[&target.to_string(), "absolute+exact"])
                    .is_ok()
            {
                self.position = target;
                self.last_progress = Some(Instant::now());
            }
            if self.visible() {
                self.volume = mpv.get_property("volume").unwrap_or(100.);
                self.muted = mpv.get_property("mute").unwrap_or(false);
            }
            if self.stats.is_some() {
                let height = mpv.get_property::<i64>("height").unwrap_or_default();
                let decoder = mpv
                    .get_property::<String>("hwdec-current")
                    .unwrap_or_default();
                let drops = mpv
                    .get_property::<i64>("frame-drop-count")
                    .unwrap_or_default();
                let cache = mpv
                    .get_property::<f64>("demuxer-cache-duration")
                    .unwrap_or_default();
                self.stats = Some(format!(
                    "{height}p    ·    {} {}    ·    {} {cache:.1} s    ·    {drops} {}",
                    tr(ui, "Décodage", "Decoder"),
                    if decoder.is_empty() || decoder == "no" {
                        "CPU"
                    } else {
                        &decoder
                    },
                    tr(ui, "Tampon", "Buffer"),
                    tr(ui, "images perdues", "dropped frames")
                ));
            }
        }
        if !self.started || !self.paused {
            // Also wake on a stalled connection, where no video frame arrives.
            ui.ctx().request_repaint_after(Duration::from_millis(300));
        }
    }

    fn bar(&mut self, ui: &mut Ui, mpv: &libmpv2::Mpv) {
        let rect = ui.max_rect();
        let pressed = |k| ui.input(|i| i.key_pressed(k));
        let mut toggle = pressed(Key::Space) || pressed(Key::K);
        let mut mute = pressed(Key::M);
        let mut fullscreen = pressed(Key::F);
        let mut info = pressed(Key::I);
        let mut volume = self.volume;
        if pressed(Key::ArrowUp) {
            volume += 5.;
        }
        if pressed(Key::ArrowDown) {
            volume -= 5.;
        }
        let seek = i32::from(pressed(Key::ArrowRight)) - i32::from(pressed(Key::ArrowLeft));
        if seek != 0 {
            self.last_progress = Some(Instant::now());
            let _ = mpv.command("seek", &[&(seek * 10).to_string(), "relative"]);
        }
        if let Some(stats) = &self.stats {
            ui.painter().text(
                rect.left_top() + vec2(20., 77.),
                Align2::LEFT_CENTER,
                stats,
                view::bold(15.),
                Color32::WHITE,
            );
        }
        if self.visible() {
            let area = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 62.), rect.max);
            let mut bar = ui.new_child(UiBuilder::new().max_rect(area));
            bar.scope(|ui| {
                Frame::NONE
                    .fill(Color32::from_black_alpha(210))
                    .inner_margin(12)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            toggle |= ui
                                .button(if self.paused {
                                    tr(ui, "Lecture", "Play")
                                } else {
                                    "Pause"
                                })
                                .clicked();
                            mute |= ui
                                .button(if self.muted {
                                    tr(ui, "Muet", "Muted")
                                } else {
                                    tr(ui, "Son", "Sound")
                                })
                                .clicked();
                            ui.spacing_mut().slider_width = 64.;
                            ui.add(Slider::new(&mut volume, 0.0..=100.0).show_value(false));
                            let mut pos = self.dragging.unwrap_or(self.position);
                            ui.colored_label(Color32::WHITE, timestamp(pos));
                            ui.spacing_mut().slider_width = (ui.available_width() - 250.).max(40.);
                            let slider = ui.add_enabled(
                                self.duration > 0.,
                                Slider::new(&mut pos, 0.0..=self.duration).show_value(false),
                            );
                            if slider.dragged() {
                                self.dragging = Some(pos);
                            }
                            if slider.drag_stopped() || (slider.changed() && !slider.dragged()) {
                                self.dragging = None;
                                self.last_progress = Some(Instant::now());
                                let _ = mpv.set_property("time-pos", pos);
                            }
                            ui.colored_label(Color32::WHITE, timestamp(self.duration));
                            info |= ui.button(tr(ui, "Infos", "Info")).clicked();
                            fullscreen |= ui.button(tr(ui, "Plein écran", "Fullscreen")).clicked();
                        });
                    });
            });
        } else {
            ui.ctx().set_cursor_icon(CursorIcon::None);
        }
        if toggle {
            if mpv.get_property::<bool>("eof-reached").unwrap_or(false) {
                let _ = mpv.set_property("time-pos", 0.0_f64);
            }
            self.paused = !self.paused;
            self.last_progress = Some(Instant::now());
            let _ = mpv.set_property("pause", self.paused);
        }
        if mute {
            self.muted = !self.muted;
            let _ = mpv.set_property("mute", self.muted);
        }
        if volume != self.volume {
            self.volume = volume.clamp(0., 100.);
            let _ = mpv.set_property("volume", self.volume);
        }
        if fullscreen {
            let full = ui.input(|i| i.viewport().fullscreen.unwrap_or(false));
            ui.ctx()
                .send_viewport_cmd(ViewportCommand::Fullscreen(!full));
        }
        if info {
            self.stats = self.stats.is_none().then(String::new);
            self.sampled = None;
            ui.ctx().request_repaint();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn automatic_attempts_are_bounded_and_manual_choices_are_respected() {
        use Host::*;
        use Quality::*;
        let hosts = [Vidmoly, Uqload];
        assert_eq!(
            plan(&hosts, None, Auto),
            [
                (Uqload, Auto),
                (Uqload, Eco),
                (Vidmoly, Auto),
                (Vidmoly, Eco)
            ]
        );
        assert_eq!(plan(&hosts, Some(Vidmoly), Hd), [(Vidmoly, Hd)]);
        assert_eq!(plan(&[Vidmoly], None, Eco), [(Vidmoly, Eco)]);
        assert!(plan(&[], None, Auto).is_empty());
    }
    #[test]
    fn stalled_playback_only_offers_retry_when_it_should_move() {
        let mut state = Controls {
            started: true,
            last_progress: Some(Instant::now() - Duration::from_secs(12)),
            ..Controls::default()
        };
        assert!(state.stalled());
        state.duration = 23.;
        state.position = 22.9;
        assert!(!state.stalled());
        state.position = 8.;
        state.paused = true;
        assert!(!state.stalled());
        state.paused = false;
        state.dragging = Some(11.);
        assert!(!state.stalled());
        state.dragging = None;
        state.last_progress = Some(Instant::now());
        assert!(!state.stalled());
    }
}
