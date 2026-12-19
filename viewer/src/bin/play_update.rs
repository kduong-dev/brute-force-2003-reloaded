//! The check for a newer release (#770, viewer/docs/menu.md "A newer release"): once a run, on a
//! thread of its own, Reloaded asks GitHub for the project's releases, and when one is newer than this
//! build the title screen says so under its version (play_menu.rs `update_notice`). Reloaded's own: the
//! game had nothing like it. It only tells: the player downloads the new release themselves (an updater
//! is out of the ticket's scope).
//!
//! **The request** (`ask`, `get`): `GET /repos/kduong-dev/brute-force-2003-reloaded/releases` of
//! GitHub's public API (`HOST`, `PATH`), not `/releases/latest`, which skips pre-releases: the 0.x
//! alphas are published as pre-releases (#766). It carries a generic User-Agent,
//! "BruteForceReloaded/<version>" (`AGENT`: GitHub's API refuses a request without one), the API's own
//! headers (`HEADERS`) and nothing about the player: no id, no cookie, no telemetry (GitHub sees the
//! address the request comes from, as it does for any download). It goes through Windows' own HTTP
//! client, WinHTTP (`win32`): the system's TLS, its certificate store and its proxy settings, its calls
//! declared here as play_release.rs declares its kernel32 ones, so the check brings no crate and no
//! licence into the build. Elsewhere than Windows (the releases are Windows' alone) there is no client,
//! and the check says so.
//!
//! **The answer** (`newest`, read with the crate's own JSON reader, bf_viewer::json): the reply's
//! releases that aren't drafts, each one's tag read as a version (`Version`: semver's order, a leading
//! "v" ignored), the highest of them. Newer than this build
//! (`CARGO_PKG_VERSION`, viewer/Cargo.toml) is the notice; the same or older is nothing. Anything else
//! (no network, a refusal, GitHub's rate limit, a reply that doesn't read) is one log line and nothing
//! on screen.
//!
//! **When** (`step`): once a run, the first frame OPTIONS' Check for Updates is on
//! (`Settings::check_updates`, on by default) once Reloaded has its game's files: when the boot has read
//! them (the app past `AppState::Boot`) and no first-run setup is up (play_setup.rs `Setup`; the product
//! owner's of 2026-12-19: nothing is asked while the setup shows, and its last page's tick box sets the
//! setting, play_setup.rs `keep_updates`), or later when the player turns it on. Never in a run that leaves
//! the player's folders alone (play_settings.rs `private_run`: a test run, BF_SETTINGS set), unless
//! BF_UPDATE_CHECK asks. Nothing waits for the thread: the title comes in at once, a server that doesn't
//! answer is given up after `TIMEOUT_MS` a step, one that trickles its reply once `REQUEST_LIMIT` is past,
//! and quitting doesn't wait for it either.
//!
//! **The notice** (`UpdateCheck::notice`): "v0.2.0 (alpha) is out:
//! github.com/kduong-dev/brute-force-2003-reloaded/releases", on the title alone, under the version line
//! in its corner, while Check for Updates is on (turning it off takes the line away).
//!
//! Test hooks (viewer/docs/menu.md "A newer release"):
//!  * BF_UPDATE_FAKE=<tag>: the reply's newest tag, with no request, in any run (a test run too): for a
//!    capture of the notice (`v0.2.0`) or of none (`v0.1.0`). Check for Updates off still means nothing.
//!  * BF_UPDATE_CHECK=1: ask GitHub in a run that leaves the player's folders alone (a test run,
//!    BF_SETTINGS=none), to try the request end to end. Check for Updates off still says no.
//!  * BF_UPDATE_HOST=<host>: ask that server instead of api.github.com, on the same path, for a failure
//!    on purpose: `nowhere.invalid` is found nowhere, an address that doesn't answer (10.255.255.1)
//!    times out.

// (elsewhere than Windows nothing sends the request: its constants are left to the tests)
#![cfg_attr(not(windows), allow(dead_code))]

use std::cmp::Ordering;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use bevy::prelude::*;
use bf_viewer::json;

use super::release::VERSION;
use super::Settings;

/// GitHub's API server, which the request goes to unless BF_UPDATE_HOST names another.
pub const HOST: &str = "api.github.com";
/// The project's releases in GitHub's API: every published release, pre-releases among them
/// (`/releases/latest` skips those, #766), newest first. The 20 newest are plenty to find the highest
/// version (`newest`), and keep the reply to tens of kilobytes (the API's default is 30).
pub const PATH: &str = "/repos/kduong-dev/brute-force-2003-reloaded/releases?per_page=20";
/// The releases page the notice names, without its "https://" (Reloaded's own words for it).
pub const PAGE: &str = "github.com/kduong-dev/brute-force-2003-reloaded/releases";
/// The request's User-Agent: Reloaded's name and version, nothing of the player's or the machine's
/// (the ticket's words; GitHub's API refuses a request without one).
pub const AGENT: &str = concat!("BruteForceReloaded/", env!("CARGO_PKG_VERSION"));
/// The request's other headers: the media type and the API version GitHub's REST documentation asks
/// a client to send.
const HEADERS: &str = "Accept: application/vnd.github+json\r\nX-GitHub-Api-Version: 2022-11-28";
/// How long each step of the request may take, in milliseconds (finding the server, connecting,
/// sending, each read of the reply): Reloaded's own, a guess at plenty for a reply of tens of
/// kilobytes. WinHTTP's own defaults are no limit to find the server and 60 s to connect.
const TIMEOUT_MS: i32 = 15_000;
/// The most of a reply that is read, in bytes: 20 releases with their notes are tens of kilobytes, so
/// a reply past this is no list of GitHub's (Reloaded's own bound).
const MAX_REPLY: usize = 4 << 20;
/// How long after the request began a read of its reply's body may still start (Reloaded's own bound,
/// #770's review): `TIMEOUT_MS` holds each step and each read, but a server that sends a few bytes inside
/// every read's limit would keep the thread reading for as long as it went on. Checked before each read
/// (`read_body`), so the reading is over by this and one read's `TIMEOUT_MS`. The steps before the body
/// keep their own limits: `TIMEOUT_MS` each, and the reply's headers WinHTTP's for them all (90 s,
/// WINHTTP_OPTION_RECEIVE_RESPONSE_TIMEOUT's default in its documentation). A whole reply came in 0.14 to
/// 0.41 s in this ticket's runs.
const REQUEST_LIMIT: Duration = Duration::from_secs(60);
/// How much of the reply one read asks for (bytes): Reloaded's own.
const CHUNK: usize = 16 * 1024;
/// BF_UPDATE_FAKE: the reply's newest tag, with no request (the module notes).
pub const FAKE_HOOK: &str = "BF_UPDATE_FAKE";
/// BF_UPDATE_CHECK: ask even in a run that leaves the player's folders alone (the module notes).
pub const CHECK_HOOK: &str = "BF_UPDATE_CHECK";
/// BF_UPDATE_HOST: the server asked instead of `HOST` (the module notes).
pub const HOST_HOOK: &str = "BF_UPDATE_HOST";

/// A release's version, as semver orders them (semver.org 2.0.0, section 11): the major, minor and
/// patch numbers, then a pre-release's dot-separated identifiers, which put it before the release of
/// the same numbers (0.2.0-rc.1 < 0.2.0). A build's metadata (`+...`) doesn't count. Reloaded's tags
/// are "v" and viewer/Cargo.toml's version (#766's release workflow); this build's is
/// `CARGO_PKG_VERSION`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version {
    /// major, minor, patch
    numbers: [u64; 3],
    /// the pre-release's identifiers, none for a release
    pre: Vec<Ident>,
}

/// A pre-release identifier: a number, compared as one, or a word, compared by its ASCII, a number
/// coming before a word (semver section 11.4.3). The variants are in that order, so the derived order
/// is semver's.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Ident {
    /// digits alone
    Number(u64),
    /// letters, digits and hyphens
    Word(String),
}

impl Version {
    /// The version a tag or a version is: `v0.2.0`, `0.2.0`, `V1.0.0-rc.1+build.5`; None for anything
    /// else (`v0.2`, `latest`, `v0.2.0-`), which the check leaves out.
    pub fn parse(text: &str) -> Option<Version> {
        let text = text.trim();
        let text = text.strip_prefix(['v', 'V']).unwrap_or(text);
        let text = text.split_once('+').map_or(text, |(version, _)| version);
        let (core, pre) = text.split_once('-').map_or((text, None), |(core, pre)| (core, Some(pre)));
        let digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
        let number = |t: &str| if digits(t) { t.parse::<u64>().ok() } else { None };
        let parts: Vec<&str> = core.split('.').collect();
        let [major, minor, patch] = parts[..] else { return None };
        let numbers = [number(major)?, number(minor)?, number(patch)?];
        let pre = match pre {
            None => vec![],
            Some(pre) => pre.split('.').map(|i| match i {
                _ if digits(i) => i.parse().ok().map(Ident::Number),
                _ if !i.is_empty() && i.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') => Some(Ident::Word(i.to_string())),
                _ => None,
            }).collect::<Option<Vec<_>>>()?,
        };
        Some(Version { numbers, pre })
    }

    /// This build's version: viewer/Cargo.toml's (`CARGO_PKG_VERSION`), which is semver (cargo
    /// refuses a manifest whose version isn't).
    pub fn current() -> Version {
        Version::parse(env!("CARGO_PKG_VERSION")).expect("cargo's package version is semver")
    }

    /// The words the notice gives it: "v", the version and, for a 0.x one, the stage, as play_release.rs
    /// `VERSION` shows this build's ("v0.2.0 (alpha)"; the product owner called the 0.x releases alpha,
    /// 2026-12-13, #44). A later stage has no word yet: "v1.0.0".
    pub fn shown(&self) -> String {
        let stage = if self.numbers[0] == 0 { " (alpha)" } else { "" };
        format!("v{self}{stage}")
    }
}

impl std::fmt::Display for Version {
    /// The version as semver writes it: `0.2.0`, `0.2.0-rc.1`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let [major, minor, patch] = self.numbers;
        write!(f, "{major}.{minor}.{patch}")?;
        for (k, i) in self.pre.iter().enumerate() {
            f.write_str(if k == 0 { "-" } else { "." })?;
            match i {
                Ident::Number(n) => write!(f, "{n}")?,
                Ident::Word(w) => f.write_str(w)?,
            }
        }
        Ok(())
    }
}

impl Ord for Version {
    /// Semver's precedence (section 11): the numbers in turn; then a release after its pre-releases;
    /// then two pre-releases' identifiers in turn, the shorter list first when one is the start of the
    /// other (a `Vec`'s own order).
    fn cmp(&self, other: &Self) -> Ordering {
        self.numbers.cmp(&other.numbers).then_with(|| match (self.pre.is_empty(), other.pre.is_empty()) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            (false, false) => self.pre.cmp(&other.pre),
        })
    }
}

impl PartialOrd for Version {
    /// `Ord`'s.
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// What a reply lists: its published releases (drafts left out) and the highest version among their
/// tags, if any reads as one.
#[derive(Clone, Debug, PartialEq)]
pub struct Releases {
    /// the releases that aren't drafts
    pub count: usize,
    /// the highest of their tags' versions
    pub newest: Option<Version>,
}

/// The releases a reply lists (GitHub's JSON: a list of release objects, each with its `tag_name` and
/// `draft`), the drafts left out (only a maintainer's token lists one, which the check never has, but
/// a draft isn't out), and the highest of their versions; a tag that isn't a version is passed over.
/// Read with the crate's own JSON reader (bf_viewer::json, #188's: RFC 8259, a nesting limit, an
/// error for a broken text, never a crash). The error says why the reply isn't such a list.
pub fn newest(reply: &[u8]) -> Result<Releases, String> {
    let text = std::str::from_utf8(reply).map_err(|e| format!("the reply isn't UTF-8: {e}"))?;
    let reply = json::parse(text).map_err(|e| format!("the reply isn't JSON: {e}"))?;
    let list = reply.items().ok_or("the reply isn't a list of releases")?;
    let published: Vec<&json::Value> = list.iter().filter(|r| r.get("draft").and_then(json::Value::as_bool) != Some(true)).collect();
    let newest = published.iter().filter_map(|r| r.get("tag_name")?.as_str()).filter_map(Version::parse).max();
    Ok(Releases { count: published.len(), newest })
}

/// The newer release the title names, if `newest` is newer than this build's `current`.
fn newer(newest: Option<&Version>, current: &Version) -> Option<Version> {
    newest.filter(|v| *v > current).cloned()
}

/// The thread's answer: the releases or why there are none, and how long the request took.
type Answer = (Result<Releases, String>, Duration);

/// Where the run's check is (`step`).
enum Stage {
    /// not started: Check for Updates hasn't been on yet, or the game's files aren't in yet (the boot, the
    /// first-run setup); `said_off`, `said_setup`: the log has said that it is off, that it waits for the
    /// setup
    Waiting { said_off: bool, said_setup: bool },
    /// the request is on its thread, whose answer comes in the slot
    Asking(Arc<Mutex<Option<Answer>>>),
    /// over: answered, faked, refused or failed (once a run)
    Done,
}

/// The check's state in the app (`plugin`): what the run allows, the thread's answer as it comes, and
/// the newer release once known, which the title's notice names (play_menu.rs `update_notice`).
#[derive(Resource)]
pub struct UpdateCheck {
    /// BF_UPDATE_FAKE's tag, if it is set: the reply, with no request
    fake: Option<String>,
    /// why this run asks nothing, if it asks nothing: play_settings.rs `private_run`'s answer (a test
    /// run, BF_SETTINGS set), unless BF_UPDATE_CHECK=1
    private: Option<String>,
    /// the server asked: `HOST`, or BF_UPDATE_HOST's
    host: String,
    /// where the check is
    stage: Stage,
    /// the newer release, once the answer names one
    newer: Option<Version>,
}

impl UpdateCheck {
    /// The run's check from its environment: BF_UPDATE_FAKE, BF_UPDATE_HOST, and whether it may ask
    /// (`private`, play_settings.rs `private_run`'s answer, waived by BF_UPDATE_CHECK=1).
    fn from_env(private: Option<String>) -> UpdateCheck {
        let var = |name: &str| std::env::var(name).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
        let forced = var(CHECK_HOOK).is_some_and(|v| v != "0");
        UpdateCheck {
            fake: var(FAKE_HOOK),
            private: private.filter(|_| !forced),
            host: var(HOST_HOOK).unwrap_or_else(|| HOST.to_string()),
            stage: Stage::Waiting { said_off: false, said_setup: false },
            newer: None,
        }
    }

    /// The title's line about a newer release, once the answer names one: "v0.2.0 (alpha) is out:
    /// github.com/..." (Reloaded's own words). The title shows it while Check for Updates is on.
    pub fn notice(&self) -> Option<String> {
        self.newer.as_ref().map(|v| format!("{} is out: {PAGE}", v.shown()))
    }

    /// Takes an answer's releases (`took`: how long the request took; none for BF_UPDATE_FAKE's): the newer
    /// one, if there is one, for the notice, and the log's line.
    fn found(&mut self, releases: &Releases, took: Option<Duration>) {
        self.newer = newer(releases.newest.as_ref(), &Version::current());
        let how = match took {
            Some(t) => format!("{} release{} listed, after {:.2} s", releases.count, if releases.count == 1 { "" } else { "s" }, t.as_secs_f32()),
            None => format!("{FAKE_HOOK}, no request"),
        };
        match (&self.newer, &releases.newest) {
            (Some(v), _) => println!("update check: {} is out, this is {VERSION} ({how}): the title says so", v.shown()),
            (None, Some(v)) => println!("update check: nothing newer than {VERSION} (the newest is {}; {how})", v.shown()),
            (None, None) if releases.count == 0 => println!("update check: no release out yet ({how})"),
            (None, None) => println!("update check: no release's tag is a version ({how})"),
        }
    }
}

/// Whether the check may go (`step`): Reloaded has its game's files, so no first-run setup is up and none
/// can come (the product owner's of 2026-12-19, #770: nothing asked while the setup shows). That is past
/// the boot (`AppState::Boot`, whose screen, or the setup in its place, is up until the boot has read the
/// files: play_menu.rs `leave_boot`; a map started straight away never has it) with no setup up
/// (`setup_up`: play_setup.rs `Setup`, which OPTIONS' Game Folder puts over the menu too).
fn ready(state: &super::AppState, setup_up: bool) -> bool {
    *state != super::AppState::Boot && !setup_up
}

/// The check in the app: its state, from the run's environment, and its frame, in `PreUpdate` so the
/// menus' systems (`Update`) see an answer in the frame it comes.
pub fn plugin(app: &mut App) {
    let private = super::settings::private_run(&super::settings::Env::current());
    app.insert_resource(UpdateCheck::from_env(private)).add_systems(PreUpdate, step);
}

/// The check's frame: the first frame Check for Updates is on with the game's files in (`ready`), the
/// answer faked (BF_UPDATE_FAKE), refused (a run that leaves the player's folders alone) or asked for
/// (`ask`'s thread); then, once the thread has answered, the answer read. Each outcome is one log line, as
/// are the setting off and the wait for the first-run setup.
fn step(settings: Res<Settings>, state: Res<State<super::AppState>>, setup: Option<Res<super::setup::Setup>>, mut check: ResMut<UpdateCheck>) {
    // (nothing watches the check for changes: the title's notice reads it every frame)
    let check = check.bypass_change_detection();
    match &mut check.stage {
        Stage::Done => {}
        Stage::Waiting { said_off, .. } if !settings.check_updates => {
            if !*said_off {
                println!("update check: off (OPTIONS' Check for Updates): nothing is asked");
                *said_off = true;
            }
        }
        Stage::Waiting { said_setup, .. } if !ready(state.get(), setup.is_some()) => {
            if setup.is_some() && !*said_setup {
                println!("update check: waits until the first-run setup is done: nothing is asked while it is up");
                *said_setup = true;
            }
        }
        Stage::Waiting { .. } => {
            check.stage = Stage::Done;
            if let Some(tag) = check.fake.clone() {
                match Version::parse(&tag) {
                    Some(v) => check.found(&Releases { count: 1, newest: Some(v) }, None),
                    None => println!("update check: {FAKE_HOOK}=\"{tag}\" isn't a version: nothing is shown"),
                }
            } else if let Some(why) = &check.private {
                println!("update check: none in this run ({why}: a run that leaves the player's folders alone; {CHECK_HOOK}=1 asks all the same)");
            } else if let Some(slot) = ask(check.host.clone()) {
                println!("update check: asking https://{}{PATH}", check.host);
                check.stage = Stage::Asking(slot);
            }
        }
        Stage::Asking(slot) => {
            let Some((answer, took)) = slot.lock().ok().and_then(|mut s| s.take()) else { return };
            check.stage = Stage::Done;
            match answer {
                Ok(releases) => check.found(&releases, Some(took)),
                Err(why) => println!("update check: failed after {:.2} s ({why}): nothing is shown", took.as_secs_f32()),
            }
        }
    }
}

/// A reply's body, read by `read` until its end (each call fills the start of the buffer it is given and
/// says how much, 0 at the end; or why it failed): an error once it is past `MAX_REPLY`, or instead of a
/// read that would start with `elapsed` (the time since the request began: the clock, or a test's) past
/// `REQUEST_LIMIT`.
fn read_body(mut read: impl FnMut(&mut [u8]) -> Result<usize, String>, elapsed: impl Fn() -> Duration) -> Result<Vec<u8>, String> {
    let (mut body, mut chunk) = (Vec::new(), vec![0u8; CHUNK]);
    loop {
        if elapsed() > REQUEST_LIMIT {
            return Err(format!("no whole reply in {} s", REQUEST_LIMIT.as_secs()));
        }
        let n = read(&mut chunk)?;
        if n == 0 {
            return Ok(body);
        }
        body.extend_from_slice(&chunk[..n.min(CHUNK)]);
        if body.len() > MAX_REPLY {
            return Err(format!("the reply is over {MAX_REPLY} bytes"));
        }
    }
}

/// Starts the request on a thread of its own (named "update check"), which nothing waits for: its
/// answer and how long it took go in the slot `step` reads. None, and a log line, if the thread can't
/// be made.
fn ask(host: String) -> Option<Arc<Mutex<Option<Answer>>>> {
    let slot = Arc::new(Mutex::new(None));
    let theirs = slot.clone();
    let started = Instant::now();
    let thread = std::thread::Builder::new().name("update check".into()).spawn(move || {
        let answer = get(&host, PATH).and_then(|reply| newest(&reply));
        if let Ok(mut s) = theirs.lock() {
            *s = Some((answer, started.elapsed()));
        }
    });
    match thread {
        Ok(_) => Some(slot),
        Err(e) => {
            println!("update check: no thread for it ({e}): nothing is asked");
            None
        }
    }
}

/// The reply's body to `GET https://<host><path>` (`win32::get`), or why there is none.
#[cfg(windows)]
fn get(host: &str, path: &str) -> Result<Vec<u8>, String> {
    win32::get(host, path)
}

/// Elsewhere than Windows there is no HTTP client in the build (the releases are Windows' alone, the
/// product owner's decision 3 of 2026-12-13): the check says so.
#[cfg(not(windows))]
fn get(_host: &str, _path: &str) -> Result<Vec<u8>, String> {
    Err("no HTTP client on this system: the releases are Windows' alone".into())
}

/// Windows' own HTTP client, WinHTTP (winhttp.dll, in every Windows since XP), the calls the request
/// needs declared here rather than pulling in a crate (as play_release.rs declares its kernel32 ones):
/// a session, a connection and a request, each a handle closed when it goes. TLS, the certificates and
/// the proxy are the system's. Values from the Windows SDK's winhttp.h.
#[cfg(windows)]
mod win32 {
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};

    /// `WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY`: the system's proxy settings, found as the browser finds them
    /// (Windows 8.1 and later).
    const ACCESS_AUTOMATIC_PROXY: u32 = 4;
    /// `WINHTTP_ACCESS_TYPE_DEFAULT_PROXY`: WinHTTP's own proxy setting, for a Windows without the above.
    const ACCESS_DEFAULT_PROXY: u32 = 0;
    /// `INTERNET_DEFAULT_HTTPS_PORT`.
    const HTTPS_PORT: u16 = 443;
    /// `WINHTTP_FLAG_SECURE`: the request over TLS.
    const FLAG_SECURE: u32 = 0x0080_0000;
    /// `WINHTTP_QUERY_STATUS_CODE` with `WINHTTP_QUERY_FLAG_NUMBER`: the reply's status as a number.
    const QUERY_STATUS_NUMBER: u32 = 19 | 0x2000_0000;
    /// `(DWORD)-1L` for a header string's length: it ends in a 0.
    const ENDS_IN_ZERO: u32 = u32::MAX;

    #[link(name = "winhttp")]
    extern "system" {
        /// `WinHttpOpen`: a session, with its User-Agent and proxy settings (synchronous: no flags).
        fn WinHttpOpen(agent: *const u16, access: u32, proxy: *const u16, bypass: *const u16, flags: u32) -> *mut c_void;
        /// `WinHttpSetTimeouts`: the session's limits, in ms, to find the server, connect, send and receive.
        fn WinHttpSetTimeouts(handle: *mut c_void, resolve: i32, connect: i32, send: i32, receive: i32) -> i32;
        /// `WinHttpConnect`: a connection to a server and port (made when the request is sent).
        fn WinHttpConnect(session: *mut c_void, server: *const u16, port: u16, reserved: u32) -> *mut c_void;
        /// `WinHttpOpenRequest`: a request of a verb and a path, HTTP/1.1 (`version` null), no referrer, any
        /// type accepted (null), its flags.
        fn WinHttpOpenRequest(connect: *mut c_void, verb: *const u16, path: *const u16, version: *const u16, referrer: *const u16,
                              accept: *const *const u16, flags: u32) -> *mut c_void;
        /// `WinHttpSendRequest`: sends it, with its extra headers and no body.
        fn WinHttpSendRequest(request: *mut c_void, headers: *const u16, headers_length: u32, optional: *mut c_void, optional_length: u32,
                              total_length: u32, context: usize) -> i32;
        /// `WinHttpReceiveResponse`: waits for the reply's headers.
        fn WinHttpReceiveResponse(request: *mut c_void, reserved: *mut c_void) -> i32;
        /// `WinHttpQueryHeaders`: a header of the reply (here its status, as a number).
        fn WinHttpQueryHeaders(request: *mut c_void, info: u32, name: *const u16, buffer: *mut c_void, length: *mut u32, index: *mut u32) -> i32;
        /// `WinHttpReadData`: the next bytes of the reply's body, waiting for them; 0 read is its end.
        fn WinHttpReadData(request: *mut c_void, buffer: *mut c_void, to_read: u32, read: *mut u32) -> i32;
        /// `WinHttpCloseHandle`: closes a handle (a request's before its connection's before its session's).
        fn WinHttpCloseHandle(handle: *mut c_void) -> i32;
    }

    /// A WinHTTP handle (`HINTERNET`), closed when it goes.
    struct Handle(*mut c_void);

    impl Handle {
        /// The handle a call gave, or, when it gave none, why (`failed`).
        fn of(raw: *mut c_void, what: &str) -> Result<Handle, String> {
            if raw.is_null() { Err(failed(what)) } else { Ok(Handle(raw)) }
        }
    }

    impl Drop for Handle {
        /// Closes it.
        fn drop(&mut self) {
            // SAFETY: a handle WinHTTP gave this module, closed once, here.
            unsafe {
                WinHttpCloseHandle(self.0);
            }
        }
    }

    /// `text` in UTF-16 with its ending 0, as WinHTTP's calls take strings.
    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// Why the call `what` failed: the thread's last error (`GetLastError`, which std reads), named when
    /// it is one of the usual (winhttp.h's `ERROR_WINHTTP_*`).
    fn failed(what: &str) -> String {
        let code = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
        let why = match code {
            12002 => "no answer in time",
            12007 => "the server's name wasn't found: no network?",
            12029 => "couldn't connect to the server",
            12030 => "the connection was dropped",
            12152 => "the server's answer didn't read",
            12175 => "the secure connection failed",
            _ => "",
        };
        if why.is_empty() { format!("{what}: error {code}") } else { format!("{what}: {why} (error {code})") }
    }

    /// The body of the reply to `GET https://<host><path>`, with the module's User-Agent and headers;
    /// an error for anything but a 200 reply (GitHub's rate limit is a 403 or a 429), a reply past
    /// `MAX_REPLY`, or one still coming in at `REQUEST_LIMIT` (`super::read_body`).
    pub fn get(host: &str, path: &str) -> Result<Vec<u8>, String> {
        let started = std::time::Instant::now();
        let (agent, server, verb, path, headers) = (wide(super::AGENT), wide(host), wide("GET"), wide(path), wide(super::HEADERS));
        // SAFETY (each call in this function): the strings are this function's, 0-ended, and live until it
        // returns, after the handles (dropped in the reverse of their making); the pointers WinHTTP fills
        // point at this function's locals, and a read's buffer at `read_body`'s, of the length it is given; a
        // null is each optional argument's "none", as winhttp.h's WINHTTP_NO_* macros are.
        let mut session = unsafe { WinHttpOpen(agent.as_ptr(), ACCESS_AUTOMATIC_PROXY, null(), null(), 0) };
        if session.is_null() {
            session = unsafe { WinHttpOpen(agent.as_ptr(), ACCESS_DEFAULT_PROXY, null(), null(), 0) };
        }
        let session = Handle::of(session, "opening WinHTTP")?;
        let t = super::TIMEOUT_MS;
        if unsafe { WinHttpSetTimeouts(session.0, t, t, t, t) } == 0 {
            return Err(failed("setting the time limits"));
        }
        let connection = Handle::of(unsafe { WinHttpConnect(session.0, server.as_ptr(), HTTPS_PORT, 0) }, "connecting")?;
        let request = Handle::of(unsafe { WinHttpOpenRequest(connection.0, verb.as_ptr(), path.as_ptr(), null(), null(), null(), FLAG_SECURE) },
                                 "making the request")?;
        if unsafe { WinHttpSendRequest(request.0, headers.as_ptr(), ENDS_IN_ZERO, null_mut(), 0, 0, 0) } == 0 {
            return Err(failed("sending the request"));
        }
        if unsafe { WinHttpReceiveResponse(request.0, null_mut()) } == 0 {
            return Err(failed("waiting for the reply"));
        }
        let (mut status, mut length) = (0u32, std::mem::size_of::<u32>() as u32);
        if unsafe { WinHttpQueryHeaders(request.0, QUERY_STATUS_NUMBER, null(), (&mut status as *mut u32).cast(), &mut length, null_mut()) } == 0 {
            return Err(failed("reading the reply's status"));
        }
        if status != 200 {
            return Err(format!("the server answered HTTP {status}"));
        }
        let read = |chunk: &mut [u8]| {
            let mut got = 0u32;
            let asked = u32::try_from(chunk.len()).unwrap_or(u32::MAX);
            if unsafe { WinHttpReadData(request.0, chunk.as_mut_ptr().cast(), asked, &mut got) } == 0 {
                return Err(failed("reading the reply"));
            }
            Ok(got as usize)
        };
        super::read_body(read, || started.elapsed())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A version, which the test's text must be.
    fn v(text: &str) -> Version {
        Version::parse(text).unwrap_or_else(|| panic!("{text} is a version"))
    }

    /// Tags read as semver, a leading "v" (either case) and a build's metadata aside; anything else
    /// isn't a version.
    #[test]
    fn tags_read_as_versions() {
        assert_eq!(v("v0.1.0"), v("0.1.0"));
        assert_eq!(v("V0.1.0"), v(" 0.1.0 "));
        assert_eq!(v("0.1.0+build.7"), v("0.1.0"));
        assert_eq!(v("v1.2.3-rc.1").to_string(), "1.2.3-rc.1");
        assert_eq!(v("1.2.3-alpha-2.x").to_string(), "1.2.3-alpha-2.x");
        for not in ["", "v", "latest", "v0.2", "0.2.0.1", "v0.2.0-", "0.2.0-rc..1", "0.x.0", "-1.0.0", "0.1.0-rc!", "vv0.1.0"] {
            assert_eq!(Version::parse(not), None, "{not:?}");
        }
        assert_eq!(Version::current().to_string(), env!("CARGO_PKG_VERSION"));
    }

    /// Semver's order (section 11's own example among them): the numbers as numbers, a pre-release
    /// before its release, numbers before words, a longer list after the shorter it starts with.
    #[test]
    fn versions_order_as_semver() {
        let order = ["0.1.0", "0.1.1", "0.2.0-alpha", "0.2.0-alpha.1", "0.2.0-alpha.beta", "0.2.0-beta", "0.2.0-beta.2", "0.2.0-beta.11",
                     "0.2.0-rc.1", "0.2.0", "0.10.0", "1.0.0", "1.0.1", "10.0.0"];
        for pair in order.windows(2) {
            assert!(v(pair[0]) < v(pair[1]), "{} < {}", pair[0], pair[1]);
        }
        assert_eq!(v("v0.2.0").cmp(&v("0.2.0+other")), Ordering::Equal);
    }

    /// The notice's words: "v", the version, "(alpha)" for a 0.x one (as play_release.rs `VERSION`).
    #[test]
    fn the_words() {
        assert_eq!(v("v0.2.0").shown(), "v0.2.0 (alpha)");
        assert_eq!(v("0.2.0-rc.1").shown(), "v0.2.0-rc.1 (alpha)");
        assert_eq!(v("1.0.0").shown(), "v1.0.0");
        assert_eq!(Version::current().shown(), VERSION);
    }

    /// The reply's newest release: the highest version of the published tags (GitHub lists newest first,
    /// but a later release of an older line can come first), drafts and tags that aren't versions
    /// passed over; an empty list is no release; a reply that isn't a list is an error.
    #[test]
    fn the_newest_release() {
        // (the shape of GitHub's reply: nested objects and lists, numbers, nulls, escapes)
        let reply = r#"[{"url":"https://api.github.com/x","id":123456789,"tag_name":"v0.1.1","draft":false,"prerelease":true,
                         "author":{"login":"someone","id":1,"site_admin":false},"assets":[{"name":"a.zip","size":1048576,"uploader":{"id":2}}],
                         "body":"Fixes \"this\" \u00e9 \ud83d\ude80\r\n- that","published_at":null},
                        {"tag_name":"v0.3.0","draft":true,"prerelease":true},
                        {"tag_name":"v0.2.0","draft":false,"prerelease":true,"body":"notes é 漢"},
                        {"tag_name":"nightly","prerelease":true},
                        {"name":"no tag"}]"#;
        assert_eq!(newest(reply.as_bytes()), Ok(Releases { count: 4, newest: Some(v("0.2.0")) }));
        assert_eq!(newest(b"[]"), Ok(Releases { count: 0, newest: None }));
        assert!(newest(br#"{"message":"API rate limit exceeded"}"#).unwrap_err().contains("isn't a list"));
        assert!(newest(b"<html>").unwrap_err().contains("isn't JSON"));
    }

    /// The reply's body is read to its end, but not past `MAX_REPLY`, and no read starts past `REQUEST_LIMIT`
    /// from the request's start (#770's review): a server that trickles a byte every 14 s (inside each
    /// read's `TIMEOUT_MS`) is given up after a minute and one more read, and a reply whose headers alone
    /// took past it isn't read at all.
    #[test]
    fn the_reply_is_bounded() {
        let parts: [&[u8]; 2] = [b"[{\"tag_name\"", b":\"v0.2.0\"}]"];
        let mut next = parts.into_iter();
        let body = read_body(|buf: &mut [u8]| Ok(next.next().map_or(0, |p| {
            buf[..p.len()].copy_from_slice(p);
            p.len()
        })), || Duration::ZERO);
        assert_eq!(body.as_deref(), Ok(&b"[{\"tag_name\":\"v0.2.0\"}]"[..]));
        let reads = std::cell::Cell::new(0u64);
        let trickle = read_body(|buf: &mut [u8]| {
            reads.set(reads.get() + 1);
            buf[0] = b' ';
            Ok(1)
        }, || Duration::from_secs(14 * reads.get()));
        assert_eq!(trickle, Err("no whole reply in 60 s".to_string()));
        assert_eq!(reads.get(), 5, "the fifth read ended at 70 s, past 60 s: no sixth");
        let late = read_body(|_: &mut [u8]| -> Result<usize, String> { panic!("a read started past the limit") },
                             || REQUEST_LIMIT + Duration::from_secs(1));
        assert_eq!(late, Err("no whole reply in 60 s".to_string()));
        let flood = read_body(|buf: &mut [u8]| Ok(buf.len()), || Duration::ZERO);
        assert!(flood.unwrap_err().contains("over 4194304 bytes"));
        assert_eq!(read_body(|_: &mut [u8]| Err("dropped".to_string()), || Duration::ZERO), Err("dropped".to_string()));
    }

    /// Only a newer release makes a notice: the same version or an older one, or none, is nothing.
    #[test]
    fn only_a_newer_release_is_named() {
        let current = v("0.1.0");
        assert_eq!(newer(Some(&v("0.1.1")), &current), Some(v("0.1.1")));
        assert_eq!(newer(Some(&v("0.2.0-rc.1")), &current), Some(v("0.2.0-rc.1")));
        assert_eq!(newer(Some(&v("0.1.0")), &current), None);
        assert_eq!(newer(Some(&v("0.1.0-rc.2")), &current), None);
        assert_eq!(newer(Some(&v("0.0.9")), &current), None);
        assert_eq!(newer(None, &current), None);
        let mut check = UpdateCheck::from_env(None);
        check.newer = Some(v("0.2.0"));
        assert_eq!(check.notice().as_deref(), Some("v0.2.0 (alpha) is out: github.com/kduong-dev/brute-force-2003-reloaded/releases"));
    }

    /// Nothing is asked before the boot has read the game's files, nor while the first-run setup (or OPTIONS'
    /// Game Folder's) is up: past the boot with no setup, in the menus or a map started straight away.
    #[test]
    fn it_waits_for_the_game_files() {
        use super::super::AppState;
        assert!(!ready(&AppState::Boot, false), "the boot screen: the setup may come yet");
        assert!(!ready(&AppState::Boot, true), "the first-run setup");
        assert!(!ready(&AppState::Menu, true), "OPTIONS' Game Folder");
        for state in [AppState::Intro, AppState::Menu, AppState::Playing, AppState::Loading] {
            assert!(ready(&state, false), "{state:?}");
        }
    }

    /// The request's User-Agent is Reloaded's name and version and nothing else.
    #[test]
    fn the_user_agent() {
        assert_eq!(AGENT, format!("BruteForceReloaded/{}", env!("CARGO_PKG_VERSION")));
        assert!(PATH.starts_with("/repos/kduong-dev/brute-force-2003-reloaded/releases") && !PATH.contains("latest"));
    }
}
