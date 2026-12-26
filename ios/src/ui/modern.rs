//! Single-window scene. The scene owns the window and UIKit retains its view
//! hierarchy. The main-thread handles below are invalidated on disconnect.
use super::*;
use appearance::{color, palette};
use objc2::{
    encode::{Encode, Encoding},
    runtime::{AnyClass, AnyProtocol},
};
use std::cell::Cell;

mod covers;
use crate::catalogue::{Card, Panel};
use panels::{Size, bind_header, font, panel_row, rounded};
const PREF: &str = "appearance.liquidGlass.v1";

unsafe extern "C" {
    fn UIAccessibilityIsReduceTransparencyEnabled() -> Bool;
    static UIAccessibilityReduceTransparencyStatusDidChangeNotification: Id;
}

#[repr(C)]
struct Insets(f64, f64, f64, f64);
// SAFETY: UIEdgeInsets uses four CGFloat values in top/left/bottom/right order.
unsafe impl Encode for Insets {
    const ENCODING: Encoding = Encoding::Struct("UIEdgeInsets", &[const { Encoding::Double }; 4]);
}

#[derive(Clone, Copy)]
struct Chrome {
    title: Id,
    back: Id,
    dock: Id,
    buttons: [Id; 5],
    brand: Id,
    gear: Id,
    find: Id,
    search: Id,
    site: Id,
}

thread_local! {
    static VIEWS:Cell<Option<Chrome>>=const{ Cell::new(None) };
}

// Dynamic lookup is essential: the same executable also runs on iOS 16–18.
fn glass_class() -> Option<&'static AnyClass> {
    AnyClass::get(c"UIGlassEffect")
}
fn current() -> Material {
    unsafe {
        let defaults: Id = msg_send![class!(NSUserDefaults), standardUserDefaults];
        let value: Id = msg_send![defaults,objectForKey:ns(PREF)];
        let choice = (!value.is_null()).then(|| {
            let flag: Bool = msg_send![value, boolValue];
            flag.as_bool()
        });
        material(
            glass_class().is_some(),
            choice,
            UIAccessibilityIsReduceTransparencyEnabled().as_bool(),
        )
    }
}

pub(super) fn apply() {
    let Some(views) = VIEWS.get() else { return };
    let dock = views.dock;
    unsafe {
        let p = palette();
        let view: Id = msg_send![dock, superview];
        let _: () = msg_send![view,setBackgroundColor:color(p.background)];
        let _: () = msg_send![views.title,setTextColor:color(p.ink)];
        let _: () = msg_send![views.brand,setTintColor:color(p.accent)];
        for b in [views.back, views.gear, views.find] {
            let _: () = msg_send![b,setTintColor:color(p.ink)];
            let _: () = msg_send![b,setBackgroundColor:color(p.surface)];
        }
        let field: Id = msg_send![views.search, searchTextField];
        let _: () = msg_send![field,setBackgroundColor:color(p.surface)];
        let _: () = msg_send![field,setTextColor:color(p.ink)];
        style_tabs(views);
        // UIGlassEffectStyleRegular = 0. The effect belongs to the navigation
        // surface only. No translucent overlay runs over AVPlayer.
        if current() == Material::Glass
            && let Some(glass) = glass_class()
        {
            let clear: Id = msg_send![class!(UIColor), clearColor];
            let effect: Id = msg_send![glass,effectWithStyle:0isize];
            let _: () = msg_send![dock,setBackgroundColor:clear];
            let _: () = msg_send![dock,setEffect:effect];
        } else {
            let _: () = msg_send![dock,setEffect:null_mut::<AnyObject>()];
            let _: () = msg_send![dock,setBackgroundColor:color(p.surface)];
        }
    }
}

extern "C-unwind" fn toggle(_: Id, _: Sel, sender: Id) {
    unsafe {
        let on: Bool = msg_send![sender, isOn];
        let defaults: Id = msg_send![class!(NSUserDefaults), standardUserDefaults];
        let _: () = msg_send![defaults,setBool:on,forKey:ns(PREF)];
    }
    apply();
}
extern "C-unwind" fn accessibility(vc: Id, _: Sel, _: Id) {
    if APP.with_borrow(|a| a.controller != vc) {
        return;
    }
    apply();
    if is_settings() {
        render();
    }
}
fn is_settings() -> bool {
    APP.with_borrow(|a| {
        matches!(
            a.pages.last().and_then(|p| p.1.first()),
            Some(Row(
                _,
                _,
                Action::Appearance
                    | Action::SaveSite
                    | Action::Panel(Panel::Themes(_))
                    | Action::ToggleUpdates
            ))
        )
    })
}
// Keep the cached discovery page, but discard transient detail stacks on tab changes.
fn root() {
    APP.with_borrow_mut(|a| {
        a.generation += 1;
        a.busy = false;
        let keep = usize::from(a.pages.first().is_some_and(|p| p.0 == "Anime-Sama"));
        a.pages.truncate(keep);
    })
}
extern "C-unwind" fn home(_: Id, _: Sel, _: Id) {
    root();
    if APP.with_borrow(|a| a.pages.is_empty()) {
        perform(Action::Home);
    } else {
        render();
        top();
    }
}
extern "C-unwind" fn list(vc: Id, cmd: Sel, sender: Id) {
    root();
    saved(vc, cmd, sender);
    top();
}
extern "C-unwind" fn latest(_: Id, _: Sel, _: Id) {
    root();
    perform(Action::Offline);
}
extern "C-unwind" fn manga(_: Id, _: Sel, _: Id) {
    root();
    perform(Action::Manga);
}
extern "C-unwind" fn catalogue_tab(_: Id, _: Sel, _: Id) {
    if is_catalogue() {
        focus_search();
        return;
    }
    root();
    if let Some(v) = VIEWS.get() {
        unsafe {
            let _: () = msg_send![v.search,setText:ns("")];
        }
    }
    perform(Action::Search(String::new(), 1));
}
pub(super) fn editing_site() -> bool {
    APP.with_borrow(|a| {
        matches!(
            a.pages.last().and_then(|p| p.1.first()),
            Some(Row(_, _, Action::SaveSite))
        )
    })
}

pub(super) fn edit_site() {
    let Some(v) = VIEWS.get() else { return };
    APP.with_borrow_mut(|a| {
        a.pages.push(Page(
            "Site Anime-Sama".into(),
            vec![
                Row(
                    "Enregistrer".into(),
                    "Domaine HTTPS sans chemin".into(),
                    Action::SaveSite,
                ),
                Row(
                    "Rétablir".into(),
                    anime_sama::DEFAULT_SITE.into(),
                    Action::ResetSite,
                ),
            ],
        ))
    });
    unsafe {
        let _: () = msg_send![v.site,setText:ns(anime_sama::site().as_str())];
        render();
        top();
        let _: Bool = msg_send![v.site, becomeFirstResponder];
    }
}

pub(super) fn save_site(reset: bool) {
    let Some(v) = VIEWS.get() else { return };
    let input = if reset {
        anime_sama::DEFAULT_SITE.to_owned()
    } else {
        unsafe { text(msg_send![v.site, text]) }
    };
    let Some(url) = anime_sama::set_site(&input) else {
        APP.with_borrow_mut(|a| {
            if let Some(page) = a.pages.last_mut() {
                page.0 = "Domaine HTTPS invalide".into();
            }
        });
        render();
        return;
    };
    unsafe {
        let defaults: Id = msg_send![class!(NSUserDefaults), standardUserDefaults];
        let _: () = msg_send![defaults,setObject:ns(url.as_str()),forKey:ns("site.v1")];
        let _: Bool = msg_send![v.site, resignFirstResponder];
    }
    APP.with_borrow_mut(|a| a.pages.clear());
    perform(Action::Home);
}

fn is_catalogue() -> bool {
    APP.with_borrow(|a| {
        a.pages
            .last()
            .is_some_and(|p| p.0 == "Catalogue" || p.0.starts_with("Recherche · "))
    })
}
fn focus_search() {
    if let Some(v) = VIEWS.get() {
        top();
        unsafe {
            let _: Bool = msg_send![v.search, becomeFirstResponder];
        }
    }
}
extern "C-unwind" fn find(_: Id, _: Sel, _: Id) {
    if !is_catalogue() {
        root();
        APP.with_borrow_mut(|a| {
            a.pages.push(Page(
                "Catalogue".into(),
                vec![Row(
                    "Rechercher un anime".into(),
                    "Saisis un titre ou ouvre le catalogue complet.".into(),
                    Action::Search(String::new(), 1),
                )],
            ))
        });
        render();
    }
    focus_search();
}

pub(super) fn panel_cell(table: Id, i: usize) -> Option<Id> {
    let (label, hint, model) = APP.with_borrow(|a| {
        let Row(label, hint, Action::Panel(panel)) = a.pages.last()?.1.get(i)? else {
            return None;
        };
        Some((label.clone(), hint.clone(), panel.clone()))
    })?;
    Some(panel_row(table, i, &label, &hint, &model))
}

// Store optional artwork separately to preserve the saved.v1 format.
pub(super) fn saved_image(slug: &str) -> Option<Url> {
    unsafe {
        let defaults: Id = msg_send![class!(NSUserDefaults), standardUserDefaults];
        let value: Id = msg_send![defaults,stringForKey:ns(&format!("saved.cover.{slug}"))];
        Url::parse(&text(value)).ok()
    }
}
pub(super) fn remember_image(slug: &str, page: Option<&Page>, saving: bool) {
    unsafe {
        let defaults: Id = msg_send![class!(NSUserDefaults), standardUserDefaults];
        let key = ns(&format!("saved.cover.{slug}"));
        if !saving {
            let _: () = msg_send![defaults,removeObjectForKey:key];
        } else if let Some(Row(_, _, Action::Panel(Panel::Banner(Some(image))))) =
            page.and_then(|p| p.1.first())
        {
            let _: () = msg_send![defaults,setObject:ns(image.as_str()),forKey:key];
        }
    }
}

// Do not rebuild the discovery shelves or cancel thumbnail loads while
// resolving a tap on a card, season or episode.
pub(super) fn loading() {
    if let Some(v) = VIEWS.get() {
        unsafe {
            let _: () = msg_send![v.title,setText:ns("Chargement…")];
        }
    }
}

pub(super) fn update(title: &str) {
    covers::clear_pending();
    let Some(v) = VIEWS.get() else { return };
    let settings = is_settings();
    let depth = APP.with_borrow(|a| a.pages.len());
    unsafe {
        let _: () = msg_send![v.title,setText:ns(title)];
        let _: () = msg_send![v.back,setHidden:Bool::new(depth<2)];
        let _: () = msg_send![v.brand,setHidden:Bool::new(depth>=2)];
        let _: () = msg_send![v.gear,setHidden:Bool::new(settings)];
        let _: () = msg_send![v.find,setHidden:Bool::new(settings || is_catalogue())];
        let table: Id = msg_send![APP.with_borrow(|a| a.controller), tableView];
        let old: Id = msg_send![table, tableHeaderView];
        let header = if editing_site() {
            v.site
        } else if is_catalogue() {
            v.search
        } else {
            null_mut()
        };
        if header != old {
            let _: () = msg_send![table,setTableHeaderView:header];
        }
        if header.is_null() {
            let _: Bool = msg_send![v.search, resignFirstResponder];
        }
        style_tabs(v);
    }
}

fn style_tabs(v: Chrome) {
    let selected = APP.with_borrow(|a| {
        a.pages
            .iter()
            .rev()
            .find_map(|page| match page.0.as_str() {
                "Catalogue" => Some(1),
                "Hors ligne" => Some(2),
                "Ma liste" => Some(3),
                "Mangas" | "Mangas · Chapitres" => Some(4),
                s if s.starts_with("Recherche · ") => Some(1),
                _ => None,
            })
            .unwrap_or(0)
    });
    let p = palette();
    unsafe {
        let clear: Id = msg_send![class!(UIColor), clearColor];
        for (i, b) in v.buttons.into_iter().enumerate() {
            let active = i == selected;
            let fg = if active {
                if p.dark { p.background } else { "#FFFFFF" }
            } else {
                p.muted
            };
            let _: () = msg_send![b,setTintColor:color(fg)];
            let caption: Id = msg_send![b,viewWithTag:90isize];
            let _: () = msg_send![caption,setTextColor:color(fg)];
            let _: () = msg_send![b,setBackgroundColor:if active {color(p.accent)} else {clear}];
            let _: () = msg_send![b,setAccessibilityTraits:if active {1u64 | (1<<3)}else{1u64}];
        }
    }
}
pub(super) fn top() {
    let vc = APP.with_borrow(|a| a.controller);
    unsafe {
        let table: Id = msg_send![vc, tableView];
        let rect = Rect {
            x: 0.,
            y: 0.,
            width: 1.,
            height: 1.,
        };
        let _: () = msg_send![table,scrollRectToVisible:rect,animated:Bool::NO];
    }
}

pub(super) fn settings_cell(table: Id) -> Id {
    let mode = current();
    let hint = match mode {
        Material::Unsupported => "Le verre natif nécessite iOS 26 ou plus récent.",
        Material::Reduced => "Fond opaque imposé par « Réduire la transparence » dans iOS.",
        _ => "Appliquer le verre à la barre de navigation.",
    };
    unsafe {
        let c = make_cell(table, "settings");
        let config: Id = msg_send![c, defaultContentConfiguration];
        let _: () = msg_send![config,setText:ns("Liquid Glass")];
        let symbol: Id = msg_send![class!(UIImage),systemImageNamed:ns("drop.fill")];
        let _: () = msg_send![config,setImage:symbol];
        let _: () = msg_send![config,setSecondaryText:ns(hint)];
        style_cell(c, config, false);
        let _: () = msg_send![c,setSelectionStyle:0isize];
        let control: Id = msg_send![class!(UISwitch), new];
        let _: () = msg_send![control,setOnTintColor:color(palette().accent)];
        let _: () = msg_send![control,setOn:Bool::new(mode==Material::Glass)];
        let _: () = msg_send![control,setEnabled:Bool::new(matches!(mode,Material::Glass|Material::Opaque))];
        let _: () = msg_send![control,setAccessibilityLabel:ns("Liquid Glass")];
        let vc = APP.with_borrow(|a| a.controller);
        let _: () =
            msg_send![control,addTarget:vc,action:sel!(toggleGlass:),forControlEvents:4096usize];
        let _: () = msg_send![c,setAccessoryView:control];
        let _: () = msg_send![control, release];
        c
    }
}
fn make_cell(table: Id, key: &str) -> Id {
    unsafe {
        let name = ns(key);
        let reusable: Id = msg_send![table,dequeueReusableCellWithIdentifier:name];
        if !reusable.is_null() {
            return reusable;
        }
        let alloc: Id = msg_send![class!(UITableViewCell), alloc];
        let c: Id = msg_send![alloc,initWithStyle:3isize,reuseIdentifier:name];
        msg_send![c, autorelease]
    }
}
fn style_cell(cell: Id, config: Id, selected: bool) {
    let p = palette();
    unsafe {
        let title: Id = msg_send![config, textProperties];
        let detail: Id = msg_send![config, secondaryTextProperties];
        let _: () = msg_send![title,setFont:font("Lato-Bold",17.)];
        let _: () = msg_send![title,setColor:color(if selected {p.accent} else {p.ink})];
        let _: () = msg_send![detail,setColor:color(p.muted)];
        let _: () = msg_send![config,setDirectionalLayoutMargins:Directional(15.,26.,15.,20.)];
        let _: () = msg_send![cell,setContentConfiguration:config];
        let bg: Id = msg_send![
            class!(UIBackgroundConfiguration),
            listGroupedCellConfiguration
        ];
        let _: () = msg_send![bg,setCornerRadius:16f64];
        let _: () = msg_send![bg,setBackgroundInsets:Directional(3.,12.,3.,12.)];
        let _: () = msg_send![bg,setBackgroundColor:color(if selected {p.panel} else {p.surface})];
        let _: () = msg_send![cell,setBackgroundConfiguration:bg];
    }
}

fn symbol(i: usize) -> Option<&'static str> {
    APP.with_borrow(|a| {
        let row = a.pages.last()?.1.get(i)?;
        Some(match &row.2 {
            Action::Save(slug, _) if a.saved.contains_key(slug) => "bookmark.fill",
            Action::Save(..) => "bookmark",
            Action::OpenUpdates | Action::CheckUpdates => "arrow.triangle.2.circlepath",
            Action::DownloadUpdate => "arrow.down.circle.fill",
            Action::ToggleUpdates => "clock",
            Action::Details(_, None) => "film",
            Action::Episodes(..) => "rectangle.stack",
            Action::History => "clock.arrow.circlepath",
            Action::ExportHistory => "square.and.arrow.up",
            Action::ImportHistory => "square.and.arrow.down",
            Action::Play(..) => "play.circle.fill",
            Action::Search(..) => "arrow.right.circle",
            _ => return None,
        })
    })
}

pub(super) fn row(
    table: Id,
    i: usize,
    title: &str,
    hint: &str,
    accessory: isize,
    preview: Option<u8>,
) -> Id {
    unsafe {
        let c = make_cell(table, "item");
        let config: Id = msg_send![c, defaultContentConfiguration];
        let _: () = msg_send![config,setText:ns(title)];
        let _: () = msg_send![config,setSecondaryText:ns(hint)];
        if let Some(id) = preview {
            let _: () = msg_send![config,setImage:appearance::image(id)];
            let props: Id = msg_send![config, imageProperties];
            let _: () = msg_send![props,setCornerRadius:10f64];
        } else if let Some(name) = symbol(i) {
            let image: Id = msg_send![class!(UIImage),systemImageNamed:ns(name)];
            let _: () = msg_send![config,setImage:image];
        }
        if title == "Synopsis" {
            let props: Id = msg_send![config, secondaryTextProperties];
            let _: () = msg_send![props,setNumberOfLines:0isize];
        }
        style_cell(c, config, accessory == 3);
        let _: () = msg_send![c,setAccessoryType:accessory];
        let none: Id = null_mut();
        let _: () = msg_send![c,setAccessoryView:none];
        if i == 0 && super::active_download().is_some() {
            let frame = Rect {
                x: 0.,
                y: 0.,
                width: 70.,
                height: 4.,
            };
            let bar: Id = msg_send![class!(UIProgressView), alloc];
            let bar: Id = msg_send![bar,initWithFrame:frame];
            let _: () = msg_send![c,setAccessoryView:bar];
            let _: () = msg_send![bar, release];
        }
        c
    }
}

// UIKit retains the constraints when they become active.
macro_rules! anchor {
    ($view:expr,$attr:ident) => {{
        let a: Id = msg_send![$view, $attr];
        a
    }};
}
fn pin(a: Id, b: Id, offset: f64) {
    unsafe {
        let c: Id = msg_send![a,constraintEqualToAnchor:b,constant:offset];
        let _: () = msg_send![c,setActive:Bool::YES];
    }
}
fn size(anchor: Id, value: f64) {
    unsafe {
        let c: Id = msg_send![anchor,constraintEqualToConstant:value];
        let _: () = msg_send![c,setActive:Bool::YES];
    }
}
fn add(parent: Id, child: Id) {
    unsafe {
        let _: () = msg_send![child,setTranslatesAutoresizingMaskIntoConstraints:Bool::NO];
        let _: () = msg_send![parent,addSubview:child];
    }
}
mod panels;

fn icon_button(vc: Id, name: &str, symbol: &str, action: Sel) -> Id {
    unsafe {
        let b: Id = msg_send![class!(UIButton),buttonWithType:1isize];
        let icon: Id = msg_send![class!(UIImage),systemImageNamed:ns(symbol)];
        let _: () = msg_send![b,setImage:icon,forState:0usize];
        let _: () = msg_send![b,setAccessibilityLabel:ns(name)];
        let _: () = msg_send![b,addTarget:vc,action:action,forControlEvents:64usize];
        rounded(b, 22.);
        let width: Id = msg_send![anchor!(b,widthAnchor),constraintEqualToConstant:44f64];
        let _: () = msg_send![width,setPriority:999f32];
        let _: () = msg_send![width,setActive:Bool::YES];
        size(anchor!(b, heightAnchor), 44.);
        b
    }
}

#[repr(C)]
struct Directional(f64, f64, f64, f64);
// SAFETY: NSDirectionalEdgeInsets is a homogeneous CGFloat aggregate.
unsafe impl Encode for Directional {
    const ENCODING: Encoding =
        Encoding::Struct("NSDirectionalEdgeInsets", &[const { Encoding::Double }; 4]);
}

fn layout(root: Id, vc: Id) -> Chrome {
    unsafe {
        let view: Id = msg_send![root, view];
        let safe: Id = msg_send![view, safeAreaLayoutGuide];
        let header: Id = msg_send![class!(UIStackView), new];
        let back = icon_button(vc, "Retour", "chevron.left", sel!(back:));
        let gear = icon_button(vc, "Réglages", "slider.horizontal.3", sel!(settings:));
        let find = icon_button(vc, "Rechercher", "magnifyingglass", sel!(find:));
        let brand = bind_header();
        let title: Id = msg_send![class!(UILabel), new];
        let _: () = msg_send![title,setFont:font("Lato-Bold",23.)];
        let _: () = msg_send![title,setAdjustsFontSizeToFitWidth:Bool::YES];
        let _: () = msg_send![title,setMinimumScaleFactor:0.72f64];
        let _: () = msg_send![header,setAlignment:3isize];
        for child in [back, brand, title, gear, find] {
            let _: () = msg_send![header,addArrangedSubview:child];
        }
        let _: () = msg_send![header,setSpacing:7f64];
        let _: () = msg_send![back,setHidden:Bool::YES];
        add(view, header);
        pin(anchor!(header, topAnchor), anchor!(safe, topAnchor), 4.);
        pin(
            anchor!(header, leadingAnchor),
            anchor!(safe, leadingAnchor),
            18.,
        );
        pin(
            anchor!(header, trailingAnchor),
            anchor!(safe, trailingAnchor),
            -18.,
        );
        size(anchor!(header, heightAnchor), 56.);
        let _: () = msg_send![root,addChildViewController:vc];
        let table: Id = msg_send![vc, tableView];
        add(view, table);
        pin(anchor!(table, topAnchor), anchor!(header, bottomAnchor), 0.);
        pin(
            anchor!(table, leadingAnchor),
            anchor!(safe, leadingAnchor),
            0.,
        );
        pin(
            anchor!(table, trailingAnchor),
            anchor!(safe, trailingAnchor),
            0.,
        );
        pin(
            anchor!(table, bottomAnchor),
            anchor!(view, bottomAnchor),
            0.,
        );
        let _: () = msg_send![table,setContentInset:Insets(0.,0.,94.,0.)];
        let _: () = msg_send![table,setSeparatorStyle:0isize];
        let _: () = msg_send![table,setCellLayoutMarginsFollowReadableWidth:Bool::NO];
        let _: () = msg_send![table,setKeyboardDismissMode:1isize];
        let _: () = msg_send![table,setRowHeight:-1f64];
        let _: () = msg_send![table,setEstimatedRowHeight:76f64];
        let _: () = msg_send![vc,didMoveToParentViewController:root];
        let site: Id = msg_send![class!(UISearchBar), new];
        let _: () = msg_send![site,setKeyboardType:3isize];
        let _: () = msg_send![site,setReturnKeyType:9isize];
        let _: () = msg_send![site,setAutocapitalizationType:0isize];
        let _: () = msg_send![site,setDelegate:vc];
        let _: () = msg_send![site, sizeToFit];
        let search: Id = msg_send![class!(UISearchBar), new];
        let _: () = msg_send![search,setSearchBarStyle:2isize];
        let _: () = msg_send![search,setPlaceholder:ns("Rechercher un anime")];
        let _: () = msg_send![search,setDelegate:vc];
        let _: () = msg_send![search, sizeToFit];

        let alloc: Id = msg_send![class!(UIVisualEffectView), alloc];
        let dock: Id = msg_send![alloc,initWithEffect:null_mut::<AnyObject>()];
        add(view, dock);
        pin(
            anchor!(dock, centerXAnchor),
            anchor!(safe, centerXAnchor),
            0.,
        );
        pin(
            anchor!(dock, bottomAnchor),
            anchor!(safe, bottomAnchor),
            -10.,
        );
        size(anchor!(dock, heightAnchor), 68.);
        let width = anchor!(dock, widthAnchor);
        let limit: Id = msg_send![width,constraintLessThanOrEqualToConstant:420f64];
        let _: () = msg_send![limit,setActive:Bool::YES];
        let fit: Id =
            msg_send![width,constraintEqualToAnchor:anchor!(safe,widthAnchor),constant:-24f64];
        let _: () = msg_send![fit,setPriority:999f32];
        let _: () = msg_send![fit,setActive:Bool::YES];
        let layer: Id = msg_send![dock, layer];
        let _: () = msg_send![layer,setCornerRadius:34f64];
        let _: () = msg_send![dock,setClipsToBounds:Bool::YES];
        let content: Id = msg_send![dock, contentView];
        let stack: Id = msg_send![class!(UIStackView), new];
        add(content, stack);
        let _: () = msg_send![stack,setDistribution:1isize];
        pin(anchor!(stack, topAnchor), anchor!(content, topAnchor), 5.);
        pin(
            anchor!(stack, bottomAnchor),
            anchor!(content, bottomAnchor),
            -5.,
        );
        pin(
            anchor!(stack, leadingAnchor),
            anchor!(content, leadingAnchor),
            6.,
        );
        pin(
            anchor!(stack, trailingAnchor),
            anchor!(content, trailingAnchor),
            -6.,
        );
        let buttons = [
            panels::tab(vc, "Découvrir", "safari", sel!(home:)),
            panels::tab(vc, "Catalogue", "square.grid.2x2", sel!(catalogue:)),
            panels::tab(vc, "Hors ligne", "arrow.down.circle", sel!(latest:)),
            panels::tab(vc, "Ma liste", "bookmark", sel!(list:)),
            panels::tab(vc, "Mangas", "book", sel!(manga:)),
        ];
        for b in buttons {
            let layer: Id = msg_send![b, layer];
            let _: () = msg_send![layer,setCornerRadius:28f64];
            let _: () = msg_send![stack,addArrangedSubview:b];
        }
        for v in [header, title, dock, stack] {
            let _: () = msg_send![v, release];
        }
        Chrome {
            title,
            brand,
            gear,
            find,
            back,
            dock,
            buttons,
            search,
            site,
        }
    }
}

extern "C-unwind" fn connect(_: Id, _: Sel, scene: Id, _: Id, _: Id) {
    unsafe {
        let alloc: Id = msg_send![class!(UIWindow), alloc];
        let win: Id = msg_send![alloc,initWithWindowScene:scene];
        let root: Id = msg_send![class!(UIViewController), new];
        let alloc: Id = msg_send![class!(AnimeTable), alloc];
        let vc: Id = msg_send![alloc,initWithStyle:0isize];
        let defaults: Id = msg_send![class!(NSUserDefaults), standardUserDefaults];
        let raw: Id = msg_send![defaults,stringForKey:ns("saved.v1")];
        let saved = serde_json::from_str(&text(raw)).unwrap_or_default();
        APP.with_borrow_mut(|a| {
            a.window = win;
            a.controller = vc;
            a.saved = saved;
        });
        VIEWS.set(Some(layout(root, vc)));
        let center: Id = msg_send![class!(NSNotificationCenter), defaultCenter];
        let _: () = msg_send![center,addObserver:vc,selector:sel!(transparencyChanged:),name:UIAccessibilityReduceTransparencyStatusDidChangeNotification,object:null_mut::<AnyObject>()];
        let _: () = msg_send![win,setRootViewController:root];
        let _: () = msg_send![root, release];
        let _: () = msg_send![vc, release];
        appearance::load();
        let _: () = msg_send![win, makeKeyAndVisible];
    }
    perform(Action::Home);
    update::startup();
}
extern "C-unwind" fn disconnect(_: Id, _: Sel, _: Id) {
    player::stop();
    covers::clear_pending();
    let (win, vc) = APP.with_borrow_mut(|a| {
        a.generation += 1;
        a.pages.clear();
        (
            std::mem::take(&mut a.window),
            std::mem::take(&mut a.controller),
        )
    });
    unsafe {
        let center: Id = msg_send![class!(NSNotificationCenter), defaultCenter];
        let _: () = msg_send![center,removeObserver:vc];
        if let Some(chrome) = VIEWS.take() {
            let _: () = msg_send![chrome.site, release];
            let _: () = msg_send![chrome.search, release];
        }
        let _: () = msg_send![win, release];
    }
}
pub(super) fn register(table: &mut ClassBuilder) {
    // Selectors and signatures match UIControl, NSNotificationCenter and
    // UIWindowSceneDelegate. Scene creation is configured in Info.plist.
    unsafe {
        panels::register(table);
        table.add_method(sel!(home:), home as Cmd);
        table.add_method(sel!(catalogue:), catalogue_tab as Cmd);
        table.add_method(sel!(latest:), latest as Cmd);
        table.add_method(sel!(manga:), manga as Cmd);
        table.add_method(sel!(find:), find as Cmd);
        table.add_method(sel!(list:), list as Cmd);
        table.add_method(sel!(toggleGlass:), toggle as Cmd);
        table.add_method(sel!(transparencyChanged:), accessibility as Cmd);
        let mut scene = ClassBuilder::new(c"AnimeScene", class!(UIResponder)).unwrap();
        scene.add_protocol(AnyProtocol::get(c"UIWindowSceneDelegate").unwrap());
        scene.add_method(sel!(window), window as extern "C-unwind" fn(Id, Sel) -> Id);
        scene.add_method(
            sel!(scene:willConnectToSession:options:),
            connect as extern "C-unwind" fn(Id, Sel, Id, Id, Id),
        );
        scene.add_method(sel!(sceneDidDisconnect:), disconnect as Cmd);
        scene.register();
    }
}
