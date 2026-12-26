mod art;
mod design;
mod desk;
use design::Design;
mod downloads;
pub(crate) mod library;
mod reader;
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

pub(crate) fn load_site() {
    if let Ok(value) =
        watchlist::data_dir().and_then(|dir| std::fs::read_to_string(dir.join("site.txt")))
    {
        anime_sama::set_site(&value);
    }
}

pub fn run(client: Client, muted: bool) -> eframe::Result {
    #[cfg(target_os = "windows")]
    let icon_bytes = include_bytes!("../../assets/icons/windows-icon.png");
    #[cfg(target_os = "linux")]
    let icon_bytes = include_bytes!("../../assets/icons/linux-icon.png");
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    let icon_bytes = include_bytes!("../../assets/anime-sama-logo.png");
    let logo = image::load_from_memory(icon_bytes).expect("Anime-Sama logo must be valid");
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

struct MangaSearch {
    query: String,
    result: Load<Vec<anime_sama::manga::Manga>>,
}

struct MangaDetail {
    manga: anime_sama::manga::Manga,
    chapters: Load<Vec<anime_sama::manga::Chapter>>,
    reader: Option<reader::Reader>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Section {
    Home,
    Catalogue,
    Downloads,
    List,
    Manga,
}

struct App {
    client: Client,
    art: Artwork,
    home: Load<Home>,
    query: String,
    prefs: Settings,
    updater: update::Updater,
    site_input: String,
    settings_open: bool,
    settings_error: Option<String>,
    search: Option<Search>,
    manga_search: Option<MangaSearch>,
    manga_detail: Option<MangaDetail>,
    detail: Option<(Title, Load<Details>)>,
    latest: bool,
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
        let mut art = Artwork::new(client.clone());
        art.desk.load();
        Self {
            home: Load::start(&cc.egui_ctx, &client, |c| c.home()),
            art,
            client,
            query: String::new(),
            prefs,
            updater: update::Updater::new(&cc.egui_ctx, prefs.auto_update && crate::supported()),
            site_input: anime_sama::site().to_string(),
            settings_open: false,
            settings_error,
            search: None,
            manga_search: None,
            manga_detail: None,
            detail: None,
            latest: false,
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

    fn browse_manga(&mut self, ctx: &Context, query: String) {
        self.navigate(Section::Manga);
        let search_query = query.clone();
        let result = Load::start(ctx, &self.client, move |_: Client| {
            anime_sama::manga::search(&search_query, 1)
        });
        self.query.clone_from(&query);
        self.manga_search = Some(MangaSearch { query, result });
    }

    fn navigate(&mut self, section: Section) {
        self.detail = None;
        self.manga_detail = None;
        self.section = section;
        self.latest = false;
        if self.search.take().is_some() || section == Section::Catalogue {
            self.art.new_page();
        }
        self.query.clear();
        if section == Section::Manga
            && let Some(search) = &self.manga_search
        {
            self.query.clone_from(&search.query);
        }
        self.error = None;
    }

    fn select(&mut self, ctx: &Context, mut title: Title) {
        if let Some(url) = &mut title.release_url
            && url.path().starts_with("/catalogue/")
            && url.origin() != anime_sama::site().origin()
        {
            let path = url.path().to_owned();
            *url = anime_sama::site();
            url.set_path(&path);
        }
        let slug = title.slug.clone();
        self.detail = Some((
            title,
            Load::start(ctx, &self.client, move |c| c.details(&slug)),
        ));
        self.player.reset();
        self.error = None;
    }

    fn back(&mut self) {
        if let Some(detail) = &mut self.manga_detail {
            if detail.reader.take().is_none() {
                self.manga_detail = None;
            }
        } else if self.detail.take().is_none() {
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
        } else if self.section == Section::Downloads {
            self.player.downloads_page(ui, &self.client);
        } else if self.section == Section::Manga {
            if let Some(detail) = &mut self.manga_detail {
                if ui.button(tr(ui, "‹   Retour", "‹   Back")).clicked() {
                    self.manga_detail = None;
                    return;
                }
                detail.chapter_list(ui, &self.client);
            } else {
                if matches!(
                    self.prefs.interface,
                    Interface::Studio(Design::Bookmarks | Design::Workshop)
                ) {
                    view::layouts::studio::marks(ui, &mut self.art);
                }
                if let Some(search) = &mut self.manga_search {
                    search.result.poll(ui);
                    if let Load::Ready(mangas) = &search.result {
                        if mangas.is_empty() {
                            ui.label(tr(ui, "Aucun manga trouvé.", "No manga found."));
                        }
                        let mut selected = None;
                        if self.prefs.interface.custom() {
                            selected = view::layouts::gallery(ui, &mut self.art, mangas);
                        } else {
                            let cols = ((ui.available_width() + 16.) / 186.).floor().max(1.);
                            let w = ((ui.available_width() + 16.) / cols).floor() - 16.;
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = vec2(16., 16.);
                                for (i, manga) in mangas.iter().enumerate() {
                                    let (rect, resp) = ui.allocate_exact_size(
                                        vec2(w, w * 1.45 + 52.),
                                        Sense::click(),
                                    );
                                    self.art.show(
                                        ui,
                                        manga.cover.as_ref(),
                                        Rect::from_min_size(rect.min, vec2(w, w * 1.45)),
                                        12,
                                    );
                                    let caption = Rect::from_min_size(
                                        rect.left_bottom() - vec2(0., 44.),
                                        vec2(w, 44.),
                                    );
                                    view::caption(
                                        ui,
                                        caption,
                                        &manga.title,
                                        view::bold(15.),
                                        if resp.hovered() {
                                            colors(ui).accent
                                        } else {
                                            colors(ui).ink
                                        },
                                        2,
                                    );
                                    let resp = resp
                                        .on_hover_cursor(CursorIcon::PointingHand)
                                        .on_hover_text(&manga.title);
                                    if resp.clicked() {
                                        selected = Some(i);
                                    }
                                }
                            });
                        }
                        if let Some(i) = selected {
                            let manga = mangas[i].clone();
                            let id = manga.id.clone();
                            self.manga_detail = Some(MangaDetail {
                                manga,
                                chapters: Load::start(&ctx, &self.client, move |_| {
                                    anime_sama::manga::chapters(&id)
                                }),
                                reader: None,
                            });
                        }
                    } else if view::status(ui, &search.result) {
                        let query = search.query.clone();
                        search.result = Load::start(&ctx, &self.client, move |_| {
                            anime_sama::manga::search(&query, 1)
                        });
                    }
                } else {
                    self.browse_manga(&ctx, String::new());
                }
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
            // The new layouts use a single category bar including latest episodes.
            if self.prefs.interface.custom() {
                self.latest = false;
            } else if self.section == Section::Home {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.latest, false, tr(ui, "À la une", "Featured"));
                    ui.selectable_value(
                        &mut self.latest,
                        true,
                        tr(ui, "Derniers épisodes", "Latest episodes"),
                    );
                });
                ui.add_space(12.);
            }
            if self.section == Section::Home {
                if let Interface::Studio(d) = self.prefs.interface
                    && matches!(
                        d,
                        Design::Dashboard
                            | Design::Travel
                            | Design::Timer
                            | Design::Mini
                            | Design::Desktop
                            | Design::Inbox
                    )
                {
                    self.home.poll(ui);
                    if let Some(t) = view::layouts::studio::home_tools(ui, &mut self.art, d) {
                        self.select(&ctx, t);
                    }
                    if matches!(d, Design::Inbox | Design::Dashboard)
                        && view::status(ui, &self.home)
                    {
                        self.home = Load::start(&ctx, &self.client, |c| c.home());
                    }
                    return;
                }
            }
            if self.section == Section::Home
                && !self.latest
                && self.prefs.interface.group() == 0
                && let Some(t) = self.player.library.recent(ui, &mut self.art, true)
            {
                self.select(&ctx, t);
                self.player.quick = true;
                return;
            }
            self.home.poll(ui);
            if let Load::Ready(home) = &self.home {
                let selected = if self.latest {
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
        self.player.downloads.poll(&ctx);
        if !self.player.active() {
            self.player.downloads.drawer(&ctx);
        }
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
        let modal = ctx.data_mut(|d| {
            d.remove_temp::<bool>(Id::new("layout-modal"))
                .unwrap_or_default()
        });
        if ctx.input(|i| i.key_pressed(Key::Escape)) && !ctx.egui_wants_keyboard_input() && !modal {
            self.back();
        }
        if let Some(detail) = &mut self.manga_detail
            && let Some(reader) = &mut detail.reader
            && let Load::Ready(chapters) = &detail.chapters
        {
            let i = reader.chapter_index();
            if let Some(ch) = chapters.get(i)
                && self
                    .art
                    .desk
                    .prefs
                    .chapter_ids
                    .get(&format!("manga/{}", detail.manga.id))
                    != Some(&ch.id)
            {
                self.art.desk.mark(&detail.manga, ch, i);
                self.art.desk.save();
            }
            if reader.show(
                root,
                &mut self.art,
                &self.client,
                &detail.manga.title,
                chapters,
            ) {
                detail.reader = None;
            }
            return;
        }
        self.sync_desk();
        let mode = self.prefs.interface;
        let wide = root.available_width() >= 1180.
            && matches!(
                mode,
                Interface::Magazine | Interface::Gazette | Interface::Timeline
            );
        let c = self.prefs.scheme.palette();
        let margin = (root.available_width() * 0.029).round().clamp(18., 54.) as i8;
        if mode == Interface::Mosaic || mode.horizontal() {
            let nav = if mode.dock() {
                Panel::bottom("bottom-nav")
            } else {
                Panel::top("top-nav")
            };
            nav.resizable(false)
                .show_separator_line(false)
                .frame(
                    Frame::NONE
                        .fill(c.surface)
                        .inner_margin(Margin::symmetric(margin, 8)),
                )
                .show(root, |ui| self.topnav(ui));
        } else {
            let rail = if mode.right_rail() {
                Panel::right("right-navigation")
            } else {
                Panel::left("navigation")
            };
            rail.resizable(false)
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
                    self.latest,
                    self.manga_detail.as_ref().map(|d| &d.manga.id),
                    self.manga_search.as_ref().map(|s| &s.query),
                );
                ScrollArea::vertical()
                    .id_salt(Id::new(scroll_id))
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        Frame::NONE
                            .inner_margin(Margin::symmetric(margin, 2))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                if let Some(message) = &self.art.desk.error {
                                    ui.label(message);
                                }
                                self.body(ui);
                                self.desk_actions(ui);
                                ui.add_space(28.);
                            });
                    });
            });
    }
}
