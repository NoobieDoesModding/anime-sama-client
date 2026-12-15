use super::*;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::Path,
};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[default]
    Fr,
    En,
}
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Scheme {
    #[default]
    Indigo,
    Night,
    Sakura,
}
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Interface {
    #[default]
    Magazine,
    Mosaic,
    Compact,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub language: Language,
    pub scheme: Scheme,
    pub interface: Interface,
    pub motion: bool,
    pub disk_cache: bool,
    pub autoplay: bool,
    pub skip_intro: bool,
    pub skip_outro: bool,
    pub auto_update: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Language::Fr,
            scheme: Scheme::Indigo,
            interface: Interface::Magazine,
            motion: true,
            disk_cache: false,
            autoplay: true,
            skip_intro: true,
            skip_outro: true,
            auto_update: true,
        }
    }
}

impl Language {
    pub fn pick<'a>(self, fr: &'a str, en: &'a str) -> &'a str {
        match self {
            Self::Fr => fr,
            Self::En => en,
        }
    }
}

pub fn prefs(ui: &Ui) -> Settings {
    ui.data(|d| d.get_temp(Id::new("preferences")).unwrap_or_default())
}
pub fn tr<'a>(ui: &Ui, fr: &'a str, en: &'a str) -> &'a str {
    prefs(ui).language.pick(fr, en)
}
pub fn colors(ui: &Ui) -> Palette {
    prefs(ui).scheme.palette()
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub surface: Color32,
    pub panel: Color32,
    pub ink: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub banner: Color32,
    pub pop: Color32,
    pub selected: Color32,
}
impl Scheme {
    pub fn palette(self) -> Palette {
        let rgb = Color32::from_rgb;
        match self {
            Self::Indigo => Palette {
                bg: rgb(246, 247, 252),
                surface: WHITE,
                panel: rgb(230, 233, 246),
                ink: rgb(27, 29, 55),
                muted: rgb(96, 101, 132),
                accent: rgb(78, 64, 226),
                banner: rgb(70, 58, 214),
                pop: rgb(221, 255, 112),
                selected: rgb(216, 212, 255),
            },
            Self::Night => Palette {
                bg: rgb(16, 19, 30),
                surface: rgb(26, 31, 48),
                panel: rgb(41, 49, 71),
                ink: rgb(240, 244, 255),
                muted: rgb(172, 183, 211),
                accent: rgb(148, 162, 255),
                banner: rgb(59, 50, 146),
                pop: rgb(120, 244, 221),
                selected: rgb(63, 72, 115),
            },
            Self::Sakura => Palette {
                bg: rgb(255, 246, 243),
                surface: rgb(255, 253, 250),
                panel: rgb(249, 226, 223),
                ink: rgb(61, 32, 49),
                muted: rgb(128, 85, 96),
                accent: rgb(177, 46, 93),
                banner: rgb(154, 44, 87),
                pop: rgb(255, 222, 141),
                selected: rgb(255, 205, 214),
            },
        }
    }
}

impl Settings {
    pub fn load(dir: &Path) -> io::Result<Self> {
        match fs::read(dir.join("settings.json")) {
            Ok(raw) => Ok(serde_json::from_slice(&raw)?),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }

    pub fn save(self, dir: &Path) -> io::Result<()> {
        fs::create_dir_all(dir)?;
        let mut f = tempfile::NamedTempFile::new_in(dir)?;
        f.write_all(&serde_json::to_vec_pretty(&self)?)?;
        f.as_file().sync_all()?;
        f.persist(dir.join("settings.json")).map_err(|e| e.error)?;
        #[cfg(unix)]
        fs::File::open(dir)?.sync_all()?;
        Ok(())
    }

    pub fn apply(self, ctx: &Context) {
        ctx.data_mut(|d| d.insert_temp(Id::new("preferences"), self));
        let dark = self.scheme == Scheme::Night;
        let theme = if dark { Theme::Dark } else { Theme::Light };
        ctx.set_theme(theme);
        let c = self.scheme.palette();
        ctx.style_mut_of(theme, |style| {
            style.visuals = if dark {
                Visuals::dark()
            } else {
                Visuals::light()
            };
            let v = &mut style.visuals;
            v.override_text_color = Some(c.ink);
            v.selection.bg_fill = c.selected;
            v.selection.stroke = Stroke::new(1.5, c.accent);
            for (widget, color) in [
                (&mut v.widgets.inactive, c.panel),
                (&mut v.widgets.hovered, c.selected),
                (&mut v.widgets.active, c.selected),
            ] {
                widget.bg_fill = color;
                widget.weak_bg_fill = color;
                widget.bg_stroke = Stroke::NONE;
                widget.corner_radius = 9.into();
            }
            v.panel_fill = c.bg;
            v.window_fill = c.surface;
            style
                .text_styles
                .insert(TextStyle::Body, FontId::proportional(16.));
            style.text_styles.insert(TextStyle::Button, view::bold(15.));
            style.spacing.button_padding = vec2(13., 9.);
            style.animation_time = if self.motion { 0.14 } else { 0. };
        });
        ctx.request_repaint();
    }
}

pub fn gear(ui: &Ui, r: Rect, wide: bool) -> bool {
    let resp = ui
        .interact(r, ui.id().with("settings-button"), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let p = ui.painter();
    let c = colors(ui);
    let name = tr(ui, "Paramètres", "Settings");
    let ink = if resp.hovered() || resp.has_focus() {
        p.rect_filled(r, 12, c.panel);
        c.accent
    } else {
        c.muted
    };
    let center = if wide {
        r.left_center() + vec2(25., 0.)
    } else {
        r.center()
    };
    p.circle_stroke(center, 7.5, Stroke::new(2., ink));
    p.circle_stroke(center, 2.7, Stroke::new(1.7, ink));
    for n in 0..8 {
        let d = Vec2::angled(n as f32 * std::f32::consts::FRAC_PI_4);
        p.line_segment([center + d * 8., center + d * 10.], Stroke::new(2.6, ink));
    }
    if wide {
        p.text(
            center + vec2(24., 0.),
            Align2::LEFT_CENTER,
            name,
            view::bold(16.),
            ink,
        );
    }
    resp.on_hover_text(format!("{name}    Ctrl + ,")).clicked()
}

fn miniature(p: &Painter, r: Rect, layout: Interface, c: Palette) {
    p.rect_filled(r, 9, c.bg);
    let block = |x: f32, y: f32, w: f32, h: f32, col: Color32| {
        let at = r.min + vec2(x * r.width(), y * r.height());
        p.rect_filled(
            Rect::from_min_size(at, vec2(w * r.width(), h * r.height())),
            3,
            col,
        );
    };
    match layout {
        Interface::Magazine => {
            block(0.04, 0.07, 0.15, 0.86, c.surface);
            block(0.06, 0.17, 0.11, 0.09, c.accent);
            block(0.23, 0.09, 0.72, 0.47, c.banner);
            let center = r.min + vec2(r.width() * 0.8, r.height() * 0.32);
            view::star(p, center, 12., c.pop);
            for i in 0..3 {
                block(0.23 + 0.25 * i as f32, 0.63, 0.22, 0.27, c.selected);
            }
        }
        Interface::Mosaic => {
            block(0.05, 0.07, 0.9, 0.11, c.surface);
            block(0.38, 0.09, 0.17, 0.07, c.accent);
            for i in 0..8 {
                block(
                    0.05 + 0.23 * (i % 4) as f32,
                    0.24 + 0.36 * (i / 4) as f32,
                    0.2,
                    0.31,
                    if i == 0 || i == 6 {
                        c.banner
                    } else {
                        c.selected
                    },
                );
            }
        }
        Interface::Compact => {
            block(0.035, 0.05, 0.09, 0.9, c.surface);
            for i in 0..4 {
                let y = 0.1 + 0.215 * i as f32;
                block(
                    0.17,
                    y,
                    0.14,
                    0.155,
                    if i == 0 { c.banner } else { c.selected },
                );
                block(0.35, y + 0.015, 0.39, 0.045, c.muted);
                block(0.35, y + 0.09, 0.22, 0.04, c.panel);
                block(0.82, y + 0.055, 0.12, 0.05, c.accent);
            }
        }
    }
}

fn switch(ui: &mut Ui, name: &str, hint: &str, on: &mut bool) {
    let c = colors(ui);
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 62.), Sense::click());
    if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        *on = !*on;
    }
    let p = ui.painter();
    p.text(
        r.min + vec2(0., 6.),
        Align2::LEFT_TOP,
        name,
        view::bold(17.),
        c.ink,
    );
    view::caption(
        ui,
        Rect::from_min_max(r.min + vec2(0., 29.), r.max - vec2(65., 0.)),
        hint,
        FontId::proportional(14.),
        c.muted,
        2,
    );
    let track = Rect::from_center_size(r.right_center() - vec2(24., 0.), vec2(45., 26.));
    p.rect_filled(track, 15, if *on { c.banner } else { c.muted });
    p.circle_filled(
        track.center() + vec2(if *on { 9.5 } else { -9.5 }, 0.),
        10.,
        WHITE,
    );
}

impl App {
    pub fn settings_page(&mut self, root: &mut Ui) {
        let before = self.prefs;
        CentralPanel::default()
            .frame(Frame::NONE.fill(before.scheme.palette().bg))
            .show(root, |ui| {
                ScrollArea::vertical()
                    .id_salt("settings-scroll")
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        let margin = ((ui.available_width() - 870.) * 0.5).max(20.);
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.;
                            ui.add_space(margin);
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.;
                                ui.set_width((ui.available_width() - margin).max(400.));
                                self.settings_content(ui);
                            });
                        });
                    });
            });
        if before != self.prefs {
            self.prefs.apply(root.ctx());
            self.settings_error = watchlist::data_dir()
                .and_then(|path| self.prefs.save(&path))
                .err()
                .map(|e| {
                    format!(
                        "{} {e}",
                        self.prefs
                            .language
                            .pick("Enregistrement impossible.", "Could not save settings.")
                    )
                });
        }
    }
    fn settings_content(&mut self, ui: &mut Ui) {
        let c = self.prefs.scheme.palette();
        let l = self.prefs.language;
        ui.add_space(24.);
        ui.horizontal(|ui| {
            if ui.button(l.pick("‹   Retour", "‹   Back")).clicked() {
                self.settings_open = false;
            }
            ui.add_space(10.);
            ui.label(RichText::new(l.pick("Paramètres", "Settings")).font(view::bold(30.)));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button(l.pick("Par défaut", "Reset defaults")).clicked() {
                    self.prefs = Settings::default();
                }
            });
        });
        if let Some(err) = &self.settings_error {
            ui.colored_label(c.accent, err);
        }
        ui.add_space(20.);
        ui.label(RichText::new(l.pick("Interface", "Layout")).font(view::bold(20.)));
        ui.add_space(6.);
        let w = (ui.available_width() - 28.) / 3.;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 14.;
            for (mode, label) in [
                (Interface::Magazine, "Magazine"),
                (Interface::Mosaic, l.pick("Mosaïque", "Mosaic")),
                (Interface::Compact, l.pick("Liste compacte", "Compact list")),
            ] {
                let (r, resp) = ui.allocate_exact_size(vec2(w, 150.), Sense::click());
                let selected = mode == self.prefs.interface;
                let p = ui.painter();
                p.rect_filled(r, 16, c.surface);
                miniature(
                    p,
                    Rect::from_min_max(r.min + vec2(12., 12.), r.max - vec2(12., 44.)),
                    mode,
                    c,
                );
                p.text(
                    r.left_bottom() + vec2(16., -23.),
                    Align2::LEFT_CENTER,
                    label,
                    view::bold(16.),
                    c.ink,
                );
                p.circle_stroke(
                    r.right_bottom() - vec2(23., 23.),
                    7.,
                    Stroke::new(1.6, if selected { c.accent } else { c.muted }),
                );
                if selected {
                    p.circle_filled(r.right_bottom() - vec2(23., 23.), 4., c.accent);
                }
                if selected || resp.hovered() || resp.has_focus() {
                    p.rect_stroke(
                        r,
                        16,
                        Stroke::new(if selected { 2. } else { 1. }, c.accent),
                        StrokeKind::Inside,
                    );
                }
                if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    self.prefs.interface = mode;
                }
            }
        });
        ui.add_space(18.);
        ui.label(RichText::new(l.pick("Thème", "Theme")).font(view::bold(20.)));
        ui.add_space(6.);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 14.;
            for (scheme, label) in [
                (Scheme::Indigo, "Indigo"),
                (Scheme::Night, l.pick("Minuit", "Midnight")),
                (Scheme::Sakura, "Sakura"),
            ] {
                let (r, resp) = ui.allocate_exact_size(vec2(w, 58.), Sense::click());
                let swatch = scheme.palette();
                let p = ui.painter();
                p.rect_filled(r, 14, swatch.surface);
                for (i, color) in [swatch.banner, swatch.pop, swatch.ink]
                    .into_iter()
                    .enumerate()
                {
                    p.circle_filled(r.left_center() + vec2(24. + 14. * i as f32, 0.), 10., color);
                }
                p.text(
                    r.left_center() + vec2(74., 0.),
                    Align2::LEFT_CENTER,
                    label,
                    view::bold(16.),
                    swatch.ink,
                );
                let selected = scheme == self.prefs.scheme;
                if selected || resp.hovered() || resp.has_focus() {
                    p.rect_stroke(
                        r,
                        14,
                        Stroke::new(if selected { 2. } else { 1. }, c.accent),
                        StrokeKind::Inside,
                    );
                }
                if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    self.prefs.scheme = scheme;
                }
            }
        });
        ui.add_space(22.);
        Frame::NONE.fill(c.surface).inner_margin(20).corner_radius(16).show(ui,|ui|{
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui|{
                                ui.label(RichText::new(l.pick("Langue de l’interface","Interface language")).font(view::bold(17.)));
                                ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
                                    ui.selectable_value(&mut self.prefs.language,Language::En,"English");
                                    ui.selectable_value(&mut self.prefs.language,Language::Fr,"Français");
                                });
                            });
                            ui.add_space(8.);
                            ui.separator();
                            switch(ui,"Animations",l.pick("Transitions et effets de survol du catalogue.","Transitions and hover effects in the catalogue."),&mut self.prefs.motion);
                            ui.separator();
                            switch(ui,l.pick("Lecture automatique","Autoplay"),l.pick("Enchaîner les épisodes de la même saison.","Play the next episode in this season."),&mut self.prefs.autoplay);
                            ui.separator();
                            switch(ui,l.pick("Passer l’intro","Skip intro"),l.pick("Utiliser les repères AniSkip pour le générique de début.","Use AniSkip timestamps for opening credits."),&mut self.prefs.skip_intro);
                            ui.separator();
                            switch(ui,l.pick("Passer l’outro","Skip outro"),l.pick("Passer le générique de fin avec AniSkip et garder la scène suivante.","Skip ending credits with AniSkip and keep the following scene."),&mut self.prefs.skip_outro);
                            ui.separator();
                            switch(ui,l.pick("Cache vidéo sur disque","Video disk cache"),l.pick("Précharge jusqu’à 60 s. Les fichiers temporaires peuvent occuper la taille d’un épisode.","Buffers up to 60 s. Temporary files can grow to the size of an episode."),&mut self.prefs.disk_cache);
                        });
        if crate::supported() {
            ui.add_space(14.);
            Frame::NONE
                .fill(c.surface)
                .inner_margin(20)
                .corner_radius(16)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    switch(
                        ui,
                        l.pick("Mises à jour automatiques", "Automatic updates"),
                        l.pick(
                            "Vérifier GitHub au démarrage, au maximum une fois par jour.",
                            "Check GitHub at startup, at most once a day.",
                        ),
                        &mut self.prefs.auto_update,
                    );
                    self.updater.settings(ui);
                });
        }
        ui.add_space(20.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_round_trip_and_leave_watchlist_alone() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path();
        fs::create_dir(p.join("watchlist")).unwrap();
        fs::write(p.join("watchlist/1.json"), b"test").unwrap();
        assert_eq!(Settings::load(p).unwrap(), Settings::default());
        let next = Settings {
            autoplay: false,
            skip_intro: false,
            skip_outro: false,
            auto_update: false,
            language: Language::En,
            scheme: Scheme::Night,
            interface: Interface::Compact,
            motion: false,
            disk_cache: true,
        };
        Settings::default().save(p).unwrap();
        next.save(p).unwrap();
        assert_eq!(Settings::load(p).unwrap(), next);
        assert_eq!(fs::read(p.join("watchlist/1.json")).unwrap(), b"test");
        fs::write(p.join("settings.json"), b"{").unwrap();
        assert!(Settings::load(p).is_err());
    }
}
