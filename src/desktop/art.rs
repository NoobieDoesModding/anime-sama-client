use anime_sama::Client;
use eframe::egui::*;
use std::{collections::HashMap, io::Cursor, sync::mpsc, thread};
use url::Url;

type Decoded = (ColorImage, Option<ColorImage>);

enum Entry {
    Loading,
    Ready(TextureHandle, u64, Option<TextureHandle>),
    Failed,
}

pub struct Artwork {
    entries: HashMap<Url, Entry>,
    send: mpsc::Sender<(Url, Option<Decoded>)>,
    receive: mpsc::Receiver<(Url, Option<Decoded>)>,
    pub(super) client: Client,
    pub(super) desk: super::desk::Desk,
    pub(super) metrics: HashMap<Url, (f32, f32)>,
    loading: usize,
    frame: u64,
    playing: bool,
}

impl Artwork {
    pub fn new(client: Client) -> Self {
        let (send, receive) = mpsc::channel();
        Self {
            entries: HashMap::new(),
            send,
            receive,
            client,
            desk: Default::default(),
            metrics: Default::default(),
            loading: 0,
            frame: 0,
            playing: false,
        }
    }

    pub fn update(&mut self, ctx: &Context, playing: bool) {
        self.frame += 1;
        if playing && !self.playing {
            self.new_page();
        }
        self.playing = playing;
        while let Ok((url, result)) = self.receive.try_recv() {
            self.loading -= 1;
            if playing {
                self.entries.remove(&url);
                continue;
            }
            let entry = if let Some((image, blur)) = result {
                let mut bins = [0usize; 36];
                for color in image.pixels.iter().step_by(37) {
                    let hsv = ecolor::Hsva::from(*color);
                    if hsv.s > 0.15 && hsv.v > 0.15 {
                        bins[((hsv.h * 36.) as usize) % 36] += 1;
                    }
                }
                let hue = bins
                    .iter()
                    .enumerate()
                    .max_by_key(|(_, n)| *n)
                    .map_or(0., |(i, _)| i as f32 * 10.);
                self.metrics.insert(
                    url.clone(),
                    (image.width() as f32 / image.height().max(1) as f32, hue),
                );
                let bytes =
                    image.pixels.len() * 4 + blur.as_ref().map_or(0, |b| b.pixels.len() * 4);
                self.make_room(bytes);
                Entry::Ready(
                    ctx.load_texture(url.as_str(), image, TextureOptions::LINEAR),
                    self.frame,
                    blur.map(|b| ctx.load_texture("hero-haze", b, TextureOptions::LINEAR)),
                )
            } else {
                Entry::Failed
            };
            self.entries.insert(url, entry);
        }
    }

    fn make_room(&mut self, incoming: usize) {
        const BUDGET: usize = 20 * 1024 * 1024;
        let mut bytes = incoming
            + self
                .entries
                .values()
                .map(|e| match e {
                    Entry::Ready(tex, _, blur) => {
                        tex.byte_size() + blur.as_ref().map_or(0, TextureHandle::byte_size)
                    }
                    _ => 0,
                })
                .sum::<usize>();
        while bytes > BUDGET {
            let oldest = self
                .entries
                .iter()
                .filter_map(|(url, entry)| match entry {
                    Entry::Ready(tex, frame, blur) if *frame + 1 < self.frame => Some((
                        url.clone(),
                        *frame,
                        tex.byte_size() + blur.as_ref().map_or(0, TextureHandle::byte_size),
                    )),
                    _ => None,
                })
                .min_by_key(|(_, frame, _)| *frame);
            let Some((url, _, size)) = oldest else { break };
            bytes -= size;
            self.entries.remove(&url);
        }
    }

    pub fn new_page(&mut self) {
        // Keep outstanding requests tracked, but free textures from old pages.
        self.entries
            .retain(|_, entry| matches!(entry, Entry::Loading));
    }

    pub fn show(&mut self, ui: &Ui, url: Option<&Url>, rect: Rect, radius: u8) {
        self.cropped(ui, url, rect, radius, 0.5);
    }
    pub fn cropped(&mut self, ui: &Ui, url: Option<&Url>, rect: Rect, radius: u8, anchor: f32) {
        if !ui.is_rect_visible(rect) {
            return;
        }
        let painter = ui.painter();
        painter.rect_filled(rect, radius, super::colors(ui).panel);
        let Some(url) = url else { return };
        match self.entries.get_mut(url) {
            Some(Entry::Ready(texture, frame, _)) => {
                *frame = self.frame;
                let ratio = rect.aspect_ratio() / texture.aspect_ratio();
                let size = vec2(ratio.min(1.), (1. / ratio).min(1.));
                let uv =
                    Rect::from_min_size(pos2((1. - size.x) * anchor, (1. - size.y) * 0.5), size);
                Image::new(&*texture)
                    .uv(uv)
                    .corner_radius(radius)
                    .paint_at(ui, rect);
            }
            Some(Entry::Failed) => {
                painter.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    super::tr(ui, "Aperçu indisponible", "No preview"),
                    FontId::default(),
                    super::colors(ui).muted,
                );
            }
            None => self.request(
                ui,
                url,
                if rect.width() > 400. {
                    (960, 540)
                } else {
                    (384, 224)
                },
            ),
            Some(Entry::Loading) => {
                if super::prefs(ui).motion {
                    let x = ui.input(|i| (i.time * 0.85).fract()) as f32;
                    let p = painter.with_clip_rect(rect.shrink(6.));
                    let a = rect.min + vec2(x * (rect.width() + 60.), 0.);
                    p.line_segment(
                        [a, a + vec2(-60., rect.height())],
                        Stroke::new(26., Color32::from_white_alpha(17)),
                    );
                    ui.ctx()
                        .request_repaint_after(std::time::Duration::from_millis(16));
                }
            }
        }
    }

    pub fn haze(&self, ui: &Ui, url: Option<&Url>, rect: Rect) {
        if let Some(Entry::Ready(_, _, Some(tex))) = url.and_then(|key| self.entries.get(key)) {
            Image::new(tex)
                .corner_radius(22)
                .tint(Color32::from_white_alpha(52))
                .paint_at(ui, rect);
        }
    }

    pub fn tilted(&mut self, ui: &Ui, url: Option<&Url>, rect: Rect, dir: f32) {
        if let Some(Entry::Ready(tex, frame, _)) = url.and_then(|url| self.entries.get_mut(url)) {
            *frame = self.frame;
            let mut mesh = Mesh::with_texture(tex.id());
            mesh.add_rect_with_uv(
                rect,
                Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                Color32::from_gray(202),
            );
            for v in &mut mesh.vertices {
                if (v.pos.x - rect.center().x) * dir > 0. {
                    v.pos.y = rect.center().y + (v.pos.y - rect.center().y) * 0.72;
                }
            }
            ui.painter().add(mesh);
        } else {
            self.show(ui, url, rect, 8);
        }
    }

    pub fn page(&mut self, ui: &mut Ui, url: &Url, width: f32, ratio: &mut f32) -> Rect {
        // Keep measured heights even after the texture leaves the cache.
        if let Some(Entry::Ready(texture, _, _)) = self.entries.get(url) {
            *ratio = texture.aspect_ratio();
        }
        let (rect, _) = ui.allocate_exact_size(vec2(width, width / *ratio), Sense::hover());
        if ui.is_rect_visible(rect) {
            let center = rect.intersect(ui.clip_rect()).center();
            match self.entries.get_mut(url) {
                Some(Entry::Ready(texture, frame, _)) => {
                    *frame = self.frame;
                    Image::new(&*texture).paint_at(ui, rect);
                }
                Some(Entry::Failed) => {
                    let button = Button::new(super::tr(ui, "Recharger la page", "Retry page"));
                    if ui
                        .place(Rect::from_center_size(center, vec2(160., 36.)), button)
                        .clicked()
                    {
                        self.entries.remove(url);
                        ui.ctx().request_repaint();
                    }
                }
                _ => {
                    ui.painter().rect_filled(rect, 0, super::colors(ui).panel);
                    ui.place(
                        Rect::from_center_size(center, Vec2::splat(28.)),
                        Spinner::new(),
                    );
                    if !self.entries.contains_key(url) {
                        self.request(ui, url, (1800, 4096));
                    }
                }
            }
        }
        rect
    }

    fn request(&mut self, ui: &Ui, url: &Url, bounds: (u32, u32)) {
        if self.loading >= 3 {
            return;
        }
        let (client, tx, url, ctx) = (
            self.client.clone(),
            self.send.clone(),
            url.clone(),
            ui.ctx().clone(),
        );
        self.entries.insert(url.clone(), Entry::Loading);
        self.loading += 1;
        thread::spawn(move || {
            let result = client.artwork(&url).ok().and_then(|b| decode(b, bounds));
            let _ = tx.send((url, result));
            ctx.request_repaint();
        });
    }
}

fn decode(bytes: Vec<u8>, (w, h): (u32, u32)) -> Option<Decoded> {
    let mut reader = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    let im = reader.decode().ok()?;
    let im = if im.width() > w || im.height() > h {
        im.thumbnail(w, h)
    } else {
        im
    }
    .into_rgba8();
    // Build the Gaussian layer once on the decode worker. Never blur manga pages.
    let haze = if h <= 540 {
        let thumb = image::imageops::thumbnail(&im, 80, 45);
        let blurred = image::imageops::blur(&thumb, 5.);
        Some(ColorImage::from_rgba_unmultiplied([80, 45], &blurred))
    } else {
        None
    };
    Some((
        ColorImage::from_rgba_unmultiplied([im.width() as usize, im.height() as usize], &im),
        haze,
    ))
}

#[test]
fn page_preserves_dimensions_after_eviction() {
    let ctx = Context::default();
    let mut art = Artwork::new(Client::default());
    let url = Url::parse("https://uploads.mangadex.org/data/hash/page.png").unwrap();
    let _ = ctx.run_ui(RawInput::default(), |ui| {
        for (size, height) in [([20, 30], 600.), ([40, 20], 200.)] {
            let texture = ctx.load_texture(
                "page",
                ColorImage::filled(size, Color32::WHITE),
                TextureOptions::LINEAR,
            );
            art.entries
                .insert(url.clone(), Entry::Ready(texture, 0, None));
            let mut ratio = 0.7;
            let rect = art.page(ui, &url, 400., &mut ratio);
            assert_eq!(rect.size(), vec2(400., height));
            art.entries.insert(url.clone(), Entry::Loading);
            assert_eq!(art.page(ui, &url, 400., &mut ratio).size(), rect.size());
        }
    });
}
