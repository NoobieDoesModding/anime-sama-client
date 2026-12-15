//! Shared UIKit appearance for the two iOS editions.
use super::*;
use std::cell::Cell;

const PREF: &str = "appearance.theme.v1";

thread_local! {
    static MODE: Cell<u8> = const { Cell::new(theme::AUTO) };
    static COLORS: Cell<&'static theme::Palette> = Cell::new(theme::resolve(theme::AUTO, false));
}

pub(super) fn palette() -> &'static theme::Palette {
    COLORS.get()
}

pub(super) fn color(hex: &str) -> Id {
    let [r, g, b] = theme::rgb(hex);
    unsafe { msg_send![class!(UIColor),colorWithRed:r,green:g,blue:b,alpha:1f64] }
}

pub(super) fn load() {
    unsafe {
        let defaults: Id = msg_send![class!(NSUserDefaults), standardUserDefaults];
        let value: isize = msg_send![defaults,integerForKey:ns(PREF)];
        apply(theme::preference(value));
    }
}

pub(super) fn select(id: u8) {
    if MODE.get() == id {
        return;
    }
    unsafe {
        let defaults: Id = msg_send![class!(NSUserDefaults), standardUserDefaults];
        let _: () = msg_send![defaults,setInteger:isize::from(id),forKey:ns(PREF)];
    }
    apply(id);
}

fn night(win: Id) -> bool {
    unsafe {
        let traits: Id = msg_send![win, traitCollection];
        let supported: Bool = msg_send![traits,respondsToSelector:sel!(userInterfaceStyle)];
        supported.as_bool() && {
            let style: isize = msg_send![traits, userInterfaceStyle];
            style == 2
        }
    }
}

fn apply(id: u8) {
    let win = APP.with_borrow(|a| a.window);
    MODE.set(id);
    unsafe {
        // Before iOS 13 only the explicit palette and bar styles are available.
        let supported: Bool =
            msg_send![win,respondsToSelector:sel!(setOverrideUserInterfaceStyle:)];
        if supported.as_bool() {
            let style = match id {
                theme::AUTO => 0isize,
                _ if theme::resolve(id, false).dark => 2,
                _ => 1,
            };
            let _: () = msg_send![win,setOverrideUserInterfaceStyle:style];
        }
    }
    paint(theme::resolve(id, night(win)));
}

pub(super) extern "C-unwind" fn traits(vc: Id, _: Sel, previous: Id) {
    unsafe {
        let _: () =
            msg_send![super(vc, class!(UITableViewController)),traitCollectionDidChange:previous];
    }
    let win = APP.with_borrow(|a| a.window);
    if win.is_null() || MODE.get() != theme::AUTO || APP.with_borrow(|a| a.controller != vc) {
        return;
    }
    let p = theme::resolve(theme::AUTO, night(win));
    if p.id != palette().id {
        paint(p);
        let table: Id = unsafe { msg_send![vc, tableView] };
        let _: () = unsafe { msg_send![table, reloadData] };
    }
}

fn paint(p: &'static theme::Palette) {
    COLORS.set(p);
    let (win, vc) = APP.with_borrow(|a| (a.window, a.controller));
    unsafe {
        let table: Id = msg_send![vc, tableView];
        let _: () = msg_send![win,setTintColor:color(p.accent)];
        let _: () = msg_send![table,setBackgroundColor:color(p.background)];
        let _: () = msg_send![table,setSeparatorColor:color(p.panel)];
        #[cfg(not(feature = "modern"))]
        {
            let nav: Id = msg_send![vc, navigationController];
            let bar: Id = msg_send![nav, navigationBar];
            let search: Id = msg_send![table, tableHeaderView];
            for v in [bar, search] {
                let _: () = msg_send![v,setBarStyle:if p.dark {1isize} else {0isize}];
                let _: () = msg_send![v,setBarTintColor:color(p.surface)];
                let _: () = msg_send![v,setTintColor:color(p.accent)];
            }
        }
        #[cfg(feature = "modern")]
        modern::apply();
    }
}

pub(super) extern "C-unwind" fn settings(_: Id, _: Sel, _: Id) {
    APP.with_borrow_mut(|a| {
        a.generation += 1;
        a.busy = false;
        if matches!(
            a.pages.last().and_then(|p| p.1.first()),
            Some(Row(_, _, Action::Theme(_) | Action::ToggleUpdates))
        ) {
            a.pages.pop();
        }
        if !matches!(
            a.pages.last().and_then(|p| p.1.first()),
            Some(Row(_, _, Action::Appearance))
        ) {
            a.pages.push(theme::settings());
        }
    });
    render();
    top();
}

pub(super) fn top() {
    #[cfg(feature = "modern")]
    modern::top();
    #[cfg(not(feature = "modern"))]
    unsafe {
        let table: Id = msg_send![APP.with_borrow(|a| a.controller), tableView];
        let path: Id = msg_send![class!(NSIndexPath),indexPathForRow:0isize,inSection:0isize];
        let _: () =
            msg_send![table,scrollToRowAtIndexPath:path,atScrollPosition:1isize,animated:Bool::NO];
    }
}

pub(super) fn preview(action: &Action) -> Option<(u8, bool)> {
    match action {
        Action::Appearance => Some((MODE.get(), false)),
        Action::Theme(id) => Some((*id, MODE.get() == *id)),
        _ => None,
    }
}

pub(super) fn name() -> &'static str {
    if MODE.get() == theme::AUTO {
        "Automatique"
    } else {
        palette().name
    }
}

pub(super) fn image(id: u8) -> Id {
    unsafe { msg_send![class!(UIImage),imageNamed:ns(&format!("theme{id}@3x.png"))] }
}
