//! Full-screen playback on the UIKit main thread.
use super::*;
use std::cell::Cell;

unsafe extern "C" {
    static AVAudioSessionCategoryPlayback: Id;
    static AVAudioSessionModeMoviePlayback: Id;
}

// Keep one owning reference until the catalogue reappears or its scene closes.
thread_local! {
    static PENDING: RefCell<Option<Box<Visit>>> = const { RefCell::new(None) };
    static PLAYER: Cell<Id> = const { Cell::new(null_mut()) };
}

fn activate_audio() -> bool {
    unsafe {
        let session: Id = msg_send![class!(AVAudioSession), sharedInstance];
        let configured: Bool = msg_send![session,
            setCategory: AVAudioSessionCategoryPlayback,
            mode: AVAudioSessionModeMoviePlayback,
            options: 0usize,
            error: null_mut::<Id>()
        ];
        if !configured.as_bool() {
            return false;
        }
        let active: Bool = msg_send![session, setActive: Bool::YES, error: null_mut::<Id>()];
        active.as_bool()
    }
}

// A resolved stream can still fail before AVPlayer starts playback.
pub(super) extern "C-unwind" fn check(vc: Id, _: Sel, player: Id) {
    if PLAYER.get() != player || PENDING.with_borrow(Option::is_none) {
        return;
    }
    unsafe {
        let state: isize = msg_send![player, timeControlStatus];
        if state == 2 {
            if let Some(visit) = PENDING.take() {
                recent::record(*visit);
                render();
            }
        } else if state == 1 {
            let _: () = msg_send![vc,performSelector:sel!(checkPlayback:),withObject:player,afterDelay:0.5f64];
        }
    }
}

pub(super) fn present(url: &Url, visit: Box<Visit>) -> Result<(), &'static str> {
    const UNAVAILABLE: &str = "Impossible d’ouvrir le lecteur. Réessaie dans un instant.";
    let vc = APP.with_borrow(|a| a.controller);
    unsafe {
        let shown: Id = msg_send![vc, presentedViewController];
        if !shown.is_null() || !PLAYER.get().is_null() {
            return Err(UNAVAILABLE);
        }
        let url: Id = msg_send![class!(NSURL), URLWithString: ns(url.as_str())];
        if url.is_null() {
            return Err(UNAVAILABLE);
        }
        let alloc: Id = msg_send![class!(AVPlayer), alloc];
        let player: Id = msg_send![alloc, initWithURL: url];
        if player.is_null() {
            return Err(UNAVAILABLE);
        }
        if !activate_audio() {
            let _: () = msg_send![player, release];
            return Err("Impossible d’activer le son. Réessaie dans un instant.");
        }
        PLAYER.set(player);
        let screen: Id = msg_send![class!(AVPlayerViewController), new];
        // Full-screen presentation pairs dismissal with the table's viewDidAppear:.
        let _: () = msg_send![screen, setModalPresentationStyle: 0isize];
        let _: () = msg_send![screen, setPlayer: player];
        let _: () = msg_send![vc, presentViewController: screen, animated: Bool::YES, completion: null_mut::<c_void>()];
        let presenter: Id = msg_send![screen, presentingViewController];
        let _: () = msg_send![screen, release];
        if presenter.is_null() {
            stop();
            return Err(UNAVAILABLE);
        }
        PENDING.set(Some(visit));
        let _: () = msg_send![player, play];
        let _: () =
            msg_send![vc,performSelector:sel!(checkPlayback:),withObject:player,afterDelay:0.5f64];
    }
    Ok(())
}

pub(super) extern "C-unwind" fn returned(vc: Id, _: Sel, animated: Bool) {
    unsafe {
        let _: () = msg_send![super(vc, class!(UITableViewController)), viewDidAppear: animated];
    }
    stop();
}

pub(super) fn stop() {
    crate::local::stop();
    PENDING.take();
    let player = PLAYER.take();
    if player.is_null() {
        return;
    }
    unsafe {
        let _: () = msg_send![player, pause];
        let _: () = msg_send![player, release];
        let session: Id = msg_send![class!(AVAudioSession), sharedInstance];
        const NOTIFY_OTHERS_ON_DEACTIVATION: usize = 1;
        let _: Bool = msg_send![session, setActive: Bool::NO,
            withOptions: NOTIFY_OTHERS_ON_DEACTIVATION, error: null_mut::<Id>()];
    }
}
