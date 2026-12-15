//! Each edit publishes a new immutable generation. A torn write or a stale
//! second window must never replace a previously committed list.
use anime_sama::Title;
use serde::{Deserialize, Serialize};
use std::{
    env,
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
};

#[derive(Serialize, Deserialize)]
struct Record {
    generation: u64,
    checksum: u32,
    titles: Vec<Title>,
}

fn checksum(generation: u64, titles: &[Title]) -> io::Result<u32> {
    Ok(crc32fast::hash(&serde_json::to_vec(&(generation, titles))?))
}

fn read_record(path: &Path, generation: u64) -> io::Result<Vec<Title>> {
    let record: Record = serde_json::from_slice(&fs::read(path)?)?;
    if record.generation != generation || record.checksum != checksum(generation, &record.titles)? {
        return Err(io::Error::other("Somme de contrôle de la liste incorrecte"));
    }
    Ok(record.titles)
}

fn publish(dir: &Path, file: &Path, data: &[u8]) -> io::Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(data)?;
    tmp.as_file().sync_all()?;
    tmp.persist_noclobber(file).map_err(|e| e.error)?;
    #[cfg(unix)]
    File::open(dir)?.sync_all()?;
    Ok(())
}

pub struct Watchlist {
    pub titles: Vec<Title>,
    pub notice: Option<String>,
    directory: PathBuf,
    generation: u64,
    recovered_older: bool,
}

pub(super) fn data_dir() -> io::Result<PathBuf> {
    #[cfg(windows)]
    let base = ["LOCALAPPDATA", "APPDATA"]
        .into_iter()
        .filter_map(env::var_os)
        .map(PathBuf::from)
        .find(|path| path.is_absolute())
        .ok_or_else(|| io::Error::other("Dossier de données Windows introuvable"))?;
    #[cfg(not(windows))]
    let base = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(".local/share")))
        .ok_or_else(|| io::Error::other("Dossier de données introuvable"))?;
    Ok(base.join("anime-sama"))
}

impl Watchlist {
    pub fn open() -> io::Result<Self> {
        Self::load(data_dir()?.join("watchlist"))
    }

    fn load(directory: PathBuf) -> io::Result<Self> {
        fs::create_dir_all(&directory)?;
        let mut generations = Vec::new();
        for entry in fs::read_dir(&directory)? {
            let path = entry?.path();
            if matches!(
                path.extension().and_then(|v| v.to_str()),
                Some("json" | "bak")
            ) {
                let generation = path
                    .file_stem()
                    .and_then(|v| v.to_str())
                    .and_then(|v| v.parse::<u64>().ok())
                    .ok_or_else(|| {
                        io::Error::other(
                            "Fichier de liste inattendu. Les fichiers existants sont conservés.",
                        )
                    })?;
                generations.push(generation);
            }
        }
        generations.sort_unstable();
        generations.dedup();
        let latest = generations.last().copied().unwrap_or(0);
        let mut list = Self {
            titles: vec![],
            directory,
            generation: latest,
            recovered_older: false,
            notice: None,
        };
        for generation in generations.into_iter().rev() {
            for ext in ["json", "bak"] {
                let path = list.directory.join(format!("{generation}.{ext}"));
                if let Ok(titles) = read_record(&path, generation) {
                    list.titles = titles;
                    list.recovered_older = generation != latest;
                    if list.recovered_older || ext == "bak" {
                        list.notice = Some(format!(
                            "Liste récupérée depuis {}. Toutes les versions sont conservées.",
                            path.display()
                        ));
                    }
                    return Ok(list);
                }
            }
        }
        if latest != 0 {
            return Err(io::Error::other(format!(
                "Aucune copie lisible dans {}. Enregistrement désactivé.",
                list.directory.display()
            )));
        }
        Ok(list)
    }

    pub fn contains(&self, slug: &str) -> bool {
        self.titles.iter().any(|t| t.slug == slug)
    }

    pub fn toggle(&mut self, title: &Title) -> io::Result<()> {
        let lock = File::create(self.directory.join(".lock"))?;
        lock.try_lock()
            .map_err(|_| io::Error::other("Liste en cours de modification. Réessaie."))?;
        let current = Self::load(self.directory.clone())?;
        if current.generation < self.generation || current.recovered_older {
            return Err(io::Error::other(
                "La dernière version est manquante ou endommagée. Restaure une sauvegarde avant de modifier la liste.",
            ));
        }
        if current.generation != self.generation || self.recovered_older {
            *self = current;
            return Err(io::Error::other(
                "Liste modifiée dans une autre fenêtre et actualisée. Réessaie.",
            ));
        }
        let mut next = self.titles.clone();
        if self.contains(&title.slug) {
            next.retain(|t| t.slug != title.slug);
        } else {
            next.insert(0, title.clone());
        }
        let generation = self
            .generation
            .checked_add(1)
            .ok_or_else(|| io::Error::other("Limite de versions atteinte"))?;
        let data = serde_json::to_vec(&Record {
            generation,
            checksum: checksum(generation, &next)?,
            titles: next.clone(),
        })?;
        publish(
            &self.directory,
            &self.directory.join(format!("{generation}.json")),
            &data,
        )?;
        self.generation = generation;
        self.titles = next;
        self.notice = publish(
            &self.directory,
            &self.directory.join(format!("{generation}.bak")),
            &data,
        )
        .err()
        .map(|e| format!("Liste enregistrée. Échec de la copie de secours : {e}"));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn title(slug: &str) -> Title {
        Title {
            slug: slug.into(),
            name: slug.into(),
            formats: vec![],
            languages: vec![],
            genres: vec![],
            image: None,
            release: None,
            release_url: None,
        }
    }
    #[test]
    fn survives_restart_corruption_and_removal() {
        let dir = tempfile::tempdir().unwrap();
        let load = || Watchlist::load(dir.path().into()).unwrap();
        let mut list = load();
        list.toggle(&title("first")).unwrap();
        list.toggle(&title("second")).unwrap();
        fs::write(dir.path().join("2.json"), "torn write").unwrap();
        let mut recovered = load();
        assert_eq!(recovered.titles.len(), 2);
        assert!(recovered.notice.is_some());
        recovered.toggle(&title("first")).unwrap();
        assert!(load().contains("second"));
        assert!(!load().contains("first"));
        assert!(dir.path().join("1.json").exists());
    }
    #[test]
    fn double_corruption_preserves_old_versions_and_blocks_edits() {
        let dir = tempfile::tempdir().unwrap();
        let mut list = Watchlist::load(dir.path().into()).unwrap();
        list.toggle(&title("first")).unwrap();
        list.toggle(&title("second")).unwrap();
        for ext in ["json", "bak"] {
            let path = dir.path().join(format!("2.{ext}"));
            let data = fs::read_to_string(&path)
                .unwrap()
                .replace("second", "edited");
            fs::write(path, data).unwrap();
        }
        let mut older = Watchlist::load(dir.path().into()).unwrap();
        assert!(older.contains("first"));
        assert!(older.notice.is_some());
        assert!(older.toggle(&title("third")).is_err());
        assert!(!dir.path().join("3.json").exists());
    }
    #[test]
    fn stale_window_cannot_overwrite_and_unreadable_files_are_preserved() {
        let dir = tempfile::tempdir().unwrap();
        let load = || Watchlist::load(dir.path().into());
        let mut stale = load().unwrap();
        load().unwrap().toggle(&title("first")).unwrap();
        assert!(stale.toggle(&title("second")).is_err());
        assert!(stale.contains("first"));
        for name in ["1.json", "1.bak"] {
            fs::write(dir.path().join(name), "bad").unwrap();
        }
        assert!(load().is_err());
        assert!(stale.toggle(&title("second")).is_err());
        assert!(!dir.path().join("2.json").exists());
    }
}
