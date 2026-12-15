//! UIKit selectors use the arm64 Objective-C ABI. UIKit objects stay on the
//! main thread. The worker sends only owned Rust data back through libdispatch.
use super::*;
mod appearance;
#[cfg(feature = "modern")]
mod modern;
mod player;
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
    Page(
        "Ma liste".into(),
        s.iter()
            .map(|(slug, name)| {
                Row(
                    name.clone(),
                    String::new(),
                    Action::Details(slug.clone(), None),
                )
            })
            .collect(),
    )
}
fn render() {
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
        #[cfg(feature = "modern")]
        modern::update(&title);
        #[cfg(not(feature = "modern"))]
        let _: () = msg_send![vc,setTitle:ns(&title)];
        let table: Id = msg_send![vc, tableView];
        let _: () = msg_send![table, reloadData];
    }
}
fn perform(action: Action) {
    if update::handle(&action) || matches!(action, Action::None) {
        return;
    }
    let generation = APP.with_borrow_mut(|a| {
        a.generation += 1;
        a.busy = false;
        a.generation
    });
    match action {
        #[cfg(feature = "modern")]
        Action::Glass => return,
        Action::Appearance => {
            APP.with_borrow_mut(|a| a.pages.push(theme::gallery()));
            render();
            appearance::top();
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
            APP.with_borrow_mut(|a| a.pages.push(page));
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
        Ok(Output::Video(url)) => {
            let Err(message) = player::present(&url) else {
                render();
                return;
            };
            APP.with_borrow_mut(|a| {
                a.pages.push(Page(
                    "Lecture indisponible".into(),
                    vec![Row("Retour".into(), message.into(), Action::Back)],
                ))
            });
        }
    }
    render();
    #[cfg(feature = "modern")]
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
    perform(Action::Search(query, 1));
}
extern "C-unwind" fn count(_: Id, _: Sel, _: Id, _: isize) -> isize {
    APP.with_borrow(|a| a.pages.last().map_or(0, |p| p.1.len().max(1) as isize))
}
fn index(path: Id) -> usize {
    unsafe { msg_send![path, row] }
}
extern "C-unwind" fn cell(_: Id, _: Sel, table: Id, path: Id) -> Id {
    let i = index(path);
    #[cfg(feature = "modern")]
    if APP.with_borrow(|a| {
        matches!(
            a.pages.last().and_then(|p| p.1.get(i)),
            Some(Row(_, _, Action::Glass))
        )
    }) {
        return modern::settings_cell(table);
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
    #[cfg(feature = "modern")]
    {
        modern::row(table, i, &title, &hint, accessory, preview)
    }
    #[cfg(not(feature = "modern"))]
    unsafe {
        let key = ns(if preview.is_some() { "theme" } else { "anime" });
        let mut cell: Id = msg_send![table,dequeueReusableCellWithIdentifier:key];
        if cell.is_null() {
            let alloc: Id = msg_send![class!(UITableViewCell), alloc];
            let new: Id = msg_send![alloc,initWithStyle:3isize,reuseIdentifier:key];
            cell = msg_send![new, autorelease];
        }
        let label: Id = msg_send![cell, textLabel];
        let detail: Id = msg_send![cell, detailTextLabel];
        let _: () = msg_send![label,setText:ns(&title)];
        let _: () = msg_send![detail,setText:ns(&hint)];
        let p = appearance::palette();
        let _: () = msg_send![label,setTextColor:appearance::color(if accessory == 3 {p.accent} else {p.ink})];
        let _: () = msg_send![detail,setTextColor:appearance::color(p.muted)];
        let _: () = msg_send![cell,setBackgroundColor:appearance::color(if accessory == 3 {p.panel} else {p.surface})];
        if let Some(id) = preview {
            let image: Id = msg_send![cell, imageView];
            let _: () = msg_send![image,setImage:appearance::image(id)];
            let layer: Id = msg_send![image, layer];
            let _: () = msg_send![layer,setCornerRadius:10f64];
            let _: () = msg_send![image,setClipsToBounds:Bool::YES];
        }
        let _: () = msg_send![cell,setAccessoryType:accessory];
        cell
    }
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
#[cfg(not(feature = "modern"))]
extern "C-unwind" fn launch(_: Id, _: Sel, _: Id, _: Id) -> Bool {
    unsafe {
        let screen: Id = msg_send![class!(UIScreen), mainScreen];
        let bounds: Rect = msg_send![screen, bounds];
        let alloc: Id = msg_send![class!(UIWindow), alloc];
        let win: Id = msg_send![alloc,initWithFrame:bounds];
        let vc: Id = msg_send![class!(AnimeTable), new];
        let defaults: Id = msg_send![class!(NSUserDefaults), standardUserDefaults];
        let raw: Id = msg_send![defaults,stringForKey:ns("saved.v1")];
        let list = serde_json::from_str(&text(raw)).unwrap_or_default();
        APP.with_borrow_mut(|a| {
            a.window = win;
            a.controller = vc;
            a.saved = list;
        });
        let nav: Id = msg_send![class!(UINavigationController), alloc];
        let nav: Id = msg_send![nav,initWithRootViewController:vc];
        let item: Id = msg_send![vc, navigationItem];
        for (left, name, action) in [
            (true, "Retour", sel!(back:)),
            (false, "Ma liste", sel!(saved:)),
        ] {
            let button: Id = msg_send![class!(UIBarButtonItem), alloc];
            let button: Id =
                msg_send![button,initWithTitle:ns(name),style:0isize,target:vc,action:action];
            if left {
                let _: () = msg_send![item,setLeftBarButtonItem:button];
            } else {
                let alloc: Id = msg_send![class!(UIBarButtonItem), alloc];
                let settings: Id = msg_send![alloc,initWithTitle:ns("⚙︎"),style:0isize,target:vc,action:sel!(settings:)];
                let _: () = msg_send![settings,setAccessibilityLabel:ns("Réglages")];
                let items: Id = msg_send![class!(NSMutableArray),arrayWithObject:button];
                let _: () = msg_send![items,addObject:settings];
                let _: () = msg_send![item,setRightBarButtonItems:items];
                let _: () = msg_send![settings, release];
            }
            let _: () = msg_send![button, release];
        }
        let table: Id = msg_send![vc, tableView];
        let bar: Id = msg_send![class!(UISearchBar), new];
        let _: () = msg_send![bar,setPlaceholder:ns("Rechercher un anime")];
        let _: () = msg_send![bar,setDelegate:vc];
        let _: () = msg_send![bar, sizeToFit];
        let _: () = msg_send![table,setTableHeaderView:bar];
        let _: () = msg_send![table,setRowHeight:62f64];
        let _: () = msg_send![bar, release];
        let _: () = msg_send![win,setRootViewController:nav];
        let _: () = msg_send![nav, release];
        let _: () = msg_send![vc, release];
        appearance::load();
        let _: () = msg_send![win, makeKeyAndVisible];
    }
    perform(Action::Home);
    update::startup();
    Bool::YES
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
        #[cfg(feature = "modern")]
        modern::register(&mut table);
        table.register();
        let mut app = ClassBuilder::new(c"AnimeDelegate", class!(UIResponder)).unwrap();
        app.add_protocol(objc2::runtime::AnyProtocol::get(c"UIApplicationDelegate").unwrap());
        #[cfg(not(feature = "modern"))]
        {
            app.add_method(sel!(window), window as extern "C-unwind" fn(Id, Sel) -> Id);
            app.add_method(
                sel!(application:didFinishLaunchingWithOptions:),
                launch as extern "C-unwind" fn(Id, Sel, Id, Id) -> Bool,
            );
        }
        app.register();
        UIApplicationMain(argc, argv, null_mut(), ns("AnimeDelegate"))
    })
}
