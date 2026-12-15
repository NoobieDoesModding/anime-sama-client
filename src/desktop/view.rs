use super::*;

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("Bold".into()))
}

fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("Logo".into()))
}

fn motion(ui: &Ui) -> bool {
    prefs(ui).motion
}

fn hover(ui: &Ui, resp: &Response) -> f32 {
    let active = resp.hovered() || resp.has_focus();
    if motion(ui) {
        ui.ctx()
            .animate_bool_with_time_and_easing(resp.id.with("lift"), active, 0.18, |t| {
                1. - (1. - t).powi(3)
            })
    } else {
        f32::from(active)
    }
}

// Short, event-driven reveal. No timer is scheduled once it settles.
fn intro(ui: &Ui, id: Id, key: usize) -> f32 {
    if !motion(ui) {
        return 1.;
    }
    let now = ui.input(|i| i.time);
    let start = ui.data_mut(|d| {
        let v = d.get_temp_mut_or_insert_with(id, || (key, now));
        if v.0 != key {
            *v = (key, now);
        }
        v.1
    });
    let t = ((now - start) as f32 / 0.42).clamp(0., 1.);
    if t < 1. {
        ui.ctx().request_repaint();
    }
    1. - (1. - t).powi(4)
}

pub(super) fn star(p: &Painter, c: Pos2, r: f32, color: Color32) {
    for x in [-1., 1.] {
        for y in [-1., 1.] {
            p.add(Shape::convex_polygon(
                vec![
                    c,
                    c + vec2(x * r, 0.),
                    c + vec2(x * r * 0.28, y * r * 0.28),
                    c + vec2(0., y * r),
                ],
                color,
                Stroke::NONE,
            ));
        }
    }
}

fn brand(ui: &Ui, c: Pos2, shift: f32) {
    let c = c + vec2(shift * 2., -shift * 2.);
    let logo = image::load_from_memory(include_bytes!("../../assets/anime-sama-logo.png"))
        .expect("Anime-Sama logo must be valid");
    let logo = logo.to_rgba8();
    let texture = ui.ctx().load_texture(
        "anime-sama-brand",
        ColorImage::from_rgba_unmultiplied(
            [logo.width() as usize, logo.height() as usize],
            logo.as_raw(),
        ),
        TextureOptions::LINEAR,
    );
    ui.painter().image(
        texture.id(),
        Rect::from_center_size(c, vec2(38., 38.)),
        Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
        WHITE,
    );
}

fn icon(p: &Painter, section: Section, c: Pos2, color: Color32) {
    let stroke = Stroke::new(1.9, color);
    let path = |points: &[(f32, f32)]| {
        p.add(Shape::line(
            points.iter().map(|&(x, y)| c + vec2(x, y)).collect(),
            stroke,
        ));
    };
    match section {
        Section::Home => {
            p.circle_stroke(c, 9., stroke);
            p.add(Shape::convex_polygon(
                vec![
                    c + vec2(5., -5.),
                    c + vec2(1.5, 1.5),
                    c + vec2(-5., 5.),
                    c + vec2(-1.5, -1.5),
                ],
                color,
                Stroke::NONE,
            ));
        }
        Section::Catalogue => {
            for dx in [-5., 5.] {
                for dy in [-5., 5.] {
                    p.rect_stroke(
                        Rect::from_center_size(c + vec2(dx, dy), Vec2::splat(7.)),
                        2,
                        stroke,
                        StrokeKind::Middle,
                    );
                }
            }
        }
        Section::Latest => path(&[
            (1., -10.),
            (-8., 1.),
            (-1., 1.),
            (-2., 10.),
            (8., -2.),
            (1., -2.),
            (1., -10.),
        ]),
        Section::List => path(&[
            (-7., 9.),
            (-7., -9.),
            (7., -9.),
            (7., 9.),
            (0., 4.),
            (-7., 9.),
        ]),
    }
}

fn hit(ui: &Ui, rect: Rect, id: Id) -> Response {
    ui.interact(rect, id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
}

impl App {
    pub fn sidebar(&mut self, ui: &mut Ui, wide: bool) {
        let area = ui.max_rect();
        let p = ui.painter();
        let x = area.left() + 39.;
        let id = ui.id();
        let logo = hit(
            ui,
            Rect::from_min_size(area.min, vec2(area.width(), 80.)),
            id.with("brand"),
        );
        brand(ui, pos2(x, area.top() + 41.), hover(ui, &logo));
        if wide {
            p.text(
                pos2(x + 29., area.top() + 40.),
                Align2::LEFT_CENTER,
                "AnimeSama",
                bold(22.),
                colors(ui).ink,
            );
        }
        if logo.clicked() {
            self.navigate(Section::Home);
        }
        p.vline(
            area.right() - 1.,
            area.y_range(),
            Stroke::new(1., colors(ui).panel),
        );
        let selected = match self.section {
            Section::Home => 0.,
            Section::Catalogue => 1.,
            Section::Latest => 2.,
            Section::List => 3.,
        };
        let active_y = area.top() + 119. + selected * 55.;
        let marker_y = if self.prefs.motion {
            ui.ctx()
                .animate_value_with_time(id.with("selection"), active_y, 0.19)
        } else {
            active_y
        };
        let marker = Rect::from_center_size(
            pos2(area.center().x, marker_y),
            vec2(area.width() - 28., 46.),
        );
        p.rect_filled(marker, 14, colors(ui).banner);
        for (i, (section, name)) in [
            (Section::Home, tr(ui, "Découvrir", "Discover")),
            (Section::Catalogue, "Catalogue"),
            (Section::Latest, tr(ui, "Épisodes", "Episodes")),
            (Section::List, tr(ui, "Ma liste", "My list")),
        ]
        .into_iter()
        .enumerate()
        {
            let y = area.top() + 119. + i as f32 * 55.;
            let r = Rect::from_center_size(pos2(area.center().x, y), vec2(area.width() - 28., 46.));
            let resp = hit(ui, r, id.with(section));
            let h = hover(ui, &resp);
            let active = (marker_y - y).abs() < 22.;
            if !active && h > 0. {
                p.rect_filled(r, 14, colors(ui).accent.gamma_multiply(0.09 * h));
            }
            let color = if active {
                WHITE
            } else if h > 0. {
                colors(ui).accent
            } else {
                colors(ui).muted
            };
            icon(p, section, pos2(x, y - 2. * h), color);
            if wide {
                p.text(
                    pos2(x + 24., y),
                    Align2::LEFT_CENTER,
                    name,
                    bold(16.),
                    color,
                );
                if section == Section::List
                    && let Ok(list) = &self.watchlist
                {
                    p.text(
                        pos2(r.right() - 13., y),
                        Align2::RIGHT_CENTER,
                        list.titles.len(),
                        bold(14.),
                        color,
                    );
                }
            }
            if resp.clicked() {
                if section == Section::Catalogue {
                    self.browse(ui.ctx(), String::new(), 1);
                } else {
                    self.navigate(section);
                }
            }
            if !wide {
                resp.on_hover_text(name);
            }
        }
        let r = Rect::from_center_size(
            pos2(area.center().x, area.bottom() - 40.),
            vec2(area.width() - 26., 44.),
        );
        if settings::gear(ui, r, wide) {
            self.settings_open = true;
        }
    }

    pub fn topnav(&mut self, ui: &mut Ui) {
        let c = colors(ui);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 48.), Sense::hover());
        let mark = hit(
            ui,
            Rect::from_center_size(r.left_center() + vec2(20., 0.), Vec2::splat(44.)),
            ui.id().with("brand"),
        );
        brand(ui, r.left_center() + vec2(20., 0.), hover(ui, &mark));
        if mark.clicked() {
            self.navigate(Section::Home);
        }
        let wide = r.width() > 890.;
        if wide {
            ui.painter().text(
                r.left_center() + vec2(50., 0.),
                Align2::LEFT_CENTER,
                "AnimeSama",
                bold(21.),
                c.ink,
            );
        }
        let gap = ((r.width() - 110.) / 4.).min(132.);
        for (i, (section, name)) in [
            (Section::Home, tr(ui, "Découvrir", "Discover")),
            (Section::Catalogue, "Catalogue"),
            (Section::Latest, tr(ui, "Épisodes", "Episodes")),
            (Section::List, tr(ui, "Ma liste", "My list")),
        ]
        .into_iter()
        .enumerate()
        {
            let at = r.center() + vec2((i as f32 - 1.5) * gap + if wide { 45. } else { 0. }, 0.);
            let tab = Rect::from_center_size(at, vec2(gap - 5., 38.));
            let resp = hit(ui, tab, ui.id().with(section));
            if section == self.section || resp.hovered() || resp.has_focus() {
                ui.painter().rect_filled(
                    tab,
                    18,
                    if self.section == section {
                        c.selected
                    } else {
                        c.panel
                    },
                );
            }
            ui.painter().text(
                at,
                Align2::CENTER_CENTER,
                name,
                bold(15.),
                if section == self.section {
                    c.accent
                } else {
                    c.ink
                },
            );
            if resp.clicked() {
                if section == Section::Catalogue {
                    self.browse(ui.ctx(), String::new(), 1);
                } else {
                    self.navigate(section);
                }
            }
        }
        if settings::gear(
            ui,
            Rect::from_center_size(r.right_center() - vec2(21., 0.), Vec2::splat(42.)),
            false,
        ) {
            self.settings_open = true;
        }
    }

    pub fn header(&mut self, ui: &mut Ui) {
        let shortcut = ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::K));
        let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 43.), Sense::hover());
        let title = match self.section {
            Section::Home => tr(ui, "Découvrir", "Discover"),
            Section::Catalogue => "Catalogue",
            Section::Latest => tr(ui, "Derniers épisodes", "Latest episodes"),
            Section::List => tr(ui, "Ma liste", "My list"),
        };
        let p = ui.painter().clone();
        let size = if bar.width() < 640. { 24. } else { 30. };
        let title_rect = p.text(
            bar.left_center(),
            Align2::LEFT_CENTER,
            title,
            bold(size),
            colors(ui).ink,
        );
        star(
            &p,
            title_rect.right_top() + vec2(11., 6.),
            7.,
            colors(ui).accent,
        );
        let mut r = bar;
        r.set_left(r.right() - (bar.width() * 0.43).min(375.));
        let field = r.shrink2(vec2(42., 9.));
        let focused = ui.memory(|m| m.has_focus(Id::new("query")));
        p.rect_filled(r, 14, colors(ui).surface);
        p.rect_stroke(
            r,
            14,
            Stroke::new(
                1.3,
                if focused {
                    colors(ui).accent
                } else {
                    colors(ui).panel
                },
            ),
            StrokeKind::Inside,
        );
        let c = r.left_center() + vec2(21., -1.);
        let stroke = Stroke::new(1.8, colors(ui).muted);
        p.circle_stroke(c, 6.8, stroke);
        p.line_segment([c + vec2(5., 5.), c + vec2(10., 10.)], stroke);
        let input = ui.place(
            field,
            TextEdit::singleline(&mut self.query)
                .id(Id::new("query"))
                .frame(Frame::NONE)
                .font(FontId::proportional(15.))
                .hint_text(if r.width() < 285. {
                    tr(ui, "Rechercher", "Search")
                } else {
                    tr(ui, "Rechercher un anime", "Search anime")
                })
                .desired_width(field.width()),
        );
        if shortcut
            || hit(
                ui,
                Rect::from_center_size(c, Vec2::splat(33.)),
                ui.id().with("loupe"),
            )
            .clicked()
        {
            input.request_focus();
        }
        if self.query.is_empty() && !focused {
            let key = Rect::from_center_size(r.right_center() - vec2(35., 0.), vec2(49., 23.));
            p.rect_filled(key, 6, colors(ui).bg);
            p.text(
                key.center(),
                Align2::CENTER_CENTER,
                "Ctrl K",
                bold(12.),
                colors(ui).muted,
            );
            if hit(ui, key, ui.id().with("hint")).clicked() {
                input.request_focus();
            }
        } else if !self.query.is_empty() {
            let close = r.right_center() - vec2(21., 0.);
            p.text(
                close,
                Align2::CENTER_CENTER,
                "×",
                bold(22.),
                colors(ui).muted,
            );
            if hit(
                ui,
                Rect::from_center_size(close, Vec2::splat(30.)),
                ui.id().with("clear"),
            )
            .clicked()
            {
                self.query.clear();
                input.request_focus();
            }
        }
        if input.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            self.browse(ui.ctx(), self.query.trim().to_owned(), 1);
        }
    }
}

pub fn status<T>(ui: &mut Ui, result: &Load<T>) -> bool {
    match result {
        Load::Waiting(_) => {
            ui.add_space(38.);
            ui.vertical_centered(|ui| {
                if motion(ui) {
                    ui.spinner();
                }
                ui.label(tr(ui, "Chargement…", "Loading…"));
            });
            false
        }
        Load::Failed(message) => {
            ui.add_space(18.);
            ui.colored_label(colors(ui).accent, message);
            ui.button(tr(ui, "Réessayer", "Retry")).clicked()
        }
        Load::Ready(_) => false,
    }
}

pub(super) fn caption(ui: &Ui, rect: Rect, label: &str, font: FontId, color: Color32, rows: usize) {
    let mut job = text::LayoutJob::simple(label.to_owned(), font, color, rect.width());
    job.wrap.max_rows = rows;
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(rect.min, galley, color);
}

fn arrow(ui: &Ui, center: Pos2, dir: f32, id: Id) -> bool {
    let resp = hit(ui, Rect::from_center_size(center, Vec2::splat(35.)), id);
    let t = hover(ui, &resp);
    let p = ui.painter();
    p.circle_filled(
        center,
        16. + t,
        if t > 0. {
            colors(ui).pop
        } else {
            colors(ui).surface
        },
    );
    let c = center + vec2(dir * t, 0.);
    p.add(Shape::line(
        vec![
            c + vec2(-2. * dir, -5.),
            c + vec2(3. * dir, 0.),
            c + vec2(-2. * dir, 5.),
        ],
        Stroke::new(
            2.,
            if t > 0. {
                Color32::BLACK
            } else {
                colors(ui).ink
            },
        ),
    ));
    resp.clicked()
}

fn spotlight(ui: &mut Ui, art: &mut Artwork, items: &[Title]) -> Option<Title> {
    if items.is_empty() {
        return None;
    }
    let width = ui.available_width();
    let height = (width * 0.305).clamp(240., 355.);
    let (r, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    if !ui.is_rect_visible(r) {
        return None;
    }
    let id = ui.id().with("cover");
    let mut index = ui
        .data(|d| d.get_temp::<usize>(id).unwrap_or_default())
        .min(items.len() - 1);
    let item = &items[index];
    let t = intro(ui, id.with("intro"), index);
    let pad = (width * 0.038).clamp(20., 44.);
    let p = ui.painter();
    let button = Rect::from_min_size(
        r.left_bottom() + vec2(pad, -pad * 0.8 - 41.),
        vec2(148., 41.),
    );
    let resp = hit(
        ui,
        Rect::from_min_max(r.min, r.max - vec2(0., 68.)),
        id.with("poster"),
    );
    let cta = hit(ui, button, id.with("open"));
    let h = hover(ui, &cta).max(hover(ui, &resp));
    let blue = colors(ui).banner;
    p.rect_filled(r, 22, blue);
    let mut photo = r;
    photo.min.x += width * 0.36;
    art.show(ui, item.image.as_ref(), photo, 22);
    let cut = r.left() + width * 0.475 + (1. - t) * width * 0.435 + 4. * h;
    let top = pos2(cut + width * 0.052, r.top());
    let bottom = pos2(cut - width * 0.06, r.bottom());
    let a = r.left() + width * 0.33;
    p.add(Shape::convex_polygon(
        vec![pos2(a, r.top()), top, bottom, pos2(a, r.bottom())],
        blue,
        Stroke::NONE,
    ));
    let stripe = |start: f32, end: f32, offset: f32, w: f32, col: Color32| {
        let v = bottom - top;
        let x = top + v * start + vec2(offset, 0.);
        let y = top + v * end + vec2(offset, 0.);
        p.add(Shape::convex_polygon(
            vec![x, x + vec2(w, 0.), y + vec2(w, 0.), y],
            col,
            Stroke::NONE,
        ));
    };
    stripe(0., 1., -1., 4., WHITE);
    stripe(0., 0.35 * t, 8., 6., colors(ui).pop);
    stripe(1. - 0.29 * t, 1., -14., 6., colors(ui).pop);
    stripe(0., 0.58, -24., 2., Color32::from_white_alpha(48));
    for row in 0..5 {
        for col in 0..7 {
            let at = top
                + vec2(
                    -53. - col as f32 * 11. - row as f32 * 3.5,
                    14. + row as f32 * 11.,
                );
            p.circle_filled(at, 1.9 - row as f32 * 0.24, Color32::from_white_alpha(68));
        }
    }
    let flash = top + (bottom - top) * (0.60 + 0.07 * (1. - t));
    star(p, flash, 23. + h * 5., colors(ui).pop);
    star(p, flash + vec2(19., -23.), 8., WHITE);
    let x = r.left() + pad + 40. * (1. - t);
    let tag = pos2(x, r.top() + pad * 0.85);
    p.line_segment(
        [tag + vec2(0., 6.), tag + vec2(24. * t, 6.)],
        Stroke::new(3., colors(ui).pop),
    );
    p.text(
        tag + vec2(34., 6.),
        Align2::LEFT_CENTER,
        tr(ui, "À  L’AFFICHE", "SPOTLIGHT"),
        bold(13.),
        colors(ui).pop,
    );
    let available = (width * 0.415 - pad).max(150.);
    let name = item.name.to_uppercase();
    let size = (height * 0.216)
        .min(available * 1.83 / name.chars().count().max(1) as f32 * 2.)
        .clamp(29., 74.);
    let mut job = text::LayoutJob::simple(name, display(size), WHITE, available);
    job.wrap.max_rows = 2;
    let title = p.layout_job(job);
    let title_y = (tag.y + 24. + button.top() - 32. - title.size().y) * 0.5;
    p.galley(pos2(x, title_y), title.clone(), WHITE);
    let genres = item
        .genres
        .iter()
        .take(3)
        .cloned()
        .collect::<Vec<_>>()
        .join("   /   ");
    caption(
        ui,
        Rect::from_min_size(pos2(x, title_y + title.size().y + 1.), vec2(available, 20.)),
        &genres,
        bold(14.),
        WHITE,
        1,
    );
    let btn = button.translate(vec2(0., -2. * h));
    p.rect_filled(btn, 12, colors(ui).pop);
    p.text(
        btn.left_center() + vec2(17., 0.),
        Align2::LEFT_CENTER,
        tr(ui, "Voir la fiche", "View details"),
        bold(16.),
        Color32::from_rgb(27, 29, 55),
    );
    let tip = btn.right_center() - vec2(21. - h * 3., 0.);
    p.line_segment(
        [tip - vec2(14., 0.), tip],
        Stroke::new(2., Color32::from_rgb(27, 29, 55)),
    );
    p.add(Shape::line(
        vec![tip + vec2(-5., -5.), tip, tip + vec2(-5., 5.)],
        Stroke::new(2., Color32::from_rgb(27, 29, 55)),
    ));
    if items.len() > 1 {
        let c = r.right_bottom() - vec2(38., 36.);
        let n = items.len();
        if arrow(ui, c - vec2(40., 0.), -1., id.with("prev")) {
            index = (index + n - 1) % n;
        }
        if arrow(ui, c, 1., id.with("next")) {
            index = (index + 1) % n;
        }
        let n_visible = n.min(8);
        let start = (index / n_visible) * n_visible;
        for i in start..(start + n_visible).min(n) {
            let point = pos2(r.center().x + (i - start) as f32 * 19., c.y);
            let area = Rect::from_center_size(point, vec2(18., 24.));
            if hit(ui, area, id.with(i)).clicked() {
                index = i;
            }
            p.circle_filled(point, 5., Color32::from_black_alpha(95));
            p.circle_filled(
                point,
                if i == index { 4.7 } else { 3. },
                if i == index { colors(ui).pop } else { WHITE },
            );
        }
        ui.data_mut(|d| d.insert_temp(id, index));
    }
    (resp.clicked() || cta.clicked()).then(|| item.clone())
}

fn tile(ui: &Ui, art: &mut Artwork, item: &Title, r: Rect, id: Id, release: bool) -> bool {
    if !ui.is_rect_visible(r) {
        return false;
    }
    let resp = hit(ui, r, id).on_hover_text(&item.name);
    let h = hover(ui, &resp);
    let cover = Rect::from_min_size(r.min - vec2(0., 4. * h), vec2(r.width(), r.height() - 52.));
    art.show(ui, item.image.as_ref(), cover, 13);
    let p = ui.painter();
    if h > 0. {
        p.rect_stroke(
            cover.expand(2.),
            15,
            Stroke::new(2., colors(ui).accent.gamma_multiply(h)),
            StrokeKind::Outside,
        );
        let center = cover.right_bottom() - vec2(24., 20. + h * 4.);
        p.circle_filled(center, 15. * h, colors(ui).pop);
        if h > 0.55 {
            p.text(
                center,
                Align2::CENTER_CENTER,
                "↗",
                bold(17.),
                Color32::BLACK,
            );
        }
    }
    let text = Rect::from_min_size(
        cover.left_bottom() + vec2(1., 8.),
        vec2(r.width() - 2., 21.),
    );
    caption(
        ui,
        text,
        &item.name,
        bold(16.),
        if h > 0.4 {
            colors(ui).accent
        } else {
            colors(ui).ink
        },
        1,
    );
    let info = if release && item.release.is_some() {
        item.release.clone().unwrap_or_default()
    } else if !item.languages.is_empty() {
        item.languages.join("   /   ")
    } else {
        item.formats.join("   ·   ")
    };
    caption(
        ui,
        text.translate(vec2(0., 22.)),
        &info,
        bold(13.),
        if release && item.release.is_some() {
            colors(ui).accent
        } else {
            colors(ui).muted
        },
        1,
    );
    resp.clicked()
}

fn columns(width: f32) -> usize {
    ((width / 192.).floor() as usize).clamp(2, 8)
}

fn row(
    ui: &mut Ui,
    art: &mut Artwork,
    heading: &str,
    items: &[Title],
    release: bool,
) -> Option<Title> {
    if items.is_empty() {
        return None;
    }
    let id = ui.id().with(heading);
    let width = ui.available_width();
    let cols = columns(width);
    let w = (width - 16. * (cols - 1) as f32) / cols as f32;
    let pages = items.len().div_ceil(cols);
    let mut page = ui
        .data(|d| d.get_temp::<usize>(id).unwrap_or_default())
        .min(pages - 1);
    let (header, _) = ui.allocate_exact_size(vec2(width, 37.), Sense::hover());
    ui.painter().text(
        header.left_center(),
        Align2::LEFT_CENTER,
        heading,
        bold(22.),
        colors(ui).ink,
    );
    if pages > 1 {
        let c = header.right_center() - vec2(18., 0.);
        if arrow(ui, c, 1., id.with("next")) {
            page = (page + 1) % pages;
        }
        if arrow(ui, c - vec2(39., 0.), -1., id.with("prev")) {
            page = (page + pages - 1) % pages;
        }
    }
    ui.add_space(8.);
    let (line, _) = ui.allocate_exact_size(vec2(width, w * 0.575 + 52.), Sense::hover());
    if ui.rect_contains_pointer(line) {
        let dx = ui.input(|i| i.smooth_scroll_delta.x);
        let key = id.with("swipe");
        let sum = ui.data(|d| d.get_temp::<f32>(key).unwrap_or_default()) + dx;
        if sum <= -95. {
            page = (page + 1).min(pages - 1);
        }
        if sum >= 95. {
            page = page.saturating_sub(1);
        }
        ui.data_mut(|d| {
            d.insert_temp(
                key,
                if dx == 0. || sum.abs() >= 95. {
                    0.
                } else {
                    sum
                },
            )
        });
    }
    ui.data_mut(|d| d.insert_temp(id, page));
    if ui.is_rect_visible(line) {
        let start = (page * cols).min(items.len().saturating_sub(cols));
        let phase = intro(ui, id.with("page"), page);
        for (col, item) in items.iter().skip(start).take(cols).enumerate() {
            let lift = (1. - phase) * (6. + col as f32 * 4.);
            let r = Rect::from_min_size(
                line.min + vec2(col as f32 * (w + 16.), lift),
                vec2(w, line.height()),
            );
            if tile(ui, art, item, r, id.with(start + col), release) {
                return Some(item.clone());
            }
        }
    }
    ui.add_space(20.);
    None
}

fn classics(ui: &mut Ui, art: &mut Artwork, items: &[Title]) -> Option<Title> {
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 37.), Sense::hover());
    ui.painter().text(
        r.left_center(),
        Align2::LEFT_CENTER,
        tr(ui, "Classiques", "Classics"),
        bold(22.),
        colors(ui).ink,
    );
    ui.add_space(8.);
    let (body, _) = ui.allocate_exact_size(vec2(w, 232.), Sense::hover());
    ui.painter().rect_filled(body, 16, colors(ui).surface);
    for (i, item) in items.iter().take(3).enumerate() {
        let center = body.left_top() + vec2(12., 42. + i as f32 * 74.);
        let r = Rect::from_center_size(center + vec2((w - 24.) / 2., 0.), vec2(w - 24., 68.));
        let resp = hit(ui, r, ui.id().with(("classic", i)));
        let h = hover(ui, &resp);
        let c = r.left_center() + vec2(2. + h * 3., 0.);
        ui.painter().text(
            c,
            Align2::LEFT_CENTER,
            format!("{:02}", i + 1),
            display(27.),
            colors(ui).accent,
        );
        let thumb = Rect::from_min_size(c + vec2(34., -25.), vec2(63., 50.));
        art.show(ui, item.image.as_ref(), thumb, 9);
        let label = Rect::from_min_max(c + vec2(108., -19.), r.right_bottom());
        caption(
            ui,
            label,
            &item.name,
            bold(15.),
            if h > 0. {
                colors(ui).accent
            } else {
                colors(ui).ink
            },
            1,
        );
        let meta = if item.languages.is_empty() {
            item.formats.join(" · ")
        } else {
            item.languages.join(" / ")
        };
        caption(
            ui,
            label.translate(vec2(0., 21.)),
            &meta,
            bold(12.),
            colors(ui).muted,
            1,
        );
        if resp.clicked() {
            return Some(item.clone());
        }
    }
    None
}

pub fn discover(
    ui: &mut Ui,
    art: &mut Artwork,
    home: &Home,
    watchlist: Option<&Watchlist>,
) -> Option<Title> {
    if prefs(ui).interface != Interface::Magazine {
        return library(ui, art, home);
    }
    if let Some(item) = spotlight(ui, art, &home.featured) {
        return Some(item);
    }
    ui.add_space(23.);
    let split = ui.available_width() >= 885. && !home.classics.is_empty();
    if split {
        let w = ui.available_width();
        let sidebar = (w * 0.28).clamp(272., 350.);
        let selected = ui
            .horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 26.;
                let a = ui
                    .vertical(|ui| {
                        ui.set_width(w - sidebar - 26.);
                        row(
                            ui,
                            art,
                            tr(ui, "Derniers épisodes", "Latest episodes"),
                            &home.episodes,
                            true,
                        )
                        .or_else(|| {
                            row(
                                ui,
                                art,
                                tr(ui, "Pépites à voir", "Hidden gems"),
                                &home.gems,
                                false,
                            )
                        })
                    })
                    .inner;
                let b = ui
                    .vertical(|ui| {
                        ui.set_width(sidebar);
                        classics(ui, art, &home.classics).or_else(|| {
                            ui.add_space(14.);
                            let (r, _) = ui.allocate_exact_size(vec2(sidebar, 38.), Sense::hover());
                            let resp = hit(ui, r, ui.id().with("all-classics"));
                            ui.painter().rect_filled(
                                r,
                                11,
                                if resp.hovered() {
                                    colors(ui).selected
                                } else {
                                    colors(ui).panel
                                },
                            );
                            ui.painter().text(
                                r.center(),
                                Align2::CENTER_CENTER,
                                tr(ui, "Tous les classiques   ↓", "All classics   ↓"),
                                bold(14.),
                                colors(ui).ink,
                            );
                            if resp.clicked() {
                                ui.data_mut(|d| d.insert_temp(Id::new("go-classics"), true));
                            }
                            None
                        })
                    })
                    .inner;
                a.or(b)
            })
            .inner;
        if selected.is_some() {
            return selected;
        }
    } else if let Some(t) = row(
        ui,
        art,
        tr(ui, "Derniers épisodes", "Latest episodes"),
        &home.episodes,
        true,
    ) {
        return Some(t);
    }
    for (label, list, release) in [
        (
            tr(ui, "Ma liste", "My list"),
            watchlist.map_or(&[][..], |list| list.titles.as_slice()),
            false,
        ),
        (
            tr(ui, "Les incontournables", "All-time favourites"),
            home.classics.as_slice(),
            false,
        ),
        (
            tr(ui, "Pépites à voir", "Hidden gems"),
            if split { &[][..] } else { home.gems.as_slice() },
            false,
        ),
        (
            tr(ui, "Nouveautés", "New arrivals"),
            home.new_titles.as_slice(),
            false,
        ),
        (
            tr(ui, "Derniers scans", "Latest scans"),
            home.scans.as_slice(),
            true,
        ),
    ] {
        if std::ptr::eq(list, home.classics.as_slice())
            && ui.data_mut(|d| {
                d.remove_temp::<bool>(Id::new("go-classics"))
                    .unwrap_or_default()
            })
        {
            ui.scroll_to_cursor(Some(Align::Min));
        }
        if let Some(item) = row(ui, art, label, list, release) {
            return Some(item);
        }
    }
    None
}

pub fn grid(ui: &mut Ui, art: &mut Artwork, items: &[Title]) -> Option<Title> {
    if items.is_empty() {
        ui.label(tr(
            ui,
            "Aucun titre trouvé. Essaie une autre recherche.",
            "No results. Try a different search.",
        ));
        return None;
    }
    if prefs(ui).interface == Interface::Compact {
        return compact(ui, art, items);
    }
    if prefs(ui).interface == Interface::Mosaic {
        return mosaic(ui, art, items);
    }
    let width = ui.available_width();
    let t = intro(ui, ui.id().with("grid"), items.len());
    let cols = columns(width);
    let w = (width - 18. * (cols - 1) as f32) / cols as f32;
    for (j, row) in items.chunks(cols).enumerate() {
        let (line, _) = ui.allocate_exact_size(vec2(width, w * 0.58 + 52.), Sense::hover());
        if ui.is_rect_visible(line) {
            for (i, item) in row.iter().enumerate() {
                let r = Rect::from_min_size(
                    line.min + vec2(i as f32 * (w + 18.), (1. - t) * (8. + 3. * i as f32)),
                    vec2(w, line.height()),
                );
                if tile(ui, art, item, r, ui.id().with((j, i)), true) {
                    return Some(item.clone());
                }
            }
        }
        ui.add_space(14.);
    }
    None
}

pub enum Action {
    Toggle,
    Open(String),
}

pub fn details(
    ui: &mut Ui,
    art: &mut Artwork,
    item: &Title,
    result: &Load<Details>,
    saved: Option<bool>,
    player: &mut Player,
    client: &Client,
) -> Option<Action> {
    let mut action = None;
    let reveal = intro(
        ui,
        ui.id().with("detail"),
        Id::new(&item.slug).value() as usize,
    );
    ui.add_space(16. * (1. - reveal));
    ui.horizontal_top(|ui| {
        let w = (ui.available_width() * 0.38).min(510.);
        let (cover, _) = ui.allocate_exact_size(vec2(w, w * 0.586), Sense::hover());
        let shift = (1. - reveal) * 14.;
        let cover = cover.shrink(shift);
        let edge = cover.translate(vec2(5. * reveal, 5. * reveal));
        ui.painter().rect_filled(edge, 17, colors(ui).accent);
        art.show(ui, item.image.as_ref(), cover, 17);
        ui.add_space(15.);
        ui.vertical(|ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(&item.name).font(bold(31.)));
            if let Load::Ready(detail) = result {
                ui.colored_label(colors(ui).muted, &detail.metadata);
                ui.add_space(4.);
                ui.label(detail.genres.join("  ·  "));
                if !detail.seasons.is_empty() {
                    ui.add_space(14.);
                    player.picker(ui, client, item, &detail.seasons);
                }
            }
            ui.add_space(9.);
            player.library.editor(ui, item);
            ui.horizontal_wrapped(|ui| {
                let label = if saved == Some(true) {
                    tr(ui, "Retirer de ma liste", "Remove from my list")
                } else {
                    tr(ui, "+   Ajouter à ma liste", "+   Add to my list")
                };
                if ui
                    .add_enabled(saved.is_some(), Button::new(label))
                    .on_hover_text(if saved == Some(true) {
                        tr(ui, "Retirer de ma liste", "Remove from my list")
                    } else {
                        tr(ui, "Ajouter à ma liste", "Add to my list")
                    })
                    .clicked()
                {
                    action = Some(Action::Toggle);
                }
                if ui.button("Anime-Sama  ↗").clicked() {
                    let url = player
                        .season_url()
                        .or_else(|| item.release_url.as_ref().map(ToString::to_string))
                        .unwrap_or_else(|| item.url());
                    action = Some(Action::Open(url));
                }
            });
        });
    });
    if let Load::Ready(detail) = result {
        ui.add_space(23.);
        ui.label(RichText::new("Synopsis").font(bold(22.)));
        ui.add_space(8.);
        let text = if detail.synopsis.is_empty() {
            tr(ui, "Aucun résumé disponible.", "No synopsis available.")
        } else {
            &detail.synopsis
        };
        ui.label(
            RichText::new(text)
                .size(17.)
                .line_height(Some(26.))
                .color(colors(ui).muted),
        );
    }
    action
}

fn library(ui: &mut Ui, art: &mut Artwork, home: &Home) -> Option<Title> {
    let sections = [
        (tr(ui, "À la une", "Featured"), &home.featured),
        (
            tr(ui, "Derniers épisodes", "Latest episodes"),
            &home.episodes,
        ),
        (tr(ui, "Pépites", "Hidden gems"), &home.gems),
        (tr(ui, "Classiques", "Classics"), &home.classics),
        (tr(ui, "Nouveautés", "New arrivals"), &home.new_titles),
        ("Scans", &home.scans),
    ];
    let id = ui.id().with("category");
    let mut selected = ui.data(|d| d.get_temp::<usize>(id)).unwrap_or_default();
    if sections[selected].1.is_empty() {
        selected = sections
            .iter()
            .position(|(_, items)| !items.is_empty())
            .unwrap_or_default();
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().button_padding = vec2(12., 8.);
        for (i, (name, items)) in sections.iter().enumerate() {
            if !items.is_empty() {
                ui.selectable_value(&mut selected, i, RichText::new(*name).font(bold(14.)));
            }
        }
    });
    ui.data_mut(|d| d.insert_temp(id, selected));
    ui.add_space(16.);
    ui.push_id(selected, |ui| grid(ui, art, sections[selected].1))
        .inner
}

fn subtitle(item: &Title) -> String {
    item.release
        .clone()
        .unwrap_or_else(|| item.languages.join("   /   "))
}

fn mosaic(ui: &mut Ui, art: &mut Artwork, items: &[Title]) -> Option<Title> {
    let width = ui.available_width();
    let cols = ((width / 355.).round() as usize).max(1);
    let gap = 14.;
    let w = (width + gap) / cols as f32 - gap;
    let h = w * 0.63;
    let entrance = intro(ui, ui.id().with("mosaic"), items.len());
    ui.spacing_mut().item_spacing.y = gap;
    for (row, group) in items.chunks(cols).enumerate() {
        let (line, _) = ui.allocate_exact_size(vec2(width, h), Sense::hover());
        if !ui.is_rect_visible(line) {
            continue;
        }
        for (i, item) in group.iter().enumerate() {
            let origin = line.min + vec2(i as f32 * (w + gap), (1. - entrance) * 14.);
            let r = Rect::from_min_size(origin, vec2(w, h));
            let resp = hit(ui, r, ui.id().with((row, i))).on_hover_text(&item.name);
            if resp.clicked() {
                return Some(item.clone());
            }
            let lift = hover(ui, &resp);
            let r = r.translate(vec2(0., -3. * lift));
            art.show(ui, item.image.as_ref(), r, 12);
            let p = ui.painter();
            let mut shade = Mesh::default();
            for (height, alpha) in [(0.62, 0), (0.32, 132), (0., 244)] {
                let y = r.bottom() - height * h;
                for x in [r.left(), r.right()] {
                    shade.colored_vertex(pos2(x, y), Color32::from_black_alpha(alpha));
                }
            }
            shade
                .indices
                .extend_from_slice(&[0, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 5]);
            p.add(shade);
            let info = subtitle(item);
            let dy = if info.is_empty() { 41. } else { 63. };
            let title = Rect::from_min_size(r.left_bottom() + vec2(16., -dy), vec2(w - 32., 26.));
            caption(ui, title, &item.name, bold(20.), WHITE, 1);
            if !info.is_empty() {
                caption(
                    ui,
                    title.translate(vec2(0., 28.)),
                    &info,
                    bold(13.),
                    colors(ui).pop,
                    1,
                );
            }
            if lift > 0. {
                let at = r.right_top() + vec2(-26., 26.);
                p.circle_filled(at, 16. * lift, colors(ui).pop);
                if lift > 0.65 {
                    p.text(at, Align2::CENTER_CENTER, "↗", bold(17.), Color32::BLACK);
                }
            }
        }
    }
    None
}

fn compact(ui: &mut Ui, art: &mut Artwork, items: &[Title]) -> Option<Title> {
    let width = ui.available_width();
    let c = colors(ui);
    let wide = width >= 660.;
    ui.spacing_mut().item_spacing.y = 2.;
    for (i, item) in items.iter().enumerate() {
        let (r, _) = ui.allocate_exact_size(vec2(width, 68.), Sense::hover());
        if !ui.is_rect_visible(r) {
            continue;
        }
        let resp = hit(ui, r, ui.id().with(i)).on_hover_text(&item.name);
        if resp.clicked() {
            return Some(item.clone());
        }
        let t = hover(ui, &resp);
        let p = ui.painter();
        if t > 0. || i % 2 == 0 {
            p.rect_filled(r, 8, if t > 0. { c.selected } else { c.surface });
        }
        let center = r.left_center();
        p.text(
            center + vec2(26., 0.),
            Align2::CENTER_CENTER,
            format!("{:02}", i + 1),
            bold(13.),
            c.muted,
        );
        art.show(
            ui,
            item.image.as_ref(),
            Rect::from_center_size(center + vec2(95., 0.), vec2(92., 52.)),
            6,
        );
        let info = if wide {
            item.release.clone().unwrap_or_default()
        } else {
            subtitle(item)
        };
        let title = Rect::from_min_size(
            center + vec2(157., if info.is_empty() { -11. } else { -21. }),
            vec2(width - if wide { 370. } else { 203. }, 22.),
        );
        caption(ui, title, &item.name, bold(16.), c.ink, 1);
        if !info.is_empty() {
            caption(
                ui,
                title.translate(vec2(0., 24.)),
                &info,
                FontId::proportional(14.),
                c.muted,
                1,
            );
        }
        if wide {
            caption(
                ui,
                Rect::from_min_size(r.right_center() - vec2(195., 9.), vec2(150., 19.)),
                &item.languages.join("  /  "),
                bold(13.),
                c.accent,
                1,
            );
        }
        p.text(
            r.right_center() - vec2(28. - t * 5., 0.),
            Align2::CENTER_CENTER,
            "→",
            bold(20.),
            c.accent,
        );
    }
    None
}
