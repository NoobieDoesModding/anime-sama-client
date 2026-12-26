use super::*;
use anime_sama::manga::{self, Chapter, MangaPage};

fn label(ui: &Ui, chapter: &Chapter) -> String {
    let name = tr(ui, "Chapitre", "Chapter");
    let language = chapter.language.to_uppercase();
    if chapter.number == "?" {
        format!("{name} · {language}")
    } else {
        format!("{name} {} · {language}", chapter.number)
    }
}

impl MangaDetail {
    pub(super) fn chapter_list(&mut self, ui: &mut Ui, client: &Client) {
        ui.add_space(12.);
        ui.label(RichText::new(&self.manga.title).font(view::bold(24.)));
        ui.add_space(14.);
        self.chapters.poll(ui);
        if let Load::Ready(chapters) = &self.chapters {
            if chapters.is_empty() {
                ui.label(tr(
                    ui,
                    "Aucun chapitre disponible.",
                    "No chapters available.",
                ));
            }
            for (index, chapter) in chapters.iter().enumerate() {
                let mut name = label(ui, chapter);
                if let Some(title) = chapter.title.as_ref().filter(|t| !t.is_empty()) {
                    name.push_str("     ");
                    name.push_str(title);
                }
                let button = Button::new(&name).truncate().fill(colors(ui).surface);
                if ui
                    .add_sized([ui.available_width(), 40.], button)
                    .on_hover_text(name)
                    .clicked()
                {
                    self.reader = Some(Reader::new(ui.ctx(), client, chapter, index));
                }
            }
        } else if view::status(ui, &self.chapters) {
            let id = self.manga.id.clone();
            self.chapters = Load::start(ui.ctx(), client, move |_| manga::chapters(&id));
        }
    }
}

pub(super) struct Reader {
    index: usize,
    pages: Load<Vec<MangaPage>>,
    ratios: Vec<f32>,
    current: usize,
    jump: Option<usize>,
    width: f32,
}

impl Reader {
    pub(super) fn chapter_index(&self) -> usize { self.index }

    pub(super) fn new(ctx: &Context, client: &Client, chapter: &Chapter, index: usize) -> Self {
        let id = chapter.id.clone();
        Self {
            index,
            pages: Load::start(ctx, client, move |_| manga::pages(&id)),
            ratios: Vec::new(),
            current: 0,
            jump: Some(0),
            width: 900.,
        }
    }

    pub(super) fn show(
        &mut self,
        root: &mut Ui,
        art: &mut Artwork,
        client: &Client,
        title: &str,
        chapters: &[Chapter],
    ) -> bool {
        let c = colors(root);
        let max = root.available_width().max(400.);
        self.pages.poll(root);
        let mut back = false;
        let mut selected = self.index;
        let count = match &self.pages {
            Load::Ready(pages) => pages.len(),
            _ => 0,
        };
        Panel::top("reader-controls")
            .resizable(false)
            .frame(
                Frame::NONE
                    .fill(c.surface)
                    .inner_margin(Margin::symmetric(16, 10)),
            )
            .show(root, |ui| {
                ui.spacing_mut().interact_size.y = 32.;
                ui.horizontal(|ui| {
                    back = ui.button(tr(ui, "‹  Chapitres", "‹  Chapters")).clicked();
                    ComboBox::from_id_salt("chapter")
                        .selected_text(label(ui, &chapters[selected]))
                        .width(180.)
                        .show_ui(ui, |ui| {
                            for (i, chapter) in chapters.iter().enumerate() {
                                ui.selectable_value(&mut selected, i, label(ui, chapter));
                            }
                        });
                    ui.add(Label::new(RichText::new(title).font(view::bold(17.))).truncate());
                });
                if count > 0 {
                    ui.horizontal(|ui| {
                        if ui.add_enabled(self.current > 0, Button::new("‹")).clicked() {
                            self.jump = Some(self.current - 1);
                        }
                        ui.label(format!("Page {} / {count}", self.current + 1));
                        if ui
                            .add_enabled(self.current + 1 < count, Button::new("›"))
                            .clicked()
                        {
                            self.jump = Some(self.current + 1);
                        }
                        ui.separator();
                        ui.label(tr(ui, "Largeur", "Width"));
                        if ui
                            .add(Slider::new(&mut self.width, 320.0..=max).show_value(false))
                            .changed()
                        {
                            self.jump = Some(self.current);
                        }
                    });
                }
            });
        if selected != self.index {
            let width = self.width;
            *self = Self::new(root.ctx(), client, &chapters[selected], selected);
            self.width = width;
        }
        CentralPanel::default()
            .frame(Frame::NONE.fill(c.bg))
            .show(root, |ui| {
                if let Load::Ready(pages) = &self.pages {
                    if pages.is_empty() {
                        ui.label(tr(ui, "Aucune page disponible.", "No pages available."));
                        return;
                    }
                    self.ratios.resize(pages.len(), 0.7);
                    let viewport_height = ui.available_height();
                    ScrollArea::vertical()
                        .id_salt(&chapters[self.index].id)
                        .auto_shrink(false)
                        .show(ui, |ui| {
                            ui.vertical_centered(|ui| {
                                ui.spacing_mut().item_spacing.y = 4.;
                                let width = self.width.min(ui.available_width());
                                let mut current = 0;
                                let mut last_height = 0.;
                                for (i, page) in pages.iter().enumerate() {
                                    let rect = art.page(ui, &page.url, width, &mut self.ratios[i]);
                                    last_height = rect.height();
                                    if rect.top() <= ui.clip_rect().top() + 10. {
                                        current = i;
                                    }
                                    if self.jump == Some(i) {
                                        ui.scroll_to_rect(rect, Some(Align::Min));
                                    }
                                }
                                if current != self.current {
                                    self.current = current;
                                    ui.ctx().request_repaint();
                                }
                                self.jump = None;
                                ui.add_space(12.);
                                back |= ui
                                    .button(tr(ui, "Retour aux chapitres", "Back to chapters"))
                                    .clicked();
                                // Let the final page align at the top even for a short spread.
                                ui.add_space((viewport_height - last_height - 56.).max(0.));
                            });
                        });
                } else if view::status(ui, &self.pages) {
                    *self = Self::new(ui.ctx(), client, &chapters[self.index], self.index);
                }
            });
        back
    }
}
