use super::*;
use Design::*;
use desk::{Command, Desk};
use std::collections::{BTreeMap, HashSet};

#[derive(Clone, Default)]
struct State {
    index: usize,
    page: usize,
    pinned: HashSet<usize>,
    revealed: HashSet<usize>,
    picks: Vec<usize>,
    filter: String,
    path: Vec<String>,
    value: f32,
    option: bool,
    code: String,
    last: f64,
    expanded: Option<usize>,
    compare: Vec<usize>,
    cursor: usize,
    random: u64,
}

fn span(d: Design, w: f32) -> usize {
    match d {
        Carousel | Projection | Zap | Novel | Handheld | Landscape | Mini => 1,
        Spread | Lightbox => 2,
        Surprise | Showcase | Stacks | Boxes => 3,
        Booth | Compare | Vhs | Intermission => 4,
        Couch | Cartridges | Prints | Books | Wall | Jukebox | Accordion | Workshop | Bookmarks => {
            6
        }
        Stars | Orbit | Hive | Pinball | Islands | Maze => 7,
        Album | Arcade | Teletext | Swatches => {
            if w > 850. {
                12
            } else {
                8
            }
        }
        _ => 8,
    }
}
fn cells(d: Design, w: f32, n: usize, focus: usize, zoom: f32) -> Vec<Rect> {
    let gap = 12.;
    let grid = |cols: usize, h: f32| {
        let a = (w + gap) / cols as f32 - gap;
        (0..n)
            .map(|i| {
                rect(
                    (i % cols) as f32 * (a + gap),
                    (i / cols) as f32 * (h + gap),
                    a,
                    h,
                )
            })
            .collect::<Vec<_>>()
    };
    match d {
        Carousel => vec![rect(w * 0.23, 0., w * 0.54, (w * 0.42).clamp(270., 520.))],
        Projection | Novel | Zap | Landscape => grid(1, (w * 0.46).clamp(300., 620.)),
        Handheld => vec![rect(w * 0.13, 10., w * 0.74, 265.)],
        Mini => vec![rect(0., 0., w.min(450.), 158.)],
        Wall => {
            let mut b = vec![rect(0., 0., w * 0.63 - 8., 322.)];
            for i in 1..n {
                b.push(if i < 3 {
                    rect(w * 0.63, (i - 1) as f32 * 166., w * 0.37, 156.)
                } else {
                    rect((i - 3) as f32 * w / 3., 334., w / 3. - 8., 145.)
                });
            }
            b
        }
        Books | Prints => {
            let active = w * 0.46;
            let small = (w - active) / (n.max(2) - 1) as f32;
            let mut x = 0.;
            (0..n)
                .map(|i| {
                    let a = if i == focus { active } else { small };
                    let y = if d == Books { (i % 3) as f32 * 12. } else { 0. };
                    let b = rect(x, y, a - 5., 360. - y);
                    x += a;
                    b
                })
                .collect()
        }
        Stars | Orbit | Hive | Islands | Maze | Pinball => {
            let h = (w * 0.61).clamp(380., 640.);
            let mut b = vec![Rect::from_center_size(
                pos2(w * 0.5, h * 0.5),
                vec2(w * 0.29, h * 0.33),
            )];
            for i in 1..n {
                let angle = std::f32::consts::TAU * (i - 1) as f32 / 6.;
                let (x, y) = if d == Pinball {
                    (
                        if i % 2 == 1 { 0.14 } else { 0.86 },
                        0.18 + 0.32 * ((i - 1) / 2) as f32,
                    )
                } else {
                    (0.5 + 0.369 * angle.cos(), 0.5 + 0.406 * angle.sin())
                };
                b.push(Rect::from_center_size(
                    pos2(x * w, y * h),
                    vec2(w * 0.245, h * 0.263) * zoom,
                ));
            }
            b
        }
        Lightbox | Spread => grid(2, (w * 0.43).clamp(275., 550.)),
        Scroll => (0..n)
            .map(|i| rect(w * 0.12, i as f32 * 348., w * 0.76, 288.))
            .collect(),
        Booth => grid(if w < 670. { 2 } else { 4 }, 270.),
        Surprise | Stacks | Boxes => grid(3, 255.),
        Couch | Cartridges => grid(if w < 650. { 2 } else { 3 }, 178.),
        Arcade => {
            let mut b = grid(4, 132.);
            for t in &mut b {
                t.min.x *= 0.64;
                t.max.x *= 0.64;
            }
            b
        }
        Swatches | Vhs | Album | Compare => grid(
            if w < 760. { 2 } else { 4 },
            if d == Compare { 138. } else { 194. },
        ),
        Teletext | Intermission | Bookmarks | Accordion | Guide | Subway | Explorer | Timer
        | Inbox | Travel => grid(1, 74.),
        _ => grid(2, 118.),
    }
}

pub(super) fn preview(p: &Painter, r: Rect, d: Design, c: settings::Palette) {
    let n = span(d, 1100.);
    let boxes = cells(d, 1100., n, 0, 1.);
    let h = boxes.iter().map(|b| b.bottom()).fold(1., f32::max);
    for (i, b) in boxes.iter().enumerate() {
        let at = |pt: Pos2| r.min + vec2(pt.x * r.width() / 1100., pt.y * r.height() / h);
        let b = Rect::from_min_max(at(b.min), at(b.max)).shrink(0.7);
        let col = [c.banner, c.accent, c.selected, c.muted][i % 4];
        if matches!(d, Stars | Orbit | Hive | Pinball | Maze | Islands) {
            p.line_segment([r.center(), b.center()], Stroke::new(1., c.accent));
        }
        p.rect_filled(b, if d == Hive { 12 } else { 3 }, col);
        if i == 0 && b.height() > 12. {
            star(p, b.center(), (b.height() * 0.22).min(10.), c.pop);
        }
        if d == Carousel {
            for x in [r.left(), r.right() - r.width() * 0.2] {
                p.rect_filled(
                    rect(x, r.top() + 10., r.width() * 0.2, r.height() - 20.),
                    3,
                    c.selected,
                );
            }
        }
    }
    if d == Arcade {
        p.rect_filled(
            rect(
                r.left() + r.width() * 0.67,
                r.top(),
                r.width() * 0.33,
                r.height(),
            ),
            3,
            c.banner,
        );
    }
}

fn step(v: usize, delta: isize, n: usize) -> usize {
    (v as isize + delta).rem_euclid(n.max(1) as isize) as usize
}
fn pick(s: &mut State, n: usize, count: usize) {
    let mut pool = (0..n).collect::<Vec<_>>();
    for j in (1..pool.len()).rev() {
        s.random = s.random.wrapping_mul(6364136223846793005).wrapping_add(1);
        pool.swap(j, (s.random >> 24) as usize % (j + 1));
    }
    let old = s.picks.clone();
    pool.retain(|v| !s.pinned.contains(v));
    s.picks = (0..count.min(n))
        .map(|i| {
            if let Some(&v) = old.get(i)
                && s.pinned.contains(&v)
            {
                v
            } else {
                let j = pool.iter().position(|v| Some(v) != old.get(i)).unwrap_or(0);
                pool.remove(j)
            }
        })
        .collect();
    s.revealed.clear();
}

pub(super) fn show(
    ui: &mut Ui,
    art: &mut Artwork,
    items: &[impl Entry],
    d: Design,
) -> Option<usize> {
    let mut desk = std::mem::take(&mut art.desk);
    let id = ui.id().with((d, items[0].key(), items.len()));
    let mut s = ui
        .data(|v| v.get_temp::<State>(id))
        .unwrap_or_else(|| State {
            value: match d {
                Timer => 60.,
                Islands => 1.,
                _ => 0.5,
            },
            random: ui.input(|i| i.time.to_bits()),
            ..Default::default()
        });
    let selected = ui
        .push_id(id, |ui| render(ui, art, items, d, &mut desk, &mut s))
        .inner;
    ui.data_mut(|v| v.insert_temp(id, s));
    art.desk = desk;
    selected
}

fn render(
    ui: &mut Ui,
    art: &mut Artwork,
    items: &[impl Entry],
    d: Design,
    desk: &mut Desk,
    s: &mut State,
) -> Option<usize> {
    let w = ui.available_width();
    let c = colors(ui);
    let n = items.len();
    let lang = prefs(ui).language;
    let mut open = None;
    let mut indices = (0..n).collect::<Vec<_>>();
    if d == Subway && items.iter().any(|t| !t.genres().is_empty()) {
        return subway(ui, art, items, s);
    }
    if d == Compare && s.compare.is_empty() {
        ui.small(tr(
            ui,
            "Choisissez deux à quatre titres pour les comparer.",
            "Pick two to four titles to compare.",
        ));
    }
    if d == Guide {
        return schedule(ui, items);
    }
    if d == Surprise
        && ui
            .add(TextEdit::singleline(&mut s.code).hint_text(tr(
                ui,
                "Filtrer par titre",
                "Filter titles",
            )))
            .changed()
    {
        s.picks.clear();
        s.revealed.clear();
    }
    if d == Surprise && !s.code.is_empty() {
        indices.retain(|&i| {
            items[i]
                .title()
                .to_lowercase()
                .contains(&s.code.to_lowercase())
        });
    }
    if matches!(d, Binder | Kanban | Agenda | Showcase) {
        return board(ui, art, items, d, desk, s);
    }
    if matches!(d, Desktop | Dashboard | Mini | Travel | Timer | Inbox) {
        utilities(ui, art, desk, s, d);
        ui.separator();
    }
    if matches!(
        d,
        Album | Vhs | Islands | Landscape | Maze | Subway | Pinball | Surprise
    ) {
        let groups = items
            .iter()
            .flat_map(|t| t.genres())
            .collect::<std::collections::BTreeSet<_>>();
        if !groups.is_empty() {
            if d == Islands && s.filter.is_empty() {
                ui.add(Slider::new(&mut s.value, 0.65..=1.05).text("Zoom"));
                let cols = ((w / (196. * s.value)).floor() as usize).max(2);
                let pitch = w / cols as f32;
                let (sea, _) = ui.allocate_exact_size(
                    vec2(w, groups.len().div_ceil(cols) as f32 * 174.),
                    Sense::hover(),
                );
                ui.painter().rect_filled(sea, 18, c.panel);
                for (i, genre) in groups.iter().enumerate() {
                    let at = sea.min
                        + vec2(
                            pitch * (0.5 + (i % cols) as f32),
                            84. + (i / cols) as f32 * 174. + if i % 2 == 0 { 7. } else { -7. },
                        );
                    let r = Rect::from_center_size(at, vec2(pitch - 20., 128.));
                    if !ui.is_rect_visible(r) {
                        continue;
                    }
                    ui.painter().rect_filled(r.expand(6.), 64, c.accent);
                    if let Some(t) = items.iter().find(|t| t.genres().contains(genre)) {
                        art.show(ui, t.cover(), r, 62);
                    }
                    ui.painter()
                        .rect_filled(r.shrink2(vec2(8., 42.)), 22, c.banner);
                    label(
                        ui,
                        rect(r.left() + 20., at.y - 10., r.width() - 40., 22.),
                        genre,
                        bold(15.),
                        WHITE,
                        1,
                    );
                    if hit(ui, r, ui.id().with(("island", i))).clicked() {
                        s.filter = genre.to_string();
                        s.page = 0;
                    }
                }
                return None;
            }
            ui.horizontal_wrapped(|ui| {
                if d == Maze {
                    if ui.button("‹").clicked() {
                        s.path.pop();
                        s.page = 0;
                    }
                    ui.label(s.path.join("  ›  "));
                }
                if ui
                    .selectable_label(
                        s.filter.is_empty() && s.path.is_empty(),
                        tr(ui, "Tout", "All"),
                    )
                    .clicked()
                {
                    s.filter.clear();
                    s.path.clear();
                    s.page = 0;
                }
                for group in &groups {
                    if d == Maze
                        && (s.path.contains(group)
                            || !items.iter().any(|t| {
                                t.genres().contains(group)
                                    && s.path.iter().all(|g| t.genres().contains(g))
                            }))
                    {
                        continue;
                    }
                    if ui
                        .selectable_label(s.filter == group.as_str(), group.as_str())
                        .clicked()
                    {
                        if d == Maze {
                            s.path.push((*group).clone());
                        } else {
                            s.filter = (*group).clone();
                        }
                        s.page = 0;
                    }
                }
            });
            if matches!(d, Pinball | Landscape) && !ui.ctx().egui_wants_keyboard_input() {
                let delta = ui.input(|i| {
                    i.key_pressed(Key::ArrowRight) as isize - i.key_pressed(Key::ArrowLeft) as isize
                });
                if delta != 0 {
                    let j = groups
                        .iter()
                        .position(|g| g.as_str() == s.filter)
                        .unwrap_or(0);
                    s.filter = groups
                        .iter()
                        .nth(step(j, delta, groups.len()))
                        .unwrap()
                        .to_string();
                    s.page = 0;
                }
            }
            indices.retain(|&i| {
                (s.filter.is_empty() || items[i].genres().contains(&s.filter))
                    && s.path.iter().all(|g| items[i].genres().contains(g))
            });
        }
    }
    if d == Swatches {
        ui.add(Slider::new(&mut s.value, 0.0..=359.).text(tr(ui, "Teinte", "Hue")));
        let hue = |i: usize| {
            items[i]
                .cover()
                .and_then(|u| art.metrics.get(u))
                .map_or(500., |v| {
                    let diff = (v.1 - s.value).abs();
                    diff.min(360. - diff)
                })
        };
        indices.sort_by(|a, b| hue(*a).total_cmp(&hue(*b)));
    }
    if d == Islands {
        ui.add(Slider::new(&mut s.value, 0.65..=1.05).text("Zoom"));
    }
    if d == Timer {
        let mut seconds = (s.value * 60.) as u32;
        indices.retain(|&i| {
            let sec = items[i].anime().map_or(0, |t| desk.seconds(t));
            if sec > 0 && sec <= seconds {
                seconds -= sec;
                true
            } else {
                false
            }
        });
    }
    if d == Inbox {
        indices.retain(|&i| {
            items[i]
                .anime()
                .is_some_and(|t| desk.saved.iter().any(|x| x.slug == t.slug))
                && !desk
                    .prefs
                    .archived
                    .contains(&format!("{}:{}", items[i].key(), items[i].info()))
        });
    }
    if d == Intermission || d == Jukebox {
        queue(ui, desk, items, s, d);
    }
    if indices.is_empty() {
        ui.label(tr(
            ui,
            "Aucun titre compatible dans cette sélection.",
            "No matching titles in this selection.",
        ));
        return None;
    }
    if matches!(d, Surprise | Booth) {
        if s.picks.iter().any(|&v| v >= indices.len()) {
            s.picks.clear();
            s.pinned.clear();
        }
        if s.picks.len() != span(d, w).min(indices.len())
            || ui.button(tr(ui, "Nouveau tirage", "Shuffle")).clicked()
        {
            s.pinned.retain(|&i| i < indices.len());
            pick(s, indices.len(), span(d, w));
        }
        indices = s.picks.iter().map(|&i| indices[i]).collect();
    }
    let count = indices.len();
    let per = if d == Landscape { count } else { span(d, w) };
    let pages = count.div_ceil(per);
    s.page = s.page.min(pages - 1);
    let idle = ui.input(|i| {
        if !i.events.is_empty() {
            s.last = i.time;
        }
        i.time - s.last
    });
    let fade = d == Projection && motion(ui);
    if fade && idle < 3. {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs_f64(3. - idle));
    }
    let opacity = if fade {
        ui.ctx()
            .animate_bool_with_time(ui.id().with("controls"), idle < 3., 0.25)
    } else {
        1.
    };
    let mut delta = 0;
    if !ui.ctx().egui_wants_keyboard_input() && !matches!(d, Pinball | Landscape) {
        delta = ui.input(|i| {
            i.key_pressed(Key::ArrowRight) as isize - i.key_pressed(Key::ArrowLeft) as isize
        });
    }
    ui.horizontal_wrapped(|ui| {
        ui.set_opacity(opacity);
        ui.label(RichText::new(d.label(lang)).font(bold(20.)).color(c.accent));
        if pages > 1 {
            if ui.button("‹").clicked() {
                s.page = step(s.page, -1, pages);
                s.cursor = 0;
            }
            ui.monospace(format!("{:02} / {:02}", s.page + 1, pages));
            if ui.button("›").clicked() {
                s.page = step(s.page, 1, pages);
                s.cursor = 0;
            }
        }
        if d == Novel {
            ui.toggle_value(&mut s.option, tr(ui, "Masquer le texte", "Hide text"));
        }
        if d == Teletext {
            ui.label(tr(ui, "Page", "Page"));
            ui.add(TextEdit::singleline(&mut s.code).desired_width(52.));
            if ui.button("GO").clicked()
                && let Ok(v) = s.code.parse::<usize>()
            {
                s.page = v.saturating_sub(100).min(pages - 1);
            }
        }
        if d == Lightbox {
            ui.add(Slider::new(&mut s.value, 0.0..=1.).text(tr(ui, "Séparation", "Divider")));
        }
    });
    let buttons = pad(ui);
    if buttons & 0x09 != 0 {
        delta = 1;
    }
    if buttons & 0x06 != 0 {
        delta = -1;
    }
    if delta != 0 && !matches!(d, Stars | Orbit | Wall) {
        let index = step(s.page * per + s.cursor, delta, count);
        s.page = index / per;
        s.cursor = index % per;
    }
    let start = s.page * per;
    let end = ((s.page + 1) * per).min(count);
    if matches!(d, Stars | Orbit | Wall) {
        if delta != 0 {
            let from = if (start..end).contains(&s.index) {
                s.index - start
            } else {
                0
            };
            s.index = start + step(from, delta, end - start);
            s.cursor = 0;
        }
        if (start..end).contains(&s.index) {
            indices.swap(start, s.index);
        }
    }
    let part = &indices[start..end];
    s.cursor = s.cursor.min(part.len() - 1);
    if (!ui.ctx().egui_wants_keyboard_input() && ui.input(|i| i.key_pressed(Key::Enter)))
        || pad(ui) & 0x1000 != 0
    {
        if d == Surprise && !s.revealed.contains(&part[s.cursor]) {
            s.revealed.insert(part[s.cursor]);
        } else {
            open = Some(part[s.cursor]);
        }
    }
    ui.add_space(8.);
    let focus = part[s.cursor];
    if matches!(d, Accordion | Scroll | Explorer) {
        let mut selected = None;
        if d == Scroll {
            ui.toggle_value(
                &mut s.option,
                tr(ui, "Charger les résumés visibles", "Load visible summaries"),
            );
        }

        for &i in part {
            let item = &items[i];
            let h = if d == Scroll {
                (w * 0.43).clamp(245., 495.)
            } else {
                80.
            };
            let (r, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
            if ui.is_rect_visible(r) {
                paint(
                    ui,
                    art,
                    r,
                    d,
                    item,
                    i,
                    resp.hovered() || s.expanded == Some(i),
                    false,
                    s,
                    1.,
                );
            }
            if resp.clicked() {
                s.expanded = if s.expanded == Some(i) { None } else { Some(i) };
            }
            if d == Scroll {
                ui.label(item.extra());
                if s.option
                    && ui.is_rect_visible(r)
                    && let Some(title) = item.anime()
                {
                    if desk.comparisons.len() > 40 {
                        desk.comparisons.retain(|slug, _| {
                            part.iter()
                                .any(|&v| items[v].anime().is_some_and(|t| t.slug == *slug))
                        });
                    }
                    let load = desk
                        .comparisons
                        .entry(title.slug.clone())
                        .or_insert_with(|| {
                            let slug = title.slug.clone();
                            Load::start(ui.ctx(), &art.client, move |c| c.details(&slug))
                        });
                    load.poll(ui);
                    if let Load::Ready(info) = load {
                        ui.label(info.synopsis.chars().take(240).collect::<String>());
                    } else if status(ui, load) {
                        desk.comparisons.remove(&title.slug);
                    }
                }
            }
            if s.expanded == Some(i) {
                Frame::NONE
                    .fill(c.surface)
                    .inner_margin(16)
                    .corner_radius(10)
                    .show(ui, |ui| {
                        ui.set_width(w - 32.);
                        if ui
                            .button(tr(ui, "Ouvrir la fiche", "Open details"))
                            .clicked()
                        {
                            selected = Some(i);
                        }
                        inline(ui, art, desk, item);
                    });
            }
        }
        return selected;
    }
    if d == Landscape {
        let mut opened = None;
        ScrollArea::horizontal()
            .id_salt("landscape")
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 0.;
                ui.horizontal(|ui| {
                    for &i in &indices {
                        let (r, resp) =
                            ui.allocate_exact_size(vec2(w * 0.56, 345.), Sense::click());
                        if resp.clicked() {
                            opened = Some(i);
                        }
                        if !ui.is_rect_visible(r) {
                            continue;
                        }
                        art.show(ui, items[i].cover(), r, 0);
                        overlay(ui, r, &items[i], 20.);
                        let y = r.bottom() - 88.;
                        ui.painter().hline(r.x_range(), y, Stroke::new(2., c.pop));
                        ui.painter().circle_filled(
                            pos2(r.center().x, y),
                            if resp.hovered() { 10. } else { 6. },
                            c.pop,
                        );
                    }
                });
            });
        return opened;
    }
    if d == Lightbox && part.len() > 1 {
        let (r, resp) = ui.allocate_exact_size(vec2(w, 380.), Sense::click_and_drag());
        if let Some(p) = resp.interact_pointer_pos() {
            s.value = ((p.x - r.left()) / w).clamp(0., 1.);
        }
        art.show(ui, items[part[0]].cover(), r, 8);
        let x = r.left() + w * s.value;
        let old = ui.clip_rect();
        ui.set_clip_rect(old.intersect(rect(x, r.top(), r.right() - x, r.height())));
        art.show(ui, items[part[1]].cover(), r, 8);
        ui.set_clip_rect(old);
        ui.painter().vline(x, r.y_range(), Stroke::new(3., c.pop));
        ui.columns(2, |cols| {
            for (col, &i) in cols.iter_mut().zip(part) {
                if col.button(items[i].title()).clicked() {
                    open = Some(i);
                }
            }
        });
        return open;
    }
    if d == Handheld {
        ui.horizontal_wrapped(|ui| {
            for j in s.page.saturating_sub(2)..(s.page + 4).min(count) {
                if ui
                    .selectable_label(s.page == j, format!("{:02}", j + 1))
                    .on_hover_text(items[indices[j]].title())
                    .clicked()
                {
                    s.page = j;
                }
            }
        });
    }
    if d == Cartridges {
        let (drop, cartridge) =
            ui.dnd_drop_zone::<usize, _>(Frame::NONE.fill(c.banner).inner_margin(16), |ui| {
                ui.set_width((w - 32.).max(1.));
                ui.colored_label(
                    WHITE,
                    tr(
                        ui,
                        "Insérer une cartouche ici  /  Entrée",
                        "Drop a cartridge here  /  Enter",
                    ),
                );
            });
        if let Some(i) = cartridge
            && *i < n
        {
            open = Some(*i);
        }
        let _ = drop;
    }
    if d == Album && part.len() < per {
        let blanks = cells(d, w, per, s.cursor, s.value);
        let origin = ui.next_widget_position();
        for r in &blanks[part.len()..] {
            let b = r.translate(origin.to_vec2());
            ui.painter()
                .rect_stroke(b, 12, Stroke::new(1., c.muted), StrokeKind::Inside);
            ui.painter()
                .text(b.center(), Align2::CENTER_CENTER, "+", bold(26.), c.muted);
        }
    }
    let boxes = cells(
        d,
        w,
        if d == Album { per } else { part.len() },
        s.cursor,
        s.value,
    );
    let height = boxes
        .iter()
        .map(|r| r.bottom())
        .fold(0., f32::max)
        .max(if d == Arcade { 335. } else { 0. });
    let (area, _) = ui.allocate_exact_size(vec2(w, height), Sense::hover());
    let boxes = boxes
        .into_iter()
        .map(|r| r.translate(area.min.to_vec2()))
        .collect::<Vec<_>>();
    backdrop(ui, area, &boxes, d, items, part);
    if d == Orbit
        && let Some((key, Load::Ready(info))) = &desk.info
        && *key == items[focus].key()
    {
        let size = info.seasons.len().min(12);
        for (i, season) in info.seasons.iter().take(size).enumerate() {
            let angle = std::f32::consts::TAU * i as f32 / size as f32;
            let at = area.center() + area.size() * Vec2::angled(angle) * 0.229;
            ui.painter().circle_filled(at, 14., c.pop);
            ui.painter()
                .text(at, Align2::CENTER_CENTER, i + 1, bold(13.), Color32::BLACK);
            if hit(
                ui,
                Rect::from_center_size(at, Vec2::splat(28.)),
                ui.id().with(("orbit", i)),
            )
            .on_hover_text(&season.label)
            .clicked()
            {
                let season = season.clone();
                desk.episodes = Some((
                    season.url().clone(),
                    Load::start(ui.ctx(), &art.client, move |c| c.episodes(&season)),
                ));
                s.expanded = Some(focus);
            }
        }
    }
    if d == Carousel && count > 1 {
        for sign in [-1, 1] {
            let j = step(s.page, sign, count);
            let r = rect(
                if sign < 0 {
                    area.left()
                } else {
                    area.right() - w * 0.205
                },
                area.top() + 40.,
                w * 0.205,
                height - 80.,
            );
            if motion(ui) {
                art.tilted(ui, items[indices[j]].cover(), r, sign as f32);
            } else {
                art.show(ui, items[indices[j]].cover(), r, 8);
            }
            if hit(ui, r, ui.id().with(("neighbor", sign))).clicked() {
                s.page = j;
            }
        }
    }
    if d == Arcade {
        let r = rect(area.left() + w * 0.66, area.top(), w * 0.34, height);
        art.show(ui, items[focus].cover(), r, 8);
        overlay(ui, r, &items[focus], 18.);
        if hit(ui, r, ui.id().with("arcade-focus")).clicked() {
            open = Some(focus);
        }
    }
    for (slot, (&i, &r)) in part.iter().zip(&boxes).enumerate() {
        if !ui.is_rect_visible(r) {
            continue;
        }
        let item = &items[i];
        let resp = ui
            .interact(
                r,
                ui.id().with(("entry", i)),
                if d == Cartridges {
                    Sense::click_and_drag()
                } else {
                    Sense::click()
                },
            )
            .on_hover_cursor(CursorIcon::PointingHand);
        if d == Cartridges {
            resp.dnd_set_drag_payload(i);
        }
        if !matches!(d, Stars | Orbit | Wall)
            && (resp.hovered() && ui.input(|i| i.pointer.delta() != Vec2::ZERO) || resp.has_focus())
        {
            s.cursor = slot;
        }
        let active = slot == s.cursor;
        let hidden = d == Surprise && !s.revealed.contains(&i);
        if resp.clicked() {
            if hidden {
                s.revealed.insert(i);
            } else if matches!(d, Books | Prints | Wall | Arcade | Hive | Stars | Orbit)
                && focus != i
            {
                s.cursor = slot;
            } else if matches!(
                d,
                Accordion
                    | Stacks
                    | Boxes
                    | Vhs
                    | Explorer
                    | Bookmarks
                    | Scroll
                    | Workshop
                    | Hive
                    | Orbit
            ) {
                s.expanded = if s.expanded == Some(i) { None } else { Some(i) };
            } else if matches!(d, Jukebox | Intermission) {
                if let Some(t) = item.anime() {
                    desk.queue.push(t.clone());
                } else {
                    open = Some(i);
                }
            } else if d == Booth {
                if !s.pinned.insert(i) {
                    s.pinned.remove(&i);
                }
            } else if d == Compare {
                if let Some(j) = s.compare.iter().position(|&x| x == i) {
                    s.compare.remove(j);
                } else if s.compare.len() < 4 {
                    s.compare.push(i);
                }
            } else {
                open = Some(i);
            }
        }
        if !hidden {
            resp.on_hover_text(item.title());
        }
        if d == Vhs && s.expanded == Some(i) {
            ui.painter().rect_filled(r, 10, c.banner);
            label(ui, r.shrink(10.), item.title(), bold(15.), c.pop, 2);
            if let Some((key, Load::Ready(info))) = &desk.info
                && *key == item.key()
            {
                label(
                    ui,
                    rect(
                        r.left() + 10.,
                        r.top() + 58.,
                        r.width() - 20.,
                        r.height() - 68.,
                    ),
                    &info.synopsis,
                    bold(13.),
                    WHITE,
                    7,
                );
            }
        } else {
            paint(ui, art, r, d, item, i, active, hidden, s, opacity);
        }
        if (d == Booth && s.pinned.contains(&i)) || (d == Compare && s.compare.contains(&i)) {
            ui.painter()
                .rect_stroke(r, 8, Stroke::new(5., c.accent), StrokeKind::Inside);
        }
        if d == Inbox
            && ui
                .put(
                    rect(r.right() - 100., r.top() + 16., 94., 40.),
                    Button::new(tr(ui, "Archiver", "Archive")),
                )
                .clicked()
        {
            desk.prefs
                .archived
                .insert(format!("{}:{}", item.key(), item.info()));
            desk.dirty = true;
        }
    }
    if d == Handheld {
        Frame::NONE
            .fill(c.panel)
            .corner_radius(16)
            .inner_margin(14)
            .show(ui, |ui| {
                ui.set_width(w - 28.);
                ui.horizontal_wrapped(|ui| {
                    if ui.button("◀").clicked() {
                        s.page = step(s.page, -1, pages);
                    }
                    if ui
                        .button(format!("A    {}", tr(ui, "Ouvrir", "Open")))
                        .clicked()
                    {
                        open = Some(focus);
                    }
                    if ui.button("▶").clicked() {
                        s.page = step(s.page, 1, pages);
                    }
                });
            });
    }
    if matches!(d, Stars | Orbit | Wall) && s.cursor != 0 {
        s.index = indices[start + s.cursor];
        s.cursor = 0;
        ui.ctx().request_repaint();
    }
    if d == Teletext {
        ui.colored_label(c.accent, format!("P{}    ‹  /  ›    ENTER", 100 + s.page));
    }
    if d == Compare && desk.comparisons.len() > 24 {
        desk.comparisons.retain(|slug, _| {
            s.compare
                .iter()
                .any(|&i| items[i].anime().is_some_and(|t| &t.slug == slug))
        });
    }
    if d == Compare && !s.compare.is_empty() {
        ui.columns(s.compare.len(), |cols| {
            for (col, &i) in cols.iter_mut().zip(&s.compare) {
                let t = &items[i];
                if col.button(t.title()).clicked() {
                    open = Some(i);
                }
                col.label(t.extra());
                col.label(t.info());
                if let Some(t) = t.anime() {
                    col.label(t.languages.join(" / "));
                    col.label(t.formats.join(" / "));
                    let load = desk.comparisons.entry(t.slug.clone()).or_insert_with(|| {
                        let slug = t.slug.clone();
                        Load::start(col.ctx(), &art.client, move |c| c.details(&slug))
                    });
                    load.poll(col);
                    if let Load::Ready(info) = load {
                        col.label(info.genres.join(" / "));
                        col.label(
                            info.seasons
                                .iter()
                                .map(|s| s.label.as_str())
                                .collect::<Vec<_>>()
                                .join(" · "),
                        );
                    } else if status(col, load) {
                        desk.comparisons.remove(&t.slug);
                    }
                    if desk.offline(&t.slug) {
                        col.label(tr(col, "Hors ligne", "Offline"));
                    }
                }
            }
        });
    }
    if matches!(
        d,
        Stacks
            | Boxes
            | Vhs
            | Accordion
            | Explorer
            | Bookmarks
            | Workshop
            | Hive
            | Orbit
            | Scroll
            | Novel
            | Spread
            | Booth
            | Stars
            | Pinball
            | Arcade
            | Maze
            | Landscape
            | Zap
            | Handheld
            | Album
            | Compare
    ) {
        let i = s.expanded.filter(|v| part.contains(v)).unwrap_or(focus);
        let item = &items[i];
        if d != Novel || !s.option {
            ui.horizontal_wrapped(|ui| {
                if ui.button(format!("↗  {}", item.title())).clicked() {
                    open = Some(i);
                }
                if ui.button(tr(ui, "Détails", "Details")).clicked() {
                    s.expanded = if s.expanded == Some(i) { None } else { Some(i) };
                }
                ui.label(item.extra());
            });
        }
        if d == Workshop {
            workshop(ui, art, desk, item);
        }
        if d == Novel && !s.option {
            Frame::NONE
                .fill(c.surface)
                .inner_margin(16)
                .corner_radius(10)
                .show(ui, |ui| {
                    ui.set_width(w - 32.);
                    ui.strong(item.title());
                    ui.label(item.info());
                    if let Some((key, Load::Ready(info))) = &desk.info
                        && *key == item.key()
                    {
                        ui.label(&info.synopsis);
                    }
                });
        }
        if s.expanded == Some(i) && !(d == Novel && s.option) {
            inline(ui, art, desk, item);
        }
    }
    open
}
fn backdrop(ui: &Ui, area: Rect, b: &[Rect], d: Design, items: &[impl Entry], part: &[usize]) {
    let c = colors(ui);
    let p = ui.painter().clone();
    match d {
        Stars | Orbit | Hive | Pinball | Islands | Maze => {
            p.rect_filled(area, 18, c.banner);
            for j in 0..62 {
                let x = (j * 397 % 991) as f32 / 991.;
                let y = (j * 157 % 313) as f32 / 313.;
                p.circle_filled(
                    area.min + area.size() * vec2(x, y),
                    1.3,
                    WHITE.gamma_multiply(0.35),
                );
            }
            if d == Orbit {
                for k in [0.26, 0.37] {
                    p.add(Shape::line(
                        (0..=60)
                            .map(|j| {
                                let a = j as f32 * std::f32::consts::TAU / 60.;
                                area.center() + area.size() * vec2(a.cos(), a.sin()) * k
                            })
                            .collect(),
                        Stroke::new(1.5, c.pop),
                    ));
                }
            }
            for i in 0..b.len() {
                for j in i + 1..b.len() {
                    let shared = items[part[i]]
                        .genres()
                        .iter()
                        .any(|g| items[part[j]].genres().contains(g));
                    if d == Stars && shared
                        || d == Maze && j == i + 1
                        || d == Hive && i == 0
                        || d == Pinball && j == i + 2
                    {
                        p.line_segment([b[i].center(), b[j].center()], Stroke::new(2., c.pop));
                    }
                }
            }
        }
        Books => {
            p.hline(area.x_range(), area.bottom(), Stroke::new(8., c.accent));
        }
        Spread => {
            p.vline(area.center().x, area.y_range(), Stroke::new(4., c.selected));
        }
        Handheld => {
            p.rect_filled(area, 24, c.panel);
            for x in [0.065, 0.935] {
                p.circle_filled(area.min + area.size() * vec2(x, 0.5), 22., c.accent);
            }
        }
        _ => {}
    }
}

fn paint(
    ui: &mut Ui,
    art: &mut Artwork,
    r: Rect,
    d: Design,
    t: &impl Entry,
    i: usize,
    active: bool,
    hidden: bool,
    s: &State,
    opacity: f32,
) {
    let c = colors(ui);
    let p = ui.painter().clone();
    let a = r.min;
    let w = r.width();
    let h = r.height();
    let fill = if active { c.selected } else { c.surface };
    let radius = if matches!(
        d,
        Teletext | Books | Prints | Arcade | Vhs | Spread | Guide | Subway
    ) {
        0
    } else {
        10
    };
    if hidden {
        p.rect_filled(r, 14, c.banner);
        p.rect_stroke(
            r.shrink(8.),
            10,
            Stroke::new(1.5, c.pop),
            StrokeKind::Inside,
        );
        p.text(r.center(), Align2::CENTER_CENTER, "?", display(92.), c.pop);
    } else if matches!(d, Books | Prints) && !active {
        p.rect_filled(r, 4, if i % 2 == 0 { c.banner } else { c.panel });
        let text = p.layout(
            t.title().to_string(),
            bold(16.),
            if i % 2 == 0 { WHITE } else { c.ink },
            h - 36.,
        );
        p.add(
            eframe::egui::epaint::TextShape::new(r.left_bottom() + vec2(8., -14.), text, c.ink)
                .with_angle(-std::f32::consts::FRAC_PI_2),
        );
    } else if matches!(
        d,
        Guide
            | Subway
            | Bookmarks
            | Accordion
            | Teletext
            | Inbox
            | Explorer
            | Travel
            | Timer
            | Intermission
            | Jukebox
            | Workshop
            | Agenda
            | Dashboard
            | Desktop
            | Binder
            | Kanban
            | Showcase
            | Mini
    ) {
        p.rect_filled(r, radius, fill);
        let x = if d == Teletext || d == Jukebox {
            p.text(
                a + vec2(12., h / 2.),
                Align2::LEFT_CENTER,
                format!("{:03}", i + 1),
                FontId::monospace(19.),
                c.accent,
            );
            60.
        } else if d == Subway || d == Bookmarks {
            let col = [c.accent, c.muted, c.banner][i % 3];
            p.rect_filled(rect(a.x, a.y, 12., h), 2, col);
            p.circle_filled(a + vec2(27., h / 2.), 8., col);
            42.
        } else {
            let width = (h - 14.).min(w * 0.25);
            art.show(ui, t.cover(), rect(a.x + 7., a.y + 7., width, h - 14.), 6);
            width + 18.
        };
        let room = if d == Guide {
            w / 3. - x
        } else {
            w - x - if d == Inbox { 110. } else { 10. }
        };
        label(
            ui,
            rect(a.x + x, a.y + 11., room, h - 20.),
            t.title(),
            if d == Teletext {
                FontId::monospace(17.)
            } else {
                bold(16.)
            },
            c.ink,
            1,
        );
        let detail = if d == Subway { t.extra() } else { t.info() };
        if d == Guide {
            let rel = t.anime().and_then(|t| t.release.as_deref()).unwrap_or("—");
            label(
                ui,
                rect(a.x + w / 3., a.y + 23., w / 3. - 12., 40.),
                rel,
                bold(15.),
                c.accent,
                1,
            );
            if let Some(t) = t.anime() {
                label(
                    ui,
                    rect(a.x + w * 0.67, a.y + 23., w * 0.31, 40.),
                    &t.languages.join(" / "),
                    bold(15.),
                    c.ink,
                    1,
                );
            }
        } else {
            label(
                ui,
                rect(a.x + x, a.y + 39., room, 22.),
                &detail,
                bold(13.),
                c.muted,
                1,
            );
        }
    } else {
        let r = if matches!(
            d,
            Boxes | Stacks | Vhs | Cartridges | Booth | Album | Couch | Arcade
        ) {
            p.rect_filled(r, 6, if d == Booth { WHITE } else { c.panel });
            let b = r.shrink(if d == Booth { 13. } else { 8. });
            if d == Stacks {
                p.rect_filled(b, 6, c.accent);
                p.rect_filled(b.shrink(5.), 6, c.banner);
                b.shrink(10.)
            } else if d == Boxes {
                p.circle_filled(b.center(), b.width().min(b.height()) * 0.47, c.banner);
                b.shrink2(vec2(b.width() * 0.1, 15.))
            } else if d == Cartridges || d == Vhs {
                p.rect_filled(b, 5, c.banner);
                b.shrink2(vec2(12., 18.))
            } else {
                b
            }
        } else {
            r
        };
        if d == Hive {
            let points = (0..6)
                .map(|j| {
                    let v = Vec2::angled(j as f32 * std::f32::consts::TAU / 6.);
                    r.center() + r.size() * 0.5 * v
                })
                .collect();
            p.add(Shape::convex_polygon(
                points,
                c.accent,
                Stroke::new(2., c.pop),
            ));
        }
        let b = if d == Hive {
            r.shrink2(r.size() * 0.17)
        } else {
            r
        };
        art.show(ui, t.cover(), b, if d == Islands { 48 } else { radius });
        if d == Projection {
            let mut child = ui.new_child(UiBuilder::new().max_rect(b));
            child.set_opacity(opacity);
            overlay(&child, b, t, 28.);
        } else if !(d == Novel && s.option) {
            overlay(
                ui,
                b,
                t,
                if d == Couch {
                    23.
                } else if b.width() < 220. {
                    14.
                } else if b.height() > 240. {
                    22.
                } else {
                    16.
                },
            );
        }
        if d == Swatches
            && let Some((_, hue)) = t.cover().and_then(|u| art.metrics.get(u))
        {
            p.rect_filled(
                rect(b.left(), b.top(), b.width(), 9.),
                2,
                ecolor::Hsva::new(hue / 360., 0.8, 0.9, 1.),
            );
        }
    }
    if active && d != Projection {
        p.rect_stroke(
            r,
            8,
            Stroke::new(if d == Couch { 5. } else { 2. }, c.accent),
            StrokeKind::Inside,
        );
    }
}

pub(super) fn inline(ui: &mut Ui, art: &Artwork, desk: &mut Desk, t: &impl Entry) {
    let key = t.key();
    if let Some(m) = t.manga() {
        if desk.chapters.as_ref().is_none_or(|(k, _)| k != &key) {
            let id = m.id.clone();
            desk.chapters = Some((
                key.clone(),
                Load::start(ui.ctx(), &art.client, move |_| {
                    anime_sama::manga::chapters(&id)
                }),
            ));
        }
        let (_, load) = desk.chapters.as_mut().unwrap();
        load.poll(ui);
        if let Load::Ready(list) = load {
            if list.is_empty() {
                ui.label(tr(ui, "Aucun chapitre", "No chapters"));
            }
            let last = desk.prefs.bookmarks.get(&key).copied();
            ScrollArea::vertical()
                .id_salt("chapters")
                .max_height(240.)
                .show(ui, |ui| {
                    for (i, ch) in list.iter().enumerate() {
                        if ui
                            .selectable_label(
                                last == Some(i),
                                format!(
                                    "{} · {}  {}",
                                    ch.number,
                                    ch.language,
                                    ch.title.as_deref().unwrap_or("")
                                ),
                            )
                            .clicked()
                        {
                            desk.command = Some(Command::Chapter(m.clone(), list.clone(), i));
                        }
                    }
                });
        } else if status(ui, load) {
            desk.chapters = None;
        }
        return;
    }
    let Some(t) = t.anime() else { return };
    if desk.info.as_ref().is_none_or(|(k, _)| k != &key) {
        let slug = t.slug.clone();
        desk.info = Some((
            key,
            Load::start(ui.ctx(), &art.client, move |c| c.details(&slug)),
        ));
        desk.episodes = None;
    }
    let (_, load) = desk.info.as_mut().unwrap();
    load.poll(ui);
    if let Load::Ready(info) = load {
        ui.label(&info.synopsis);
        ui.label(info.genres.join("  /  "));
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr(ui, "Ma liste +/-", "My list +/-")).clicked() {
                desk.command = Some(Command::Toggle(t.clone()));
            }
        });
        let mut load_season = None;
        let mode = prefs(ui).interface;
        if matches!(mode, Studio(Stacks | Boxes | Orbit)) {
            let c = colors(ui);
            ScrollArea::horizontal()
                .id_salt("season-discs")
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for (i, season) in info.seasons.iter().enumerate() {
                            let (r, resp) =
                                ui.allocate_exact_size(vec2(122., 136.), Sense::click());
                            let rise = hover(ui, &resp) * 9.;
                            let p = ui.painter();
                            if mode == Studio(Stacks) {
                                let tilt = ((i as f32 - (info.seasons.len() as f32 - 1.) * 0.5)
                                    * 0.11)
                                    .clamp(-0.4, 0.4);
                                let rot = emath::Rot2::from_angle(tilt);
                                let center = r.center() - vec2(0., rise);
                                let path = [
                                    vec2(-44., -43.),
                                    vec2(44., -43.),
                                    vec2(44., 43.),
                                    vec2(-44., 43.),
                                ]
                                .map(|v| center + rot * v);
                                p.add(Shape::convex_polygon(
                                    path.to_vec(),
                                    c.banner,
                                    Stroke::new(1.5, c.accent),
                                ));
                            } else {
                                p.circle_filled(r.center() - vec2(0., rise), 54., c.banner);
                                p.circle_stroke(
                                    r.center() - vec2(0., rise),
                                    48.,
                                    Stroke::new(1., c.pop),
                                );
                            }
                            p.text(
                                r.center() - vec2(0., rise),
                                Align2::CENTER_CENTER,
                                format!("{:02}", i + 1),
                                display(30.),
                                WHITE,
                            );
                            label(
                                ui,
                                rect(r.left() + 6., r.bottom() - 17., 110., 18.),
                                &season.label,
                                bold(13.),
                                c.ink,
                                1,
                            );
                            if resp.on_hover_text(&season.label).clicked() {
                                load_season = Some(season.clone());
                            }
                        }
                    });
                });
        } else {
            ui.horizontal_wrapped(|ui| {
                for season in &info.seasons {
                    if ui.button(&season.label).clicked() {
                        load_season = Some(season.clone());
                    }
                }
            });
        }
        if let Some(season) = load_season {
            desk.episodes = Some((
                season.url().clone(),
                Load::start(ui.ctx(), &art.client, move |c| c.episodes(&season)),
            ));
        }
        if let Some((url, episodes)) = &mut desk.episodes {
            episodes.poll(ui);
            let mut next = None;
            if let Load::Ready(ep) = episodes {
                ui.horizontal_wrapped(|ui| {
                    for lang in &ep.languages {
                        if ui
                            .selectable_label(lang.url() == url, &lang.label)
                            .clicked()
                        {
                            next = Some(lang.clone());
                        }
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    for label in &ep.labels {
                        if ui.button(label).clicked() {
                            let mut title = t.clone();
                            title.release_url = Some(url.clone());
                            title.release =
                                Some(format!("Épisode {}", label.trim_start_matches("Épisode ")));
                            desk.command = Some(Command::Open(title, true));
                        }
                    }
                });
            } else if status(ui, episodes) {
                next = anime_sama::Season::from_catalogue_url(url.clone()).ok();
            }
            if let Some(lang) = next {
                desk.episodes = Some((
                    lang.url().clone(),
                    Load::start(ui.ctx(), &art.client, move |c| c.episodes(&lang)),
                ));
            }
        }
    } else if status(ui, load) {
        desk.info = None;
    }
}

fn board(
    ui: &mut Ui,
    art: &mut Artwork,
    items: &[impl Entry],
    d: Design,
    desk: &mut Desk,
    s: &mut State,
) -> Option<usize> {
    let c = colors(ui);
    let w = ui.available_width();
    let mut result = None;
    let en = prefs(ui).language == settings::Language::En;
    let mut columns = match d {
        Binder => vec![tr(ui, "Sans dossier", "Unfiled")],
        Agenda => {
            if en {
                vec![
                    "Unscheduled",
                    "Mon",
                    "Tue",
                    "Wed",
                    "Thu",
                    "Fri",
                    "Sat",
                    "Sun",
                ]
            } else {
                vec![
                    "À planifier",
                    "Lun",
                    "Mar",
                    "Mer",
                    "Jeu",
                    "Ven",
                    "Sam",
                    "Dim",
                ]
            }
        }
        Showcase => vec!["I", "II", "III"],
        _ => {
            if en {
                vec!["Plan to watch", "Watching", "On hold", "Completed"]
            } else {
                vec!["À voir", "En cours", "En pause", "Terminé"]
            }
        }
    }
    .into_iter()
    .map(str::to_string)
    .collect::<Vec<_>>();
    ui.label(tr(
        ui,
        "Glissez les cartes entre les rubriques.",
        "Drag cards between sections.",
    ));
    if d == Binder {
        ui.horizontal(|ui| {
            ui.add(TextEdit::singleline(&mut s.code).hint_text(tr(ui, "Intercalaire", "Folder")));
            if ui.button("+").clicked() && !s.code.trim().is_empty() {
                desk.prefs.folders.push(std::mem::take(&mut s.code));
                desk.dirty = true;
            }
        });
        columns.extend(desk.prefs.folders.clone());
    }
    let count = columns.len();
    let key = |i: usize| {
        if d == Agenda {
            format!("Agenda/{}/{}", items[i].key(), items[i].info())
        } else {
            format!("{d:?}/{}", items[i].key())
        }
    };
    let mut groups = vec![Vec::new(); count];
    for (i, t) in items.iter().enumerate() {
        let column = if d == Kanban && t.anime().is_some() {
            desk.status
                .get(&t.anime().unwrap().slug)
                .copied()
                .unwrap_or(0)
        } else {
            desk.prefs
                .columns
                .get(&key(i))
                .copied()
                .unwrap_or(if d == Showcase { i % 3 } else { 0 })
        };
        groups[column.min(count - 1)].push(i);
    }
    let mut drop = None;
    if d == Showcase {
        for j in 0..3 {
            let k = desk.prefs.order[j].min(2);
            ui.horizontal(|ui| {
                ui.strong(&columns[k]);
                if ui.button("↑").clicked() {
                    desk.prefs.order.swap(j, (j + 2) % 3);
                    desk.dirty = true;
                }
                if ui
                    .add(Slider::new(&mut desk.prefs.heights[k], 100..=265))
                    .changed()
                {
                    desk.dirty = true;
                }
            });
            let height = desk.prefs.heights[k].max(100) as f32;
            let (_, payload) =
                ui.dnd_drop_zone::<usize, _>(Frame::NONE.fill(c.panel).inner_margin(8), |ui| {
                    ui.set_width(w - 16.);
                    ScrollArea::horizontal()
                        .id_salt(("shelf", k))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.set_min_height(height);
                                for &i in &groups[k] {
                                    let (r, resp) = ui.allocate_exact_size(
                                        vec2(height * 0.83, height),
                                        Sense::click_and_drag(),
                                    );
                                    resp.dnd_set_drag_payload(i);
                                    if resp.clicked() {
                                        result = Some(i);
                                    }
                                    if ui.is_rect_visible(r) {
                                        art.show(ui, items[i].cover(), r, 6);
                                        overlay(ui, r, &items[i], 14.);
                                    }
                                }
                            });
                        });
                });
            if let Some(i) = payload {
                drop = Some((*i, k));
            }
        }
    } else {
        let width = ((w - 10. * (count - 1) as f32) / count as f32).max(if d == Agenda {
            126.
        } else {
            184.
        });
        ScrollArea::horizontal().id_salt("boards").show(ui, |ui| {
            ui.horizontal_top(|ui| {
                for (col, name) in columns.iter().enumerate() {
                    let (_, payload) = ui.dnd_drop_zone::<usize, _>(
                        Frame::NONE.fill(c.panel).inner_margin(7).corner_radius(10),
                        |ui| {
                            ui.set_width(width - 14.);
                            ui.set_min_height(285.);
                            ui.strong(format!("{}  ·  {}", name, groups[col].len()));
                            let pitch = 96.;
                            let origin = ui.next_widget_position();
                            ui.allocate_space(vec2(width - 14., pitch * groups[col].len() as f32));
                            let start = ((ui.clip_rect().top() - origin.y) / pitch).floor().max(0.)
                                as usize;
                            let end = (((ui.clip_rect().bottom() - origin.y) / pitch)
                                .ceil()
                                .max(0.) as usize)
                                .min(groups[col].len());
                            for row in start..end {
                                let i = groups[col][row];
                                let r = Rect::from_min_size(
                                    origin + vec2(0., row as f32 * pitch),
                                    vec2(width - 14., 90.),
                                );
                                if !ui.is_rect_visible(r) {
                                    continue;
                                }
                                let resp = ui.interact(
                                    r,
                                    ui.id().with(("board", i)),
                                    Sense::click_and_drag(),
                                );
                                resp.dnd_set_drag_payload(i);
                                if resp.clicked() {
                                    result = Some(i);
                                }
                                resp.context_menu(|ui| {
                                    for (dest, label) in columns.iter().enumerate() {
                                        if ui.button(label).clicked() {
                                            drop = Some((i, dest));
                                            ui.close();
                                        }
                                    }
                                });
                                art.show(ui, items[i].cover(), r, 6);
                                overlay(ui, r, &items[i], 14.);
                                if resp.hovered() {
                                    ui.painter().rect_stroke(
                                        r,
                                        6,
                                        Stroke::new(2., c.accent),
                                        StrokeKind::Inside,
                                    );
                                }
                            }
                        },
                    );
                    if let Some(i) = payload {
                        drop = Some((*i, col));
                    }
                }
            });
        });
    }
    if let Some((i, col)) = drop
        && i < items.len()
    {
        if d == Kanban
            && let Some(t) = items[i].anime()
        {
            desk.command = Some(Command::Status(t.clone(), col));
        } else {
            desk.prefs.columns.insert(key(i), col);
            desk.dirty = true;
        }
        ui.ctx().request_repaint();
    }
    result
}

fn queue(ui: &mut Ui, desk: &mut Desk, items: &[impl Entry], s: &mut State, d: Design) {
    if d == Jukebox {
        ui.horizontal_wrapped(|ui| {
            ui.monospace(format!("{:0>3}", s.code));
            for i in 0..10 {
                if ui.button(i.to_string()).clicked() && s.code.len() < 4 {
                    s.code.push_str(&i.to_string());
                }
            }
            if ui.button("×").clicked() {
                s.code.clear();
            }
            if ui.button("+").clicked()
                && let Ok(v) = s.code.parse::<usize>()
                && v > 0
                && let Some(t) = items.get(v - 1).and_then(Entry::anime)
            {
                desk.queue.push(t.clone());
                s.code.clear();
            }
        });
    }
    let mut total = 0;
    let mut unknown = 0;
    for t in &desk.queue {
        let secs = desk.seconds(t);
        if secs == 0 {
            unknown += 1;
        } else {
            total += secs;
        }
    }
    ui.label(format!(
        "{} · {} min · {} {}",
        tr(ui, "File", "Queue"),
        total / 60,
        unknown,
        tr(ui, "durées inconnues", "unknown durations")
    ));
    ui.horizontal_wrapped(|ui| {
        let mut remove = None;
        for (i, t) in desk.queue.iter().enumerate() {
            if ui.button(&t.name).clicked() {
                desk.command = Some(Command::Open(t.clone(), true));
            }
            if ui.small_button("×").clicked() {
                remove = Some(i);
            }
        }
        if let Some(i) = remove {
            desk.queue.remove(i);
        }
    });
}

fn utilities(ui: &mut Ui, art: &mut Artwork, desk: &mut Desk, s: &mut State, d: Design) {
    if d == Timer {
        ui.add(Slider::new(&mut s.value, 5.0..=240.).text("min"));
        ui.label(tr(
            ui,
            "Sélection parmi les durées mesurées pendant la lecture.",
            "Selection based on measured running times.",
        ));
    }
    if d == Travel {
        if let Some(free) = desk.free {
            ui.label(format!(
                "{:.1} {} ",
                free as f64 / 1073741824.,
                tr(ui, "Gio libres", "GiB available")
            ));
        }
        let mut groups = BTreeMap::new();
        for (i, item) in desk.local.iter().enumerate() {
            let duration = desk
                .history
                .iter()
                .find(|e| e.season.path() == item.path && e.episode == item.episode)
                .map_or(0., |e| e.duration);
            let name = if duration <= 0. {
                tr(ui, "Durée inconnue", "Unknown duration")
            } else if duration < 1200. {
                "< 20 min"
            } else if duration < 2400. {
                "20 – 40 min"
            } else {
                "> 40 min"
            };
            groups.entry(name).or_insert_with(Vec::new).push(i);
        }
        for (group, items) in groups {
            ui.collapsing(format!("{group} · {}", items.len()), |ui| {
                for i in items {
                    let item = &desk.local[i];
                    if ui
                        .button(format!("▶  {} · {}", item.name, item.episode))
                        .clicked()
                    {
                        desk.command = Some(Command::Local(item.clone()));
                    }
                }
            });
        }
        if desk.local.is_empty() {
            ui.label(tr(ui, "Aucune vidéo locale", "No local videos"));
        }
    }
    if d == Mini {
        ui.toggle_value(
            &mut desk.mini,
            tr(
                ui,
                "Épingler les trois dernières lectures",
                "Pin last three sessions",
            ),
        );
        for e in desk.history.iter().filter(|e| !e.finished).take(3) {
            if ui
                .button(format!("▶ {} · {}", e.title.name, e.episode))
                .clicked()
            {
                desk.command = Some(Command::Open(e.title.clone(), true));
            }
        }
    }
    if matches!(d, Dashboard | Desktop) {
        let names = if d == Dashboard {
            [
                tr(ui, "Reprendre", "Resume"),
                tr(ui, "Sorties", "Releases"),
                tr(ui, "Hors ligne", "Offline"),
            ]
        } else {
            [
                tr(ui, "Favoris", "Favourites"),
                tr(ui, "Historique", "History"),
                tr(ui, "Recherche", "Search"),
            ]
        };
        if d == Dashboard {
            ui.horizontal_wrapped(|ui| {
                for (i, name) in names.iter().enumerate() {
                    if ui
                        .toggle_value(&mut desk.prefs.widgets[i], format!("− {name}"))
                        .changed()
                    {
                        desk.dirty = true;
                    }
                }
            });
        }
        for (i, name) in names.iter().enumerate() {
            let mut draw = |ui: &mut Ui| {
                if d == Desktop && i == 2 {
                    ui.text_edit_singleline(&mut s.filter);
                    if ui.button(tr(ui, "Catalogue", "Browse")).clicked() {
                        desk.command = Some(Command::Go(Section::Catalogue));
                    }
                }
                let rows = if d == Dashboard && i == 1 {
                    desk.releases.iter().collect::<Vec<_>>()
                } else if d == Desktop && i != 1 {
                    desk.saved
                        .iter()
                        .filter(|t| {
                            i == 0 || t.name.to_lowercase().contains(&s.filter.to_lowercase())
                        })
                        .collect()
                } else {
                    desk.history
                        .iter()
                        .filter(|e| d == Desktop || !e.finished)
                        .map(|e| &e.title)
                        .collect()
                };
                if d == Dashboard && i == 2 {
                    for t in &desk.local {
                        if ui.button(format!("{} · {}", t.name, t.episode)).clicked() {
                            desk.command = Some(Command::Local(t.clone()));
                        }
                    }
                } else {
                    for t in rows.into_iter().take(30) {
                        if ui.button(&t.name).clicked() {
                            desk.command = Some(Command::Open(t.clone(), d == Dashboard && i == 0));
                        }
                    }
                }
            };
            if d == Desktop {
                let key = format!("window-{i}");
                let [x, y] = desk
                    .prefs
                    .positions
                    .get(&key)
                    .copied()
                    .unwrap_or([90. + i as f32 * 255., 280. + i as f32 * 30.]);
                if let Some(w) = Window::new(*name)
                    .id(ui.id().with(i))
                    .default_pos(pos2(x, y))
                    .default_size(vec2(230., 190.))
                    .vscroll(true)
                    .show(ui.ctx(), &mut draw)
                {
                    let pos = w.response.rect.min;
                    if [x, y] != [pos.x, pos.y] {
                        desk.prefs.positions.insert(key, [pos.x, pos.y]);
                        desk.dirty = true;
                    }
                }
            } else if !desk.prefs.widgets[i] {
                ui.horizontal(|ui| {
                    ui.strong(*name);
                    if ui
                        .add(Slider::new(&mut desk.prefs.sizes[i], 80..=350))
                        .changed()
                    {
                        desk.dirty = true;
                    }
                });
                ScrollArea::vertical()
                    .id_salt(i)
                    .max_height(desk.prefs.sizes[i] as f32)
                    .show(ui, draw);
            }
        }
    }
    if d == Inbox {
        if ui
            .button(tr(
                ui,
                "Réafficher les notifications",
                "Restore notifications",
            ))
            .clicked()
        {
            desk.prefs.archived.clear();
            desk.dirty = true;
        }
    }
    let _ = art;
}

#[cfg(not(windows))]
pub(in crate::desktop) fn pad(_: &Ui) -> u16 {
    0
}

#[cfg(windows)]
pub(in crate::desktop) fn pad(ui: &Ui) -> u16 {
    #[repr(C)]
    #[derive(Default)]
    struct State {
        packet: u32,
        buttons: u16,
        left: u8,
        right: u8,
        sticks: [i16; 4],
    }
    #[link(name = "xinput9_1_0")]
    unsafe extern "system" {
        fn XInputGetState(index: u32, state: *mut State) -> u32;
    }
    if !ui.input(|i| i.focused) {
        return 0;
    }
    let id = Id::new("xinput-layout");
    let frame = ui.ctx().cumulative_frame_nr();
    let (last, held, pressed) =
        ui.data(|d| d.get_temp::<(u64, u16, u16)>(id))
            .unwrap_or((u64::MAX, 0, 0));
    if last == frame {
        return pressed;
    }
    let mut state = State::default();
    // State follows the C layout of XINPUT_STATE and is valid for this synchronous call.
    let connected = unsafe { XInputGetState(0, &mut state) } == 0;
    let mut keys = state.buttons;
    if state.left > 100 {
        keys |= 0x100;
    }
    if state.right > 100 {
        keys |= 0x200;
    }
    if state.sticks[0] < -19000 {
        keys |= 4;
    }
    if state.sticks[0] > 19000 {
        keys |= 8;
    }
    let down = keys & !held;
    ui.data_mut(|d| d.insert_temp(id, (frame, keys, down)));
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(if connected {
            32
        } else {
            1200
        }));
    down
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn booth_keeps_pinned_cards() {
        let mut s = State::default();
        pick(&mut s, 12, 4);
        let first = s.picks[0];
        s.pinned.insert(first);
        for _ in 0..40 {
            pick(&mut s, 12, 4);
            assert_eq!(s.picks[0], first);
            assert_eq!(s.picks.iter().collect::<HashSet<_>>().len(), 4);
        }
    }

    #[test]
    fn studio_screens() {
        let ctx = Context::default();
        let mut fonts = FontDefinitions::default();
        for name in ["Bold", "Logo"] {
            fonts.families.insert(
                FontFamily::Name(name.into()),
                fonts.families[&FontFamily::Proportional].clone(),
            );
        }
        ctx.set_fonts(fonts);
        let mut art = Artwork::new(Client::default());
        let titles = (0..1000)
            .map(|i| Title {
                name: format!("Titre de test {i} {}", "Très long ".repeat(9)),
                slug: i.to_string(),
                image: None,
                formats: vec![],
                genres: vec!["Sport".into(), "Action".into()],
                languages: vec!["VF".into()],
                release: None,
                release_url: None,
            })
            .collect::<Vec<_>>();
        let mut checked = 0;
        for mode in Interface::ALL {
            let Studio(d) = mode else { continue };
            checked += 1;
            for (width, count) in [(500., 1), (1080., 17), (2250., 1000)] {
                let p = Settings {
                    interface: mode,
                    motion: false,
                    ..Settings::default()
                };
                p.apply(&ctx);
                let start = std::time::Instant::now();
                let out = ctx.run_ui(
                    RawInput {
                        screen_rect: Some(rect(0., 0., width, 740.)),
                        ..Default::default()
                    },
                    |ui| {
                        preview(ui.painter(), rect(0., 0., 150., 90.), d, colors(ui));
                        assert_eq!(gallery(ui, &mut art, &titles[..0]), None);
                        gallery(ui, &mut art, &titles[..count]);
                    },
                );
                if count == 1000 {
                    println!("layout {d:?} {} us", start.elapsed().as_micros());
                }
                assert!(!out.shapes.is_empty(), "{d:?}");
            }
        }
        assert_eq!(checked, 48);
    }
}

pub(in crate::desktop) fn home_tools(ui: &mut Ui, art: &mut Artwork, d: Design) -> Option<Title> {
    let titles = match d {
        Inbox => art.desk.releases.clone(),
        Timer => art
            .desk
            .history
            .iter()
            .filter(|e| e.duration > 0. && !e.episode.starts_with("Chapitre "))
            .map(|e| {
                let mut t = e.title.clone();
                t.release = Some(format!("Épisode {}", e.episode));
                t.release_url = Some(e.current_season());
                t
            })
            .collect(),
        _ => Vec::new(),
    };
    if !titles.is_empty() {
        return show(ui, art, &titles, d).map(|i| titles[i].clone());
    }
    let mut desk = std::mem::take(&mut art.desk);
    let mut s = State {
        value: 60.,
        ..Default::default()
    };
    utilities(ui, art, &mut desk, &mut s, d);
    art.desk = desk;
    if d == Inbox {
        ui.label(tr(
            ui,
            "Aucune sortie disponible.",
            "No releases available.",
        ));
    }
    if d == Timer {
        ui.label(tr(
            ui,
            "Regardez un épisode pour mesurer sa durée.",
            "Play an episode to measure its running time.",
        ));
    }
    None
}

fn schedule(ui: &mut Ui, items: &[impl Entry]) -> Option<usize> {
    let mut selected = None;
    let c = colors(ui);
    let mut grid = BTreeMap::<String, Vec<(String, usize)>>::new();
    for (i, t) in items.iter().enumerate() {
        let release = t.anime().and_then(|t| t.release.as_deref()).unwrap_or("");
        let slot = release
            .split_whitespace()
            .find(|word| {
                let date = word.split(['/', '-', '.']).collect::<Vec<_>>();
                let time = word.split([':', 'h']).collect::<Vec<_>>();
                date.len() == 3
                    && date
                        .iter()
                        .all(|n| !n.is_empty() && n.parse::<u32>().is_ok())
                    || time.len() == 2
                        && time[0].parse::<u8>().is_ok_and(|h| h < 24)
                        && time[1].parse::<u8>().is_ok_and(|m| m < 60)
            })
            .unwrap_or(tr(ui, "Horaire inconnu", "Unknown time"))
            .to_owned();

        grid.entry(t.title().to_string())
            .or_default()
            .push((slot, i));
    }
    let page_id = ui.id().with("schedule-page");
    let pages = grid.len().div_ceil(24).max(1);
    let mut page = ui
        .data(|d| d.get_temp::<usize>(page_id))
        .unwrap_or_default()
        .min(pages - 1);
    if pages > 1 {
        ui.horizontal(|ui| {
            if ui.button("‹").clicked() {
                page = step(page, -1, pages);
            }
            ui.label(format!("{} / {}", page + 1, pages));
            if ui.button("›").clicked() {
                page = step(page, 1, pages);
            }
        });
        ui.data_mut(|d| d.insert_temp(page_id, page));
    }
    let grid = grid
        .into_iter()
        .skip(page * 24)
        .take(24)
        .collect::<Vec<_>>();
    let columns = grid
        .iter()
        .flat_map(|(_, row)| row.iter().map(|(day, _)| day.clone()))
        .collect::<std::collections::BTreeSet<_>>();

    let w = ((ui.available_width() - 204.) / columns.len().max(1) as f32).clamp(168., 360.);
    ScrollArea::horizontal().id_salt("guide").show(ui, |ui| {
        Grid::new("schedule")
            .striped(true)
            .spacing(vec2(5., 6.))
            .show(ui, |ui| {
                ui.strong(tr(ui, "Série", "Series"));
                for day in &columns {
                    ui.colored_label(c.accent, day.as_str());
                }
                ui.end_row();
                for (name, row) in grid {
                    if ui
                        .add_sized([182., 40.], Button::new(&name).truncate())
                        .on_hover_text(&name)
                        .clicked()
                    {
                        selected = Some(row[0].1);
                    }
                    for day in &columns {
                        ui.vertical(|ui| {
                            ui.set_width(w);
                            for (slot, i) in &row {
                                if slot == day {
                                    let info = items[*i].info();
                                    let text = if info.is_empty() {
                                        tr(ui, "Voir la fiche", "View details")
                                    } else {
                                        &info
                                    };
                                    if ui
                                        .add_sized(
                                            [w, 40.],
                                            Button::new(text).fill(c.selected).truncate(),
                                        )
                                        .clicked()
                                    {
                                        selected = Some(*i);
                                    }
                                }
                            }
                        });
                    }
                    ui.end_row();
                }
            });
    });
    selected
}

fn subway(ui: &mut Ui, art: &mut Artwork, items: &[impl Entry], s: &mut State) -> Option<usize> {
    let mut lines = BTreeMap::new();
    let c = colors(ui);
    let mut open = None;
    for (i, t) in items.iter().enumerate() {
        if t.genres().is_empty() {
            lines
                .entry(tr(ui, "Autres", "Other"))
                .or_insert_with(Vec::new)
                .push(i);
        }
        for g in t.genres() {
            lines.entry(g.as_str()).or_insert_with(Vec::new).push(i);
        }
    }
    if ui
        .button(tr(ui, "Toutes les lignes", "All lines"))
        .clicked()
    {
        s.filter.clear();
    }
    for (j, (genre, stops)) in lines.iter().enumerate() {
        if !s.filter.is_empty() && s.filter != *genre {
            continue;
        }
        let color = [c.accent, c.muted, c.ink][j % 3];
        ui.colored_label(
            color,
            RichText::new(format!("M{}   {}", j + 1, genre)).font(bold(18.)),
        );
        ScrollArea::horizontal()
            .id_salt(("metro", j))
            .show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    for &i in stops {
                        let frame =
                            Rect::from_min_size(ui.next_widget_position(), vec2(168., 172.));
                        if !ui.is_rect_visible(frame) {
                            ui.allocate_space(frame.size());
                            continue;
                        }
                        ui.vertical(|ui| {
                            ui.set_width(168.);
                            let (r, resp) =
                                ui.allocate_exact_size(vec2(168., 132.), Sense::click());
                            if resp.clicked() {
                                open = Some(i);
                            }
                            if ui.is_rect_visible(r) {
                                let y = r.top() + 13.;
                                ui.painter().hline(
                                    r.left()..=r.right() + 10.,
                                    y,
                                    Stroke::new(4., color),
                                );
                                ui.painter().circle(
                                    r.center_top() + vec2(0., 13.),
                                    8.,
                                    c.surface,
                                    Stroke::new(3., color),
                                );
                                let b = rect(r.left(), r.top() + 30., 168., 100.);
                                art.show(ui, items[i].cover(), b, 8);
                                overlay(ui, b, &items[i], 14.);
                            }
                            ui.horizontal_wrapped(|ui| {
                                for g in items[i].genres().iter().filter(|g| g.as_str() != *genre) {
                                    if ui.small_button(g).clicked() {
                                        s.filter = g.clone();
                                    }
                                }
                            });
                        });
                    }
                });
            });
    }
    open
}

pub(in crate::desktop) fn marks(ui: &mut Ui, art: &mut Artwork) {
    let desk = &mut art.desk;
    if desk.prefs.marked.is_empty() {
        return;
    }
    let c = colors(ui);
    let mut swap = None;
    ui.horizontal_wrapped(|ui| {
        for (i, m) in desk.prefs.marked.iter().enumerate() {
            let key = format!("manga/{}", m.id);
            let name = desk.prefs.progress.get(&key).unwrap_or(&m.title);
            let r = ui.add(
                Button::new(name)
                    .fill(if i % 2 == 0 { c.panel } else { c.selected })
                    .sense(Sense::click_and_drag()),
            );
            r.dnd_set_drag_payload(("mark".to_owned(), i));
            if let Some(payload) = r.dnd_release_payload::<(String, usize)>()
                && payload.0 == "mark"
                && payload.1 < desk.prefs.marked.len()
            {
                swap = Some((i, payload.1));
            }
            if r.clicked() {
                let id = m.id.clone();
                desk.chapters = Some((
                    key,
                    Load::start(ui.ctx(), &art.client, move |_| {
                        anime_sama::manga::chapters(&id)
                    }),
                ));
                desk.resume_manga = Some(m.clone());
            }
        }
    });
    if let Some((a, b)) = swap {
        desk.prefs.marked.swap(a, b);
        desk.dirty = true;
    }
    if let Some(m) = &desk.resume_manga
        && let Some((key, chapters)) = &mut desk.chapters
    {
        if *key != format!("manga/{}", m.id) {
            desk.resume_manga = None;
            return;
        }
        chapters.poll(ui);
        if let Load::Ready(list) = chapters {
            if let Some(i) = list
                .iter()
                .position(|ch| Some(&ch.id) == desk.prefs.chapter_ids.get(key))
            {
                desk.command = Some(Command::Chapter(m.clone(), list.clone(), i));
                desk.resume_manga = None;
            } else {
                ui.label(tr(
                    ui,
                    "Ce chapitre est indisponible.",
                    "This chapter is unavailable.",
                ));
            }
        } else if status(ui, chapters) {
            desk.resume_manga = None;
        }
    }
    ui.separator();
}

fn workshop(ui: &mut Ui, art: &mut Artwork, desk: &mut Desk, item: &impl Entry) {
    let c = colors(ui);
    let key = item.key();
    ui.columns(2, |cols| {
        let ui = &mut cols[0];
        let (r, brush) = ui.allocate_exact_size(vec2(ui.available_width(), 255.), Sense::drag());
        art.show(ui, item.cover(), r, 12);
        ui.painter()
            .rect_filled(r, 12, Color32::from_white_alpha(120));
        let paths = desk.prefs.sketches.entry(key.clone()).or_default();
        if brush.drag_started() && paths.len() < 180 {
            paths.push(vec![]);
        }
        if brush.dragged()
            && let Some(p) = brush.interact_pointer_pos()
            && let Some(path) = paths.last_mut()
            && path.len() < 2000
        {
            let q = (p - r.min) / r.size();
            path.push([q.x.clamp(0., 1.), q.y.clamp(0., 1.)]);
        }
        if brush.drag_stopped() {
            desk.dirty = true;
        }
        for path in paths.iter().filter(|l| l.len() > 1) {
            ui.painter().add(Shape::line(
                path.iter()
                    .map(|v| r.min + r.size() * vec2(v[0], v[1]))
                    .collect(),
                Stroke::new(2., c.banner),
            ));
        }
        if ui
            .button(tr(ui, "Annuler le trait", "Undo stroke"))
            .clicked()
        {
            paths.pop();
            desk.dirty = true;
        }
        let ui = &mut cols[1];
        ui.strong(item.title());
        let note = desk.prefs.notes.entry(key).or_default();
        if ui
            .add(
                TextEdit::multiline(note)
                    .desired_rows(9)
                    .desired_width(ui.available_width())
                    .hint_text(tr(ui, "Notes personnelles", "Personal notes")),
            )
            .changed()
        {
            desk.dirty = true;
        }
    });
}
