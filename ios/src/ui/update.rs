//! Shared by both UI editions. Unsigned IPAs are handed to the system share
//! sheet for signing outside the app. No provisioning credentials are used.
use super::*;
use anime_sama::updates::{self, Edition, Release, VERSION};

const EDITION: Edition = if cfg!(feature = "modern") {
    Edition::Ios16
} else {
    Edition::Ios10
};
const DISABLED: &str = "updates.disabled";
const CHECKED: &str = "updates.lastCheck";
#[derive(Default)]
struct Status {
    busy: bool,
    available: Option<Release>,
    message: String,
}
thread_local! {static STATUS:RefCell<Status>=RefCell::new(Status::default());}
fn defaults() -> Id {
    unsafe { msg_send![class!(NSUserDefaults), standardUserDefaults] }
}
fn automatic() -> bool {
    let disabled: Bool = unsafe { msg_send![defaults(),boolForKey:ns(DISABLED)] };
    !disabled.as_bool()
}
fn now() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}

fn page() -> Page {
    let mut rows = vec![Row(
        "Vérification quotidienne".into(),
        if automatic() {
            "Activée"
        } else {
            "Désactivée"
        }
        .into(),
        Action::ToggleUpdates,
    )];
    STATUS.with_borrow(|s| {
        rows.push(Row(
            if s.busy {
                "Veuillez patienter…"
            } else {
                "Vérifier maintenant"
            }
            .into(),
            if s.message.is_empty() {
                format!("Version {VERSION}")
            } else {
                s.message.clone()
            },
            if s.busy {
                Action::None
            } else {
                Action::CheckUpdates
            },
        ));
        if let Some(r) = &s.available
            && !s.busy
        {
            rows.push(Row(
                format!("Télécharger {}", r.tag),
                "IPA à signer avant installation".into(),
                Action::DownloadUpdate,
            ));
        }
    });
    Page("Mises à jour".into(), rows)
}
fn refresh() {
    let visible = APP.with_borrow_mut(|a| {
        if a.controller.is_null() {
            return false;
        }
        if let Some(p) = a.pages.last_mut()
            && matches!(p.1.first(), Some(Row(_, _, Action::ToggleUpdates)))
        {
            *p = page();
            true
        } else {
            false
        }
    });
    if visible {
        render();
    }
}
pub(super) extern "C-unwind" fn open(_: Id, _: Sel, _: Id) {
    APP.with_borrow_mut(|a| {
        a.generation += 1;
        a.busy = false;
        if !matches!(
            a.pages.last().and_then(|p| p.1.first()),
            Some(Row(_, _, Action::ToggleUpdates))
        ) {
            a.pages.push(page());
        }
    });
    refresh();
    #[cfg(feature = "modern")]
    modern::top();
}

pub(super) fn startup() {
    let last: f64 = unsafe { msg_send![defaults(),doubleForKey:ns(CHECKED)] };
    if automatic() && !(0.0..86400.).contains(&(now() - last)) {
        run(false);
    }
}

pub(super) fn handle(action: &Action) -> bool {
    match action {
        Action::OpenUpdates => open(null_mut(), sel!(updates:), null_mut()),
        Action::ToggleUpdates => {
            let disable = automatic();
            unsafe {
                let _: () = msg_send![defaults(),setBool:Bool::new(disable),forKey:ns(DISABLED)];
            }
            refresh();
        }
        Action::CheckUpdates => run(false),
        Action::DownloadUpdate => run(true),
        _ => return false,
    }
    true
}

enum ResultEvent {
    Checked(std::io::Result<Option<Release>>),
    Package(Option<Vec<u8>>),
}
fn run(download: bool) {
    let Some(release) = STATUS.with_borrow_mut(|s| {
        if s.busy {
            return None;
        }
        s.busy = true;
        s.message = if download {
            "Téléchargement…"
        } else {
            "Vérification… "
        }
        .into();
        Some(s.available.clone())
    }) else {
        return;
    };
    refresh();
    std::thread::spawn(move || {
        let event = if download {
            let bytes = release
                .filter(|r| r.size <= 32 * 1024 * 1024)
                .and_then(|r| {
                    let mut buf = Vec::with_capacity(r.size as usize);
                    r.download(&mut buf, |_| {}).ok()?;
                    Some(buf)
                });
            ResultEvent::Package(bytes)
        } else {
            ResultEvent::Checked(updates::check(EDITION))
        };
        unsafe {
            dispatch_async_f(
                &raw const _dispatch_main_q,
                Box::into_raw(Box::new(event)).cast(),
                finish,
            );
        }
    });
}

pub(super) fn decorate(p: &mut Page) {
    if p.0 != "Anime-Sama" {
        return;
    }
    p.1.retain(|row| !matches!(row.2, Action::OpenUpdates));
    STATUS.with_borrow(|s| {
        if let Some(r) = &s.available {
            p.1.insert(
                0,
                Row(
                    format!("Mise à jour · {}", r.tag),
                    "Télécharger l’IPA".into(),
                    Action::OpenUpdates,
                ),
            );
        }
    });
}

extern "C" fn finish(ptr: *mut c_void) {
    let event = unsafe { *Box::from_raw(ptr.cast::<ResultEvent>()) };
    let mut package = None;
    STATUS.with_borrow_mut(|s| {
        s.busy = false;
        s.message = match event {
            ResultEvent::Checked(Ok(r)) => {
                unsafe {
                    let _: () = msg_send![defaults(),setDouble:now(),forKey:ns(CHECKED)];
                }
                s.available = r;
                if s.available.is_some() {
                    "Nouvelle version disponible"
                } else {
                    "Aucune version plus récente"
                }
            }
            ResultEvent::Checked(Err(_)) => "Vérification impossible",
            ResultEvent::Package(Some(bytes)) => {
                package = Some(bytes);
                "IPA vérifié · signature requise"
            }
            ResultEvent::Package(None) => "Téléchargement ou contrôle SHA-256 impossible",
        }
        .into();
    });
    let front = APP.with_borrow_mut(|a| {
        for p in &mut a.pages {
            decorate(p);
        }
        !a.controller.is_null() && a.pages.last().is_some_and(|p| p.0 == "Anime-Sama")
    });
    if front {
        render();
    } else {
        refresh();
    }
    if let Some(bytes) = package
        && !share(&bytes)
    {
        STATUS.with_borrow_mut(|s| s.message = "Reviens ici pour exporter l’IPA.".into());
        refresh();
    }
}
fn share(bytes: &[u8]) -> bool {
    let vc = APP.with_borrow(|a| a.controller);
    if vc.is_null() {
        return false;
    }
    unsafe {
        let shown: Id = msg_send![vc, presentedViewController];
        if !shown.is_null() {
            return false;
        }
        let manager: Id = msg_send![class!(NSFileManager), defaultManager];
        let temp: Id = msg_send![manager, temporaryDirectory];
        let file: Id = msg_send![temp,URLByAppendingPathComponent:ns(EDITION.file())];
        let data: Id = msg_send![class!(NSData),dataWithBytes:bytes.as_ptr().cast::<c_void>(),length:bytes.len()];
        let ok: Bool = msg_send![data,writeToURL:file,atomically:Bool::YES];
        if !ok.as_bool() {
            return false;
        }
        let items: Id = msg_send![class!(NSArray),arrayWithObject:file];
        let alloc: Id = msg_send![class!(UIActivityViewController), alloc];
        let sheet: Id = msg_send![alloc,initWithActivityItems:items,applicationActivities:null_mut::<AnyObject>()];
        let pop: Id = msg_send![sheet, popoverPresentationController];
        if !pop.is_null() {
            let view: Id = msg_send![vc, view];
            let rect: Rect = msg_send![view, bounds];
            let _: () = msg_send![pop,setSourceView:view];
            let _: () = msg_send![pop,setSourceRect:rect];
        }
        let _: () = msg_send![vc,presentViewController:sheet,animated:Bool::YES,completion:null_mut::<c_void>()];
        let _: () = msg_send![sheet, release];
    }
    true
}
