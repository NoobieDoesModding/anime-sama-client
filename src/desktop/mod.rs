mod art;
pub(crate) mod library;
mod settings;
use settings::{Interface, Settings, colors, prefs, tr};
mod player;
pub(crate) mod update;
mod video;
mod view;
mod watchlist;
use player::Player;
use watchlist::Watchlist;

use anime_sama::{Client, Details, Error, Home, Page, Title};
use art::Artwork;
use eframe::egui::*;
use std::{
    sync::{Arc, mpsc},
    thread,
};

const WHITE: Color32 = Color32::WHITE;

pub fn run(client: Client, muted: bool) -> eframe::Result {
    let logo = image::load_from_memory(include_bytes!("../../assets/anime-sama-logo.png"))
        .expect("Anime-Sama logo must be valid");
    let logo = logo.to_rgba8();
    let icon = Arc::new(IconData {
        rgba: logo.as_raw().clone(),
        width: logo.width(),
        height: logo.height(),
    });
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([1280., 800.])
            .with_min_inner_size([670., 480.])
            .with_app_id("anime-sama")
            .with_icon(icon),
        ..Default::default()
    };
    eframe::run_native(
        "Anime-Sama",
        options,
        Box::new(move |cc| {
            let ctx = &cc.egui_ctx;
            let mut fonts = FontDefinitions::default();
            fonts.font_data.insert(
                "Lato".into(),
                FontData::from_static(include_bytes!("../../assets/Lato-Bold.ttf")).into(),
            );
            let mut families = fonts.families[&FontFamily::Proportional].clone();
            families.insert(0, "Lato".to_owned());
            fonts
                .families
                .insert(FontFamily::Name("Bold".into()), families);
            fonts.font_data.insert(
                "Bebas".into(),
                FontData::from_static(include_bytes!("../../assets/bebas/BebasNeue-Regular.ttf"))
                    .into(),
            );
            fonts
                .families
                .insert(FontFamily::Name("Logo".into()), vec!["Bebas".to_owned()]);
            ctx.set_fonts(fonts);
            Ok(Box::new(App::new(cc, client, muted)))
        }),
    )
}

// Each view owns its receiver. Dropping the view also discards late responses.
enum Load<T> {
    Waiting(mpsc::Receiver<Result<T, Error>>),
    Ready(T),
    Failed(String),
}

impl<T: Send + 'static> Load<T> {
    fn start(
        ctx: &Context,
        client: &Client,
        request: impl FnOnce(Client) -> Result<T, Error> + Send + 'static,
    ) -> Self {
        let (tx, rx) = mpsc::channel();
        let (ctx, client) = (ctx.clone(), client.clone());
        thread::spawn(move || {
            let _ = tx.send(request(client));
            ctx.request_repaint();
        });
        Self::Waiting(rx)
    }

    fn poll(&mut self, ui: &Ui) {
        if let Self::Waiting(rx) = self {
            *self = match rx.try_recv() {
                Ok(Ok(value)) => Self::Ready(value),
                Ok(Err(err)) => Self::Failed(match err {
                    Error::Unavailable => tr(ui,"Aucune source disponible. Essaie une autre langue ou ouvre la saison sur Anime-Sama.","No source available. Try another language or open the season on Anime-Sama.").into(),
                    Error::Markup(_) => tr(ui,"Page illisible. Le site a peut-être changé.","Could not read the page. The site may have changed.").into(),
                    Error::Http(_) => tr(ui,"Connexion impossible. Vérifie le réseau puis réessaie.","Connection failed. Check your network and try again.").into(),
                    _ => err.to_string(),
                }),
                Err(mpsc::TryRecvError::Disconnected) => {
                    Self::Failed(tr(ui,"Requête interrompue.","Request interrupted.").to_owned())
                }
                Err(mpsc::TryRecvError::Empty) => return,
            }
        }
    }
}

struct Search {
    query: String,
    page: u32,
    result: Load<Page>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Section {
    Home,
    Catalogue,
    Latest,
    List,
}

struct App {
    client: Client,
    art: Artwork,
    home: Load<Home>,
    query: String,
    prefs: Settings,
    updater: update::Updater,
    settings_open: bool,
    settings_error: Option<String>,
    search: Option<Search>,
    detail: Option<(Title, Load<Details>)>,
    section: Section,
    watchlist: Result<Watchlist, std::io::Error>,
    player: Player,
    error: Option<String>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>, client: Client, muted: bool) -> Self {
        let (prefs, settings_error) =
            match watchlist::data_dir().and_then(|path| Settings::load(&path)) {
                Ok(prefs) => (prefs, None),
                Err(e) => (
                    Settings::default(),
                    Some(format!(
                        "Paramètres illisibles / Cannot read settings · {e}"
                    )),
                ),
            };
        prefs.apply(&cc.egui_ctx);
        Self {
            home: Load::start(&cc.egui_ctx, &client, |c| c.home()),
            art: Artwork::new(client.clone()),
            client,
            query: String::new(),
            prefs,
            updater: update::Updater::new(&cc.egui_ctx, prefs.auto_update && crate::supported()),
            settings_open: false,
            settings_error,
            search: None,
            detail: None,
            section: Section::Home,
            watchlist: Watchlist::open(),
            player: Player::new(cc, muted),
            error: None,
        }
    }

    fn browse(&mut self, ctx: &Context, query: String, page: u32) {
        self.navigate(Section::Catalogue);
        self.query = query.clone();
        let result = Load::start(ctx, &self.client, move |c| c.search(&query, page));
        self.search = Some(Search {
            query: self.query.clone(),
            page,
            result,
        });
    }

    fn navigate(&mut self, section: Section) {
        self.detail = None;
        self.section = section;
        if self.search.take().is_some() || section == Section::Catalogue {
            self.art.new_page();
        }
        self.query.clear();
        self.error = None;
    }

    fn select(&mut self, ctx: &Context, title: Title) {
        let slug = title.slug.clone();
        self.detail = Some((
            title,
            Load::start(ctx, &self.client, move |c| c.details(&slug)),
        ));
        self.player.reset();
        self.error = None;
    }

    fn back(&mut self) {
        if self.detail.take().is_none() {
            self.navigate(Section::Home);
        }
        self.error = None;
    }

    fn body(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if let Some(message) = &self.error {
            ui.colored_label(colors(ui).accent, message);
        }
        if let Some(err) = &self.player.library.error {
            ui.colored_label(
                colors(ui).accent,
                format!(
                    "{} · {err}",
                    tr(ui, "Suivi indisponible", "Tracking unavailable")
                ),
            );
        }
        match &self.watchlist {
            Err(err) => {
                ui.colored_label(
                    colors(ui).accent,
                    format!(
                        "{} · {err}",
                        tr(ui, "Liste indisponible", "List unavailable")
                    ),
                );
            }
            Ok(list) => {
                if let Some(message) = &list.notice {
                    ui.colored_label(colors(ui).ink, message);
                }
            }
        }
        if let Some((title, result)) = &mut self.detail {
            if ui.button(tr(ui, "‹   Retour", "‹   Back")).clicked() {
                self.back();
                return;
            }
            ui.add_space(16.);
            result.poll(ui);
            let saved = self
                .watchlist
                .as_ref()
                .ok()
                .map(|list| list.contains(&title.slug));
            let action = view::details(
                ui,
                &mut self.art,
                title,
                result,
                saved,
                &mut self.player,
                &self.client,
            );
            match action {
                Some(view::Action::Toggle) => {
                    if let Ok(list) = &mut self.watchlist {
                        self.error = list.toggle(title).err().map(|err| {
                            format!(
                                "{} · {err}",
                                tr(ui, "Échec de la sauvegarde", "Could not save")
                            )
                        });
                    }
                }
                Some(view::Action::Open(link)) => {
                    self.error = webbrowser::open(&link).err().map(|e| e.to_string())
                }
                None => {}
            }
            if view::status(ui, result) {
                let retry = title.clone();
                self.select(&ctx, retry);
            }
        } else if let Some(search) = &mut self.search {
            search.result.poll(ui);
            if !search.query.is_empty() {
                ui.label(
                    RichText::new(format!(
                        "{} « {} »",
                        tr(ui, "Résultats pour", "Results for"),
                        search.query
                    ))
                    .font(view::bold(21.)),
                );
                ui.add_space(16.);
            }
            if let Load::Ready(page) = &search.result {
                if let Some(t) = view::grid(ui, &mut self.art, &page.titles) {
                    self.select(&ctx, t);
                    return;
                }
                if search.page == 1 && !page.has_next {
                    return;
                }
                let mut go = search.page;
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(
                            search.page > 1,
                            Button::new(tr(ui, "‹  Précédent", "‹  Previous")),
                        )
                        .clicked()
                    {
                        go -= 1;
                    }
                    ui.label(format!("  Page {}  ", search.page));
                    if ui
                        .add_enabled(page.has_next, Button::new(tr(ui, "Suivant  ›", "Next  ›")))
                        .clicked()
                    {
                        go += 1;
                    }
                });
                if go != search.page {
                    let query = search.query.clone();
                    self.browse(&ctx, query, go);
                }
            } else if view::status(ui, &search.result) {
                let (query, page) = (search.query.clone(), search.page);
                self.browse(&ctx, query, page);
            }
        } else if self.section == Section::List {
            let saved = self
                .watchlist
                .as_ref()
                .map_or(&[][..], |list| list.titles.as_slice());
            if let Some(t) = self.player.library.list(ui, &mut self.art, saved) {
                let play = self.player.library.history_selected();
                if play
                    && t.release
                        .as_deref()
                        .is_some_and(|s| s.starts_with("Chapitre "))
                    && let Some(url) = t.release_url.clone()
                    && anime_sama::Season::from_catalogue_url(url.clone()).is_ok()
                {
                    self.error = webbrowser::open(url.as_str()).err().map(|e| e.to_string());
                } else {
                    self.select(&ctx, t);
                    self.player.quick = play;
                }
            }
        } else {
            if self.section == Section::Home
                && let Some(t) = self.player.library.recent(ui, &mut self.art, true)
            {
                self.select(&ctx, t);
                self.player.quick = true;
                return;
            }
            self.home.poll(ui);
            if let Load::Ready(home) = &self.home {
                let selected = if self.section == Section::Latest {
                    view::grid(ui, &mut self.art, &home.episodes)
                } else {
                    view::discover(ui, &mut self.art, home, self.watchlist.as_ref().ok())
                };
                if let Some(t) = selected {
                    self.select(&ctx, t);
                }
            } else if view::status(ui, &self.home) {
                self.home = Load::start(&ctx, &self.client, |c| c.home());
            }
        }
    }
}

impl eframe::App for App {
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.player.flush();
        self.player.release_frame();
    }

    fn ui(&mut self, root: &mut Ui, _: &mut eframe::Frame) {
        let ctx = root.ctx().clone();
        self.art.update(&ctx, self.player.active());
        if ctx.input_mut(|i| {
            i.consume_key(Modifiers::COMMAND, Key::Q) || i.consume_key(Modifiers::COMMAND, Key::W)
        }) {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        if self.player.active() {
            CentralPanel::default()
                .frame(Frame::NONE.fill(Color32::BLACK))
                .show(root, |ui| self.player.show(ui, &self.client));
            return;
        }
        self.player.release_frame();
        self.updater.poll(&ctx);
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Comma)) {
            self.settings_open = !self.settings_open;
        }
        if self.settings_open {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.settings_open = false;
            }
            self.settings_page(root);
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) && !ctx.egui_wants_keyboard_input() {
            self.back();
        }
        let wide = root.available_width() >= 1180. && self.prefs.interface == Interface::Magazine;
        let c = self.prefs.scheme.palette();
        let margin = (root.available_width() * 0.029).round().clamp(18., 54.) as i8;
        if self.prefs.interface == Interface::Mosaic {
            Panel::top("top-nav")
                .resizable(false)
                .show_separator_line(false)
                .frame(
                    Frame::NONE
                        .fill(c.surface)
                        .inner_margin(Margin::symmetric(margin, 8)),
                )
                .show(root, |ui| self.topnav(ui));
        } else {
            Panel::left("navigation")
                .resizable(false)
                .exact_size(if wide { 200. } else { 78. })
                .show_separator_line(false)
                .frame(Frame::NONE.fill(c.surface))
                .show(root, |ui| self.sidebar(ui, wide));
        }
        Panel::top("search-bar")
            .resizable(false)
            .show_separator_line(false)
            .frame(
                Frame::NONE
                    .fill(c.bg)
                    .inner_margin(Margin::symmetric(margin, 20)),
            )
            .show(root, |ui| self.header(ui));
        CentralPanel::default()
            .frame(Frame::NONE.fill(c.bg))
            .show(root, |ui| {
                let scroll_id = (
                    self.prefs.interface,
                    self.detail.as_ref().map(|d| &d.0.slug),
                    self.search.as_ref().map(|s| (&s.query, s.page)),
                    self.section,
                );
                ScrollArea::vertical()
                    .id_salt(Id::new(scroll_id))
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        Frame::NONE
                            .inner_margin(Margin::symmetric(margin, 2))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                self.body(ui);
                                ui.add_space(28.);
                            });
                    });
            });
    }
}
