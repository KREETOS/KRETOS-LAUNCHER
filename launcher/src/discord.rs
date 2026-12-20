//! Discord Rich Presence while the game runs: the player's Discord profile shows KRETOS
//! LAUNCHER, the Minecraft version and the time they have been playing.
//!
//! Discord's local IPC is spoken directly (frames of opcode u32 LE + length u32 LE + JSON, over
//! `discord-ipc-N` named pipes on Windows or sockets on Linux and macOS; no SDK). A thread of its
//! own connects when Discord runs, retries every 15 seconds when it does not, keeps under
//! Discord's update limit and clears the activity when the game ends or the launcher closes.
//! Nothing is sent without an application ID, or with `KRETOS_NO_DISCORD=1` (or the older
//! `HORIZON_NO_DISCORD=1`).
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::sync::{Condvar, Mutex, OnceLock};
use std::thread::Thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

/// The "KRETOS LAUNCHER" application on Discord's developer portal. Its name and icon are what
/// Discord shows; this ID only has to be set when the application exists. A build can set it
/// with `KRETOS_DISCORD_APP_ID` instead.
pub const DISCORD_APP_ID: &str = "1450822329012850779";
/// Points the launcher at a test's fake Discord (a folder holding `discord-ipc-0`).
const IPC_DIR_ENV: &str = "KRETOS_DISCORD_IPC_DIR";
const OLD_IPC_DIR_ENV: &str = "HORIZON_DISCORD_IPC_DIR";

/// Discord drops activity updates beyond 5 in 20 seconds.
const BURST: usize = 5;
const WINDOW: Duration = Duration::from_secs(20);
/// Between two tries to reach Discord while it isn't running.
const RETRY: Duration = Duration::from_secs(15);
/// The activity is sent again this often, so a Discord restarted meanwhile gets it back.
const REFRESH: Duration = Duration::from_secs(60);

const HANDSHAKE: u32 = 0;
const FRAME: u32 = 1;
const CLOSE: u32 = 2;
const PING: u32 = 3;
const PONG: u32 = 4;

/// What the profile says: nothing, or the game that is running and its Minecraft version.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Status {
    Off,
    /// The launcher is open and no game is running.
    Menus,
    Playing {
        version: String,
    },
}

/// What Discord should show, and when the current game started.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Wanted {
    status: Status,
    since: Option<u64>,
}

impl Wanted {
    /// A new status at `now`; false if it is the one already wanted.
    fn update(&mut self, status: Status, now: u64) -> bool {
        if self.status == status {
            return false;
        }
        self.since = matches!(status, Status::Playing { .. }).then_some(now);
        self.status = status;
        true
    }
}

struct Shared {
    wanted: Wanted,
    stop: bool,
    stopped: bool,
}

static SHARED: Mutex<Shared> = Mutex::new(Shared {
    wanted: Wanted {
        status: Status::Menus,
        since: None,
    },
    stop: false,
    stopped: false,
});
static STOPPED: Condvar = Condvar::new();
static THREAD: OnceLock<Thread> = OnceLock::new();

/// The configured Discord application ID, if any: the run-time variable wins over the bundled
/// one, and an empty value means presence is off.
pub fn app_id() -> Option<String> {
    std::env::var("KRETOS_DISCORD_APP_ID")
        .ok()
        .or_else(|| option_env!("KRETOS_DISCORD_APP_ID").map(str::to_owned))
        .or_else(|| Some(DISCORD_APP_ID.to_owned()))
        .map(|id| id.trim().to_owned())
        .filter(|id| !id.is_empty())
}

/// Starts the presence thread, once, when the launcher opens. Nothing happens without an
/// application ID or when the player turned it off for this run.
pub fn start() {
    if THREAD.get().is_some()
        || app_id().is_none()
        || std::env::var_os("KRETOS_NO_DISCORD").is_some_and(|v| v != "0")
        || std::env::var_os("HORIZON_NO_DISCORD").is_some_and(|v| v != "0")
    {
        return;
    }
    match std::thread::Builder::new()
        .name("Discord presence".into())
        .spawn(run)
    {
        Ok(handle) => {
            let _ = THREAD.set(handle.thread().clone());
        }
        Err(e) => eprintln!("KRETOS: no Discord presence: {e}"),
    }
}

/// The game started: `version` is its Minecraft version.
pub fn playing(version: &str) {
    set(Status::Playing {
        version: clean(version),
    });
}

/// The launcher is open and no game is running (or a game just closed): the profile says it.
pub fn in_menus() {
    set(Status::Menus);
}

/// On quit: clears the activity, waiting at most a moment for Discord.
pub fn stop() {
    let Some(thread) = THREAD.get() else {
        return;
    };
    let mut shared = lock();
    shared.stop = true;
    thread.unpark();
    let _ = STOPPED.wait_timeout_while(shared, Duration::from_millis(300), |s| !s.stopped);
}

fn set(status: Status) {
    let Some(thread) = THREAD.get() else {
        return;
    };
    if lock().wanted.update(status, unix_now()) {
        thread.unpark();
    }
}

fn lock() -> std::sync::MutexGuard<'static, Shared> {
    SHARED.lock().unwrap_or_else(|e| e.into_inner())
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Discord's fields are 128 bytes at most: keep one line and leave room for the prefix.
fn clean(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control())
        .take(100)
        .collect::<String>()
        .trim()
        .to_owned()
}

fn run() {
    let mut client: Option<Client> = None;
    let mut sent: Option<(Wanted, Instant)> = None;
    let mut last_try: Option<Instant> = None;
    let mut limit = RateLimit::default();
    loop {
        let (wanted, stop) = {
            let s = lock();
            (s.wanted.clone(), s.stop)
        };
        if stop || wanted.status == Status::Off {
            if let Some(mut c) = client.take() {
                let _ = c.set_activity(None);
                c.close();
            }
            sent = None;
            if stop {
                lock().stopped = true;
                STOPPED.notify_all();
                return;
            }
            std::thread::park();
            continue;
        }
        let now = Instant::now();
        if client.is_none() {
            if let Some(wait) = last_try.and_then(|t| RETRY.checked_sub(now - t)) {
                std::thread::park_timeout(wait);
                continue;
            }
            last_try = Some(now);
            client = Client::connect();
            if client.is_none() {
                continue;
            }
        }
        let due = sent
            .as_ref()
            .is_none_or(|(w, at)| *w != wanted || now - *at >= REFRESH);
        if !due {
            let at = sent.as_ref().expect("sent").1;
            std::thread::park_timeout(REFRESH - (now - at));
            continue;
        }
        let wait = limit.wait(now);
        if !wait.is_zero() {
            std::thread::park_timeout(wait);
            continue;
        }
        limit.record(now);
        let c = client.as_mut().expect("connected");
        match c.set_activity(activity(&wanted.status, wanted.since)) {
            Ok(()) => sent = Some((wanted, now)),
            Err(e) => {
                eprintln!("KRETOS: Discord presence disconnected ({e})");
                client = None;
                sent = None;
            }
        }
    }
}

/// The activity Discord shows for `status`; `None` clears it.
fn activity(status: &Status, since: Option<u64>) -> Option<Value> {
    let (details, state, version) = match status {
        Status::Off => return None,
        Status::Menus => ("In the launcher", "Minecraft: Java Edition", None),
        Status::Playing { version } => {
            ("Playing Minecraft", "Java Edition", Some(version.as_str()))
        }
    };
    let mut activity = json!({
        "details": match version {
            Some(version) => format!("{details} {version}"),
            None => details.to_string(),
        },
        "state": state,
    });
    if let Some(start) = since {
        activity["timestamps"] = json!({ "start": start });
    }
    Some(activity)
}

/// At most [`BURST`] updates in any [`WINDOW`].
#[derive(Default)]
struct RateLimit {
    sent: std::collections::VecDeque<Instant>,
}

impl RateLimit {
    /// How long until the next update may go.
    fn wait(&self, now: Instant) -> Duration {
        if self.sent.len() < BURST {
            return Duration::ZERO;
        }
        (self.sent[0] + WINDOW).saturating_duration_since(now)
    }

    fn record(&mut self, now: Instant) {
        if self.sent.len() == BURST {
            self.sent.pop_front();
        }
        self.sent.push_back(now);
    }
}

fn encode(op: u32, payload: &Value) -> Vec<u8> {
    let body = payload.to_string();
    let mut frame = Vec::with_capacity(8 + body.len());
    frame.extend_from_slice(&op.to_le_bytes());
    frame.extend_from_slice(&(body.len() as u32).to_le_bytes());
    frame.extend_from_slice(body.as_bytes());
    frame
}

fn read_frame(r: &mut impl Read) -> io::Result<(u32, Value)> {
    let mut header = [0; 8];
    r.read_exact(&mut header)?;
    let op = u32::from_le_bytes(header[..4].try_into().expect("4 bytes"));
    let len = u32::from_le_bytes(header[4..].try_into().expect("4 bytes")) as usize;
    if len > 1 << 20 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "frame too large",
        ));
    }
    let mut body = vec![0; len];
    r.read_exact(&mut body)?;
    Ok((op, serde_json::from_slice(&body)?))
}

trait Pipe: Read + Write + Send {}
impl<T: Read + Write + Send> Pipe for T {}

struct Client {
    pipe: Box<dyn Pipe>,
    nonce: u64,
}

impl Client {
    /// The first Discord socket that answers the handshake with READY.
    fn connect() -> Option<Self> {
        let id = app_id()?;
        sockets().into_iter().find_map(|path| {
            let mut client = Client {
                pipe: open(&path).ok()?,
                nonce: 0,
            };
            match client.handshake(&id) {
                Ok(()) => Some(client),
                Err(_) => None,
            }
        })
    }

    fn handshake(&mut self, app_id: &str) -> io::Result<()> {
        let hello = json!({"v": 1, "client_id": app_id});
        self.pipe.write_all(&encode(HANDSHAKE, &hello))?;
        self.reply(|frame| frame["evt"] == "READY")
    }

    fn set_activity(&mut self, activity: Option<Value>) -> io::Result<()> {
        self.nonce += 1;
        let nonce = self.nonce.to_string();
        let command = json!({
            "cmd": "SET_ACTIVITY",
            "args": {"pid": std::process::id(), "activity": activity},
            "nonce": nonce,
        });
        self.pipe.write_all(&encode(FRAME, &command))?;
        self.reply(|frame| frame["nonce"] == nonce.as_str())
    }

    /// Reads until the frame `ours` picks, answering pings; an ERROR is not fatal.
    fn reply(&mut self, ours: impl Fn(&Value) -> bool) -> io::Result<()> {
        loop {
            match read_frame(&mut self.pipe)? {
                (FRAME, frame) if ours(&frame) => return Ok(()),
                (PING, frame) => self.pipe.write_all(&encode(PONG, &frame))?,
                (CLOSE, frame) => {
                    return Err(io::Error::new(
                        io::ErrorKind::ConnectionAborted,
                        frame["message"].as_str().unwrap_or("closed").to_owned(),
                    ));
                }
                _ => {}
            }
        }
    }

    fn close(mut self) {
        let _ = self.pipe.write_all(&encode(CLOSE, &json!({})));
    }
}

/// Where Discord listens: `discord-ipc-0..9` in the temporary folders (and Flatpak's and Snap's
/// subfolders) on Linux and macOS, named pipes on Windows.
fn sockets() -> Vec<PathBuf> {
    let fake = std::env::var_os(IPC_DIR_ENV).or_else(|| std::env::var_os(OLD_IPC_DIR_ENV));
    sockets_with(
        |key| {
            if key == "IPC_DIR" {
                fake.clone()
            } else {
                std::env::var_os(key)
            }
        },
        cfg!(windows),
    )
}

fn sockets_with(var: impl Fn(&str) -> Option<std::ffi::OsString>, windows: bool) -> Vec<PathBuf> {
    let names = (0..10).map(|n| format!("discord-ipc-{n}"));
    if let Some(dir) = var("IPC_DIR") {
        return names.map(|n| PathBuf::from(&dir).join(n)).collect();
    }
    if windows {
        return names.map(|n| PathBuf::from(r"\\?\pipe\").join(n)).collect();
    }
    let mut dirs: Vec<PathBuf> = ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"]
        .into_iter()
        .filter_map(&var)
        .map(PathBuf::from)
        .collect();
    dirs.push("/tmp".into());
    dirs.dedup();
    let mut paths = Vec::new();
    for dir in dirs {
        for sub in ["", "app/com.discordapp.Discord", "snap.discord"] {
            paths.extend(names.clone().map(|n| dir.join(sub).join(n)));
        }
    }
    paths
}

#[cfg(unix)]
fn open(path: &std::path::Path) -> io::Result<Box<dyn Pipe>> {
    let stream = std::os::unix::net::UnixStream::connect(path)?;
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    Ok(Box::new(stream))
}

#[cfg(windows)]
fn open(path: &std::path::Path) -> io::Result<Box<dyn Pipe>> {
    let pipe = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)?;
    Ok(Box::new(pipe))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn playing(version: &str) -> Status {
        Status::Playing {
            version: version.into(),
        }
    }

    #[test]
    fn sockets_cover_where_discord_listens() {
        let env = |pairs: &'static [(&'static str, &'static str)]| {
            move |key: &str| {
                pairs
                    .iter()
                    .find(|(k, _)| *k == key)
                    .map(|(_, v)| std::ffi::OsString::from(v))
            }
        };
        let macos = sockets_with(env(&[("TMPDIR", "/var/folders/xy/abc/T/")]), false);
        assert_eq!(
            macos[0],
            PathBuf::from("/var/folders/xy/abc/T/discord-ipc-0")
        );
        assert!(macos.contains(&PathBuf::from("/var/folders/xy/abc/T/discord-ipc-9")));
        assert!(macos.contains(&PathBuf::from("/tmp/discord-ipc-0")));
        let linux = sockets_with(
            env(&[("XDG_RUNTIME_DIR", "/run/user/1000"), ("TMPDIR", "/tmp")]),
            false,
        );
        assert_eq!(linux[0], PathBuf::from("/run/user/1000/discord-ipc-0"));
        for path in [
            "/run/user/1000/app/com.discordapp.Discord/discord-ipc-0",
            "/run/user/1000/snap.discord/discord-ipc-0",
            "/tmp/discord-ipc-0",
        ] {
            assert!(linux.contains(&PathBuf::from(path)), "{path}");
        }
        assert_eq!(linux.len(), 2 * 3 * 10, "/tmp is listed once");
        let windows = sockets_with(env(&[("TEMP", r"C:\Temp")]), true);
        assert_eq!(windows.len(), 10);
        #[cfg(windows)]
        assert_eq!(windows[0], PathBuf::from(r"\\?\pipe\discord-ipc-0"));
        let fake = sockets_with(env(&[("IPC_DIR", "/tmp/hz")]), false);
        assert_eq!(fake.len(), 10);
        assert_eq!(fake[0], PathBuf::from("/tmp/hz/discord-ipc-0"));
    }

    #[test]
    fn frames_round_trip() {
        let frame = encode(FRAME, &json!({"cmd": "SET_ACTIVITY"}));
        assert_eq!(&frame[..4], &[1, 0, 0, 0]);
        assert_eq!(frame[4..8], (frame.len() as u32 - 8).to_le_bytes());
        let (op, value) = read_frame(&mut frame.as_slice()).unwrap();
        assert_eq!((op, value), (FRAME, json!({"cmd": "SET_ACTIVITY"})));
        assert!(read_frame(&mut &frame[..6]).is_err());
        let huge = [1, 0, 0, 0, 0, 0, 0, 2];
        assert!(read_frame(&mut huge.as_slice()).is_err());
    }

    #[test]
    fn activities_show_the_launcher_then_the_game() {
        assert_eq!(activity(&Status::Off, None), None);
        let menus = activity(&Status::Menus, None).unwrap();
        assert_eq!(menus["details"], "In the launcher");
        assert_eq!(menus["state"], "Minecraft: Java Edition");
        assert!(menus.get("timestamps").is_none());
        let shown = activity(&playing("26.4.1"), Some(1000)).unwrap();
        assert_eq!(shown["details"], "Playing Minecraft 26.4.1");
        assert_eq!(shown["state"], "Java Edition");
        assert_eq!(shown["timestamps"]["start"], 1000);
        assert!(shown.get("assets").is_none());
        assert!(shown.get("party").is_none());
    }

    #[test]
    fn time_counts_from_starting_the_game() {
        let mut w = Wanted {
            status: Status::Menus,
            since: None,
        };
        assert!(!w.update(Status::Menus, 10));
        assert!(w.update(playing("1"), 20));
        assert_eq!(w.since, Some(20));
        assert!(w.update(playing("2"), 30));
        assert_eq!(w.since, Some(30));
        assert!(w.update(Status::Menus, 40));
        assert_eq!(w.since, None);
        assert!(w.update(Status::Off, 50));
        assert_eq!(w.since, None);
    }

    #[test]
    fn long_or_multiline_versions_are_kept_short_and_on_one_line() {
        assert_eq!(clean("26.4.1\n"), "26.4.1");
        assert_eq!(clean("abc\0def").len(), 6);
        assert_eq!(clean(&"x".repeat(200)).len(), 100);
    }

    #[test]
    fn at_most_five_updates_in_twenty_seconds() {
        let t = Instant::now();
        let mut limit = RateLimit::default();
        for i in 0..5 {
            let now = t + Duration::from_secs(i);
            assert_eq!(limit.wait(now), Duration::ZERO);
            limit.record(now);
        }
        assert_eq!(
            limit.wait(t + Duration::from_secs(5)),
            Duration::from_secs(15)
        );
        assert_eq!(limit.wait(t + WINDOW), Duration::ZERO);
    }
}
