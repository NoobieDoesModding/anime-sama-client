#![cfg_attr(all(windows, feature = "desktop"), windows_subsystem = "windows")]

#[cfg(feature = "desktop")]
mod desktop;

use anime_sama::{Client, Title};

fn print_titles(titles: &[Title]) {
    if titles.is_empty() {
        println!("No results.");
    }
    for t in titles {
        let info = t.release.clone().unwrap_or_else(|| t.formats.join(", "));
        println!(
            "{}  |  {}  |  {}\n  {}",
            t.name,
            info,
            t.languages.join(", "),
            t.url()
        );
    }
}

fn supported() -> bool {
    cfg!(all(
        any(windows, target_os = "linux"),
        target_arch = "x86_64"
    ))
}
fn edition() -> anime_sama::updates::Edition {
    use anime_sama::updates::Edition;
    if cfg!(windows) {
        Edition::Windows
    } else {
        Edition::Linux
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    #[cfg(feature = "desktop")]
    desktop::load_site();
    let client = Client::default();
    match args.first().map(String::as_str) {
        #[cfg(feature = "desktop")]
        None => desktop::run(client, false)?,
        #[cfg(feature = "desktop")]
        Some("--mute") if args.len() == 1 => desktop::run(client, true)?,
        Some("check-update" | "update") if args.len() == 1 && supported() => {
            use anime_sama::updates::{VERSION, check};
            #[cfg(not(feature = "desktop"))]
            if args[0] == "update" {
                return Err("Self-installation requires the desktop build. Use check-update for a download link.".into());
            }
            println!("Anime-Sama {VERSION}");
            if let Some(release) = check(edition())? {
                println!("{}  {}", release.tag, release.url);
                #[cfg(feature = "desktop")]
                if args[0] == "update" {
                    desktop::update::stage(&release, |_| {})?;
                    println!("Installed");
                }
            } else {
                println!("Up to date");
            }
        }
        #[cfg(feature = "desktop")]
        Some("history") if args.len() == 1 => {
            let lib = desktop::library::Library::open();
            if let Some(error) = lib.error {
                return Err(error.into());
            }
            if lib.history.is_empty() {
                println!("No playback history.");
            }
            for entry in &lib.history {
                let t = entry.seconds as u64;
                println!("{} | {} | {}:{:02}",entry.title.name,entry.visit().subtitle(), t/60, t%60);
            }
        }
        #[cfg(feature = "desktop")]
        Some("import-history" | "export-history") if args.len() == 2 => {
            let mut lib = desktop::library::Library::open();
            if let Some(error) = lib.error {
                return Err(error.into());
            }
            let path = std::path::Path::new(&args[1]);
            if args[0] == "import-history" {
                println!("Imported: {}", lib.import(path)?);
            } else {
                println!("Exported: {}", lib.export(path)?);
            }
        }
        Some("latest") if args.len() == 1 => print_titles(&client.home()?.episodes),
        Some("scans") if args.len() == 1 => print_titles(&client.home()?.scans),
        Some("search") if (2..=3).contains(&args.len()) => {
            let page = args.get(2).map(|p| p.parse()).transpose()?.unwrap_or(1);
            let results = client.search(&args[1], page)?;
            print_titles(&results.titles);
            if results.has_next {
                println!("More results on page {}", page + 1);
            }
        }
        Some("info") if args.len() == 2 => {
            let d = client.details(&args[1])?;
            println!(
                "{}\n{}\n{}\n\n{}",
                d.name,
                d.metadata,
                d.genres.join(", "),
                d.synopsis
            );
        }
        Some("--help" | "-h") => {
            println!(
                "Usage: anime-sama [check-update | latest | scans | search <query> [page] | info <slug>]"
            );
            #[cfg(feature = "desktop")]
            println!(
                "Run without arguments for the desktop app, use --mute to start muted or update to install the new version.\nHistory: history | import-history <file.json> | export-history <file.json>"
            );
        }
        #[cfg(not(feature = "desktop"))]
        None => return Err("This build requires a command. Try anime-sama --help".into()),
        _ => return Err("Invalid arguments. Try anime-sama --help".into()),
    }
    Ok(())
}
