//! Discord Rich Presence: "Listening to Pulse" with the song, the artist, the cover and a time bar.
//! A background thread talks to the Discord app; when Discord is not running it tries again later.

use discord_rich_presence::activity::{Activity, ActivityType, Assets, StatusDisplayType, Timestamps};
use discord_rich_presence::{DiscordIpc, DiscordIpcClient};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The Application ID of the "Pulse" app on discord.com/developers. Its name is what Discord shows
/// after "Listening to".
pub const APP_ID: &str = "1577227522951614514";
const ICON: &str = "https://raw.githubusercontent.com/seltenbas-lang/pulse-pc/418abcdb03f74c221217ef28c97f06037ecd38eb/crates/pulse-app/icons/pulse.png";

#[derive(Clone, PartialEq, Default)]
pub struct Song {
    pub title: String,
    pub artist: String,
    pub art: String,
    /// unix ms when the song (at position 0) started, and when it ends; 0 = unknown
    pub start: i64,
    pub end: i64,
}

enum Msg {
    Show(Song),
    Clear,
}

static ON: AtomicBool = AtomicBool::new(true);
static TX: OnceLock<Sender<Msg>> = OnceLock::new();
static LAST: Mutex<Option<Song>> = Mutex::new(None);

pub fn set_enabled(on: bool) {
    ON.store(on, Ordering::Relaxed);
    if !on {
        clear();
    }
}

fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

/// Called often: only tells Discord when the song, play state or time actually changed.
pub fn update(title: &str, artist: &str, art: &str, playing: bool, pos: f64, duration: f64) {
    if APP_ID.is_empty() || !ON.load(Ordering::Relaxed) {
        return;
    }
    if !playing || title.is_empty() {
        clear();
        return;
    }
    let start = now_ms() - (pos * 1000.0) as i64;
    let end = if duration > 0.0 { start + (duration * 1000.0) as i64 } else { 0 };
    let song = Song { title: title.into(), artist: artist.into(), art: art.into(), start, end };
    let mut last = LAST.lock().unwrap();
    if let Some(l) = &*last
        && l.title == song.title
        && l.artist == song.artist
        && (l.start - song.start).abs() < 2000
    {
        return;
    }
    *last = Some(song.clone());
    send(Msg::Show(song));
}

pub fn clear() {
    if LAST.lock().unwrap().take().is_some() {
        send(Msg::Clear);
    }
}

fn send(m: Msg) {
    let tx = TX.get_or_init(|| {
        let (tx, rx) = channel();
        let _ = std::thread::Builder::new().name("discord".into()).spawn(move || run(rx));
        tx
    });
    let _ = tx.send(m);
}

fn activity(s: &Song) -> Activity<'_> {
    let image = if s.art.starts_with("https://") || s.art.starts_with("http://") { s.art.as_str() } else { ICON };
    let mut a = Activity::new()
        .activity_type(ActivityType::Listening)
        .status_display_type(StatusDisplayType::Details)
        .details(clip(&s.title))
        .assets(Assets::new().large_image(image).large_text("Pulse").small_image(ICON).small_text("Pulse"));
    if !s.artist.is_empty() {
        a = a.state(clip(&s.artist));
    }
    if s.start > 0 {
        let mut t = Timestamps::new().start(s.start);
        if s.end > s.start {
            t = t.end(s.end);
        }
        a = a.timestamps(t);
    }
    a
}

/// Discord refuses texts under 2 or over 128 characters.
fn clip(s: &str) -> String {
    let mut t: String = s.chars().take(128).collect();
    while t.chars().count() < 2 {
        t.push(' ');
    }
    t
}

fn run(rx: Receiver<Msg>) {
    let mut client: Option<DiscordIpcClient> = None;
    let mut want: Option<Song> = None;
    loop {
        // wait for news; while Discord is away, look again every 15 seconds
        let wait = if want.is_some() && client.is_none() { Duration::from_secs(15) } else { Duration::from_secs(3600) };
        match rx.recv_timeout(wait) {
            Ok(Msg::Show(s)) => want = Some(s),
            Ok(Msg::Clear) => want = None,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            Err(_) => return,
        }
        while let Ok(m) = rx.try_recv() {
            match m {
                Msg::Show(s) => want = Some(s),
                Msg::Clear => want = None,
            }
        }
        if client.is_none() {
            if want.is_none() {
                continue;
            }
            let mut c = DiscordIpcClient::new(APP_ID);
            if c.connect().is_err() {
                continue;
            }
            client = Some(c);
        }
        let c = client.as_mut().unwrap();
        let ok = match &want {
            Some(s) => c.set_activity(activity(s)).is_ok(),
            None => c.clear_activity().is_ok(),
        };
        if !ok {
            // Discord was closed: connect again with the next song or in 15 seconds
            let _ = c.close();
            client = None;
        }
    }
}
