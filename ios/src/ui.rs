//! UIKit selectors use the arm64 Objective-C ABI. UIKit objects stay on the
//! main thread. The worker sends only owned Rust data back through libdispatch.
use super::*;
use anime_sama::history;
mod appearance;
mod modern;
mod player;
mod recent;
mod update;
use objc2::{
    class, msg_send,
    rc::autoreleasepool,
    runtime::{AnyObject, Bool, ClassBuilder, Sel},
    sel,
};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    ffi::{CStr, CString, c_char, c_void},
    ptr::null_mut,
};

// UIKit uses a four-double homogeneous aggregate for CGRect on arm64.
#[repr(C)]
struct Rect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}
// SAFETY: arm64 CGFloat is double and both nested pairs are contiguous.
unsafe impl objc2::encode::Encode for Rect {
    const ENCODING: objc2::encode::Encoding = {
        use objc2::encode::Encoding::{Double, Struct};
        Struct(
            "CGRect",
            &[
                Struct("CGPoint", &[Double, Double]),
                Struct("CGSize", &[Double, Double]),
            ],
        )
    };
}

type Id = *mut AnyObject;
type Cmd = extern "C-unwind" fn(Id, Sel, Id);
type Saved = BTreeMap<String, String>;

unsafe extern "C" {
    fn UIApplicationMain(argc: i32, argv: *mut *mut c_char, principal: Id, delegate: Id) -> i32;
    static _dispatch_main_q: u8;
    fn dispatch_time(when: u64, delta: i64) -> u64;
    fn dispatch_after_f(
        when: u64,
        queue: *const u8,
        ctx: *mut c_void,
        callback: extern "C" fn(*mut c_void),
    );
    fn dispatch_async_f(queue: *const u8, ctx: *mut c_void, callback: extern "C" fn(*mut c_void));
}

struct State {
    controller: Id,
    window: Id,
    pages: Vec<Page>,
    saved: Saved,
    generation: u64,
    busy: bool,
}
thread_local! {
    static APP:RefCell<State>=const {RefCell::new(State{
        controller:null_mut(),window:null_mut(),pages:Vec::new(),saved:BTreeMap::new(),generation:0,busy:false
    })};
}

fn ns(s: &str) -> Id {
    let s = CString::new(s.replace('\0', "")).unwrap();
    unsafe { msg_send![class!(NSString),stringWithUTF8String:s.as_ptr()] }
}
fn text(s: Id) -> String {
    if s.is_null() {
        return String::new();
    }
    unsafe {
        let p: *const c_char = msg_send![s, UTF8String];
        if p.is_null() {
            String::new()
        } else {
            CStr::from_ptr(p).to_string_lossy().into_owned()
        }
    }
}
fn saved_list(s: &Saved) -> Page {
    let cards = s.iter().map(|(slug, name)| catalogue::Card {
        name: name.clone(),
        slug: slug.clone(),
        hint: String::new(),
        scan: None,
        image: modern::saved_image(slug),
    });
    let mut rows = catalogue::grid(cards);
    if rows.is_empty() {
        rows.push(Row(
            "Ta liste est vide.".into(),
            "Ajoute un titre depuis sa fiche.".into(),
            Action::None,
        ));
    }
    rows.insert(0, recent::link());
    Page("Ma liste".into(), rows)
}
// Keep at most one update pending. UIKit owns the animation between samples.
thread_local! {
    static REFRESH_PENDING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
fn active_download() -> Option<u64> {
    APP.with_borrow(|a| {
        if a.busy {
            return None;
        }
        match &a.pages.last()?.1.get(1)?.2 {
            Action::Transfer(id, _) => Some(*id),
            _ => None,
        }
    })
}
fn schedule_progress() {
    if active_download().is_none() || REFRESH_PENDING.with(|flag| flag.replace(true)) {
        return;
    }
    unsafe {
        dispatch_after_f(
            dispatch_time(0, 500_000_000),
            &raw const _dispatch_main_q,
            null_mut(),
            refresh_progress,
        );
    }
}
extern "C" fn refresh_progress(_: *mut c_void) {
    REFRESH_PENDING.with(|flag| flag.set(false));
    let Some(id) = active_download() else { return };
    let Ok(mut queue) = TRANSFERS.try_lock() else {
        return schedule_progress();
    };
    let current = queue.current("", 0);
    drop(queue);
    let Some((_, t, count)) = current.filter(|(key, _, _)| *key == id) else {
        perform(Action::Offline);
        return;
    };
    let vc = APP.with_borrow_mut(|a| {
        if let Some(row) = a.pages.last_mut().and_then(|p| p.1.first_mut()) {
            row.0 = format!("{} · {:.0} %", t.name, t.fraction() * 100.);
            row.1 = format!("{count} en file · {:.2} Mio/s · ≈ {} s", t.speed(), t.eta());
        }
        a.controller
    });
    unsafe {
        let table: Id = msg_send![vc, tableView];
        let index: Id = msg_send![class!(NSIndexPath), indexPathForRow:0isize inSection:0isize];
        let cell: Id = msg_send![table, cellForRowAtIndexPath:index];
        if !cell.is_null() {
            let bar: Id = msg_send![cell, accessoryView];
            if !bar.is_null() {
                let _: () = msg_send![bar,setProgress:t.fraction() animated:Bool::YES];
            }
            let config: Id = msg_send![cell, contentConfiguration];
            if !config.is_null() {
                let copy: Id = msg_send![config, copy];
                APP.with_borrow(|a| {
                    if let Some(row) = a.pages.last().and_then(|p| p.1.first()) {
                        let _: () = msg_send![copy,setText:ns(&row.0)];
                        let _: () = msg_send![copy,setSecondaryText:ns(&row.1)];
                    }
                });
                let _: () = msg_send![cell,setContentConfiguration:copy];
                let _: () = msg_send![copy, release];
            }
        }
    }
    schedule_progress();
}
fn render() {
    schedule_progress();
    let (vc, title) = APP.with_borrow(|a| {
        (
            a.controller,
            if a.busy {
                "Chargement…".into()
            } else {
                a.pages.last().map(|p| p.0.clone()).unwrap_or_default()
            },
        )
    });
    unsafe {
        modern::update(&title);
        let table: Id = msg_send![vc, tableView];
        let _: () = msg_send![table, reloadData];
    }
}
fn perform(action: Action) {
    if matches!(action, Action::Panel(_)) {
        return;
    }
    if update::handle(&action) || matches!(action, Action::None) {
        return;
    }
    let generation = APP.with_borrow_mut(|a| {
        a.generation += 1;
        a.busy = false;
        a.generation
    });
    match action {
        Action::Glass => return,
        Action::Site => return modern::edit_site(),
        Action::SaveSite => return modern::save_site(false),
        Action::ResetSite => return modern::save_site(true),
        Action::History => {
            let page = recent::page();
            APP.with_borrow_mut(|a| a.pages.push(page));
            render();
            modern::top();
            return;
        }
        Action::ImportHistory => return recent::pick(),
        Action::ExportHistory => return recent::export(),
        Action::Chapter(url) => {
            unsafe {
                let target: Id = msg_send![class!(NSURL),URLWithString:ns(url.as_str())];
                let app: Id = msg_send![class!(UIApplication), sharedApplication];
                let options: Id = msg_send![class!(NSDictionary), dictionary];
                let _: () = msg_send![app,openURL:target,options:options,completionHandler:null_mut::<c_void>()];
            }
            return;
        }
        Action::Appearance => {
            let gallery = catalogue::gallery();
            APP.with_borrow_mut(|a| a.pages.push(gallery));
            render();
            modern::top();
            return;
        }
        Action::Theme(id) => appearance::select(id),
        Action::Back => APP.with_borrow_mut(|a| {
            if a.pages.len() > 1 {
                a.pages.pop();
            }
        }),
        Action::Save(slug, name) => {
            let json = APP.with_borrow_mut(|a| {
                modern::remember_image(&slug, a.pages.last(), !a.saved.contains_key(&slug));
                if a.saved.remove(&slug).is_none() {
                    a.saved.insert(slug, name);
                }
                for page in &mut a.pages {
                    if page.0 == "Ma liste" {
                        *page = saved_list(&a.saved);
                    }
                }
                serde_json::to_string(&a.saved).unwrap()
            });
            unsafe {
                let defaults: Id = msg_send![class!(NSUserDefaults), standardUserDefaults];
                let _: () = msg_send![defaults,setObject:ns(&json),forKey:ns("saved.v1")];
            }
        }
        request => {
            let in_place = matches!(
                request,
                Action::Details(..) | Action::Episodes(..) | Action::Play(..)
            );
            APP.with_borrow_mut(|a| a.busy = true);
            std::thread::spawn(move || {
                let response = Box::new((generation, fetch(request)));
                // Ownership transfers exactly once to complete on the main queue.
                unsafe {
                    dispatch_async_f(
                        &raw const _dispatch_main_q,
                        Box::into_raw(response).cast(),
                        complete,
                    );
                }
            });
            if in_place {
                modern::loading();
                return;
            }
        }
    }
    render();
}
extern "C" fn complete(ptr: *mut c_void) {
    let (generation, result) =
        unsafe { *Box::from_raw(ptr.cast::<(u64, Result<Output, Error>)>()) };
    if !APP.with_borrow_mut(|a| {
        if generation != a.generation {
            return false;
        }
        a.busy = false;
        true
    }) {
        return;
    }
    match result {
        Ok(Output::Page(mut page)) => {
            update::decorate(&mut page);
            APP.with_borrow_mut(|a| {
                if page.0 == "Hors ligne" && a.pages.last().is_some_and(|p| p.0 == page.0) {
                    a.pages.pop();
                }
                a.pages.push(page)
            });
        }
        Err(_) => APP.with_borrow_mut(|a| {
            a.pages.push(Page(
                "Indisponible".into(),
                vec![Row(
                    "Retour".into(),
                    "Vérifie la connexion ou essaie une autre langue.".into(),
                    if a.pages.is_empty() {
                        Action::Home
                    } else {
                        Action::Back
                    },
                )],
            ))
        }),
        Ok(Output::Video(url, visit)) => {
            let Err(message) = player::present(&url, visit) else {
                render();
                return;
            };
            crate::local::stop();
            APP.with_borrow_mut(|a| {
                a.pages.push(Page(
                    "Lecture indisponible".into(),
                    vec![Row("Retour".into(), message.into(), Action::Back)],
                ))
            });
        }
    }
    render();
    modern::top();
}

extern "C-unwind" fn back(_: Id, _: Sel, _: Id) {
    if APP.with_borrow(|a| a.pages.len() < 2) {
        APP.with_borrow_mut(|a| a.pages.clear());
        perform(Action::Home)
    } else {
        perform(Action::Back)
    }
}
extern "C-unwind" fn saved(_: Id, _: Sel, _: Id) {
    APP.with_borrow_mut(|a| {
        a.generation += 1;
        a.busy = false;
        if a.pages.last().is_none_or(|p| p.0 != "Ma liste") {
            a.pages.push(saved_list(&a.saved));
        }
    });
    render();
}
extern "C-unwind" fn search(_: Id, _: Sel, bar: Id) {
    let query = unsafe {
        let _: Bool = msg_send![bar, resignFirstResponder];
        text(msg_send![bar, text])
    };
    if modern::editing_site() {
        modern::save_site(false);
    } else {
        perform(Action::Search(query, 1));
    }
}
extern "C-unwind" fn count(_: Id, _: Sel, _: Id, _: isize) -> isize {
    APP.with_borrow(|a| a.pages.last().map_or(0, |p| p.1.len().max(1) as isize))
}
fn index(path: Id) -> usize {
    unsafe { msg_send![path, row] }
}
extern "C-unwind" fn cell(_: Id, _: Sel, table: Id, path: Id) -> Id {
    let i = index(path);
    if APP.with_borrow(|a| {
        matches!(
            a.pages.last().and_then(|p| p.1.get(i)),
            Some(Row(_, _, Action::Glass))
        )
    }) {
        return modern::settings_cell(table);
    }
    if let Some(cell) = modern::panel_cell(table, i) {
        return cell;
    }
    let (title, hint, accessory, preview) = APP.with_borrow(|a| {
        let Some(row) = a.pages.last().and_then(|p| p.1.get(i)) else {
            return ("Aucun titre".into(), String::new(), 0isize, None);
        };
        let name = match &row.2 {
            Action::Save(slug, _) => if a.saved.contains_key(slug) {
                "Retirer de ma liste"
            } else {
                "Ajouter à ma liste"
            }
            .into(),
            _ => row.0.clone(),
        };
        let preview = appearance::preview(&row.2);
        let hint = if matches!(row.2, Action::Appearance) {
            appearance::name().into()
        } else {
            row.1.clone()
        };
        let accessory = match row.2 {
            Action::Theme(_) if preview.is_some_and(|(_, active)| active) => 3,
            Action::Theme(_) | Action::None | Action::Save(..) => 0,
            _ => 1,
        };
        (name, hint, accessory, preview.map(|(id, _)| id))
    });
    modern::row(table, i, &title, &hint, accessory, preview)
}
extern "C-unwind" fn select(_: Id, _: Sel, table: Id, path: Id) {
    unsafe {
        let _: () = msg_send![table,deselectRowAtIndexPath:path,animated:Bool::YES];
    }
    let i = index(path);
    let action = APP.with_borrow(|a| {
        if a.busy {
            None
        } else {
            a.pages.last()?.1.get(i).map(|r| r.2.clone())
        }
    });
    if let Some(action) = action {
        perform(action);
    }
}
extern "C-unwind" fn window(_: Id, _: Sel) -> Id {
    APP.with_borrow(|a| a.window)
}
// Registered callbacks follow UITableViewDelegate/DataSource and UIApplicationDelegate.
#[unsafe(export_name = "main")]
pub extern "C" fn start(argc: i32, argv: *mut *mut c_char) -> i32 {
    autoreleasepool(|_| unsafe {
        let mut table = ClassBuilder::new(c"AnimeTable", class!(UITableViewController)).unwrap();
        table.add_protocol(objc2::runtime::AnyProtocol::get(c"UISearchBarDelegate").unwrap());
        table.add_method(sel!(settings:), appearance::settings as Cmd);
        table.add_method(sel!(traitCollectionDidChange:), appearance::traits as Cmd);
        table.add_method(sel!(updates:), update::open as Cmd);
        table.add_method(sel!(back:), back as Cmd);
        table.add_method(sel!(saved:), saved as Cmd);
        table.add_method(sel!(checkPlayback:), player::check as Cmd);
        recent::register(&mut table);
        table.add_method(sel!(searchBarSearchButtonClicked:), search as Cmd);
        table.add_method(
            sel!(viewDidAppear:),
            player::returned as extern "C-unwind" fn(Id, Sel, Bool),
        );
        table.add_method(
            sel!(tableView:numberOfRowsInSection:),
            count as extern "C-unwind" fn(Id, Sel, Id, isize) -> isize,
        );
        table.add_method(
            sel!(tableView:cellForRowAtIndexPath:),
            cell as extern "C-unwind" fn(Id, Sel, Id, Id) -> Id,
        );
        table.add_method(
            sel!(tableView:didSelectRowAtIndexPath:),
            select as extern "C-unwind" fn(Id, Sel, Id, Id),
        );
        modern::register(&mut table);
        table.register();
        let mut app = ClassBuilder::new(c"AnimeDelegate", class!(UIResponder)).unwrap();
        app.add_protocol(objc2::runtime::AnyProtocol::get(c"UIApplicationDelegate").unwrap());
        app.register();
        UIApplicationMain(argc, argv, null_mut(), ns("AnimeDelegate"))
    })
}
