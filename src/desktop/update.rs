use super::*;
use anime_sama::updates::{self, Release, VERSION};
use std::path::Path;
use std::{
    fs,
    io::{self, Read},
    time::Duration,
};

enum State {
    Idle,
    Checking,
    Current,
    Available(Release),
    Download(u64),
    Installed,
    Failed(String),
}
pub struct Updater {
    state: State,
    events: Option<mpsc::Receiver<State>>,
    prompt: bool,
}
impl Updater {
    pub fn new(ctx: &Context, enabled: bool) -> Self {
        let mut this = Self {
            state: State::Idle,
            events: None,
            prompt: false,
        };
        if enabled
            && watchlist::data_dir().is_ok_and(|dir| {
                let path = dir.join("last-update-check");
                let previous = fs::metadata(path)
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|m| m.elapsed().ok());
                previous.is_none_or(|age| age >= Duration::from_secs(86400))
            })
        {
            this.check(ctx);
        }
        this
    }

    fn check(&mut self, ctx: &Context) {
        let (tx, rx) = mpsc::channel();
        self.events = Some(rx);
        self.state = State::Checking;
        let ctx = ctx.clone();
        thread::spawn(move || {
            let state = match updates::check(crate::edition()) {
                Ok(result) => {
                    if let Ok(dir) = watchlist::data_dir() {
                        let _ = fs::create_dir_all(&dir);
                        let _ = fs::write(dir.join("last-update-check"), VERSION);
                    }
                    result.map_or(State::Current, State::Available)
                }
                Err(e) => State::Failed(e.to_string()),
            };
            let _ = tx.send(state);
            ctx.request_repaint();
        });
    }

    fn install(&mut self, ctx: &Context, release: Release) {
        let (tx, rx) = mpsc::channel();
        self.events = Some(rx);
        self.state = State::Download(0);
        let ctx = ctx.clone();
        thread::spawn(move || {
            let mut pct = 0;
            let result = stage(&release, |bytes| {
                let progress = 100 * bytes / release.size;
                if progress != pct {
                    pct = progress;
                    let _ = tx.send(State::Download(progress));
                    ctx.request_repaint();
                }
            });
            let _ = tx.send(match result {
                Ok(()) => State::Installed,
                Err(e) => State::Failed(e.to_string()),
            });
            ctx.request_repaint();
        });
    }

    pub fn settings(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("Anime-Sama · {VERSION}"));
            if ui
                .add_enabled(
                    !matches!(
                        self.state,
                        State::Checking | State::Download(_) | State::Installed
                    ),
                    Button::new(tr(ui, "Vérifier maintenant", "Check now")),
                )
                .clicked()
            {
                self.check(ui.ctx());
            }
        });
        match &self.state {
            State::Available(r) => {
                if ui
                    .button(format!("{} {}", tr(ui, "Installer", "Install"), r.tag))
                    .clicked()
                {
                    self.prompt = true;
                }
            }
            State::Checking => {
                ui.label(tr(ui, "Vérification…", "Checking…"));
            }
            State::Current => {
                ui.label(tr(
                    ui,
                    "Aucune version plus récente disponible.",
                    "No newer version available.",
                ));
            }
            State::Failed(reason) => {
                ui.label(format!(
                    "{} · {reason}",
                    tr(ui, "Échec de la mise à jour", "Update failed")
                ));
                ui.hyperlink_to("GitHub", updates::RELEASES);
            }
            State::Installed => {
                ui.label(tr(
                    ui,
                    "Mise à jour installée. Relance l’application.",
                    "Update installed. Restart the app.",
                ));
            }
            _ => {}
        }
    }

    pub fn poll(&mut self, ctx: &Context) {
        if let Some(rx) = &self.events {
            for event in rx.try_iter() {
                if matches!(event, State::Available(_)) {
                    self.prompt = true;
                }
                self.state = event;
            }
            if !matches!(self.state, State::Checking | State::Download(_)) {
                self.events = None;
            }
        }
        if !self.prompt {
            return;
        }
        Modal::new(Id::new("github-update")).show(ctx, |ui| self.prompt_ui(ui, ctx));
    }

    fn prompt_ui(&mut self, ui: &mut Ui, ctx: &Context) {
        ui.set_width(405.);
        ui.heading(tr(ui, "Mise à jour", "Software update"));
        ui.add_space(10.);
        match &self.state {
            State::Available(r) => {
                ui.label(format!("{VERSION}  →  {}", r.tag));
                let filename = r.url.rsplit('/').next().unwrap_or_default();
                ui.label(format!("{filename} · {:.1} MB", r.size as f64 / 1e6));
                ScrollArea::vertical().max_height(145.).show(ui, |ui| {
                    ui.label(&r.notes);
                });
                ui.hyperlink_to("GitHub", &r.page);
                ui.add_space(8.);
                let mut start = false;
                ui.horizontal(|ui| {
                    start = ui
                        .button(tr(ui, "Télécharger et installer", "Download and install"))
                        .clicked();
                    if ui.button(tr(ui, "Plus tard", "Later")).clicked() {
                        self.prompt = false;
                    }
                });
                if start {
                    self.install(ctx, r.clone());
                }
            }
            State::Download(p) => {
                ui.add(ProgressBar::new(*p as f32 / 100.).show_percentage());
            }
            State::Installed | State::Failed(_) => {
                if let State::Failed(e) = &self.state {
                    ui.label(tr(
                        ui,
                        "Installation impossible. Téléchargement manuel disponible sur GitHub.",
                        "Install failed. You can download the release from GitHub.",
                    ));
                    ui.label(e);
                    ui.hyperlink_to("GitHub", updates::RELEASES);
                } else {
                    ui.label(tr(ui, "Installation terminée. Relance l’application pour utiliser la nouvelle version.", "Installed. Restart the app to use the new version."));
                }
                if ui.button("OK").clicked() {
                    self.prompt = false;
                }
            }
            _ => {}
        }
    }
}

// Closing the window may cancel a download, but must never interrupt the
// sequence of Windows renames between saving the old files and committing.
#[cfg(windows)]
static CLOSING: std::sync::Mutex<bool> = std::sync::Mutex::new(false);

#[cfg(windows)]
impl Drop for Updater {
    fn drop(&mut self) {
        *CLOSING.lock().unwrap_or_else(|e| e.into_inner()) = true;
    }
}

pub fn stage(release: &Release, progress: impl FnMut(u64)) -> io::Result<()> {
    let exe = std::env::current_exe()?;
    let dir = exe
        .parent()
        .ok_or_else(|| io::Error::other("No application directory"))?;
    let mut download = tempfile::NamedTempFile::new_in(dir)?;
    release.download(&mut download, progress)?;
    download.as_file().sync_all()?;
    #[cfg(windows)]
    {
        let stage = tempfile::Builder::new()
            .prefix(".anime-sama-")
            .tempdir_in(dir)?;
        let mut archive = zip::ZipArchive::new(download.reopen()?)?;
        // Never extract paths or scripts from the archive.
        let with_dll = crate::edition() != updates::Edition::Windows7;
        let names = ["anime-sama.exe", "libmpv-2.dll"];
        for &name in &names[..if with_dll { 2 } else { 1 }] {
            let item = archive.by_name(name)?;
            let len = item.size();
            if !item.is_file() || !(1024..=256 * 1024 * 1024).contains(&len) {
                return Err(io::Error::other("Invalid ZIP entry"));
            }
            let mut out = fs::File::create_new(stage.path().join(name))?;
            if io::copy(&mut item.take(len + 1), &mut out)? != len {
                return Err(io::Error::other("Incomplete ZIP entry"));
            }
            out.sync_all()?;
        }
        let closing = CLOSING.lock().unwrap_or_else(|e| e.into_inner());
        if *closing {
            return Err(io::Error::other("Installation cancelled"));
        }
        swap_windows(&exe, stage, with_dll)?;
    }
    #[cfg(not(windows))]
    install_linux(&exe, download)?;
    Ok(())
}

#[cfg(not(windows))]
fn install_linux(exe: &Path, download: tempfile::NamedTempFile) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mut header = [0; 20];
    download.reopen()?.read_exact(&mut header)?;
    if &header[..6] != b"\x7fELF\x02\x01" || header[18..] != [62, 0] {
        return Err(io::Error::other("Invalid Linux x64 executable"));
    }
    download
        .as_file()
        .set_permissions(fs::Permissions::from_mode(0o755))?;
    download.persist(exe).map_err(|e| e.error)?;
    Ok(())
}

// Rename the previous portable installation on the same volume. Keep the
// rollback files if a sharing violation prevents restoration.
#[cfg(any(windows, test))]
fn swap_windows(exe: &Path, stage: tempfile::TempDir, with_dll: bool) -> io::Result<()> {
    let dll = exe.with_file_name("libmpv-2.dll");
    let old_exe = stage.path().join("previous.exe");
    let old_dll = stage.path().join("previous.dll");
    let mut moved = 0;
    let result = (|| {
        fs::rename(exe, &old_exe)?;
        moved = 1;
        if with_dll {
            fs::rename(&dll, &old_dll)?;
            moved = 2;
            fs::rename(stage.path().join("libmpv-2.dll"), &dll)?;
            moved = 3;
        }
        fs::rename(stage.path().join("anime-sama.exe"), exe)
    })();
    if result.is_err() {
        let mut restored = true;
        if moved == 3 {
            restored &= fs::remove_file(&dll).is_ok();
        }
        if moved >= 2 {
            restored &= fs::rename(old_dll, &dll).is_ok();
        }
        if moved >= 1 {
            restored &= fs::rename(old_exe, exe).is_ok();
        }
        if !restored {
            return Err(io::Error::other(format!(
                "Backup: {}",
                stage.keep().display()
            )));
        }
    }
    result
}

#[cfg(test)]
#[test]
fn portable_update_restores_pair_if_installation_fails() {
    let root = tempfile::tempdir().unwrap();
    let exe = root.path().join("anime-sama.exe");
    let dll = root.path().join("libmpv-2.dll");
    fs::write(&exe, "old").unwrap();
    fs::write(&dll, "old").unwrap();
    for success in [false, true] {
        let stage = tempfile::tempdir_in(root.path()).unwrap();
        fs::write(stage.path().join("libmpv-2.dll"), "new").unwrap();
        if success {
            fs::write(stage.path().join("anime-sama.exe"), "new").unwrap();
        }
        assert_eq!(swap_windows(&exe, stage, true).is_ok(), success);
        for f in [&exe, &dll] {
            assert_eq!(
                fs::read_to_string(f).unwrap(),
                if success { "new" } else { "old" }
            );
        }
    }

    let stage = tempfile::tempdir_in(root.path()).unwrap();
    fs::write(stage.path().join("anime-sama.exe"), "legacy").unwrap();
    swap_windows(&exe, stage, false).unwrap();
    assert_eq!(fs::read_to_string(exe).unwrap(), "legacy");
    assert_eq!(fs::read_to_string(dll).unwrap(), "new");
}

#[cfg(all(test, target_os = "linux", target_arch = "x86_64"))]
#[test]
fn linux_installs_executable_only_after_validation() {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    let exe = root.path().join("anime-sama");
    fs::write(&exe, b"old").unwrap();
    let bad = tempfile::NamedTempFile::new_in(root.path()).unwrap();
    fs::write(bad.path(), [0; 20]).unwrap();
    assert!(install_linux(&exe, bad).is_err());
    assert_eq!(fs::read(&exe).unwrap(), b"old");
    let good = tempfile::NamedTempFile::new_in(root.path()).unwrap();
    fs::copy("/bin/true", good.path()).unwrap();
    install_linux(&exe, good).unwrap();
    assert_ne!(exe.metadata().unwrap().permissions().mode() & 0o100, 0);
    assert!(std::process::Command::new(exe).status().unwrap().success());
}
