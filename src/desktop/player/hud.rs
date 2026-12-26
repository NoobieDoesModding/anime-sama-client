use super::*;

const RED: Color32 = Color32::from_rgb(240, 15, 37);
const SOFT: Color32 = Color32::from_gray(211);
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Panel {
    Episodes,
    Speed,
}
#[derive(Default)]
pub(super) struct Action {
    pub episode: Option<usize>,
    pub offline: bool,
    toggle: bool,
    mute: bool,
    full: bool,
    info: bool,
    volume: Option<f64>,
    seek: Option<f64>,
    jump: i32,
    speed: Option<f64>,
}
#[derive(Clone, Copy, Hash, Debug)]
enum Icon {
    Back,
    Download,
    Play,
    Pause,
    Rewind,
    Forward,
    Sound,
    Mute,
    Prev,
    Next,
    Episodes,
    Speed,
    Info,
    Full,
    Exit,
}
fn icon(
    ui: &Ui,
    center: Pos2,
    kind: Icon,
    label: &str,
    enabled: bool,
    selected: bool,
    size: f32,
) -> bool {
    use Icon::*;
    let r = Rect::from_center_size(center, Vec2::splat(size));
    let response = ui.interact(
        r,
        ui.id().with(("playback", kind)),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let hot = enabled && (response.hovered() || response.has_focus());
    let p = ui.painter();
    if hot || selected {
        p.circle_filled(
            center,
            size * 0.49,
            Color32::from_white_alpha(if hot { 46 } else { 26 }),
        );
    }
    let col = if enabled {
        WHITE
    } else {
        Color32::from_white_alpha(85)
    };
    let scale = (size / 42.).min(1.05);
    let pt = |x: f32, y: f32| center + vec2(x, y) * scale;
    let line = |coords: &[(f32, f32)]| {
        p.add(Shape::line(
            coords.iter().map(|&(x, y)| pt(x, y)).collect(),
            Stroke::new(2.2 * scale, col),
        ));
    };
    let fill = |coords: &[(f32, f32)]| {
        p.add(Shape::convex_polygon(
            coords.iter().map(|&(x, y)| pt(x, y)).collect(),
            col,
            Stroke::NONE,
        ));
    };
    match kind {
        Back => {
            line(&[(11., 0.), (-11., 0.)]);
            line(&[(-2., -9.), (-11., 0.), (-2., 9.)]);
        }
        Download => {
            line(&[(0., -11.), (0., 4.)]);
            line(&[(-6., -2.), (0., 4.), (6., -2.)]);
            line(&[(-10., 5.), (-10., 10.), (10., 10.), (10., 5.)]);
        }
        Play => fill(&[(-7., -12.), (12., 0.), (-7., 12.)]),
        Pause => {
            for x in [-5., 5.] {
                p.rect_filled(
                    Rect::from_center_size(pt(x, 0.), vec2(6., 22.) * scale),
                    1,
                    col,
                );
            }
        }
        Next | Prev => {
            let d = if matches!(kind, Next) { 1. } else { -1. };
            fill(&[(-9. * d, -10.), (6. * d, 0.), (-9. * d, 10.)]);
            line(&[(9. * d, -10.), (9. * d, 10.)]);
        }
        Rewind | Forward => {
            let d = if matches!(kind, Forward) { 1. } else { -1. };
            let arc: Vec<_> = (0..=32)
                .map(|i| {
                    let a = -1.52 - i as f32 * 0.164;
                    (d * 11. * a.cos(), 1. + 11. * a.sin())
                })
                .collect();
            line(&arc);
            fill(&[(-2. * d, -15.), (5. * d, -10.), (-2. * d, -5.)]);
            p.text(
                pt(0., 1.5),
                Align2::CENTER_CENTER,
                "10",
                view::bold(11. * scale),
                col,
            );
        }
        Sound | Mute => {
            fill(&[(-12., -4.), (-8., -4.), (-8., 4.), (-12., 4.)]);
            fill(&[(-9., -4.), (-1., -10.), (-1., 10.), (-9., 4.)]);
            if matches!(kind, Mute) {
                line(&[(4., -4.), (12., 4.)]);
                line(&[(4., 4.), (12., -4.)]);
            } else {
                for radius in [6., 11.] {
                    line(
                        &(0..=12)
                            .map(|i| {
                                let a = (i as f32 - 6.) * 0.15;
                                (radius * a.cos(), radius * a.sin())
                            })
                            .collect::<Vec<_>>(),
                    );
                }
            }
        }
        Episodes => {
            for y in [-7., 0., 7.] {
                line(&[(-11., y), (-8., y)]);
                line(&[(-5., y), (11., y)]);
            }
        }
        Speed => {
            line(
                &(0..=28)
                    .map(|i| {
                        let a = 2.65 + i as f32 * 0.147;
                        (11. * a.cos(), 3. + 11. * a.sin())
                    })
                    .collect::<Vec<_>>(),
            );
            line(&[(0., 3.), (6., -4.)]);
            p.circle_filled(pt(0., 3.), 2. * scale, col);
        }
        Info => {
            p.circle_stroke(center, 11. * scale, (2. * scale, col));
            line(&[(0., -1.), (0., 6.)]);
            p.circle_filled(pt(0., -5.), 1.4 * scale, col);
        }
        Full | Exit => {
            for x in [-1., 1.] {
                for y in [-1., 1.] {
                    let (a, b) = if matches!(kind, Full) {
                        (11., 4.)
                    } else {
                        (4., 11.)
                    };
                    line(&[(a * x, b * y), (a * x, a * y), (b * x, a * y)]);
                }
            }
        }
    }
    if selected {
        p.circle_filled(pt(0., 17.), 2., RED);
    }
    if enabled {
        response
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(label)
            .clicked()
    } else {
        false
    }
}
fn shade(ui: &Ui, top: bool, height: f32) {
    let r = ui.max_rect();
    let mut mesh = Mesh::default();
    for (i, (f, a)) in [(0., 232), (0.37, 180), (0.69, 78), (1., 0)]
        .into_iter()
        .enumerate()
    {
        let y = if top {
            r.top() + f * height
        } else {
            r.bottom() - f * height
        };
        for x in [r.left(), r.right()] {
            mesh.colored_vertex(pos2(x, y), Color32::from_black_alpha(a));
        }
        if i > 0 {
            let n = i as u32 * 2;
            mesh.indices.extend([n - 2, n - 1, n, n - 1, n + 1, n]);
        }
    }
    ui.painter().add(mesh);
}
pub(super) struct Header {
    pub back: bool,
    pub download: bool,
}
pub(super) fn header(
    ui: &mut Ui,
    name: &str,
    episode: &str,
    source: &str,
    download: bool,
    enabled: bool,
) -> Header {
    let r = ui.max_rect();
    shade(ui, true, 125.);
    let y = r.top() + 39.;
    let back = icon(
        ui,
        pos2(r.left() + 36., y),
        Icon::Back,
        tr(ui, "Retour", "Back"),
        true,
        false,
        44.,
    );
    let download = download
        && icon(
            ui,
            pos2(r.right() - 36., y),
            Icon::Download,
            tr(ui, "Télécharger l’épisode", "Download episode"),
            enabled,
            false,
            42.,
        );
    let rect = Rect::from_min_max(pos2(r.left() + 70., y - 24.), pos2(r.right() - 65., y + 3.));
    view::caption(
        ui,
        rect,
        name,
        view::bold(if r.width() > 950. { 24. } else { 20. }),
        WHITE,
        1,
    );
    let sub = format!(
        "{} {}     ·     {}",
        tr(ui, "Épisode", "Episode"),
        episode,
        source
    );
    view::caption(
        ui,
        rect.translate(vec2(0., 29.)),
        &sub,
        view::bold(14.),
        SOFT,
        1,
    );
    Header { back, download }
}

fn at(r: Rect, x: f32, duration: f64) -> f64 {
    ((x - r.left()) / r.width()).clamp(0., 1.) as f64 * duration
}
fn rail(p: &Painter, r: Rect, amount: f64, cache: f64, h: f32, color: Color32, thumb: f32) {
    let x = |v: f64| r.left() + r.width() * v.clamp(0., 1.) as f32;
    let y = r.center().y;
    for (v, c) in [
        (1., Color32::from_white_alpha(65)),
        (cache, Color32::from_white_alpha(102)),
        (amount, color),
    ] {
        if v > 0. {
            p.rect_filled(
                Rect::from_min_max(pos2(r.left(), y - h), pos2(x(v), y + h)),
                3,
                c,
            );
        }
    }
    p.circle_filled(pos2(x(amount), y), thumb, color);
}
fn badge(ui: &Ui, center: Pos2, text: &str) {
    let g = ui
        .painter()
        .layout_no_wrap(text.into(), view::bold(15.), WHITE);
    let r = Rect::from_center_size(center, g.size());
    ui.painter()
        .rect_filled(r.expand2(vec2(12., 7.)), 6, Color32::from_black_alpha(225));
    ui.painter().galley(r.min, g, WHITE);
}

impl Controls {
    pub(super) fn notice(&mut self, text: String) {
        self.toast = Some((Instant::now(), text));
    }
    fn timeline(&mut self, ui: &Ui, a: &mut Action, pad: f32) {
        let r = ui.max_rect();
        let y = r.bottom() - 83.;
        let track = Rect::from_min_max(
            pos2(r.left() + pad, y - 13.),
            pos2(r.right() - pad, y + 13.),
        );
        let known = self.duration > 0. && self.duration.is_finite();
        let response = ui.interact(
            track,
            ui.id().with("timeline"),
            if known {
                Sense::click_and_drag()
            } else {
                Sense::hover()
            },
        );
        let hot = known && (response.hovered() || response.dragged());
        let target = response
            .interact_pointer_pos()
            .or_else(|| response.hover_pos())
            .map(|pt| at(track, pt.x, self.duration));
        if response.dragged() {
            self.dragging = target;
        }
        if response.drag_stopped() || response.clicked() {
            a.seek = target.or(self.dragging.take());
        }
        let pos = self.dragging.or(a.seek).unwrap_or(self.position);
        let duration = if known { self.duration } else { f64::INFINITY };
        rail(
            ui.painter(),
            track,
            pos / duration,
            (self.position + self.buffered) / duration,
            if hot { 3.5 } else { 2. },
            RED,
            if hot { 8. } else { 5. },
        );
        if hot && let Some(t) = target {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            let x = (track.left() + track.width() * (t / duration) as f32)
                .clamp(r.left() + 50., r.right() - 50.);
            badge(ui, pos2(x, y - 34.), &timestamp(t));
        }
        let time = if !known {
            format!("{}  /  --:--", timestamp(pos))
        } else if self.remaining {
            format!("−{}", timestamp((duration - pos).max(0.)))
        } else {
            format!("{}  /  {}", timestamp(pos), timestamp(duration))
        };
        let x = if r.width() >= 800. {
            r.left() + pad + 365.
        } else {
            r.center().x
        };
        let y = if r.width() >= 800. {
            r.bottom() - 38.
        } else {
            r.bottom() - 59.
        };
        let rect = ui.painter().text(
            pos2(x, y),
            Align2::CENTER_CENTER,
            time,
            view::bold(14.),
            WHITE,
        );
        if known
            && ui
                .interact(rect.expand(2.), ui.id().with("remaining"), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(tr(ui, "Temps restant", "Remaining time"))
                .clicked()
        {
            self.remaining = !self.remaining;
        }
    }
    fn toolbar(&mut self, ui: &Ui, eps: &Episodes, index: usize, a: &mut Action) {
        use Icon::*;
        let r = ui.max_rect();
        let wide = r.width() >= 800.;
        let pad = if wide { 28. } else { 14. };
        let step = ((r.width() - 2. * pad) / 10.).clamp(26., 50.);
        let size = step.min(44.);
        let y = r.bottom() - if wide { 38. } else { 26. };
        let left = |n: f32| pos2(r.left() + pad + size / 2. + n * step, y);
        let right = |n: f32| pos2(r.right() - pad - size / 2. - n * step, y);
        self.timeline(ui, a, pad);
        let paused = self.paused || self.ended;
        a.toggle |= icon(
            ui,
            left(0.),
            if paused { Play } else { Pause },
            if paused {
                tr(ui, "Lecture (Espace)", "Play (Space)")
            } else {
                "Pause (Space)"
            },
            true,
            false,
            size,
        );
        if icon(
            ui,
            left(1.),
            Rewind,
            tr(ui, "Reculer de 10 s (J)", "Back 10s (J)"),
            true,
            false,
            size,
        ) {
            a.jump = -10;
        }
        if icon(
            ui,
            left(2.),
            Forward,
            tr(ui, "Avancer de 10 s (L)", "Forward 10s (L)"),
            true,
            false,
            size,
        ) {
            a.jump = 10;
        }
        a.mute |= icon(
            ui,
            left(3.),
            if self.muted || self.volume == 0. {
                Mute
            } else {
                Sound
            },
            tr(ui, "Son (M)", "Mute / unmute (M)"),
            true,
            false,
            size,
        );
        let width = (right(5.).x - left(3.).x - step - 16.).min(88.);
        if width >= 38. {
            let vol = Rect::from_center_size(
                left(3.) + vec2(step / 2. + width / 2. + 5., 0.),
                vec2(width, 24.),
            );
            let response = ui
                .interact(vol, ui.id().with("volume"), Sense::click_and_drag())
                .on_hover_cursor(CursorIcon::PointingHand);
            if (response.dragged() || response.clicked())
                && let Some(pt) = response.interact_pointer_pos()
            {
                a.volume = Some(at(vol, pt.x, 100.).round());
            }
            rail(
                ui.painter(),
                vol,
                if self.muted {
                    0.
                } else {
                    a.volume.unwrap_or(self.volume) / 100.
                },
                0.,
                2.,
                WHITE,
                5.,
            );
        }
        let full = ui.input(|i| i.viewport().fullscreen.unwrap_or(false));
        a.full |= icon(
            ui,
            right(0.),
            if full { Exit } else { Full },
            tr(ui, "Plein écran (F)", "Fullscreen (F)"),
            true,
            false,
            size,
        );
        a.info |= icon(
            ui,
            right(1.),
            Info,
            tr(ui, "Statistiques (I)", "Playback stats (I)"),
            true,
            self.stats.is_some(),
            size,
        );
        for (n, p, k, label) in [
            (2., Panel::Speed, Speed, tr(ui, "Vitesse (S)", "Speed (S)")),
            (
                3.,
                Panel::Episodes,
                Episodes,
                tr(ui, "Épisodes (E)", "Episodes (E)"),
            ),
        ] {
            let active = self.panel == Some(p);
            if icon(ui, right(n), k, label, true, active, size) {
                self.panel = (!active).then_some(p);
            }
        }
        if icon(
            ui,
            right(4.),
            Next,
            tr(ui, "Épisode suivant (N)", "Next episode (N)"),
            eps.available(index + 1),
            false,
            size,
        ) {
            a.episode = Some(index + 1);
        }
        if icon(
            ui,
            right(5.),
            Prev,
            tr(ui, "Épisode précédent (P)", "Previous episode (P)"),
            index > 0 && eps.available(index - 1),
            false,
            size,
        ) {
            a.episode = Some(index - 1);
        }
    }
    fn menu(&mut self, ui: &mut Ui, eps: &Episodes, index: usize, a: &mut Action) {
        let Some(panel) = self.panel else { return };
        let r = ui.max_rect();
        let height = (r.height() - 187.).clamp(90., 350.);
        let area = Rect::from_min_size(
            r.right_bottom() - vec2(280., height + 103.),
            vec2(260., height),
        );
        let mut child = ui.new_child(UiBuilder::new().max_rect(area));
        child
            .painter()
            .rect_filled(area, 12, Color32::from_rgb(24, 24, 27));
        child.painter().rect_stroke(
            area,
            12,
            (1., Color32::from_white_alpha(38)),
            StrokeKind::Inside,
        );
        let title = if panel == Panel::Speed {
            tr(ui, "Vitesse de lecture", "Playback speed")
        } else {
            tr(ui, "Épisodes", "Episodes")
        };
        child.painter().text(
            area.left_top() + vec2(17., 13.),
            Align2::LEFT_TOP,
            title,
            view::bold(18.),
            WHITE,
        );
        let list = Rect::from_min_max(area.min + vec2(8., 45.), area.max - vec2(8., 9.));
        let mut list_ui = child.new_child(UiBuilder::new().max_rect(list));
        let rates = [0.5, 0.75, 1., 1.25, 1.5, 1.75, 2.];
        let speed = panel == Panel::Speed;
        let len = if speed { rates.len() } else { eps.labels.len() };
        let mut scroll = ScrollArea::vertical().id_salt(("player-list", speed, index));
        if !speed && !self.menu_open {
            scroll = scroll.vertical_scroll_offset(index.saturating_sub(2) as f32 * 40.);
        }
        list_ui.spacing_mut().item_spacing.y = 0.;
        scroll.show_rows(&mut list_ui, 40., len, |ui, range| {
            for i in range {
                let current = if speed {
                    (self.speed - rates[i]).abs() < 0.01
                } else {
                    i == index
                };
                let available = speed || eps.available(i) || current;
                let (row, response) = ui.allocate_exact_size(
                    vec2(ui.available_width(), 40.),
                    if available {
                        Sense::click()
                    } else {
                        Sense::hover()
                    },
                );
                if response.hovered() || current {
                    ui.painter().rect_filled(
                        row.shrink(1.),
                        6,
                        Color32::from_white_alpha(if current { 32 } else { 18 }),
                    );
                }
                if current {
                    ui.painter().rect_filled(
                        Rect::from_center_size(row.left_center() + vec2(4., 0.), vec2(3., 22.)),
                        2,
                        RED,
                    );
                }
                let label = if speed {
                    format!("{}×", rates[i])
                } else {
                    format!("{} {}", tr(ui, "Épisode", "Episode"), eps.labels[i])
                };
                view::caption(
                    ui,
                    row.shrink2(vec2(16., 10.)),
                    &label,
                    view::bold(15.),
                    if available { WHITE } else { Color32::GRAY },
                    1,
                );
                if available && response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    if speed {
                        a.speed = Some(rates[i]);
                    } else if !current {
                        a.episode = Some(i);
                    }
                    self.panel = None;
                }
            }
        });
    }

    pub(super) fn overlay(
        &mut self,
        ui: &mut Ui,
        eps: &Episodes,
        index: usize,
        cached: bool,
    ) -> Action {
        let r = ui.max_rect();
        let mut a = Action::default();
        let key = |k| ui.input(|i| i.key_pressed(k));
        a.toggle = key(Key::Space) || key(Key::K);
        a.full = key(Key::F);
        a.mute = key(Key::M);
        a.info = key(Key::I);
        a.jump = 10
            * (i32::from(key(Key::L) || key(Key::ArrowRight))
                - i32::from(key(Key::J) || key(Key::ArrowLeft)));
        if key(Key::ArrowUp) {
            a.volume = Some(self.volume + 5.);
        }
        if key(Key::ArrowDown) {
            a.volume = Some(self.volume - 5.);
        }
        if key(Key::N) && eps.available(index + 1) {
            a.episode = Some(index + 1);
        }
        if key(Key::P) && index > 0 && eps.available(index - 1) {
            a.episode = Some(index - 1);
        }
        for (k, p) in [(Key::S, Panel::Speed), (Key::E, Panel::Episodes)] {
            if key(k) {
                self.panel = (self.panel != Some(p)).then_some(p);
            }
        }
        let visible = self.visible();
        self.opacity = if prefs(ui).motion && self.started {
            ui.ctx()
                .animate_bool_with_time(ui.id().with("hud"), visible, 0.2)
        } else {
            f32::from(visible)
        };
        if self.opacity > 0. {
            let mut layer = ui.new_child(UiBuilder::new().max_rect(r));
            layer.set_opacity(self.opacity);
            shade(&layer, false, 181.);
            self.toolbar(&layer, eps, index, &mut a);
            if cached && !self.stalled() && self.panel.is_none() {
                let rect = Rect::from_center_size(
                    pos2(r.left() + 98., r.bottom() - 131.),
                    vec2(166., 34.),
                );
                a.offline = layer
                    .place(
                        rect,
                        Button::new(tr(ui, "Continuer hors ligne", "Continue offline"))
                            .fill(Color32::from_black_alpha(195)),
                    )
                    .clicked();
            }
        } else {
            ui.ctx().set_cursor_icon(CursorIcon::None);
        }
        let show_next = self.panel.is_none()
            && eps.available(index + 1)
            && self.duration > 30.
            && self.duration - self.position <= 15.
            && self.dragging.is_none();
        let bottom = 105.;
        if show_next {
            let text = format!(
                "▶   {} {}",
                tr(ui, "Épisode suivant", "Next episode"),
                eps.labels[index + 1]
            );
            let area =
                Rect::from_min_size(r.right_bottom() - vec2(238., bottom + 46.), vec2(216., 46.));
            let resp = ui
                .interact(area, ui.id().with("up-next"), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            ui.painter()
                .rect_filled(area, 6, if resp.hovered() { SOFT } else { WHITE });
            view::caption(
                ui,
                area.shrink2(vec2(14., 12.)),
                &text,
                view::bold(16.),
                Color32::BLACK,
                1,
            );
            if resp.clicked() {
                a.episode = Some(index + 1);
            }
        }
        if let Some(stats) = self.stats.as_ref().filter(|s| !s.is_empty()) {
            badge(ui, pos2(r.center().x, r.top() + 99.), stats);
        }
        if let Some((at, text)) = &self.toast
            && at.elapsed() < Duration::from_millis(1450)
        {
            badge(ui, pos2(r.center().x, r.top() + r.height() * 0.32), text);
            ui.ctx()
                .request_repaint_after(Duration::from_millis(1450).saturating_sub(at.elapsed()));
        }
        let region = Rect::from_min_max(
            r.min + vec2(0., 77.),
            r.max - vec2(0., if show_next || cached { 160. } else { 100. }),
        );
        if !self.stalled() && self.started && region.is_positive() {
            let resp = ui.interact(region, ui.id().with("video-surface"), Sense::click());
            if resp.double_clicked() {
                self.pending_click = None;
                a.full = true;
            } else if resp.clicked() && self.panel.take().is_none() {
                self.pending_click = Some(Instant::now());
            }
        }
        if let Some(when) = self.pending_click {
            let wait = Duration::from_secs_f64(
                ui.ctx().options(|o| o.input_options.max_double_click_delay),
            );
            if when.elapsed() >= wait {
                a.toggle = true;
                self.pending_click = None;
            } else {
                ui.ctx()
                    .request_repaint_after(wait.saturating_sub(when.elapsed()));
            }
        }
        self.menu(ui, eps, index, &mut a);
        self.menu_open = self.panel == Some(Panel::Episodes);
        a
    }
    pub(super) fn apply(&mut self, ui: &Ui, mpv: &libmpv2::Mpv, a: Action) {
        if let Some(rate) = a.speed
            && mpv.set_property("speed", rate).is_ok()
        {
            self.speed = rate;
            self.notice(format!("{rate}×"));
        }
        if let Some(pos) = a.seek {
            if mpv.set_property("time-pos", pos).is_ok() {
                self.position = pos;
                self.last_progress = Some(Instant::now());
            }
        } else if a.jump != 0
            && mpv
                .command("seek", &[&a.jump.to_string(), "relative+exact"])
                .is_ok()
        {
            self.last_progress = Some(Instant::now());
            self.notice(format!("{:+} s", a.jump));
        }
        if a.toggle {
            if self.ended {
                let _ = mpv.set_property("time-pos", 0.0_f64);
            }
            self.paused = !self.paused && !self.ended;
            self.last_progress = Some(Instant::now());
            let _ = mpv.set_property("pause", self.paused);
            self.notice(
                if self.paused {
                    "Pause"
                } else {
                    tr(ui, "Lecture", "Play")
                }
                .into(),
            );
        }
        if a.mute || (a.volume.is_some() && self.muted) {
            self.muted = !self.muted;
            let _ = mpv.set_property("mute", self.muted);
            self.notice(
                if self.muted {
                    tr(ui, "Muet", "Muted")
                } else {
                    tr(ui, "Son activé", "Unmuted")
                }
                .into(),
            );
        }
        if let Some(volume) = a.volume {
            self.volume = volume.clamp(0., 100.);
            let _ = mpv.set_property("volume", self.volume);
            self.notice(format!("{} %", self.volume.round()));
        }
        if a.full {
            let full = ui.input(|i| i.viewport().fullscreen.unwrap_or(false));
            ui.ctx()
                .send_viewport_cmd(ViewportCommand::Fullscreen(!full));
        }
        if a.info {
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
    fn timeline_limits_and_hour_clock() {
        let track = Rect::from_min_size(pos2(20., 0.), vec2(400., 20.));
        assert_eq!(at(track, -20., 600.), 0.);
        assert_eq!(at(track, 220., 600.), 300.);
        assert_eq!(at(track, 540., 600.), 600.);
        assert_eq!(timestamp(3599.), "59:59");
        assert_eq!(timestamp(3661.), "1:01:01");
    }
    #[test]
    fn playback_controls_on_compact_and_wide_windows() {
        let season = Season::from_catalogue_url(
            anime_sama::site()
                .join("/catalogue/test/saison1/vostfr/")
                .unwrap(),
        )
        .unwrap();
        let eps = Episodes::local((1..=99).map(|i| i.to_string()).collect(), &season);
        for (w, h) in [(670., 480.), (1280., 720.), (2560., 1080.)] {
            let ctx = Context::default();
            let mut fonts = FontDefinitions::default();
            fonts.families.insert(
                FontFamily::Name("Bold".into()),
                fonts.families[&FontFamily::Proportional].clone(),
            );
            ctx.set_fonts(fonts);
            let mut c = Controls {
                duration: 1200.,
                position: 70.,
                paused: true,
                started: true,
                speed: 1.,
                ..Default::default()
            };
            let mut frame = |events: Vec<Event>| {
                let mut result = Action::default();
                let _ = ctx.run_ui(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(w, h))),
                        events,
                        ..Default::default()
                    },
                    |ui| {
                        result = c.overlay(ui, &eps, 50, false);
                        header(
                            ui,
                            &"長いタイトル Anime ".repeat(20),
                            "51",
                            "Local",
                            false,
                            false,
                        );
                    },
                );
                result
            };
            frame(vec![]);
            for k in [Key::K, Key::L, Key::J, Key::M, Key::F, Key::I] {
                let key = |pressed| Event::Key {
                    key: k,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                };
                let a = frame(vec![key(true)]);
                match k {
                    Key::K => assert!(a.toggle),
                    Key::L => assert_eq!(a.jump, 10),
                    Key::J => assert_eq!(a.jump, -10),
                    Key::F => assert!(a.full),
                    Key::I => assert!(a.info),
                    _ => assert!(a.mute),
                }
                frame(vec![key(false)]);
            }
            let mut click = |x, y| {
                let pos = pos2(x, y);
                frame(vec![Event::PointerMoved(pos)]);
                let button = |pressed| Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                };
                frame(vec![button(true)]);
                frame(vec![button(false)])
            };
            assert_eq!(click(w * 0.5, h - 83.).seek, Some(600.));
            let (x, y) = if w < 800. {
                (36., h - 26.)
            } else {
                (50., h - 38.)
            };
            assert!(click(x, y).toggle);
            assert_eq!(click(x + 50., y).jump, -10);
            assert_eq!(click(x + 100., y).jump, 10);
            assert!(click(w - x, y).full);
            click(w - x - 100., y);
            let top = h - 103. - (h - 187.).min(350.);
            let choice = click(w - 140., top + 65.);
            assert_eq!(choice.speed, Some(0.5));
            assert!(!choice.toggle);
            click(w - x - 150., y);
            assert_eq!(c.panel, Some(Panel::Episodes));
            assert!(c.pending_click.is_none());
        }
    }
}
