//! Desktop browsing modes. Preview diagrams and live cards share the same geometry.
use super::*;
use Interface::*;
pub(in crate::desktop) mod studio;

impl Interface {
    pub fn dock(self) -> bool {
        matches!(
            self,
            Cinema
                | Vinyl
                | Filmstrip
                | Studio(
                    Design::Carousel
                        | Design::Projection
                        | Design::Couch
                        | Design::Handheld
                        | Design::Pinball
                )
        )
    }
    pub fn horizontal(self) -> bool {
        self.dock()
            || matches!(self, Studio(d) if matches!(d.group(),1|3|4|5))
            || matches!(self, Bento | Posters | Comic | Tickets)
    }
    pub fn right_rail(self) -> bool {
        matches!(
            self,
            Split | Cascade | Studio(Design::Binder | Design::Books | Design::Agenda)
        )
    }
}

pub(crate) trait Entry {
    fn key(&self) -> String;
    fn anime(&self) -> Option<&Title> {
        None
    }
    fn manga(&self) -> Option<&anime_sama::manga::Manga> {
        None
    }
    fn genres(&self) -> &[String] {
        self.anime().map_or(&[], |t| &t.genres)
    }

    fn title(&self) -> &str;
    fn cover(&self) -> Option<&url::Url>;
    fn info(&self) -> String;
    fn extra(&self) -> String {
        String::new()
    }
}
impl Entry for Title {
    fn key(&self) -> String {
        format!("anime/{}", self.slug)
    }
    fn anime(&self) -> Option<&Title> {
        Some(self)
    }
    fn title(&self) -> &str {
        &self.name
    }
    fn cover(&self) -> Option<&url::Url> {
        self.image.as_ref()
    }
    fn info(&self) -> String {
        subtitle(self)
    }
    fn extra(&self) -> String {
        self.genres
            .iter()
            .take(3)
            .cloned()
            .collect::<Vec<_>>()
            .join("  /  ")
    }
}
impl Entry for anime_sama::manga::Manga {
    fn key(&self) -> String {
        format!("manga/{}", self.id)
    }
    fn manga(&self) -> Option<&anime_sama::manga::Manga> {
        Some(self)
    }
    fn title(&self) -> &str {
        &self.title
    }
    fn cover(&self) -> Option<&url::Url> {
        self.cover.as_ref()
    }
    fn info(&self) -> String {
        "Manga".into()
    }
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}

// Compute in local coordinates so scrolling never changes the arrangement.
fn slots(mode: Interface, width: f32, count: usize) -> Vec<Rect> {
    let mut out = Vec::with_capacity(count);
    let mut y = 0.;
    let gap = 14.;
    match mode {
        Bento | Comic => {
            while out.len() < count {
                let left = count - out.len();
                let n = left.min(if mode == Bento { 5 } else { 3 });
                let flip = (out.len() / n) % 2 == 1;
                let hero = if n == 1 {
                    width
                } else {
                    (width - gap) * if mode == Bento { 0.5 } else { 0.61 }
                };
                let h = (width * if mode == Bento { 0.32 } else { 0.41 }).clamp(290., 510.);
                let rest = width - hero - gap;
                let side = if flip { 0. } else { hero + gap };
                out.push(rect(if flip { width - hero } else { 0. }, y, hero, h));
                if n > 1 {
                    let rows = if n > 2 { 2 } else { 1 };
                    let small_h = (h + gap) / rows as f32 - gap;
                    for row in 0..rows {
                        let cols = if n == 5 || (n == 4 && row == 1) { 2 } else { 1 };
                        let w = (rest + gap) / cols as f32 - gap;
                        for col in 0..cols {
                            out.push(rect(
                                side + col as f32 * (w + gap),
                                y + row as f32 * (small_h + gap),
                                w,
                                small_h,
                            ));
                        }
                    }
                }
                y += h + gap;
            }
        }
        Cascade => {
            let cols = ((width / 270.).round() as usize).max(2);
            let mut bottoms = vec![0f32; cols];
            let w = (width + gap) / cols as f32 - gap;
            for i in 0..count {
                let col = (0..cols)
                    .min_by(|a, b| bottoms[*a].total_cmp(&bottoms[*b]))
                    .unwrap();
                let h = w * [1.22, 0.82, 1.48, 1., 0.93, 1.33, 0.76][i % 7] + 54.;
                out.push(rect(col as f32 * (w + gap), bottoms[col], w, h));
                bottoms[col] += h + gap;
            }
        }
        Gazette => {
            while out.len() < count {
                let n = (count - out.len()).min(4);
                let front = if n == 1 { width } else { (width - gap) * 0.54 };
                out.push(rect(0., y, front, 354.));
                for j in 1..n {
                    out.push(rect(
                        front + gap,
                        y + (j - 1) as f32 * (366. / (n - 1) as f32),
                        width - front - gap,
                        366. / (n - 1) as f32 - 12.,
                    ));
                }
                y += 384.;
            }
        }
        Timeline | Terminal => {
            let h = if mode == Timeline { 124. } else { 43. };
            for i in 0..count {
                out.push(rect(0., h * i as f32, width, h));
            }
        }
        Posters | Tickets | Vinyl => {
            let target = match mode {
                Posters => 194.,
                Tickets => 480.,
                _ => 310.,
            };
            let cols = ((width / target).floor() as usize).max(1);
            let w = (width + gap) / cols as f32 - gap;
            let h = match mode {
                Posters => w * 1.41 + 58.,
                Tickets => 150.,
                _ => w * 0.68 + 58.,
            };
            for i in 0..count {
                out.push(rect(
                    (i % cols) as f32 * (w + gap),
                    (i / cols) as f32 * (h + gap),
                    w,
                    h,
                ));
            }
        }
        _ => unreachable!("interactive modes have their own viewport"),
    }
    out
}

fn stage(mode: Interface, width: f32, count: usize) -> (Rect, Vec<Rect>) {
    if mode == Split {
        let w = width * 0.55;
        let h = (width * 0.44).clamp(370., 520.);
        let pitch = h / 5.;
        (
            rect(0., 0., w, h),
            (0..count)
                .map(|i| rect(w + 16., i as f32 * pitch, width - w - 16., pitch - 6.))
                .collect(),
        )
    } else {
        let h = (width * 0.39).clamp(235., 520.);
        let w = (width + 10.) / 6. - 10.;
        (
            rect(0., 0., width, h),
            (0..count)
                .map(|i| rect(i as f32 * (w + 10.), h + 14., w, w * 0.57))
                .collect(),
        )
    }
}

pub(in crate::desktop) fn preview(p: &Painter, area: Rect, mode: Interface, c: settings::Palette) {
    let p = p.with_clip_rect(area);
    let mut region = area.shrink(5.);
    if mode.horizontal() {
        let mut bar = region;
        if mode.dock() {
            bar.set_top(region.bottom() - 7.);
            region.max.y -= 11.;
        } else {
            bar.set_bottom(region.top() + 7.);
            region.min.y += 11.;
        }
        p.rect_filled(bar, 3, c.selected);
        p.rect_filled(
            Rect::from_center_size(bar.center(), vec2(bar.width() * 0.22, 4.)),
            2,
            c.accent,
        );
    } else {
        let x = if mode.right_rail() {
            region.max.x - 12.
        } else {
            region.min.x
        };
        p.rect_filled(rect(x, region.top(), 12., region.height()), 2, c.selected);
        p.circle_filled(pos2(x + 6., region.top() + 10.), 3., c.accent);
        if mode.right_rail() {
            region.max.x -= 16.;
        } else {
            region.min.x += 16.;
        }
    }
    let p = p.with_clip_rect(region);
    if let Studio(d) = mode {
        studio::preview(&p, region, d, c);
        return;
    }
    let width = 1100.;
    let boxes = match mode {
        Cinema | Split => {
            let (hero, mut tiles) = stage(mode, width, if mode == Cinema { 6 } else { 5 });
            tiles.insert(0, hero);
            tiles
        }
        Filmstrip => (0..10)
            .map(|i| rect((i % 5) as f32 * 254., (i / 5) as f32 * 230., 240., 204.))
            .collect(),
        _ => slots(mode, width, 24),
    };
    let sy = region.height()
        / match mode {
            Cinema => 540.,
            Split => 490.,
            Terminal => 360.,
            Comic => 550.,
            _ => 480.,
        };
    for (i, b) in boxes.iter().enumerate() {
        let transform = |v: Pos2| region.min + vec2(v.x * region.width() / width, v.y * sy);
        let r = Rect::from_min_max(transform(b.min), transform(b.max)).shrink(0.7);
        if r.top() >= region.bottom() {
            continue;
        }
        let color = [c.banner, c.selected, c.accent, c.panel, c.muted][i % 5];
        match mode {
            Terminal | Timeline => {
                p.circle_filled(r.left_center() + vec2(4., 0.), 2., c.accent);
                p.rect_filled(
                    rect(
                        r.left() + 11.,
                        r.center().y - 1.5,
                        r.width() * (0.39 + 0.12 * (i % 4) as f32),
                        3.,
                    ),
                    1,
                    color,
                );
                if mode == Timeline {
                    p.vline(r.left() + 4., r.y_range(), Stroke::new(1., c.accent));
                }
            }
            Vinyl => {
                p.circle_filled(
                    r.center() + vec2(r.width() * 0.17, 0.),
                    r.height() * 0.43,
                    c.ink,
                );
                p.rect_filled(
                    rect(r.left(), r.top(), r.width() * 0.62, r.height()),
                    2,
                    color,
                );
            }
            _ => {
                p.rect_filled(r, if mode == Comic { 0 } else { 2 }, color);
                if mode == Tickets {
                    p.circle_filled(r.center_top(), 3., c.bg);
                    p.circle_filled(r.center_bottom(), 3., c.bg);
                }
                if i == 0 {
                    star(&p, r.center(), (r.height() * 0.23).min(9.), c.pop);
                }
            }
        }
    }
}

fn label(ui: &Ui, r: Rect, text: &str, font: FontId, ink: Color32, rows: usize) {
    if r.width() > 4. {
        caption(ui, r, text, font, ink, rows);
    }
}

fn overlay(ui: &Ui, r: Rect, item: &impl Entry, size: f32) {
    let mut mesh = Mesh::default();
    for (y, alpha) in [
        (r.top(), 0),
        (r.bottom() - r.height().min(160.) * 0.8, 45),
        (r.bottom(), 246),
    ] {
        for x in [r.left(), r.right()] {
            mesh.colored_vertex(pos2(x, y), Color32::from_black_alpha(alpha));
        }
    }
    mesh.indices
        .extend_from_slice(&[0, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 5]);
    ui.painter().add(mesh);
    let info = item.info();
    let sub = !info.is_empty() && r.height() > 140.;
    let y = r.bottom() - size * 1.35 - if sub { 37. } else { 12. };
    let x = r.left() + 14.;
    let w = r.width() - 28.;
    label(
        ui,
        rect(x, y, w, size * 1.35),
        item.title(),
        bold(size),
        WHITE,
        1,
    );
    if sub {
        label(
            ui,
            rect(x, r.bottom() - 30., w, 21.),
            &info,
            bold(14.),
            colors(ui).pop,
            1,
        );
    }
}

fn card(
    ui: &Ui,
    art: &mut Artwork,
    item: &impl Entry,
    mode: Interface,
    i: usize,
    r: Rect,
    lift: f32,
) {
    let c = colors(ui);
    let p = ui.painter();
    let x = r.left();
    let y = r.top();
    let w = r.width();
    let h = r.height();
    let fill = c.surface.lerp_to_gamma(c.selected, lift);
    let ink = c.ink.lerp_to_gamma(c.accent, lift);
    let cover = item.cover();
    match mode {
        Bento => {
            art.show(ui, cover, r, 18);
            overlay(ui, r, item, if w > 380. { 27. } else { 16. });
        }
        Comic => {
            p.rect_filled(r, 0, c.ink);
            art.show(ui, cover, r.shrink(4.), 0);
            let strip = rect(x + 4., r.bottom() - 46., w - 8., 42.);
            p.rect_filled(strip, 0, c.surface);
            p.rect_filled(rect(x + 4., y + 4., 52., 30.), 0, c.pop);
            p.text(
                pos2(x + 30., y + 19.),
                Align2::CENTER_CENTER,
                format!("{:02}", i + 1),
                bold(16.),
                Color32::BLACK,
            );
            label(
                ui,
                strip.shrink2(vec2(10., 7.)),
                item.title(),
                bold(19.),
                ink,
                1,
            );
        }
        Vinyl => {
            let side = w * 0.68;
            let center = pos2(r.right() - side * 0.5 - 9. + lift * 8., y + side * 0.5);
            p.circle_filled(center, side * 0.49, Color32::from_rgb(25, 24, 32));
            for j in 0..10 {
                p.circle_stroke(
                    center,
                    side * (0.24 + 0.023 * j as f32),
                    Stroke::new(1., Color32::from_white_alpha(32)),
                );
            }
            p.circle_filled(center, side * 0.203, c.pop);
            p.circle_filled(center, side * 0.044, Color32::BLACK);
            p.rect_filled(rect(x + 4., y + 5., side, side), 4, c.selected);
            art.show(ui, cover, rect(x, y, side, side), 4);
            label(
                ui,
                rect(x, y + side + 12., w, 24.),
                item.title(),
                bold(18.),
                ink,
                1,
            );
            label(
                ui,
                rect(x, y + side + 36., w, 20.),
                &item.info(),
                bold(13.),
                c.muted,
                1,
            );
        }
        Tickets => {
            p.rect_filled(r, 16, fill);
            let stub = r.right() - 76.;
            let thumb = w * 0.32;
            art.show(ui, cover, rect(x + 9., y + 9., thumb, h - 18.), 10);
            for j in 0..13 {
                p.vline(
                    stub,
                    (y + 12. + j as f32 * 10.)..=(y + 17. + j as f32 * 10.),
                    Stroke::new(1., c.muted),
                );
            }
            for at in [y, r.bottom()] {
                p.circle_filled(pos2(stub, at), 9., c.bg);
            }
            p.text(
                pos2(stub + 38., y + 45.),
                Align2::CENTER_CENTER,
                format!("{:02}", i + 1),
                display(30.),
                ink,
            );
            for j in 0..17 {
                let b = if j % 3 == 0 { 2. } else { 1. };
                p.vline(
                    stub + 14. + j as f32 * 3.,
                    (y + 78.)..=(y + 116.),
                    Stroke::new(b, c.ink),
                );
            }
            let start = x + thumb + 23.;
            label(
                ui,
                rect(start, y + 26., stub - start - 10., 62.),
                item.title(),
                bold(19.),
                ink,
                2,
            );
            label(
                ui,
                rect(start, y + 100., stub - start - 10., 25.),
                &item.info(),
                bold(14.),
                c.accent,
                1,
            );
        }
        Timeline => {
            let line = x + 26.;
            p.vline(line, r.y_range(), Stroke::new(2., c.selected));
            p.circle_filled(pos2(line, y + h / 2.), 8. + lift * 3., c.accent);
            p.circle_filled(pos2(line, y + h / 2.), 3., c.bg);
            p.rect_filled(rect(x + 52., y + 6., w - 52., h - 12.), 14, fill);
            art.show(ui, cover, rect(x + 62., y + 16., 158., 92.), 10);
            label(
                ui,
                rect(x + 239., y + 20., w - 258., 22.),
                &item.info(),
                bold(15.),
                c.accent,
                1,
            );
            label(
                ui,
                rect(x + 239., y + 45., w - 258., 32.),
                item.title(),
                bold(21.),
                ink,
                1,
            );
            label(
                ui,
                rect(x + 239., y + 79., w - 258., 20.),
                &item.extra(),
                bold(14.),
                c.muted,
                1,
            );
        }
        Terminal => {
            p.rect_filled(
                r,
                0,
                if lift > 0. {
                    c.selected
                } else if i % 2 == 0 {
                    c.surface
                } else {
                    c.bg
                },
            );
            let mono = FontId::monospace(14.);
            let status = w * 0.72;
            p.text(
                r.left_center() + vec2(12., 0.),
                Align2::LEFT_CENTER,
                if lift > 0. {
                    ">>>".to_string()
                } else {
                    format!("{:03}", i + 1)
                },
                mono.clone(),
                c.accent,
            );
            label(
                ui,
                rect(x + 68., y + 12., status - 82., 20.),
                item.title(),
                mono.clone(),
                ink,
                1,
            );
            label(
                ui,
                rect(x + status, y + 12., w - status - 12., 20.),
                &item.info(),
                mono,
                c.muted,
                1,
            );
        }
        Gazette => {
            p.hline(r.x_range(), y, Stroke::new(2., c.ink));
            if h > 200. {
                art.show(ui, cover, rect(x, y + 10., w, h - 112.), 0);
                label(
                    ui,
                    rect(x, y + h - 93., w, 60.),
                    item.title(),
                    bold(23.),
                    ink,
                    2,
                );
                label(
                    ui,
                    rect(x, y + h - 26., w, 22.),
                    &item.info(),
                    bold(14.),
                    c.muted,
                    1,
                );
            } else {
                let image = w * 0.33;
                art.show(
                    ui,
                    cover,
                    rect(r.right() - image, y + 10., image, h - 16.),
                    0,
                );
                label(
                    ui,
                    rect(x, y + 11., w - image - 10., 58.),
                    item.title(),
                    bold(17.),
                    ink,
                    2,
                );
                label(
                    ui,
                    rect(x, y + 78., w - image - 10., 23.),
                    &item.info(),
                    bold(13.),
                    c.accent,
                    1,
                );
            }
        }
        Posters | Cascade => {
            let poster = mode == Posters;
            p.rect_filled(r, if poster { 5 } else { 19 }, fill);
            let art_box = rect(x, y, w, h - 58.);
            let anchor = art
                .desk
                .prefs
                .crops
                .get(&item.key())
                .copied()
                .unwrap_or(0.5);
            art.cropped(ui, cover, art_box, if poster { 5 } else { 19 }, anchor);
            if poster {
                p.rect_filled(rect(x, y, 5., h - 58.), 1, c.banner);
                p.hline(r.x_range(), r.bottom() - 1., Stroke::new(2., c.selected));
            }
            label(
                ui,
                rect(x + 10., r.bottom() - 49., w - 20., 41.),
                item.title(),
                bold(15.),
                ink,
                2,
            );
        }
        _ => unreachable!(),
    }
}

fn stage_view(
    ui: &mut Ui,
    art: &mut Artwork,
    items: &[impl Entry],
    mode: Interface,
) -> Option<usize> {
    let c = colors(ui);
    let width = ui.available_width();
    let split = mode == Split;
    let per = if split { 5 } else { 6 };
    let id = ui.id().with((mode, items[0].title(), items.len()));
    let mut current = ui
        .data(|d| d.get_temp::<usize>(id))
        .unwrap_or_default()
        .min(items.len() - 1);
    let (tools, _) = ui.allocate_exact_size(vec2(width, 40.), Sense::hover());
    let last_page = (items.len() - 1) / per;
    let mut page = current / per;
    for (direction, x) in [(-1., tools.right() - 68.), (1., tools.right() - 20.)] {
        if arrow(ui, pos2(x, tools.center().y), direction, id.with(x as i32)) {
            page = if direction < 0. {
                (page + last_page) % (last_page + 1)
            } else {
                (page + 1) % (last_page + 1)
            };
            current = page * per;
        }
    }
    let first = page * per;
    let n = per.min(items.len() - first);
    ui.painter().text(
        tools.left_center(),
        Align2::LEFT_CENTER,
        format!(
            "{:02} — {:02}   /   {:02}",
            first + 1,
            first + n,
            items.len()
        ),
        FontId::monospace(15.),
        c.muted,
    );
    let (mut hero, mut tiles) = stage(mode, width, n);
    let lock_id = id.with("lock");
    let mut locked = ui.data(|d| d.get_temp::<bool>(lock_id)).unwrap_or_default();
    if split {
        let lock = rect(tools.left() + 130., tools.top(), 150., 38.);
        if ui
            .put(
                lock,
                Button::new(if locked {
                    tr(ui, "Libérer", "Unlock")
                } else {
                    tr(ui, "Figer · Espace", "Lock · Space")
                }),
            )
            .clicked()
            || (!ui.ctx().egui_wants_keyboard_input() && ui.input(|i| i.key_pressed(Key::Space)))
        {
            locked = !locked;
            ui.data_mut(|d| d.insert_temp(lock_id, locked));
        }
        let fraction = if art.desk.prefs.split > 0. {
            art.desk.prefs.split.clamp(0.3, 0.68)
        } else {
            0.55
        };
        hero.max.x = width * fraction;
        for tile in &mut tiles {
            tile.min.x = hero.max.x + 16.;
        }
    }
    let height = tiles.last().unwrap().bottom().max(hero.bottom());
    let (area, _) = ui.allocate_exact_size(vec2(width, height + 6.), Sense::hover());
    let hero = hero.translate(area.min.to_vec2());
    if split {
        let grip = rect(hero.right() + 2., hero.top(), 12., hero.height());
        let drag = ui
            .interact(grip, id.with("divider"), Sense::drag())
            .on_hover_cursor(CursorIcon::ResizeHorizontal);
        ui.painter()
            .vline(grip.center().x, grip.y_range(), Stroke::new(2., c.muted));
        if drag.dragged()
            && let Some(p) = drag.interact_pointer_pos()
        {
            art.desk.prefs.split = ((p.x - area.left()) / width).clamp(0.3, 0.68);
        }
        if drag.drag_stopped() {
            art.desk.dirty = true;
        }
    }
    let mut chosen = None;
    let mut responses = Vec::new();
    for (index, tile) in tiles.iter().enumerate() {
        let i = first + index;
        let r = tile.translate(area.min.to_vec2());
        let resp = hit(ui, r, id.with(i));
        let hover_id = id.with(("hover", i));
        let now = ui.input(|v| v.time);
        let stable = ui.data_mut(|d| {
            if !resp.hovered() {
                d.remove::<f64>(hover_id);
                return false;
            }
            now - *d.get_temp_mut_or_insert_with(hover_id, || now) >= 0.12
        });
        if !locked && (resp.has_focus() || resp.hovered() && (split || !motion(ui) || stable)) {
            current = i;
        }
        if resp.hovered() && !locked && !split && current != i {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(100));
        }
        if resp.clicked() {
            chosen = Some(i);
        }
        responses.push((i, r));
    }
    ui.data_mut(|d| d.insert_temp(id, current));
    let entry = &items[current];
    let t = intro(ui, id.with("hero"), current);
    let hero = hero.shrink((1. - t) * 4.);
    art.show(ui, entry.cover(), hero, 16);
    overlay(ui, hero, entry, if split { 23. } else { 32. });
    if hit(ui, hero, id.with("open"))
        .on_hover_text(entry.title())
        .clicked()
    {
        chosen = Some(current);
    }
    if !split
        && let Some(title) = entry.anime()
        && art.desk.latest(&title.slug).is_some()
    {
        let button = rect(hero.left() + 12., hero.top() + 12., 132., 38.);
        if ui
            .put(button, Button::new(tr(ui, "▶ Reprendre", "▶ Resume")))
            .clicked()
        {
            art.desk.command = Some(desk::Command::Open(title.clone(), true));
            chosen = None;
        }
    }
    for (i, r) in responses {
        let item = &items[i];
        if split {
            ui.painter()
                .rect_filled(r, 10, if current == i { c.selected } else { c.surface });
            let thumb = rect(
                r.left() + 6.,
                r.top() + 6.,
                r.width() * 0.28,
                r.height() - 12.,
            );
            art.show(ui, item.cover(), thumb, 7);
            let start = thumb.right() + 12.;
            label(
                ui,
                rect(start, r.center().y - 21., r.right() - start - 8., 45.),
                item.title(),
                bold(16.),
                c.ink,
                2,
            );
        } else {
            art.show(ui, item.cover(), r, 8);
        }
        if !split && let Some(e) = item.anime().and_then(|t| art.desk.latest(&t.slug)) {
            let fraction = (e.seconds / e.duration.max(1.)).clamp(0., 1.) as f32;
            ui.painter().rect_filled(
                rect(r.left(), r.bottom() - 5., r.width() * fraction, 5.),
                2,
                c.pop,
            );
        }
        if current == i {
            ui.painter().rect_stroke(
                r.expand(2.),
                10,
                Stroke::new(2., c.accent),
                StrokeKind::Outside,
            );
        }
    }
    chosen
}

fn filmstrip(ui: &mut Ui, art: &mut Artwork, items: &[impl Entry]) -> Option<usize> {
    let c = colors(ui);
    let w = (ui.available_width() * 0.32).clamp(235., 380.);
    let mut chosen = None;
    for (row, group) in items.chunks(10).enumerate() {
        let h = w * 0.58 + 46.;
        let id = ui.id().with(("strip", row, items[0].key()));
        let mut offset = ui.data(|d| d.get_temp::<f32>(id)).unwrap_or(0.);
        let pitch = w + ui.spacing().item_spacing.x;
        ui.horizontal(|ui| {
            if ui.button("‹").clicked() {
                offset = (offset - pitch).max(0.);
            }
            if ui.button("›").clicked() {
                offset += pitch;
            }
        });
        let mut next = offset;
        Frame::NONE
            .fill(c.banner)
            .inner_margin(6)
            .corner_radius(6)
            .show(ui, |ui| {
                let scroll = ScrollArea::horizontal()
                    .horizontal_scroll_offset(offset)
                    .id_salt(("film", row))
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for (i, item) in group.iter().enumerate() {
                                let (r, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
                                let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                                if !ui.is_rect_visible(r) {
                                    continue;
                                }
                                if resp.clicked() {
                                    chosen = Some(row * 10 + i);
                                }
                                for j in 0..16 {
                                    for y in [r.top() + 2., r.bottom() - 10.] {
                                        ui.painter().rect_filled(
                                            rect(
                                                r.left() + (j as f32 + 0.2) * w / 16.,
                                                y,
                                                w / 27.,
                                                8.,
                                            ),
                                            2,
                                            c.bg,
                                        );
                                    }
                                }
                                let frame = r.shrink2(vec2(0., 18.));
                                art.show(ui, item.cover(), frame, 0);
                                overlay(ui, frame, item, 18.);
                                if resp.hovered() || resp.has_focus() {
                                    ui.painter().rect_stroke(
                                        frame,
                                        0,
                                        Stroke::new(3., c.pop),
                                        StrokeKind::Inside,
                                    );
                                }
                            }
                        });
                    });
                next = scroll.state.offset.x;
                if !ui.input(|i| i.pointer.any_down() || i.smooth_scroll_delta.length() > 0.1) {
                    let max = (scroll.content_size.x - scroll.inner_rect.width()).max(0.);
                    if next < max - 1. {
                        next = (next / pitch).round() * pitch;
                    }
                }
            });
        ui.data_mut(|d| d.insert_temp(id, next));
        ui.add_space(12.);
    }
    chosen
}

fn release_day(text: &str) -> Option<(u32, u32, u32)> {
    text.split_whitespace().find_map(|part| {
        let mut parts = part
            .trim_matches(|c: char| !c.is_ascii_digit())
            .split(['.', '/', '-']);
        let a = parts.next()?;
        let m = parts.next()?.parse::<u32>().ok()?;
        let b = parts.next()?;
        if parts.next().is_some() {
            return None;
        }
        let (year, day) = if a.len() == 4 { (a, b) } else { (b, a) };
        let y = year.parse::<u32>().ok()?;
        let d = day.parse::<u32>().ok()?;
        let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
        let max = match m {
            2 => 28 + leap as u32,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        };
        (year.len() == 4 && (1..=12).contains(&m) && (1..=max).contains(&d)).then_some((y, m, d))
    })
}

pub(in crate::desktop) fn gallery(
    ui: &mut Ui,
    art: &mut Artwork,
    items: &[impl Entry],
) -> Option<usize> {
    if items.is_empty() {
        return None;
    }
    let mode = prefs(ui).interface;
    match mode {
        Studio(d) => return studio::show(ui, art, items, d),
        Cinema | Split => return stage_view(ui, art, items, mode),
        Filmstrip => return filmstrip(ui, art, items),
        _ => {}
    }
    let width = ui.available_width();
    let id = ui.id().with((mode, items[0].key(), items.len()));
    let c = colors(ui);
    let mut order = (0..items.len()).collect::<Vec<_>>();
    let mut target = None;
    let mut chosen = None;
    let mut cursor = ui
        .data(|d| d.get_temp::<usize>(id.with("cursor")))
        .unwrap_or_default();
    if mode == Terminal {
        let mut query = ui
            .data(|d| d.get_temp::<String>(id.with("filter")))
            .unwrap_or_default();
        let mut help = ui
            .data(|d| d.get_temp::<bool>(id.with("help")))
            .unwrap_or_default();
        ui.horizontal(|ui| {
            ui.label(">");
            ui.add(
                TextEdit::singleline(&mut query)
                    .hint_text("vf + hors ligne + non vu")
                    .desired_width(width - 90.),
            );
            if ui.button("?").clicked() || ui.input(|i| i.key_pressed(Key::Questionmark)) {
                help = !help;
            }
        });
        if help {
            ui.label(tr(ui,"Filtres séparés par + · VF, VOSTFR, hors ligne, non vu, titre · ↑ ↓ déplacer · Entrée ouvrir · F favori · Échap retour","Combine with + · VF, VOSTFR, offline, unseen, title · ↑ ↓ move · Enter open · F favourite · Esc back"));
        }
        let lower = query.to_lowercase();
        order.retain(|&i| {
            let item = &items[i];
            lower.split('+').all(|segment| match segment.trim() {
                "vf" | "vostfr" => item.anime().is_some_and(|t| {
                    t.languages
                        .iter()
                        .any(|l| l.eq_ignore_ascii_case(segment.trim()))
                }),
                "hors ligne" | "offline" => item.anime().is_some_and(|t| art.desk.offline(&t.slug)),
                "non vu" | "unseen" => item
                    .anime()
                    .is_none_or(|t| art.desk.latest(&t.slug).is_none()),
                q => item.title().to_lowercase().contains(q),
            })
        });
        ui.data_mut(|d| {
            d.insert_temp(id.with("filter"), query);
            d.insert_temp(id.with("help"), help);
        });
        if order.is_empty() {
            ui.label(tr(ui, "Aucun résultat", "No results"));
            return None;
        }
    }
    if mode == Bento {
        if !art.desk.prefs.bento.is_empty() {
            if let Some(k) = items.iter().position(|t| t.key() == art.desk.prefs.bento) {
                order.swap(0, k);
            }
            if ui.button(tr(ui, "Détacher", "Unpin")).clicked() {
                art.desk.prefs.bento.clear();
                art.desk.dirty = true;
            }
        } else {
            ui.small(tr(
                ui,
                "Glissez un titre sur la première case pour l’épingler.",
                "Drag a title to the first tile to pin it.",
            ));
        }
    }
    if mode == Comic {
        if ui
            .toggle_value(
                &mut art.desk.prefs.rtl,
                tr(ui, "Lecture de droite à gauche", "Read right to left"),
            )
            .changed()
        {
            art.desk.dirty = true;
        }
    }
    if mode == Gazette {
        ui.horizontal_wrapped(|ui| {
            ui.strong(tr(ui, "Sommaire", "Contents"));
            for j in (0..items.len()).step_by(4).take(100) {
                if ui
                    .small_button((j / 4 + 1).to_string())
                    .on_hover_text(items[j].title())
                    .clicked()
                {
                    target = Some(j);
                }
            }
        });
    }
    let mut boxes = slots(mode, width, order.len());
    if mode == Comic && art.desk.prefs.rtl {
        for b in &mut boxes {
            *b = rect(width - b.right(), b.top(), b.width(), b.height());
        }
    }
    if mode == Cascade {
        let mut bottoms = std::collections::BTreeMap::new();
        for (i, b) in boxes.iter_mut().enumerate() {
            let col = b.left().round() as i32;
            let y = bottoms.entry(col).or_insert(0.);
            let ratio = items[i]
                .cover()
                .and_then(|u| art.metrics.get(u))
                .map(|m| m.0);
            let lock = id.with(("height", i, b.width() as u32));
            let above = ui.next_widget_position().y + *y < ui.clip_rect().top();
            let h = ui.data_mut(|d| {
                let height = d.get_temp_mut_or_insert_with(lock, || b.height());
                if !above && let Some(a) = ratio {
                    *height = b.width() / a.clamp(0.55, 1.8) + 58.;
                }
                *height
            });
            *b = rect(b.left(), *y, b.width(), h);
            *y += h + 14.;
        }
    }
    if mode == Timeline {
        let dates = items
            .iter()
            .map(|t| {
                t.anime()
                    .and_then(|a| a.release.as_deref())
                    .and_then(release_day)
            })
            .collect::<Vec<_>>();
        order.sort_by_key(|&i| std::cmp::Reverse(dates[i]));
        let mut y = 0.;
        let mut marks = Vec::new();
        let mut previous = None;
        for (slot, &i) in order.iter().enumerate() {
            let day = dates[i];
            if slot == 0 || day != previous {
                let label = day.map_or_else(
                    || tr(ui, "Date inconnue", "Date unknown").to_owned(),
                    |(y, m, d)| format!("{d:02}/{m:02}/{y}"),
                );
                marks.push((y, label));
                y += 36.;
                previous = day;
            }
            boxes[slot] = rect(0., y, width, 124.);
            y += 124.;
        }
        ui.horizontal_wrapped(|ui| {
            if art.desk.last_seen > 0 {
                let elapsed = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs()
                    .saturating_sub(art.desk.last_seen);
                ui.label(format!(
                    "{} · {} h {} min",
                    tr(ui, "Dernière visite", "Last visit"),
                    elapsed / 3600,
                    (elapsed % 3600) / 60
                ));
            }
            if ui
                .button(tr(ui, "Premier non vu", "First unseen"))
                .clicked()
            {
                target = order.iter().position(|&i| {
                    items[i].anime().is_none_or(|t| {
                        !art.desk.history.iter().any(|e| {
                            e.finished
                                && e.title.slug == t.slug
                                && t.release_url
                                    .as_ref()
                                    .is_none_or(|u| u.path() == e.season.path())
                                && t.release.as_ref().is_none_or(|r| {
                                    r.split_whitespace().last() == Some(e.episode.as_str())
                                })
                        })
                    })
                });
            }
        });
        let base = ui.next_widget_position();
        for (y, label) in marks {
            ui.painter().text(
                base + vec2(12., y + 6.),
                Align2::LEFT_TOP,
                label,
                bold(17.),
                c.accent,
            );
        }
    }
    cursor = cursor.min(order.len() - 1);
    let mut expanded = ui.data(|d| d.get_temp::<usize>(id.with("expanded")));
    if !ui.ctx().egui_wants_keyboard_input() && matches!(mode, Terminal | Cascade | Comic) {
        for (key, dir) in [
            (Key::ArrowRight, Vec2::X),
            (Key::ArrowLeft, -Vec2::X),
            (Key::ArrowDown, Vec2::Y),
            (Key::ArrowUp, -Vec2::Y),
        ] {
            if ui.input(|i| i.key_pressed(key)) {
                let from = boxes[cursor].center();
                if let Some((j, _)) = boxes
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| (r.center() - from).dot(dir) > 1.)
                    .min_by_key(|(_, r)| {
                        let v = r.center() - from;
                        (v.length() + v.dot(dir.rot90()).abs() * 2.) as i32
                    })
                {
                    cursor = j;
                    target = Some(j);
                }
            }
        }
        if ui.input(|i| i.key_pressed(Key::Enter)) {
            chosen = Some(order[cursor]);
        }
        if mode == Terminal
            && ui.input(|i| i.key_pressed(Key::F))
            && let Some(t) = items[order[cursor]].anime()
        {
            art.desk.command = Some(desk::Command::Toggle(t.clone()));
        }
    }
    let height = boxes.iter().map(|b| b.bottom()).fold(0., f32::max);
    let (area, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let t = intro(ui, id.with("enter"), items.len());
    for (slot, (&i, r)) in order.iter().zip(boxes).enumerate() {
        let item = &items[i];
        let r = r.translate(area.min.to_vec2());
        if target == Some(slot) {
            ui.scroll_to_rect(r, Some(Align::Center));
        }
        if !ui.is_rect_visible(r) {
            continue;
        }
        let resp = ui
            .interact(
                r,
                id.with(i),
                if mode == Bento {
                    Sense::click_and_drag()
                } else {
                    Sense::click()
                },
            )
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(item.title());
        if mode == Bento {
            resp.dnd_set_drag_payload(i);
            if slot == 0
                && let Some(source) = resp.dnd_release_payload::<usize>()
                && *source < items.len()
            {
                art.desk.prefs.bento = items[*source].key();
                art.desk.dirty = true;
            }
        }
        let pointer = resp.interact_pointer_pos().unwrap_or(r.center());
        if resp.clicked() {
            if mode == Comic
                || mode == Posters && pointer.y > r.bottom() - 58.
                || mode == Vinyl && pointer.x > r.left() + r.width() * 0.68
            {
                expanded = Some(i);
                ui.data_mut(|d| d.insert_temp(Id::new("layout-modal"), true));
            } else if mode == Tickets
                && pointer.x > r.right() - 76.
                && let Some(title) = item.anime()
            {
                art.desk.command = Some(desk::Command::Open(title.clone(), true));
            } else {
                chosen = Some(i);
            }
        }
        if resp.hovered() && ui.input(|i| i.pointer.delta() != Vec2::ZERO) {
            cursor = slot;
        }
        let lift = hover(ui, &resp);
        let rise = if matches!(mode, Terminal | Timeline | Comic) {
            0.
        } else {
            3. * lift
        };
        let r = r.translate(vec2(0., (1. - t) * 10. - rise));
        card(ui, art, item, mode, i, r, lift);
        if mode == Tickets
            && let Some(title) = item.anime()
        {
            let state = if art.desk.offline(&title.slug) {
                "SD"
            } else if let Some(e) = art.desk.latest(&title.slug) {
                if e.finished { "✓" } else { "▶" }
            } else {
                "+"
            };
            ui.painter().text(
                r.right_bottom() - vec2(38., 17.),
                Align2::CENTER_CENTER,
                state,
                bold(15.),
                c.ink,
            );
        }
        if lift > 0. || (slot == cursor && matches!(mode, Terminal | Cascade | Comic)) {
            ui.painter().rect_stroke(
                r,
                if mode == Comic { 0 } else { 10 },
                Stroke::new(2., c.accent),
                StrokeKind::Inside,
            );
        }
    }
    ui.data_mut(|d| d.insert_temp(id.with("cursor"), cursor));
    if let Some(i) = expanded.filter(|&i| i < items.len()) {
        ui.data_mut(|d| d.insert_temp(Id::new("layout-modal"), true));
        let mut opened = true;
        let item = &items[i];
        Window::new(item.title())
            .id(id.with("back"))
            .open(&mut opened)
            .collapsible(false)
            .vscroll(true)
            .default_width(width.min(680.))
            .show(ui.ctx(), |ui| {
                if mode == Posters {
                    let crop = art.desk.prefs.crops.entry(item.key()).or_insert(0.5);
                    if ui
                        .add(Slider::new(crop, 0.0..=1.).text(tr(ui, "Cadrage", "Crop")))
                        .changed()
                    {
                        art.desk.dirty = true;
                    }
                }
                let w = ui.available_width().min(620.);
                let (r, _) = ui.allocate_exact_size(vec2(w, w * 0.56), Sense::hover());
                art.show(ui, item.cover(), r, 9);
                if ui
                    .button(tr(ui, "Ouvrir la fiche", "Open details"))
                    .clicked()
                {
                    chosen = Some(i);
                }
                if mode != Comic {
                    let mut desk = std::mem::take(&mut art.desk);
                    studio::inline(ui, art, &mut desk, item);
                    art.desk = desk;
                }
            });
        if !opened
            || chosen.is_some()
            || art.desk.command.is_some()
            || ui.input(|i| i.key_pressed(Key::Escape))
        {
            expanded = None;
            ui.data_mut(|d| d.insert_temp(Id::new("layout-modal"), false));
        }
    }
    ui.data_mut(|d| {
        let key = id.with("expanded");
        if let Some(i) = expanded {
            d.insert_temp(key, i);
        } else {
            d.remove::<usize>(key);
        }
    });
    chosen
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desktop::settings::{Scheme, Settings};

    #[test]
    fn every_entry_has_a_non_overlapping_slot() {
        for mode in Interface::ALL {
            if !mode.custom() || matches!(mode, Cinema | Split | Filmstrip | Studio(_)) {
                continue;
            }
            for width in [490., 612., 960., 1400., 2520.] {
                for n in 0..=37 {
                    let cells = slots(mode, width, n);
                    assert_eq!(cells.len(), n);
                    for (i, cell) in cells.iter().enumerate() {
                        assert!(cell.width() > 0. && cell.height() > 0.);
                        assert!(cell.left() >= 0. && cell.right() <= width + 0.1);
                        for prev in &cells[..i] {
                            assert!(!cell.shrink(0.1).intersects(*prev), "{mode:?} {cell:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn render_and_click_each_gallery_without_network() {
        let items: Vec<_> = (0..17)
            .map(|i| anime_sama::manga::Manga {
                id: i.to_string(),
                title: format!(
                    "Série {i} — Une histoire beaucoup trop longue pour une seule ligne"
                ),
                cover: None,
            })
            .collect();
        let mut art = Artwork::new(Client::default());
        for mode in Interface::ALL
            .into_iter()
            .filter(|m| m.custom() && m.group() == 0)
        {
            let ctx = Context::default();
            let mut fonts = FontDefinitions::default();
            for name in ["Bold", "Logo"] {
                fonts.families.insert(
                    FontFamily::Name(name.into()),
                    fonts.families[&FontFamily::Proportional].clone(),
                );
            }
            ctx.set_fonts(fonts);
            let settings = Settings {
                interface: mode,
                scheme: Scheme::Shared(8),
                motion: false,
                ..Default::default()
            };
            settings.apply(&ctx);
            let mut pos = Pos2::ZERO;
            let mut selected = None;
            for step in 0..3 {
                let mut raw = RawInput {
                    screen_rect: Some(rect(0., 0., 960., 740.)),
                    ..Default::default()
                };
                if step > 0 {
                    raw.events.push(Event::PointerMoved(pos));
                    raw.events.push(Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed: step == 1,
                        modifiers: Modifiers::NONE,
                    });
                }
                let output = ctx.run_ui(raw, |ui| {
                    ui.set_width(940.);
                    pos = ui.next_widget_position()
                        + vec2(
                            96.,
                            match mode {
                                Terminal => 55.,
                                Timeline => 112.,
                                _ => 85.,
                            },
                        );
                    selected = gallery(ui, &mut art, &items).or(selected);
                });
                assert!(!output.shapes.is_empty(), "{mode:?} frame {step}");
            }
            if mode == Comic {
                assert!(ctx.data(|d| {
                    d.get_temp::<bool>(Id::new("layout-modal"))
                        .unwrap_or_default()
                }));
            } else {
                assert_eq!(selected, Some(0), "{mode:?}");
            }
        }
    }

    #[test]
    fn timeline_dates() {
        assert_eq!(release_day("Episode · 2024-02-29"), Some((2024, 2, 29)));
        assert_eq!(release_day("11/07/2026"), Some((2026, 7, 11)));
        assert_eq!(release_day("29/02/2025"), None);
        assert_eq!(release_day("Épisode 12"), None);
    }

    #[test]
    fn all_layouts_keep_the_selected_palette() {
        for interface in Interface::ALL {
            let settings = Settings {
                interface,
                scheme: Scheme::Shared(19),
                ..Settings::default()
            };
            let json = serde_json::to_string(&settings).unwrap();
            assert_eq!(settings, serde_json::from_str::<Settings>(&json).unwrap());
        }
    }
}
