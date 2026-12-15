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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let client = Client::default();
    match args.first().map(String::as_str) {
        #[cfg(feature = "desktop")]
        None => desktop::run(client, false)?,
        #[cfg(feature = "desktop")]
        Some("--mute") if args.len() == 1 => desktop::run(client, true)?,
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
            println!("Usage: anime-sama [latest | scans | search <query> [page] | info <slug>]");
            #[cfg(feature = "desktop")]
            println!("Run without arguments for the desktop app, or use --mute to start muted.");
        }
        #[cfg(not(feature = "desktop"))]
        None => return Err("This build requires a command. Try anime-sama --help".into()),
        _ => return Err("Invalid arguments. Try anime-sama --help".into()),
    }
    Ok(())
}
