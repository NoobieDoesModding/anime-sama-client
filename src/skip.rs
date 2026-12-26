//! Optional AniSkip lookups. A missing or ambiguous match leaves playback alone.
use crate::{Client, Season, css};
use scraper::Html;
use serde::Deserialize;
use std::{
    collections::HashMap,
    sync::{LazyLock, Mutex, mpsc},
    time::Duration,
};

// The MAL link is on the catalogue page, not the season page. Reuse the page
// the viewer already opened, even when a native UI restores a season by URL.
static TITLES: LazyLock<Mutex<HashMap<String, u32>>> = LazyLock::new(Default::default);

pub(crate) fn remember(slug: &str, doc: &Html) {
    let links = css("a[href]");
    let mut ids = doc.select(&links).filter_map(|el| {
        let path = el
            .attr("href")?
            .strip_prefix("https://myanimelist.net/anime/")?;
        path.split('/')
            .next()?
            .parse::<u32>()
            .ok()
            .filter(|id| *id != 0)
    });
    let id = ids.next().filter(|first| ids.all(|id| id == *first));
    if let Ok(mut titles) = TITLES.lock() {
        titles.remove(slug);
        if let Some(id) = id {
            if titles.len() >= 128 {
                titles.clear();
            }
            titles.insert(slug.to_owned(), id);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Episode {
    pub mal: u32,
    pub number: u32,
}

impl Episode {
    pub fn from_labels(season: &Season, labels: &[String], index: usize) -> Option<Self> {
        let label = labels.get(index)?;
        let mut path = season.url().path_segments()?.skip(1);
        let slug = path.next()?;
        let season = path.next()?.strip_prefix("saison")?.parse::<u32>().ok()?;
        let number = label.trim().parse::<u32>().ok().filter(|n| *n > 0)?;
        let base = *TITLES.lock().ok()?.get(slug)?;
        let first = labels.first()?.parse::<u32>().ok()?;
        let sequel = |mal, n: u32, offset: u32, len| {
            let n = if first == 1 {
                n
            } else if first == offset + 1 {
                n.checked_sub(offset)?
            } else {
                return None;
            };
            (1..=len).contains(&n).then_some((mal, n))
        };
        let (mal, number) = match (base, season) {
            (_, 1) => (base, number),
            // One Piece sagas use the original continuous episode numbering.
            (21, 2..) if first >= 62 && number >= first => (base, number),
            // Explicit sequel mappings only. A season number is not a MAL id.
            // Cross-checked with github.com/erengy/anime-relations.
            (40748, 2) => sequel(51009, number, 24, 23)?,
            (40748, 3) => sequel(57658, number, 47, 12)?,
            (52299, 2) => sequel(58567, number, 12, 13)?,
            (16498, 2) => sequel(25777, number, 25, 12)?,
            (16498, 3) => match sequel(35760, number, 37, 22)? {
                (_, n @ 13..) => (38524, n - 12),
                episode => episode,
            },
            (16498, 4) => match sequel(40028, number, 59, 28)? {
                (_, n @ 17..) => (48583, n - 16),
                episode => episode,
            },
            (31964, 2..=8) => {
                let (id, offset, len) = [
                    (33486, 13, 25),
                    (36456, 38, 25),
                    (38408, 63, 25),
                    (41587, 88, 25),
                    (49918, 113, 25),
                    (54789, 138, 21),
                    (60098, 159, 11),
                ][season as usize - 2];
                sequel(id, number, offset, len)?
            }
            (52991, 2) => sequel(59978, number, 28, 10)?,
            _ => return None,
        };
        Some(Self { mal, number })
    }

    fn fetch(self, duration: f64, enabled: [bool; 2]) -> Option<Markers> {
        let url = format!(
            "https://api.aniskip.com/v2/skip-times/{}/{}?types=op&types=ed&episodeLength={duration:.3}",
            self.mal, self.number
        );
        let mut response = Client::with_timeout(Duration::from_secs(6))
            .0
            .get(&url)
            .call()
            .ok()?;
        if response.status() != 200 {
            return None;
        }
        let bytes = response
            .body_mut()
            .with_config()
            .limit(64 * 1024)
            .read_to_vec()
            .ok()?;
        markers(&bytes, duration, enabled)
    }
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Interval {
    start_time: f64,
    end_time: f64,
}
type Markers = [Option<Interval>; 2];

fn markers(bytes: &[u8], duration: f64, enabled: [bool; 2]) -> Option<Markers> {
    #[derive(Deserialize)]
    struct Response {
        found: bool,
        results: Vec<Marker>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Marker {
        skip_type: String,
        interval: Interval,
        episode_length: f64,
    }
    let data: Response = serde_json::from_slice(bytes).ok()?;
    if !data.found {
        return None;
    }
    let mut result = [None; 2];
    let mut distance = [6.0; 2];
    for marker in data.results {
        let i = match marker.skip_type.as_str() {
            "op" => 0,
            "ed" => 1,
            _ => continue,
        };
        let delta = (marker.episode_length - duration).abs();
        let Interval {
            start_time: start,
            end_time: end,
        } = marker.interval;
        if !enabled[i]
            || delta > distance[i]
            || start < 0.
            || end > duration + 1.
            || !(10.0..=180.0).contains(&(end - start))
            || (i == 0 && end > duration * 0.55)
            || (i == 1 && start < duration * 0.55)
        {
            continue;
        }
        distance[i] = delta;
        result[i] = Some(Interval {
            start_time: start,
            end_time: end.min(duration - 0.25),
        });
    }
    Some(result)
}

#[derive(Default)]
pub struct AutoSkip {
    request: Option<(Episode, [bool; 2])>,
    pending: Option<mpsc::Receiver<Markers>>,
    remaining: Markers,
    duration: f64,
}

impl AutoSkip {
    pub fn new(episode: Option<Episode>, intro: bool, outro: bool) -> Self {
        Self {
            request: episode
                .filter(|_| intro || outro)
                .map(|key| (key, [intro, outro])),
            ..Self::default()
        }
    }

    pub fn active(&self) -> bool {
        self.request.is_some()
            || self.pending.is_some()
            || self.remaining.iter().any(Option::is_some)
    }

    /// Called only during playback. Both the input and seek target are in seconds.
    pub fn tick(&mut self, position: f64, duration: f64) -> Option<f64> {
        if !position.is_finite() || position < 0. || !duration.is_finite() || duration <= 0. {
            return None;
        }
        if let Some((episode, enabled)) = self.request.take() {
            if duration < 300. {
                return None;
            }
            self.duration = duration;
            let (tx, rx) = mpsc::channel();
            self.pending = Some(rx);
            // Dropping the receiver on episode change discards late answers.
            let _ = std::thread::Builder::new()
                .name("aniskip".into())
                .spawn(move || {
                    let _ = tx.send(episode.fetch(duration, enabled).unwrap_or_default());
                });
        }
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(markers) => self.remaining = markers,
                Err(mpsc::TryRecvError::Empty) => return None,
                Err(mpsc::TryRecvError::Disconnected) => {}
            }
            self.pending = None;
        }
        if (self.duration - duration).abs() > 2. {
            self.remaining = [None; 2];
            return None;
        }
        for slot in &mut self.remaining {
            if let Some(interval) = *slot
                && position >= interval.start_time
            {
                // Consume before seeking. Rewinding never triggers the same jump twice.
                *slot = None;
                if position + 0.75 < interval.end_time {
                    return Some(interval.end_time.min(duration - 0.25));
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SAMPLE: &[u8] = br#"{"found":true,"results":[
        {"skipType":"op","interval":{"startTime":130,"endTime":220},"episodeLength":1440},
        {"skipType":"ed","interval":{"startTime":1290,"endTime":1380},"episodeLength":1440}
    ]}"#;

    fn track(enabled: [bool; 2]) -> AutoSkip {
        AutoSkip {
            remaining: markers(SAMPLE, 1440., enabled).unwrap(),
            duration: 1440.,
            ..AutoSkip::default()
        }
    }

    #[test]
    fn keeps_cold_open_post_credits_and_rewinds() {
        let mut skip = track([true, true]);
        assert_eq!(skip.tick(0., 1440.), None);
        assert_eq!(skip.tick(129.9, 1440.), None);
        assert_eq!(skip.tick(130.2, 1440.), Some(220.));
        assert_eq!(skip.tick(131., 1440.), None);
        assert_eq!(skip.tick(1290., 1440.), Some(1380.));
        assert!(!skip.active());
        assert_eq!(skip.tick(1300., 1440.), None);
    }

    #[test]
    fn respects_preferences_and_resume() {
        let mut skip = track([false, true]);
        assert_eq!(skip.tick(140., 1440.), None);
        assert_eq!(skip.tick(1312., 1440.), Some(1380.));
        let mut skip = track([true, false]);
        assert_eq!(skip.tick(560., 1440.), None);
        assert_eq!(skip.tick(131., 1440.), None);
        assert_eq!(skip.tick(1291., 1440.), None);
        assert!(!AutoSkip::new(Some(Episode { mal: 20, number: 1 }), false, false).active());
    }

    #[test]
    fn rejects_bad_or_mismatched_times() {
        assert!(markers(b"not JSON", 1440., [true, true]).is_none());
        assert!(
            markers(SAMPLE, 1390., [true, true])
                .unwrap()
                .iter()
                .all(Option::is_none)
        );
        let invalid = br#"{"found":true,"results":[
            {"skipType":"op","interval":{"startTime":-2,"endTime":50},"episodeLength":1440},
            {"skipType":"op","interval":{"startTime":0,"endTime":900},"episodeLength":1440},
            {"skipType":"ed","interval":{"startTime":1420,"endTime":1470},"episodeLength":1440},
            {"skipType":"recap","interval":{"startTime":0,"endTime":90},"episodeLength":1440}
        ]}"#;
        assert!(
            markers(invalid, 1440., [true, true])
                .unwrap()
                .iter()
                .all(Option::is_none)
        );
        assert!(track([true, true]).tick(130., f64::NAN).is_none());
    }

    #[test]
    fn respects_seasons_and_numbering() {
        remember(
            "test-skip",
            &Html::parse_fragment(
                r#"<a href="https://myanimelist.net/manga/8"></a><a href="https://myanimelist.net/anime/40748"></a>"#,
            ),
        );
        let lookup = |season: &str, first: &str, label: &str| {
            let url = format!("{}catalogue/test-skip/{season}/vf/", crate::DEFAULT_SITE)
                .parse()
                .unwrap();
            Episode::from_labels(
                &Season::from_catalogue_url(url).unwrap(),
                &[first.into(), label.into()],
                1,
            )
        };
        assert_eq!(
            lookup("saison1", "1", "8"),
            Some(Episode {
                mal: 40748,
                number: 8
            })
        );
        assert_eq!(
            lookup("saison2", "25", "26"),
            Some(Episode {
                mal: 51009,
                number: 2
            })
        );
        assert_eq!(lookup("saison2", "1", "2"), lookup("saison2", "25", "26"));
        assert!(lookup("saison1", "1", "SP1").is_none());
        assert!(lookup("film", "1", "1").is_none());
        assert!(lookup("saison4", "1", "2").is_none());
    }

    #[test]
    #[ignore = "Uses the public Anime-Sama catalogue and AniSkip"]
    fn live_markers() {
        let client = Client::default();
        let details = client.details("naruto").unwrap();
        let season = &details.seasons[0];
        let episodes = client.episodes(season).unwrap();
        let episode = Episode::from_labels(season, &episodes.labels, 0).unwrap();
        assert_eq!(episode, Episode { mal: 20, number: 1 });
        let marks = episode.fetch(1429.2, [true, true]).unwrap();
        assert!(marks[0].is_some());
    }
}
