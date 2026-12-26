//! Serial HLS queue. Only the worker touches media and pending files.
use crate::{Client, Quality, Season};
use std::{
    io,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU8, AtomicUsize, Ordering::Relaxed},
        mpsc,
    },
    time::{Duration, Instant},
};

#[derive(Default)]
pub(crate) struct Control {
    mode: AtomicU8,
    episode: AtomicUsize,
    fraction: AtomicUsize,
    episode_fraction: AtomicUsize,
    speed: AtomicUsize,
    eta: AtomicUsize,
    paused_ms: AtomicUsize,
}
impl Control {
    pub fn checkpoint(&self) -> io::Result<()> {
        while self.mode.load(Relaxed) == 1 {
            std::thread::sleep(Duration::from_millis(50));
            self.paused_ms.fetch_add(50, Relaxed);
        }
        if self.mode.load(Relaxed) == 2 {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "Annulé"));
        }
        Ok(())
    }
    pub fn begin(&self, index: usize) {
        self.episode_fraction.store(0, Relaxed);
        self.episode.store(index, Relaxed);
    }
    pub fn report(
        &self,
        n: usize,
        total: usize,
        fraction: f32,
        bytes: u64,
        started: Instant,
        downloaded: f32,
    ) {
        let elapsed = (started.elapsed().as_secs_f32()
            - self.paused_ms.load(Relaxed) as f32 / 1000.)
            .max(0.01);
        self.speed.store((bytes as f32 / elapsed) as usize, Relaxed);
        self.episode_fraction
            .store((fraction * 10000.) as usize, Relaxed);
        self.fraction.store(
            ((n as f32 + fraction) * 10000. / total as f32) as usize,
            Relaxed,
        );
        if downloaded > 0. {
            self.eta.store(
                ((total as f32 - n as f32 - fraction) * elapsed / downloaded).ceil() as usize,
                Relaxed,
            );
        }
    }
}
pub struct Ticket {
    pub name: String,
    pub path: String,
    pub index: Option<usize>,
    control: Control,
    result: Mutex<Option<String>>,
}
impl Ticket {
    pub fn pause(&self, pause: bool) {
        let _ = self.control.mode.compare_exchange(
            if pause { 0 } else { 1 },
            if pause { 1 } else { 0 },
            Relaxed,
            Relaxed,
        );
    }
    pub fn cancel(&self) {
        self.control.mode.store(2, Relaxed);
    }
    pub fn paused(&self) -> bool {
        self.control.mode.load(Relaxed) == 1
    }
    pub fn fraction(&self) -> f32 {
        self.control.fraction.load(Relaxed) as f32 / 10000.
    }
    pub fn episode(&self) -> usize {
        self.control.episode.load(Relaxed)
    }
    pub fn episode_fraction(&self) -> f32 {
        self.control.episode_fraction.load(Relaxed) as f32 / 10000.
    }
    pub fn speed(&self) -> f32 {
        if self.paused() {
            0.
        } else {
            self.control.speed.load(Relaxed) as f32 / 1048576.
        }
    }
    pub fn eta(&self) -> usize {
        self.control.eta.load(Relaxed)
    }
    pub fn result(&self) -> Option<String> {
        self.result.try_lock().ok()?.clone()
    }
}
struct Work {
    client: Client,
    root: PathBuf,
    season: Season,
    quality: Quality,
    ticket: Arc<Ticket>,
}
impl Work {
    fn run(&self) -> io::Result<usize> {
        let t = &self.ticket;
        t.control.checkpoint()?;
        std::fs::create_dir_all(&self.root)?;
        let pending = self.root.join("pending.json");
        let data =
            serde_json::json!({"name":t.name,"path":t.path,"index":t.index,"quality":self.quality});
        let tmp = self.root.join("pending.tmp");
        std::fs::write(&tmp, serde_json::to_vec(&data)?)?;
        std::fs::rename(tmp, &pending)?;
        let result = self.client.controlled(
            &self.root,
            &self.season,
            &t.name,
            t.index,
            self.quality,
            |_| {},
            &t.control,
        );
        if result.is_ok() || t.control.mode.load(Relaxed) == 2 {
            let _ = std::fs::remove_file(pending);
        }
        result
    }
}
pub struct Queue(mpsc::SyncSender<Work>);
impl Queue {
    pub fn new() -> io::Result<Self> {
        let (tx, rx) = mpsc::sync_channel::<Work>(32);
        std::thread::Builder::new()
            .name("offline-hls".into())
            .spawn(move || {
                for w in rx {
                    let message = match w.run() {
                        Ok(n) => {
                            w.ticket.control.fraction.store(10000, Relaxed);
                            format!("{n} épisode(s) téléchargé(s)")
                        }
                        Err(e) => e.to_string(),
                    };
                    *w.ticket.result.lock().unwrap() = Some(message);
                }
            })?;
        Ok(Self(tx))
    }
    pub fn submit(
        &self,
        client: &Client,
        root: PathBuf,
        season: Season,
        name: String,
        index: Option<usize>,
        quality: Quality,
    ) -> io::Result<Arc<Ticket>> {
        let ticket = Arc::new(Ticket {
            name,
            path: season.url().path().into(),
            index,
            control: Control::default(),
            result: Mutex::new(None),
        });
        ticket.control.begin(index.unwrap_or(usize::MAX));
        self.0
            .try_send(Work {
                client: client.clone(),
                root,
                season,
                quality,
                ticket: ticket.clone(),
            })
            .map_err(|_| io::Error::other("File de téléchargement pleine ou indisponible"))?;
        Ok(ticket)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stale_notification_cannot_cancel_next_job() {
        let mut mobile = Mobile::default();
        for id in 1..=2 {
            mobile.jobs.push_back((
                id,
                Arc::new(Ticket {
                    name: "test".into(),
                    path: "/test/".into(),
                    index: Some(id as usize),
                    control: Control::default(),
                    result: Mutex::new(None),
                }),
            ));
        }
        let (_, first, count) = mobile.current("pause", 1).unwrap();
        assert_eq!(count, 2);
        assert!(first.paused());
        mobile.current("resume", 1);
        assert!(!first.paused());
        first.control.report(1, 2, 0.5, 1024, Instant::now(), 0.5);
        assert_eq!(first.fraction(), 0.75);
        assert_eq!(first.episode_fraction(), 0.5);
        *first.result.lock().unwrap() = Some("ok".into());
        let (id, second, count) = mobile.current("cancel", 1).unwrap();
        assert_eq!((id, count), (2, 1));
        assert!(second.control.checkpoint().is_ok());
        assert_eq!(mobile.message, "ok");
    }
    #[test]
    fn cancelled_pause_wakes() {
        let c = Arc::new(Control::default());
        c.mode.store(1, Relaxed);
        let other = c.clone();
        let worker = std::thread::spawn(move || other.checkpoint());
        c.mode.store(2, Relaxed);
        assert_eq!(
            worker.join().unwrap().unwrap_err().kind(),
            io::ErrorKind::Interrupted
        );
    }
}

/// Process-wide controller for native mobile views that may be recreated.
#[derive(Default)]
pub struct Mobile {
    queue: Option<Queue>,
    jobs: std::collections::VecDeque<(u64, Arc<Ticket>)>,
    next: u64,
    pub message: String,
}
impl Mobile {
    pub fn enqueue(
        &mut self,
        client: &Client,
        root: PathBuf,
        season: Season,
        name: String,
        index: Option<usize>,
    ) -> io::Result<()> {
        if self
            .jobs
            .iter()
            .any(|(_, t)| t.path == season.url().path() && t.index == index && t.result().is_none())
        {
            return Ok(());
        }
        if self.queue.is_none() {
            self.queue = Some(Queue::new()?);
        }
        let t = self.queue.as_ref().unwrap().submit(
            client,
            root,
            season,
            name,
            index,
            Quality::Auto,
        )?;
        self.next += 1;
        self.jobs.push_back((self.next, t));
        Ok(())
    }
    pub fn current(&mut self, command: &str, id: u64) -> Option<(u64, Arc<Ticket>, usize)> {
        while let Some(msg) = self.jobs.front().and_then(|(_, t)| t.result()) {
            self.jobs.pop_front();
            self.message = msg;
        }
        let (key, t) = self.jobs.front()?;
        if *key == id {
            match command {
                "pause" => t.pause(true),
                "resume" => t.pause(false),
                "cancel" => t.cancel(),
                _ => {}
            }
        }
        Some((*key, t.clone(), self.jobs.len()))
    }
}
