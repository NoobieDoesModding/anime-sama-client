use super::*;
use std::io::{self, Read};

pub(super) fn link() -> Row {
    let detail = load().ok().and_then(|items| {
        items.first().map(|last| format!("{} · {} · {} entrées", last.name, last.subtitle(), items.len()))
    }).unwrap_or_else(|| "Revoir un épisode ou importer une sauvegarde JSON".into());
    Row(
        "Historique".into(),
        detail,
        Action::History,
    )
}

fn load() -> io::Result<Vec<Visit>> {
    unsafe {
        let defaults: Id = msg_send![class!(NSUserDefaults), standardUserDefaults];
        let raw: Id = msg_send![defaults,stringForKey:ns("history.v1")];
        if raw.is_null() {
            Ok(vec![])
        } else {
            history::parse(text(raw).as_bytes())
        }
    }
}

fn save(visits: &[Visit]) {
    let json = history::backup(visits).to_string();
    unsafe {
        let defaults: Id = msg_send![class!(NSUserDefaults), standardUserDefaults];
        let _: () = msg_send![defaults,setObject:ns(&json),forKey:ns("history.v1")];
    }
    APP.with_borrow_mut(|a| {
        for p in &mut a.pages {
            if p.0 == "Historique" {
                *p = page();
            } else if p.0 == "Ma liste" && matches!(p.1.first(), Some(Row(_, _, Action::History))) {
                p.1[0] = link();
            }
        }
    });
}

pub(super) fn record(mut visit: Visit) {
    if let Ok(mut items) = load() {
        visit.time = history::now();
        history::record(&mut items, visit);
        save(&items);
    }
}

pub(super) fn page() -> Page {
    let mut rows = vec![Row(
        "Importer un fichier JSON".into(),
        "Historique Anime-Sama uniquement".into(),
        Action::ImportHistory,
    )];
    rows.push(Row(
        "Exporter l’historique".into(),
        "Enregistrer ou partager le fichier JSON".into(),
        Action::ExportHistory,
    ));
    match load() {
        Ok(items) if items.is_empty() => rows.push(Row(
            "Aucun épisode visionné.".into(),
            String::new(),
            Action::None,
        )),
        Ok(items) => rows.extend(items.into_iter().map(|v| {
            Row(
                v.name.clone(),
                v.subtitle(),
                if v.chapter() {
                    Action::Chapter(v.season)
                } else {
                    Action::Play(Box::new(v))
                },
            )
        })),
        Err(_) => rows.push(Row(
            "Historique illisible".into(),
            String::new(),
            Action::None,
        )),
    }
    Page("Historique".into(), rows)
}

pub(super) fn export() {
    if !load().is_ok_and(|items| {
        update::share(
            "anime-sama-historique.json",
            history::backup(&items).to_string().as_bytes(),
        )
    }) {
        APP.with_borrow_mut(|a| {
            if let Some(p) = a.pages.last_mut().filter(|p| p.0 == "Historique") {
                p.1[1].1 = "Export impossible.".into();
            }
        });
        render();
    }
}

pub(super) fn pick() {
    let vc = APP.with_borrow(|a| a.controller);
    unsafe {
        let types: Id = msg_send![class!(NSArray),arrayWithObject:ns("public.json")];
        let alloc: Id = msg_send![class!(UIDocumentPickerViewController), alloc];
        let picker: Id = msg_send![alloc,initWithDocumentTypes:types,inMode:0usize];
        let _: () = msg_send![picker,setDelegate:vc];
        let _: () = msg_send![vc,presentViewController:picker,animated:Bool::YES,completion:null_mut::<c_void>()];
        let _: () = msg_send![picker, release];
    }
}

fn import(path: String) -> io::Result<usize> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(history::MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    let mut items = load()?;
    let count = history::merge(&mut items, history::parse(&bytes)?);
    save(&items);
    Ok(count)
}

extern "C-unwind" fn picked(_: Id, _: Sel, _: Id, url: Id) {
    let path: Id = unsafe { msg_send![url, path] };
    let result = match import(text(path)) {
        Ok(n) => format!("Entrées ajoutées · {n}"),
        Err(_) => "Fichier illisible ou historique invalide.".into(),
    };
    APP.with_borrow_mut(|a| {
        if let Some(p) = a.pages.last_mut().filter(|p| p.0 == "Historique") {
            p.1[0].1 = result;
        }
    });
    render();
}

extern "C-unwind" fn picked_many(vc: Id, cmd: Sel, picker: Id, urls: Id) {
    let url: Id = unsafe { msg_send![urls, firstObject] };
    if !url.is_null() {
        picked(vc, cmd, picker, url);
    }
}

pub(super) unsafe fn register(table: &mut ClassBuilder) {
    type Pick = extern "C-unwind" fn(Id, Sel, Id, Id);
    unsafe {
        table.add_method(sel!(documentPicker:didPickDocumentAtURL:), picked as Pick);
        table.add_method(
            sel!(documentPicker:didPickDocumentsAtURLs:),
            picked_many as Pick,
        );
    }
}
