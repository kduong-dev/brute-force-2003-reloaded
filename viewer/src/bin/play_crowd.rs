//! A crowd past the deathmatch's eight slots (#897; viewer/docs/testtools/speed-test.md): how many
//! characters a frame can carry, for the match sizes of epic #896. **A test hook, Reloaded's own; the
//! game has no such match.** Normal play never comes here: without the hook nothing below runs, no
//! system is added, and the few places that ask it read "no".
//!
//! `BF_TEST_CROWD=<n>[,<option>...]`, n characters, 1 to `MOST` (0 too where they stand: the map alone):
//!
//!  - **They fight**, two teams (Blue and Red, turn about) in the deathmatch of slots (#852-#854): the
//!    same bots, brains, hunt, credit and 6 s respawns as a match on an arena has, one slot each, on any
//!    level with a walk graph (`BF_MAP`). No score or time limit, unless `BF_MATCH` sets one.
//!  - `stand=<x>:<z>:<yaw>`: they stand instead, brainless test map characters in rows ahead of (x, z)
//!    looking along yaw (degrees, 0 to -z), all inside the view: for the drawing alone. On a map file
//!    (`BF_TEST_MAP_FILE`) they come once it is loaded.
//!  - `cap=<n>`: the world's pair table's most tests a pass (below).
//!  - `index`: a pair is found in that table by its two characters' ids, not by looking through it from its
//!    first entry: what that search costs, by a run with and one without (below).
//!
//! **What is sized for eight, and the way round it here:**
//!
//!  - **The slots**: `play_bots::BOTS_MOST` and `Rules::bot_list` stop at seven bots, and only an arena
//!    (mp1-mp8) has a deathmatch of slots (`testworld::arena`). `Hook::bots` makes the slots' bots itself,
//!    and `begin_play` takes the hook as a deathmatch of slots on any level.
//!  - **The start points**: `SLOT_POINTS` names eight, an arena has 15 or 16 and the largest squad
//!    deathmatch map 26. A crowd has its own (`prepare`): as many points of the level's walk graph as it
//!    has characters (at least `LEAST_POINTS`), spread over its largest piece, which `play_bots::map_points`
//!    gives the start and the respawns. The game's rule stands: the point farthest from everyone.
//!  - **The pair table** (#928, play_pair_table.rs): a pass tests at most five of its due pairs, and a
//!    pair's next test is put off by up to 0.087 s for each one tested before it in the pass, or put in the
//!    table since the last. Eight No Allegiance players are 28 pairs; 64 against 64 are 4,096, which would
//!    each come up once in half a minute, their first tests spread over the first six minutes, and a bot
//!    sees a hostile only by its pair's last test. So the cap grows with the table (`pair_cap`: five for each
//!    28 pairs, the share eight players' have) and what puts a test off counts no further than eight players'
//!    pairs do (`stagger`): each pair is tested as often as in a match of eight.
//!  - **The player**, who would be one more fighter standing where he started: he is out of the world
//!    (`Player::absent`), and in a fight he goes where a bot goes (`watch`), so the picture, the sounds and
//!    the HUD are those of a player in the thick of it. Nobody sees, hits or walks into him, and he isn't
//!    one of the n.
//!  - **The score board** has eight rows and shows eight; **the radar** has no limit; **the sounds** have
//!    none either (every voice asked for is made); **each character's random stream** is its own, seeded by
//!    its slot (`play_bots::slot_bot`), so none is shared out thinner.
//!
//! The log of what a frame costs is `BF_FRAME_PARTS`' (play_frame_parts.rs), the series of runs
//! `tools/speed_test.py`'s.

use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use bf_viewer::bf::nav::{kind, Graph};

use super::play_bots::SlotBot;
use super::*;

/// The most characters the hook takes: twice the most the product owner wants in a match (128, #896).
/// Reloaded's own.
const MOST: usize = 256;

/// The fewest start points a crowd has: twice an arena's, so a small crowd's respawns have somewhere to
/// go as well. Reloaded's own.
const LEAST_POINTS: usize = 32;

/// The pairs of the most players the game's deathmatch has, eight, each hostile to the others (8 x 7 / 2):
/// what the pair table's five tests a pass are shared out over (`pair_cap`), and the most pairs its start
/// puts in at once (`stagger`).
pub(super) const EIGHT_PAIRS: usize = 28;

/// How far (m) a point of the walk graph may be from the floor under it to be a start point: the graph's
/// points stand on or a little over the ground. Reloaded's own.
const OFF_FLOOR: f32 = 1.5;

/// How near (m) another living character counts for the bot the watcher goes with (`busiest`): about the
/// range the guns fight at. Reloaded's own.
const WATCH_NEAR: f32 = 30.0;

/// How long (s) the watcher stays with one bot, while it lives: six views in a 30 s log. Reloaded's own.
const WATCH_FOR: f32 = 5.0;

/// The rows of a crowd that stands: how far ahead the first is, how far apart they are and how far apart
/// two in one stand (m), and how much of the picture's half width a row takes. Reloaded's own: 128
/// characters come to nine rows, the last 32 m away, none out of the picture.
const FIRST_ROW: f32 = 8.0;
const ROW: f32 = 3.0;
const SPACING: f32 = 1.8;
const ROW_WIDTH: f32 = 0.75;
/// The picture's shape the rows are made for: 16:9, the speed test's window sizes.
const ASPECT: f32 = 16.0 / 9.0;

/// `BF_TEST_CROWD` as it was set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Hook {
    /// how many characters
    pub count: usize,
    /// they stand, seen from there: x, z and the way it looks (radians), else they fight
    pub stand: Option<(f32, f32, f32)>,
    /// the pair table's most tests a pass, else as many as `pair_cap` gives it
    pub cap: Option<usize>,
    /// a pair looked up by its ids
    pub index: bool,
}

impl Hook {
    /// The hook's value read (the module's notes); what is wrong with one that can't be.
    fn parse(value: &str) -> Result<Hook, String> {
        let mut words = value.split(',').map(str::trim);
        let count = words.next().unwrap_or("");
        let count: usize = count.parse().map_err(|_| format!("{count:?} is no number of characters"))?;
        let mut hook = Hook { count, stand: None, cap: None, index: false };
        for word in words {
            match word.split_once('=') {
                None if word == "index" => hook.index = true,
                Some(("cap", n)) => hook.cap = Some(n.parse().ok().filter(|&n| n > 0).ok_or_else(|| format!("cap: {n:?} is no number of tests"))?),
                Some(("stand", place)) => {
                    let at: Vec<f32> = place.split(':').filter_map(|v| v.trim().parse().ok()).filter(|v: &f32| v.is_finite()).collect();
                    let [x, z, yaw] = at[..] else { return Err(format!("stand: {place:?} is no <x>:<z>:<yaw>")) };
                    hook.stand = Some((x, z, yaw.to_radians()));
                }
                _ => return Err(format!("{word:?} is no option")),
            }
        }
        if count > MOST || (count == 0 && hook.fights()) {
            return Err(format!("{count} characters: 1 to {MOST}"));
        }
        Ok(hook)
    }

    /// Whether the crowd fights (else it stands).
    pub fn fights(&self) -> bool {
        self.stand.is_none()
    }

    /// The crowd's characters as the deathmatch's bots, one for each slot from 1: Blue and Red turn about,
    /// each two of a kind across from each other, so both teams have the same characters; the kinds every
    /// seventh of a bot's 34 (`play_bots::bot_characters`), so even a small crowd has the game's and
    /// Reloaded's own in it. No difficulty of their own: the match's.
    pub fn bots(&self, game: &Game) -> Vec<SlotBot> {
        let kinds = play_bots::bot_characters(game);
        if kinds.is_empty() {
            println!("crowd: no characters for its bots in the game's data: none");
            return vec![];
        }
        (0..self.count).map(|k| {
            let (kind, name) = kinds[(k / 2 * 7) % kinds.len()].clone();
            SlotBot { slot: k + 1, kind, name, number: None, color: k % 2, difficulty: None }
        }).collect()
    }
}

/// `BF_TEST_CROWD`'s crowd, read once; None without the hook. A value that can't be read ends the run with
/// what is wrong with it: a measurement of something else is worth nothing.
pub(super) fn asked() -> Option<Hook> {
    static HOOK: OnceLock<Option<Hook>> = OnceLock::new();
    *HOOK.get_or_init(|| {
        let value = std::env::var("BF_TEST_CROWD").ok().filter(|v| !v.trim().is_empty())?;
        match Hook::parse(&value) {
            Ok(hook) => Some(hook),
            Err(why) => {
                eprintln!("BF_TEST_CROWD={value}: {why}");
                std::process::exit(2);
            }
        }
    })
}

/// Whether `u` is a crowd's watcher (the module's notes: the player, out of the world): play.rs
/// `update_player` leaves him out of the characters that push each other apart, and the radar shows what is
/// round him (play_hud.rs `radar_knowledge`).
pub(super) fn watches(u: &Player) -> bool {
    u.absent && u.controlled && asked().is_some()
}

/// The most of its due pairs one pass of the world's pair table tests, of `usual` (its `PER_PASS`), with
/// `entries` pairs in it: `usual` without a crowd; with one the hook's `cap`, else `usual` for each
/// `EIGHT_PAIRS`, at least `usual`.
pub(super) fn pair_cap(usual: usize, entries: usize) -> usize {
    match asked() {
        None => usual,
        Some(hook) => hook.cap.unwrap_or_else(|| (usual * entries).div_ceil(EIGHT_PAIRS).max(usual)),
    }
}

/// The count that puts a pair's test off in the world's pair table (its STAGGER's: the pairs tested before it in the
/// pass, or put in since the last): `count` without a crowd; with one no more than `most`, what a match of eight comes to.
pub(super) fn stagger(count: u32, most: usize) -> u32 {
    if asked().is_some() { count.min(most as u32) } else { count }
}

/// Whether the pair table looks a pair up by its ids (the hook's `index`).
pub(super) fn indexed() -> bool {
    asked().is_some_and(|hook| hook.index)
}

/// A crowd's start and respawn points (`prepare`), each with the way it faces.
static POINTS: Mutex<Vec<(Vec3, f32)>> = Mutex::new(Vec::new());

/// The start points a crowd has in place of the map's, with their names (none: 0) as `Arena::starts` and
/// `Arena::start_names` list them (play_bots.rs `map_points`); None without a crowd that fights.
pub(super) fn points() -> Option<(Vec<(Vec3, f32)>, Vec<u32>)> {
    asked().filter(Hook::fights)?;
    let points = POINTS.lock().unwrap_or_else(|p| p.into_inner()).clone();
    let names = vec![0; points.len()];
    (!points.is_empty()).then_some((points, names))
}

/// Which of `points` to take for `n` spread out over them (all of them where there are no more): the first,
/// then each time the one farthest from those taken, by its nearest: the game's own way to pick a respawn
/// (play_bots.rs `farthest`).
fn spread(points: &[Vec3], n: usize) -> Vec<usize> {
    if points.is_empty() || n == 0 {
        return vec![];
    }
    let mut taken = vec![0];
    let mut near: Vec<f32> = points.iter().map(|p| p.distance_squared(points[0])).collect();
    while taken.len() < n.min(points.len()) {
        let next = (0..points.len()).max_by(|&a, &b| near[a].total_cmp(&near[b]).then(b.cmp(&a))).unwrap_or(0);
        taken.push(next);
        for (d, p) in near.iter_mut().zip(points) {
            *d = d.min(p.distance_squared(points[next]));
        }
    }
    taken
}

/// The start points of a crowd that fights on `level` (`begin_play`, before its bots are put on them): of
/// the plain world points of the walk graph's largest piece (each can be walked to from each other) with a
/// floor under them, as many as the crowd has characters and at least `LEAST_POINTS`, spread out, each
/// facing the middle of them all.
pub(super) fn prepare(level: Option<&Level>) {
    let Some(hook) = asked().filter(Hook::fights) else { return };
    let graph = level.map(|l| Graph::new(&l.points));
    let (piece, _) = graph.as_ref().map_or((vec![], vec![]), Graph::strong);
    let arena = world::arena();
    let floor = |at: Vec3| {
        let (y, _) = arena.as_ref()?.floor_below(at.x, at.z, at.y + 1.0, world::Body::Character)?;
        ((y - at.y).abs() <= OFF_FLOOR).then_some(Vec3::new(at.x, y, at.z))
    };
    let all: Vec<Vec3> = graph.iter().flat_map(|g| g.nodes.iter().enumerate())
        .filter(|&(i, n)| n.kind == kind::WORLD && piece.get(i) == Some(&0) && graph.as_ref().is_some_and(|g| g.valid(i as u32)))
        .filter_map(|(_, n)| floor(n.at)).collect();
    let taken: Vec<Vec3> = spread(&all, hook.count.max(LEAST_POINTS)).into_iter().map(|i| all[i]).collect();
    let middle = taken.iter().sum::<Vec3>() / taken.len().max(1) as f32;
    let points: Vec<(Vec3, f32)> = taken.into_iter().map(|p| {
        let to = middle - p;
        (p, if to.xz().length_squared() < 1.0 { 0.0 } else { (-to.x).atan2(-to.z) })
    }).collect();
    println!("crowd: {} characters, two teams; {} start points of the {} in the walk graph's largest piece{}", hook.count, points.len(), all.len(),
             if points.is_empty() { ": the map's own instead" } else { "" });
    *POINTS.lock().unwrap_or_else(|p| p.into_inner()) = points;
}

/// Whether the crowd is in its places (`ready`).
static PLACED: AtomicBool = AtomicBool::new(false);

/// Whether a crowd is in its places, or there is none to wait for: a frame's times are worth logging
/// (play_frame_parts.rs).
pub(super) fn ready() -> bool {
    asked().is_none_or(|hook| hook.fights()) || PLACED.load(Relaxed)
}

/// Where the `n` characters of a crowd that stands are, seen from the watcher: each its place to the right
/// of him and ahead of him (m), row after row, a row as wide as the picture is there (`ROW_WIDTH`).
fn rows(n: usize) -> Vec<Vec2> {
    let half = (fov_at(1.0) * 0.5).tan() * ASPECT * ROW_WIDTH;
    let mut places = vec![];
    let mut ahead = FIRST_ROW;
    while places.len() < n {
        let row = ((2.0 * ahead * half / SPACING) as usize + 1).min(n - places.len());
        let left = (row - 1) as f32 * 0.5;
        places.extend((0..row).map(|i| Vec2::new((i as f32 - left) * SPACING, ahead)));
        ahead += ROW;
    }
    places
}

/// Puts a crowd that stands in its places, once, as soon as the map it stands on is there (a map file's
/// ground and things come in the frames after the start: play_editor_maps.rs `MapFiles::loading`): the
/// watcher at the hook's place, the rest ahead of him, facing him, each as the match would make it but a
/// dummy (it fights nobody, and has no brain). `spawn_player` makes their bodies in the same frame.
fn stand(mut player: ResMut<Player>, mut squad: ResMut<Squad>, game: Res<GameData>, files: Option<Res<editor_maps::MapFiles>>) {
    let Some((hook, (x, z, yaw))) = asked().and_then(|h| Some((h, h.stand?))) else { return };
    if PLACED.load(Relaxed) || files.is_some_and(|f| f.loading()) {
        return;
    }
    PLACED.store(true, Relaxed);
    let put = |u: &mut Player, x: f32, z: f32, yaw: f32| {
        let top = world::arena().and_then(|a| a.ground(x, z)).unwrap_or(0.0) + 1.0;
        u.position = Vec3::new(x, stand_y(x, z, top, world::Body::Character) - GROUND, z);
        u.prev_xz = Vec2::new(x, z);
        u.fall_from = u.position.y + GROUND;
        (u.yaw, u.cam_yaw, u.cam_pitch) = (yaw, yaw, 0.0);
        if let Some(npc) = u.npc.as_mut() {
            npc.face = yaw;
        }
    };
    put(&mut player, x, z, yaw);
    player.rig.cut = true;
    let (ahead, right) = (Vec2::new(-yaw.sin(), -yaw.cos()), Vec2::new(yaw.cos(), -yaw.sin()));
    let bots = hook.bots(&game.0);
    let made = bots.len();
    for (b, place) in bots.iter().zip(rows(made)) {
        let mut u = play_bots::slot_bot(b);
        if let Some(npc) = u.npc.as_mut() {
            npc.fight = false;
        }
        let at = Vec2::new(x, z) + right * place.x + ahead * place.y;
        put(&mut u, at.x, at.y, wrap_angle(yaw + std::f32::consts::PI));
        squad.0.push(u);
    }
    println!("crowd: {made} characters standing ahead of ({x:.1}, {z:.1}), feet at y {:.2}", player.position.y + GROUND);
}

/// The bot the watcher is with, and how long he stays (s).
#[derive(Resource, Default)]
struct Watched {
    who: Option<Who>,
    left: f32,
}

/// The bot of `squad` with the most living characters within `WATCH_NEAR` of it, alive and with a body, but
/// `last`, whom the watcher was with (unless there is no other); the first of the squad's where two have as many.
fn busiest(squad: &[Player], last: Option<Who>) -> Option<&Player> {
    let living = |u: &&Player| !u.dead && !u.absent && u.loaded.is_some();
    let near = |u: &Player| squad.iter().filter(living).filter(|o| o.position.distance_squared(u.position) < WATCH_NEAR * WATCH_NEAR).count();
    let pick = |but: Option<Who>| squad.iter().filter(living).filter(|u| Some(u.who()) != but).rev().max_by_key(|u| near(u));
    pick(last).or_else(|| pick(None))
}

/// Takes the watcher along with a bot (the module's notes), after the characters' step and before the
/// sounds and the camera, which read where the player stands and looks: the busiest one (`busiest`), another
/// after `WATCH_FOR` or at its death, the camera cut behind it.
fn watch(time: Res<Time>, mut watched: ResMut<Watched>, mut player: ResMut<Player>, squad: Res<Squad>) {
    watched.left -= frame_dt(&time);
    let same = watched.who.filter(|_| watched.left > 0.0).and_then(|w| squad.0.iter().find(|u| u.who() == w && !u.dead && u.loaded.is_some()));
    let Some(u) = same.or_else(|| busiest(&squad.0, watched.who)) else { return };
    if watched.who != Some(u.who()) || same.is_none() {
        (watched.who, watched.left) = (Some(u.who()), WATCH_FOR);
        player.rig.cut = true;
    }
    (player.position, player.prev_xz, player.height, player.head_height) = (u.position, u.prev_xz, u.height, u.head_height);
    (player.yaw, player.cam_yaw, player.cam_pitch, player.team) = (u.yaw, u.cam_yaw, u.cam_pitch, u.team);
    player.fall_from = u.fall_from;
}

/// A crowd's system, with the hook alone.
pub fn plugin(app: &mut App) {
    let Some(hook) = asked() else { return };
    if hook.fights() {
        app.init_resource::<Watched>()
            .add_systems(Update, watch.after(update_player).before(play_sounds).run_if(in_state(AppState::Playing)));
    } else {
        app.add_systems(Update, stand.before(spawn_player).run_if(in_state(AppState::Playing)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The hook reads a number of characters and its options; anything else is refused, saying what.
    #[test]
    fn the_hook_reads() {
        assert_eq!(Hook::parse("64"), Ok(Hook { count: 64, stand: None, cap: None, index: false }));
        assert_eq!(Hook::parse(" 128 , index , cap=5 "), Ok(Hook { count: 128, stand: None, cap: Some(5), index: true }));
        let Ok(h) = Hook::parse("32,stand=-110.5:40:90") else { panic!("stands") };
        let (x, z, yaw) = h.stand.unwrap();
        assert!(!h.fights() && (x, z) == (-110.5, 40.0) && (yaw - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
        assert_eq!(Hook::parse("0,stand=1:2:3").map(|h| h.count), Ok(0), "the map alone");
        for bad in ["", "0", "257", "many", "8,stand=1:2", "8,stand=1:2:x", "8,cap=0", "8,fast"] {
            assert!(Hook::parse(bad).is_err(), "{bad:?}");
        }
    }

    /// The points taken are spread out: the ends of a line first, then its middle; no more than there are.
    #[test]
    fn the_start_points_are_spread_out() {
        let line: Vec<Vec3> = (0..9).map(|i| Vec3::X * i as f32).collect();
        assert_eq!(spread(&line, 3), vec![0, 8, 4]);
        assert_eq!(spread(&line, 5).len(), 5);
        let mut all = spread(&line, 40);
        all.sort_unstable();
        assert_eq!(all, (0..9).collect::<Vec<_>>());
        assert!(spread(&[], 3).is_empty());
    }

    /// A crowd that stands is in rows, everyone in the picture and nobody on another's place.
    #[test]
    fn a_standing_crowd_is_in_the_picture() {
        let edge = (fov_at(1.0) * 0.5).tan() * ASPECT;
        for n in [0, 1, 8, 32, 128, MOST] {
            let places = rows(n);
            assert_eq!(places.len(), n);
            assert!(places.iter().all(|p| p.x.abs() + 0.5 < p.y * edge), "{n}: one out of the picture");
            assert!(places.iter().enumerate().all(|(i, a)| places[..i].iter().all(|b| a.distance(*b) >= SPACING - 1e-3)), "{n}: two on one place");
        }
        assert!(rows(128).last().unwrap().y <= 35.0, "{:?}", rows(128).last());
    }

    /// The pair table's cap and what puts a test off are the game's without a crowd, whatever is in it.
    #[test]
    fn the_pair_table_is_the_games_without_a_crowd() {
        assert_eq!((pair_cap(5, 28), pair_cap(5, 4096)), (5, 5));
        assert_eq!((stagger(3, 5), stagger(4096, EIGHT_PAIRS)), (3, 4096));
        assert!(!indexed() && points().is_none() && ready());
    }
}
