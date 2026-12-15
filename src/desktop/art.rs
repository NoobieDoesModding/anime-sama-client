use anime_sama::Client;
use eframe::egui::*;
use std::{collections::HashMap, io::Cursor, sync::mpsc, thread};
use url::Url;

enum Entry {
    Loading,
    Ready(TextureHandle, u64),
    Failed,
}

pub struct Artwork {
    entries: HashMap<Url, Entry>,
    send: mpsc::Sender<(Url, Option<ColorImage>)>,
    receive: mpsc::Receiver<(Url, Option<ColorImage>)>,
    client: Client,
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
            let entry = if let Some(image) = result {
                let bytes = image.pixels.len() * 4;
                self.make_room(bytes);
                Entry::Ready(
                    ctx.load_texture(url.as_str(), image, TextureOptions::LINEAR),
                    self.frame,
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
                    Entry::Ready(tex, _) => tex.byte_size(),
                    _ => 0,
                })
                .sum::<usize>();
        while bytes > BUDGET {
            let oldest = self
                .entries
                .iter()
                .filter_map(|(url, entry)| match entry {
                    Entry::Ready(tex, frame) if *frame + 1 < self.frame => {
                        Some((url.clone(), *frame, tex.byte_size()))
                    }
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
        if !ui.is_rect_visible(rect) {
            return;
        }
        let painter = ui.painter();
        painter.rect_filled(rect, radius, super::colors(ui).panel);
        let Some(url) = url else { return };
        match self.entries.get_mut(url) {
            Some(Entry::Ready(texture, frame)) => {
                *frame = self.frame;
                let ratio = rect.aspect_ratio() / texture.aspect_ratio();
                let size = vec2(ratio.min(1.), (1. / ratio).min(1.));
                let uv = Rect::from_center_size(pos2(0.5, 0.5), size);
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
            None if self.loading < 3 => {
                let (client, tx, url, ctx) = (
                    self.client.clone(),
                    self.send.clone(),
                    url.clone(),
                    ui.ctx().clone(),
                );
                self.entries.insert(url.clone(), Entry::Loading);
                self.loading += 1;
                let large = rect.width() > 400.;
                thread::spawn(move || {
                    let result = client.artwork(&url).ok().and_then(|b| decode(b, large));
                    let _ = tx.send((url, result));
                    ctx.request_repaint();
                });
            }
            _ => {}
        }
    }
}

fn decode(bytes: Vec<u8>, large: bool) -> Option<ColorImage> {
    let mut reader = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    let im = reader.decode().ok()?;
    let (w, h) = if large { (960, 540) } else { (384, 224) };
    let im = if im.width() > w || im.height() > h {
        im.thumbnail(w, h)
    } else {
        im
    }
    .into_rgba8();
    Some(ColorImage::from_rgba_unmultiplied(
        [im.width() as usize, im.height() as usize],
        &im,
    ))
}
