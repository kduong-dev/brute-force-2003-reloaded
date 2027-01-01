//! The Sentry (#80), the squad's proximity mine: "Explosive trap that detonates when an enemy
//! approaches."
//!
//! It's set down and goes off as play_grenade.rs's other types do (place_hi; its explosion
//! h_01f142eb: Damage 62.5-88.5, type 10, radius 4; exp-mine + light_explosion and 145f09e5).
//! Its `timer` is 9999 s: what sets it off is the item set IFSET_PROXIMITY_EXPLOSIVE's
//! (function-type 8) handlers in default.xbe, vtable 0x39bc50:
//!  - on-placed 0x147570 marks it placed (+0x1bc bit 2) once it's down; nothing else arms it
//!    (no arming timer in the code);
//!  - per frame 0x147620, once placed: a check every 0.05-0.15 s (`CHECK_EVERY`), and if the
//!    check says so it goes off at once (vfunc +0x15c);
//!  - the check 0x146e00 goes through every living character: a friend - on the mine's team
//!    (unless the team table at 0x3ffd80 makes that team hostile to itself: team 7) or the
//!    thrower - within the radius
//!    stops it there (no blast this check); anyone else within it is a target. It goes off when
//!    there's a target and no friend within the radius. The radius is the item's h_0a811e94
//!    (3 m, every Sentry), the test 0x146cb0 a 3D sphere round the mine's node.
//!  - characters whose type can disarm only count standing on it (filter 0x147430,
//!    `WISE_REACH`): a type whose `<combat-skill>` list of special actions
//!    holds 3, SA_DISARM (Tex's alone; `SkillData::hazards`), for any mine but its own squad's
//!    (his skill's +0x94, 0x13d8f0, says no for a mine whose owner is in his squad; every other
//!    skill's, 0x280040, yes);
//!  - a character whose special use has this mine (char+0x640: Tex disarming it) is a friend
//!    (FUN_00146e00's slot 4, 0x1474f0): it can't go off while he's at it;
//!  - it has 1 hitpoint: a shot that strikes it sets it off.
//!
//! The level's own mines (#228): an item object of a Sentry type with h_1cb7d5f2 (the tutorial's
//! three `<h_1d1d4f05>` item spawns in the mine field) is set down and armed as it loads (its
//! attribute handler 0x14a0a0: +0x1bc bit 1, the item set's +0x10), its team its
//! `item-alignment` (+0x1c0: 1, the enemies'), owned by nobody. So it goes off for the squad's
//! Confed marines within its 3 m, but Tex, who handles mines, only sets it off stepping on it:
//! take09 has him 0.84 m from the first for 8 s (71-79 s) before the disarm. Going off it sends
//! DESTROYED to the triggers that listen to it (0x149520 at 0x1496fc: the tutorial's
//! calculator471 counts them, and at three its target disables the lesson's plate158 and clears
//! "Move closer to a mine."; it doesn't end the lesson, and a disarm sends no DESTROYED, so
//! disarms never count). The levels lay 86 such mines on 16 levels, none a spawn-trigger template,
//! and the demo arms all 86 at the load (#145: the data's armed item spawns of a function-type 8
//! type, and `BF_SENTRY_LOG` on each of the 16; todo/145-tex-disarm answers §1.4 lists 36 of
//! them): the squad's Sentry h_e5f1f063 on the tutorial (3), e05 (4), e10 (6), m03_a (5), m03_b
//! (5), m03_c (4), m08_b (14), m09_x (1), m14_a (7) and m14_b (1); the Sentry h_f73de83d on e16
//! (14), e34 (6), e40 (7), m09_b (1), m09_x (3) and m14_c (2); e23's h_ecfe0d8c (3). `load_kits`
//! makes a kit for each type (m14_c's from its squad's own Sentries; e16's, e34's and e40's from
//! the level's item spawns since #82, m09_b's, m09_x's and e23's by type since #317: before,
//! those had no kit there and were left out). Each is dropped straight down onto the floor
//! at its placement's x, z (`fly_grenades`' floor), so its node is its placement's: the game's
//! may settle downhill on a slope (todo/145-tex-disarm answers Q3 and Q6 fit the takes' set-off
//! and walks with each tutorial mine ~0.3 m downhill of its placement: not modelled).
//!
//! **The disarm** (#145, play_special_use.rs): every armed Sentry is Tex's special-use object
//! (the per-frame 0x147620 writes +0x79 = 6 RACT_SPECIAL_USE, +0x110 = 3 SA_DISARM, +0x114 = 5.0
//! and the low bit +0x71 bit 6 on a level's at its first armed frame, whatever its placement
//! says; the on-placed FUN_00147570 the same with 2.0 on one a character sets down: `Mine::time`).
//! The use tracker offers it (play_usables.rs), measured to its node (its model h_075885e5 has
//! no use point or button). At the countdown's end (0x122800 -> the item's +0x138, 0x14a3e0)
//! FUN_0014a170 disarms it (unarmed, RACT 2: a pickup), its type's use sound plays at it
//! (FUN_00158140 -> FUN_00157fe0: h_e2bdaee8 on h_e5f1f063 and h_ecfe0d8c, none on h_f73de83d)
//! and USE_OBJECT goes to its listeners (`disarm`); the walk-over takes it from the next frame
//! (FUN_0011c170: +1 Sentry, the pickup sound h_e4097f62, PICKUP_OBJECT, "Sentry":
//! `take_disarmed`). No DESTROYED.
//!
//! The demo has no enemies in the deathmatch: the squad is one team, so its mines only go off for
//! a test hook's hostile (BF_TEST_HOSTILE), the test map's enemy NPCs (play_testtools.rs) or a
//! shot. Measured (todo/80-sentry-mine, the tester's spec): never set off by Tex (the thrower)
//! walking or running over it or standing beside it, nor by Flint stepping onto it (0.16 m); an
//! enemy brought up a slope set it off at 2.51 m across / 0.63 m above the mine's feet, not at
//! 2.61 / 0.67; gone <= 0.1 s after; a shot sets it off.
//! Not done: the AI's avoidance of it, one blast setting off another (needs blasts to hurt
//! objects).

use super::*;
use super::grenade::{Grenade, GrenadeKits};

/// function-type IFSET_PROXIMITY_EXPLOSIVE (the item set registered at 0x1469f9 with the
/// vtable 0x39bc50): the Sentry's definitions.
const PROXIMITY_EXPLOSIVE: i64 = 8;
/// The check comes when the mine's timer (+0x1d0) passes CHECK_EVERY s (0x147620: += dt, then
/// compared with 0.15 at 0x3a51e4); then the timer restarts at a random 0..CHECK_JITTER s (the
/// game's rand in [1, 2) - 1, times 0.1 at 0x3a4ff0): a check every 0.05-0.15 s, the first
/// 0.15 s after it's down.
const CHECK_EVERY: f32 = 0.15;
const CHECK_JITTER: f32 = 0.1;
/// The trigger radius if a definition hasn't h_0a811e94 (every Sentry has 3).
const DEFAULT_RADIUS: f32 = 3.0;
/// Characters whose type can disarm (the type's byte +0x294 + 3, SA_DISARM, which the filter reads
/// directly as +0x297) and whose skill's +0x94(3, mine) agrees count only standing on it: within
/// WISE_REACH m across (0.09 = 0.3^2 at 0x3a52f0) between the two nodes and WISE_DY m up or down
/// (+-1.5 at 0x3a4fb4, 0x3a52f4) - filter 0x147430 (`handles_mine`, from the type's
/// `<combat-skill>` list: Tex; BF_TEST_HOSTILE's `wise` makes a hostile one too).
const WISE_REACH: f32 = 0.3;
const WISE_DY: f32 = 1.5;
/// BF_TEST_HOSTILE's defaults: from 5 m out, step in to the mine at 0.25 m/s, after waiting
/// RIG_WAIT s where it's put. (The test's choice: slow enough that a check every <= 0.15 s
/// catches it within 0.04 m.)
const RIG_FROM: f32 = 5.0;
const RIG_TO: f32 = 0.0;
const RIG_SPEED: f32 = 0.25;
const RIG_WAIT: f32 = 1.0;

/// A Sentry that's down (placed) and armed: its check timer (+0x1d0), its owner's team when it
/// was set down (+0x1c0, written by 0x147570), and what its disarm needs (#145): its name and the
/// time (+0x114).
#[derive(Component)]
pub(super) struct Mine {
    check: f32,
    team: u8,
    /// its placement's name, what its listeners and the level's triggers call it (the tutorial's
    /// h_0f4c4c41, h_064b7cd7, h_1d422d6d); 0 for one a character set down
    name: u32,
    /// its disarm's time (+0x114, s): LEVEL_TIME for a level's, PLACED_TIME for one a character
    /// set down
    time: f32,
}

/// An armed level mine's disarm time (s): the per-frame 0x147620 writes +0x114 = 5.0 at its first
/// armed frame (0x147664-0x1476a4, with +0x79 6, +0x110 3 and +0x71 bit 6), whatever its
/// placement's h_ed287bc6 says (todo/145-tex-disarm answers Q1): " (Moderate)", take20's prompt.
const LEVEL_TIME: f32 = 5.0;
/// A mine a character set down: its disarm time (s), written by the on-placed FUN_00147570
/// (0x1475ce-0x14760e, the rest as 0x147620's): " (Easy)". Unfilmed.
const PLACED_TIME: f32 = 2.0;

/// A disarmed Sentry (#145: FUN_0014a170 cleared its armed bit, +0x1bc bit 1, and set its
/// reticule-action to 2, a pickup): lying where the mine was, of the grenade kit `kind`, under its
/// placement's name `name` (0 for one a character set down), till the walk-over takes it
/// (`take_disarmed`).
#[derive(Component)]
pub(super) struct Disarmed {
    kind: usize,
    name: u32,
}

/// The kind of request the disarm's use sound is (`WorldSound::kind`): none, as FUN_00157fe0 plays
/// it through FUN_0017c020 at once, with no request (play_vehicle_sound.rs's KIND_NONE).
const KIND_NONE: u8 = 0;

/// The special-use object an armed mine is (#145: `special_use::Object::mine`) for the use tracker
/// (play_usables.rs `target`): mine `m`, grenade `g` of the kits `kits`, entity `e` with its
/// transform `tr`. Its point is its node (the grenade's translation; FUN_0015a500 and FUN_0015a480
/// on a model without h_ee389721 or h_10f81d34), the squad's own when a squad member set it down
/// (its owner, +0x1e4, in his squad: Tex's +0x94 refuses it), its label its type's display name
/// ("Sentry"). None for one going off this frame (its fuse out or set off).
pub(super) fn object(e: Entity, g: &Grenade, m: &Mine, tr: &Transform, kits: &GrenadeKits) -> Option<super::special_use::Object> {
    let kit = kits.0.get(g.kind).filter(|_| g.landed && g.fuse > 0.0 && !g.set_off)?;
    Some(super::special_use::Object::mine(e, m.name, tr.translation, m.time, g.thrower < SQUAD, &kit.def.display))
}

/// The Sentries that are down, for the shots (1 hitpoint): each one's entity and bounding
/// sphere (world centre, radius), as of the last `trip`; and the shots on their way to one -
/// the mine, and seconds until the shot gets there (it goes off then). play.rs's
/// `update_player` tests each shot against them as it's made, before the teammates in its way
/// (the first on the line takes it); the bodies on the ground don't stop shots (they're shoved
/// and the shot goes on), so a mine behind one is still struck.
#[derive(Resource, Default)]
pub(super) struct MineTargets {
    targets: Vec<(Entity, Vec3, f32)>,
    struck: Vec<(Entity, f32)>,
}

impl MineTargets {
    /// The nearest mine on a shot's line (from `origin` along `dir`) before `dist`, and how far
    /// along it the shot meets its sphere.
    pub(super) fn first_on(&self, origin: Vec3, dir: Vec3, dist: f32) -> Option<(Entity, f32)> {
        self.all_on(origin, dir, dist).into_iter().min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Every mine on a shot's line before `dist`, and how far along it the shot meets each one's
    /// sphere (a pass-through ray's, play_rays.rs, meets them all).
    pub(super) fn all_on(&self, origin: Vec3, dir: Vec3, dist: f32) -> Vec<(Entity, f32)> {
        self.targets.iter().filter_map(|&(e, c, r)| {
            let along = (c - origin).dot(dir);
            let miss = (origin + dir * along).distance(c);
            (along > 0.0 && miss < r && along - r < dist).then(|| (e, (along - (r * r - miss * miss).sqrt()).max(0.0)))
        }).collect()
    }

    /// A shot meets mine `e` `t` m out, flying at `speed` m/s: it goes off when the shot gets
    /// there. (`now`, the sim time, for BF_SENTRY_LOG.)
    pub(super) fn strike(&mut self, e: Entity, t: f32, speed: f32, now: f32) {
        self.struck.push((e, t / speed.max(1.0)));
        if std::env::var("BF_SENTRY_LOG").is_ok() {
            println!("t {now:.2}: a shot strikes the mine {e} {t:.1} m out");
        }
    }
}

/// The test hooks' set-up (read when a map starts) and the first mine they're staged round.
#[derive(Resource, Default)]
pub(super) struct TestRig {
    /// BF_TEST_HOSTILE: the character, from / to (m), speed (m/s), wise (see WISE_REACH)
    hostile: Option<(usize, f32, f32, f32, bool)>,
    /// BF_TEST_MINE_FRIEND: the character, how far from the mine (m), for how long after it's
    /// down (s)
    friend: Option<(usize, f32, f32)>,
    /// BF_TEST_SHOOT_MINE: seconds after the first mine is down
    shoot: Option<f32>,
    /// the first mine down: it, where it lies, the way from its thrower to it when it came down
    /// (flat, unit), when
    first: Option<(Entity, Vec3, Vec3, f32)>,
    /// the hostile's distance when the mine went (it's held there after)
    held_at: Option<f32>,
}

/// How near (m, across) the level's own model of an unnamed placed mine is looked for round its
/// placement's place (`place_mines`: the level's models stand where they're placed).
const MODEL_REACH: f32 = 1.0;

/// The level's own mines (see the module notes) once they're made (`place_mines`): each one's
/// entity and its placement's name, for its DESTROYED when it goes off (`mines_gone`); a disarmed
/// one is taken off (`disarm`, #145).
#[derive(Resource, Default)]
pub(super) struct PlacedMines {
    made: bool,
    /// made this frame: their entities may not be in the world's queries yet
    fresh: bool,
    list: Vec<(Entity, u32)>,
}

/// A squad deathmatch's next round (#800, play_match.rs `restart_world`), after play_grenade.rs's
/// `round_sweep` has taken every armed mine out: the level's own are let go of without their
/// DESTROYED (the sweep removes them, FUN_00088cf0; only a mine that goes off sends it, 0x1496fc),
/// and no shot is on its way to one. How many mines it let go of (the log's).
pub(super) fn round_sweep(world: &mut World) -> usize {
    let mut mines = world.resource_mut::<PlacedMines>();
    let n = mines.list.len();
    mines.list.clear();
    mines.fresh = false;
    let mut targets = world.resource_mut::<MineTargets>();
    targets.targets.clear();
    targets.struck.clear();
    n
}

pub fn plugin(app: &mut App) {
    app.init_resource::<MineTargets>().init_resource::<TestRig>().init_resource::<PlacedMines>()
        .add_systems(OnEnter(AppState::Playing), reset)
        .add_systems(Update, test_rig.after(squad_control).before(update_player).run_if(in_state(AppState::Playing)))
        .add_systems(Update, (place_mines.before(super::grenade::GrenadeSystems),
                              (publish_targets, mines_gone).after(super::grenade::GrenadeSystems)).run_if(in_state(AppState::Playing)));
    // (`trip` runs in play_grenade.rs's chain, right before the grenades' fuses)
}

/// The level's own mines (#228) and other live grenade items (#82), once the character is in (the
/// level's objects are spawned by then, as play_pickups.rs's `find_pickups` waits for): each item
/// object of a grenade type the level places with h_1cb7d5f2 (`Placement::placed`: set down and
/// armed as it loads, the item handler 0x14a0a0: +0x1bc bit 1 and its item set's let-go +0x10) is
/// down where it's placed, on its `item-alignment`'s team, owned by nobody, its fuse running from
/// the load (its body settles on the floor: a first contact). A Sentry type gets its check
/// (`Mine`); the rest only the fuse (m09_b's Thermo h_e04e05e1: 15 s, held by its startup
/// cinematic's cutscene bit until the script's 123 at 9.0 s, so it goes off 24 s after the level's
/// start, todo/82 leads Round 2 Q1). A Roller (m09_a's h_0bde6982) is left out for now, its level
/// model shown as before: which side its seek helper takes is in doubt (#316: FUN_00148720 copies
/// the item's team once, at the let-go; if 0x14a0a0 lets it go before `item-alignment` is applied,
/// the helper's team stays -1 and it never seeks). A spawn-trigger's template isn't in the world
/// (FUN_000dfe90 takes it out as the trigger links): e16's, e23's, e34's ... Roller templates stay
/// out (the demo's spawn copies make characters and pickups only). The level's own model of it is
/// hidden (the grenade is drawn in its place): the one of its name, or for an unnamed one the
/// nearest of its type within MODEL_REACH across. BF_SENTRY_LOG=1 lists them.
fn place_mines(mut commands: Commands, map: Res<MapLevel>, kits: Option<Res<GrenadeKits>>, player: Res<Player>, mut mines: ResMut<PlacedMines>,
               mut scenery: Query<(&bf_viewer::level_scene::Placed, &Transform, &mut Visibility)>) {
    let Some(kits) = kits else { return };
    if mines.made || (player.loaded.is_none() && !player.stand_in) {
        return;
    }
    mines.made = true;
    mines.fresh = true;
    let Some(level) = map.0.as_ref() else { return };
    let log = std::env::var("BF_SENTRY_LOG").is_ok() || std::env::var("BF_GRENADE_LOG").is_ok();
    let templates = level.spawn_templates();
    for o in level.objects.iter().filter(|o| o.placed && !templates.contains(&o.name)) {
        let Some(kind) = kits.0.iter().position(|k| k.def.name == o.kind) else { continue };
        let kit = &kits.0[kind];
        // (a level's own Roller: left out until #316 settles its side, see above)
        if kit.def.function_type == super::roller::ROLLING_BOMB {
            if log {
                println!("t {:.2}: the level's Roller h_{:08x} left out (#316: its side in doubt)", player.sim_time, o.name);
            }
            continue;
        }
        let e = kit.spawn_model(&mut commands, Transform::from_matrix(o.transform), None);
        // (its team: item-alignment, +0x1c0; the ALIGN_ numbers are the demo's team numbers)
        let team = o.alignment.clamp(0, 9) as u8;
        commands.entity(e).insert(Grenade::placed(kind, kit.def.fuse.max(0.0), player.sim_time));
        let at = o.transform.w_axis.truncate();
        if kit.def.function_type == PROXIMITY_EXPLOSIVE {
            commands.entity(e).insert(Mine { check: 0.0, team, name: o.name, time: LEVEL_TIME });
        }
        mines.list.push((e, o.name));
        // the level's model of it: by its name, else (unnamed) the nearest of its type
        let model = scenery.iter_mut().filter(|(p, t, _)| p.tag == o.tag && p.kind == o.kind
                && if o.name != 0 { p.name == o.name } else { t.translation.xz().distance(at.xz()) < MODEL_REACH })
            .min_by(|a, b| a.1.translation.distance_squared(at).total_cmp(&b.1.translation.distance_squared(at)));
        if let Some((_, _, mut v)) = model {
            *v = Visibility::Hidden;
        }
        if log {
            println!("t {:.2}: the level's {} h_{:08x} ({}) set down armed at {:.2}, team {team}, fuse {} s", player.sim_time,
                     if kit.def.function_type == PROXIMITY_EXPLOSIVE { "mine" } else { "grenade" }, o.name, kit.def.label, at, kit.def.fuse);
        }
    }
}

/// A level mine that has gone off (its grenade gone: play_grenade.rs's `fly_grenades` despawns
/// it): DESTROYED to the triggers that listen to it (0x149520 sends it from the grenade, at
/// 0x1496fc: iD 0, the grenade the subject, data -1).
fn mines_gone(mut mines: ResMut<PlacedMines>, live: Query<(), With<Grenade>>, mut events: ResMut<super::triggers::TriggerEvents>, player: Res<Player>) {
    if std::mem::take(&mut mines.fresh) {
        return;
    }
    let mut gone = vec![];
    mines.list.retain(|&(e, name)| {
        let alive = live.contains(e);
        if !alive {
            gone.push(name);
        }
        alive
    });
    for name in gone {
        if std::env::var("BF_SENTRY_LOG").is_ok() {
            println!("t {:.2}: the level's mine or grenade h_{name:08x} went off", player.sim_time);
        }
        if name != 0 {
            events.0.push(super::triggers::ObjectEvent { from: name, signal: bf_viewer::bf::triggers::sig::DESTROYED, subject: name, data: -1 });
        }
    }
}

/// A squad member by name (brutus, flint, hawk, tex) or squad slot (0-3).
fn character(s: &str) -> Option<usize> {
    let s = s.trim();
    s.parse::<usize>().ok().filter(|&i| i < SQUAD).or_else(|| CHARACTERS[..SQUAD].iter().position(|c| c.eq_ignore_ascii_case(s)))
}

/// A new map: no shots on their way, the test hooks read afresh.
///
/// Test hooks:
///  - BF_TEST_HOSTILE=<character>[,<from m>,<to m>,<m/s>][,wise]: that squadmate is on another
///    team (hostile to the squad's mines) and stands still, out of the squad AI. Once the first
///    Sentry is down it's put <from> m (default 5) beyond the mine, on the far side from the
///    thrower, waits RIG_WAIT s, then is stepped in toward the mine at <m/s> (0.25) until <to>
///    m (0) across; held where it was once the mine goes. `wise`: it handles mines and knows
///    this one (counts only standing on it).
///  - BF_TEST_MINE_FRIEND=<character>,<m>[,<s>]: once the first mine is down, that squadmate
///    is held <m> m beside it (square to the thrower's line) for <s> s (default: for good), then
///    let go to the squad AI; until the mine is down it follows the squad as usual.
///  - BF_TEST_SHOOT_MINE=<s>: <s> s after the first mine is down, the player (under
///    BF_TEST_GOTO's autopilot) aims at it and fires until it's gone.
fn reset(mut targets: ResMut<MineTargets>, mut rig: ResMut<TestRig>, mut mines: ResMut<PlacedMines>) {
    targets.targets.clear();
    targets.struck.clear();
    // (the level's own mines are made again for the new map, `place_mines`)
    *mines = PlacedMines::default();
    let list = |k: &str| std::env::var(k).ok().map(|v| v.split(',').map(|x| x.trim().to_string()).collect::<Vec<_>>());
    let num = |v: &[String], i: usize, d: f32| v.get(i).and_then(|x| x.parse::<f32>().ok()).unwrap_or(d);
    *rig = TestRig {
        hostile: list("BF_TEST_HOSTILE").and_then(|v| Some((character(v.first()?)?, num(&v, 1, RIG_FROM), num(&v, 2, RIG_TO), num(&v, 3, RIG_SPEED),
                                                           v.iter().any(|x| x.eq_ignore_ascii_case("wise"))))),
        friend: list("BF_TEST_MINE_FRIEND").and_then(|v| Some((character(v.first()?)?, num(&v, 1, 2.0), num(&v, 2, f32::MAX)))),
        shoot: std::env::var("BF_TEST_SHOOT_MINE").ok().and_then(|v| v.trim().parse::<f32>().ok()),
        first: None,
        held_at: None,
    };
}

/// How far above the feet a character is for the mine's check (m). The game tests the
/// character's node position (0x146cb0); where that is on the body isn't read. Fitted to the
/// recording's enemy brought up a slope toward the mine (take03): feet 2.51 m across and 0.63 m
/// above the mine's node set it off, 2.61 m / 0.67 m didn't (2 s), so with the 3 m sphere the
/// point is 0.81-1.01 m above the feet; the middle of that. (The mine's own point is its
/// model's middle, GRENADE_RADIUS above the ground here: the model is 0.14 m tall.) On flat
/// ground a character sets it off from 2.88 m across.
const BODY_CENTRE: f32 = 0.9;

/// Where a character is for the mine's check: BODY_CENTRE above the feet (play.rs's position is
/// the root, -GROUND above them), raised with a jump; at the controls of a hummer or a chopper, in
/// his seat, as those who ride with him are in theirs (play_vehicles.rs `met`).
fn body_point(u: &Player) -> Vec3 {
    let met = super::vehicles::met(u);
    met.at + Vec3::Y * (met.height + GROUND + BODY_CENTRE)
}

/// The skill whose +0x94 lets its own squad's mines count as usual: CSKILL 3, Tex's Berserker
/// (0x13d8f0; every other skill's is the default 0x280040).
const SKILL_BERSERKER: i64 = 3;

/// The filter 0x147430's question for character `u` and a mine set down by squad slot `thrower`
/// (OTHER: by nobody, a level's own): it counts only standing on the mine (WISE_REACH) when its
/// type can disarm (the type's byte +0x294 + 3, SA_DISARM, which the filter reads directly: its
/// `<combat-skill>` list of special actions, `SkillData::hazards`, holds 3: Tex) and its skill
/// doesn't let the mine pass as its own squad's (Tex's Berserker, 0x13d8f0: a mine whose owner is
/// in his squad).
fn handles_mine(u: &Player, game: &Game, thrower: usize) -> bool {
    let Some(skill) = game.character_type(u.kind).and_then(|t| t.skill.as_ref()) else { return false };
    if !skill.hazards.contains(&super::special_use::SA_DISARM) {
        return false;
    }
    let own_squads = thrower < SQUAD && u.in_squad();
    !(skill.skill_set == SKILL_BERSERKER && own_squads)
}

/// The team the game's team table (0x3ffd80, 10 x 10 bytes) makes hostile to itself: its
/// diagonal is 0 but for team 7. (Characters on different teams are always hostile to each
/// other in the check: the table is only looked up for the same team.) A deathmatch's No
/// Allegiance players are on it (#852, play_damage.rs `deathmatch_side`): a mine the player sets
/// down there stops for the player alone, and goes off for a No Allegiance bot.
const SELF_HOSTILE_TEAM: u8 = 7;

/// Whether `u` is a friend of a mine set down by `thrower` on team `team`: the same team (and
/// not one hostile to itself) or the thrower (0x146e00). (Only the squad throws: a test map
/// NPC of the thrower's character isn't them.)
fn friend(u: &Player, thrower: usize, team: u8) -> bool {
    (u.team == team && team != SELF_HOSTILE_TEAM) || (u.character == thrower && u.in_squad())
}

/// Whether `u` is the user of the mine `e` (#145: its char+0x640, the friend test of FUN_00146e00's
/// slot 4, 0x1474f0): Tex disarming it, from his use's start to his cancel or his countdown's end,
/// and through the frame the countdown ends. In that frame his use is in its end clip, with no
/// link, and the mine waits on `Player::disarmed` for `disarm`, after `trip`; the game's is
/// unarmed by then (0x122800 -> 0x14a3e0 -> FUN_0014a170 at once) and checks no more, so it
/// can't go off for a follower then either.
fn disarming(u: &Player, e: Entity) -> bool {
    u.disarmed.contains(&e) || u.special.as_ref().is_some_and(|s| s.linked() && s.object.item.is_some_and(|i| i.0 == e))
}

/// The game's check (0x146e00) for a mine at `at` with trigger `radius`, set down by character
/// `thrower` on team `team`: true if any character not its friend is within the radius and no
/// friend is - the first friend found within it ends the check. The mine's user (`using`:
/// `disarming`, Tex at it) is a friend first (the slot 4 test 0x1474f0, #145); the other `wise`
/// characters count only standing on it (WISE_REACH).
fn check(at: Vec3, radius: f32, thrower: usize, team: u8, units: &[&Player], wise: impl Fn(&Player) -> bool, using: impl Fn(&Player) -> bool) -> bool {
    let mut found = false;
    for u in units.iter().filter(|u| !u.dead) {
        let p = body_point(u);
        if using(u) {
            if p.distance_squared(at) < radius * radius {
                return false;
            }
            continue;
        }
        if wise(u) {
            let d = p - at;
            if d.y.abs() >= WISE_DY || Vec2::new(d.x, d.z).length() >= WISE_REACH {
                continue;
            }
        }
        let near = p.distance_squared(at) < radius * radius;
        if friend(u, thrower, team) {
            // a friend near: not this time
            if near {
                return false;
            }
        } else {
            found |= near;
        }
    }
    found
}

/// The Sentries that are down: each runs its check every 0.05-0.15 s and goes off when it says
/// so, or when a shot that struck it (play.rs's `update_player`, see `MineTargets`) gets there
/// (the fuse set to 0: play_grenade.rs's `fly_grenades` sets it off this frame). Those still
/// standing are handed to the next frame's shots by `publish_targets`. BF_SENTRY_LOG=1 prints
/// each check with a target about, and what set one off.
#[allow(clippy::too_many_arguments)]
pub(super) fn trip(mut commands: Commands, time: Res<Time>, player: Res<Player>, squad: Res<Squad>, game: Res<GameData>,
                   kits: Option<Res<GrenadeKits>>, mut targets: ResMut<MineTargets>, rig: Res<TestRig>,
                   mut mines: Query<(Entity, &mut Grenade, &Transform, Option<&mut Mine>)>, mut rng: Local<u32>) {
    let Some(kits) = kits else { return };
    let dt = frame_dt(&time);
    let log = std::env::var("BF_SENTRY_LOG").is_ok();
    let is_mine = |g: &Grenade| g.landed && kits.0.get(g.kind).is_some_and(|k| k.def.function_type == PROXIMITY_EXPLOSIVE);
    let now = player.sim_time;
    let mut due = vec![];
    targets.struck.retain_mut(|(e, left)| {
        *left -= dt;
        if *left <= 0.0 {
            due.push(*e);
        }
        *left > 0.0
    });
    // (the demo's own random stream for the check timer's restart, not the game's)
    let mut roll = || {
        *rng = rng.wrapping_mul(0x0019_660D).wrapping_add(0x3C6E_F35F);
        (*rng >> 9) as f32 / (1u32 << 23) as f32
    };
    let hostile_wise = rig.hostile.filter(|h| h.4).map(|h| h.0);
    let units: Vec<&Player> = std::iter::once(&*player).chain(squad.0.iter()).collect();
    for (e, mut g, tr, mine) in &mut mines {
        if !is_mine(&g) {
            continue;
        }
        if due.contains(&e) {
            g.fuse = 0.0;
            g.set_off = true;
            if log {
                println!("t {now:.2}: the mine {e} is shot: it goes off");
            }
            continue;
        }
        // placed: the owner's team kept with it (0x147570 writes it at +0x1c0), and its disarm's
        // time (+0x114, 2.0 from the same handler; #145)
        let Some(mut m) = mine else {
            let team = units.iter().find(|u| u.character == g.thrower).map_or(0, |u| u.team);
            commands.entity(e).insert(Mine { check: 0.0, team, name: 0, time: PLACED_TIME });
            continue;
        };
        m.check += dt;
        if m.check <= CHECK_EVERY {
            continue;
        }
        m.check = roll() * CHECK_JITTER;
        let def = &kits.0[g.kind].def;
        let radius = if def.proximity_radius > 0.0 { def.proximity_radius } else { DEFAULT_RADIUS };
        let at = tr.translation;
        let thrower = g.thrower;
        let go = check(at, radius, thrower, m.team, &units,
                       |u| (hostile_wise == Some(u.character) && u.team != 0) || handles_mine(u, &game.0, thrower), |u| disarming(u, e));
        if log {
            // the nearest target and friend (3D to the body point, and across)
            let nearest = |friends: bool| units.iter().filter(|u| !u.dead && friend(u, g.thrower, m.team) == friends)
                .map(|u| (body_point(u).distance(at), (body_point(u) - at).xz().length()))
                .min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((d, across)) = nearest(false).filter(|t| t.0 < radius + 1.5) {
                let (f, f_across) = nearest(true).unwrap_or((f32::MAX, f32::MAX));
                println!("t {now:.2}: mine {e} check: target {d:.2} m ({across:.2} m across), nearest friend {f:.2} m ({f_across:.2} m across): {}",
                         if go { "goes off" } else { "stays" });
            }
        }
        // (it goes off now: 0x147620 calls the grenade's +0x15c itself, not through the fuse, so the
        // fuse's cutscene gate doesn't hold it)
        if go {
            g.fuse = 0.0;
            g.set_off = true;
        }
    }
}

/// The Sentries still standing once this frame's grenades have gone off (down, fuse not run
/// out: not set off by their check, a shot, BF_TEST_DETONATE or another blast), whose bounding
/// spheres the next frame's shots are tested against (`MineTargets`).
pub(super) fn publish_targets(kits: Option<Res<GrenadeKits>>, mut targets: ResMut<MineTargets>, mines: Query<(Entity, &Grenade, &Transform)>) {
    let Some(kits) = kits else { return };
    targets.targets = mines.iter().filter(|(_, g, _)| g.landed && g.fuse > 0.0)
        .filter_map(|(e, g, tr)| kits.0.get(g.kind).filter(|k| k.def.function_type == PROXIMITY_EXPLOSIVE)
            .map(|k| (e, tr.transform_point(k.bounds.0), k.bounds.1)))
        .collect();
}

/// The mines whose disarm ended this frame (#145: `Player::disarmed`, which play_special_use.rs
/// `step` fills at the countdown's end; the item's +0x138, 0x14a3e0): FUN_0014a170 makes each a
/// pickup (its armed bit cleared and reticule-action 2: its `Grenade` and `Mine` taken off,
/// `Disarmed` put on, and out of the level's list, so no DESTROYED goes for it), and FUN_00158140
/// has FUN_00157fe0 play its type's use sound at its node (`WeaponDef::use_sound`, through
/// FUN_0017c020: h_e2bdaee8 on h_e5f1f063 and h_ecfe0d8c, none on h_f73de83d) before the
/// USE_OBJECT the use sends itself (play_special_use.rs `send`). A use whose mine went meanwhile
/// (set off or shot) is ended (`special_use::lost`). In `special_use::SpecialUpdate`, after the
/// characters' step; BF_SENTRY_LOG logs each disarm.
#[allow(clippy::too_many_arguments)]
pub(super) fn disarm(mut commands: Commands, mut player: ResMut<Player>, mut squad: ResMut<Squad>, kits: Option<Res<GrenadeKits>>,
                     mut placed: ResMut<PlacedMines>, mines: Query<(&Grenade, &Mine, &Transform)>) {
    let log = std::env::var("BF_SENTRY_LOG").is_ok();
    let now = player.sim_time;
    let mut done = vec![];
    for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
        // (the target gone: 0x11aa06 ends the countdown when +0x640 is gone, `special_use::lost`)
        if u.special.as_ref().is_some_and(|s| s.linked() && s.object.item.is_some_and(|i| !mines.contains(i.0))) {
            super::special_use::lost(u);
        }
        if !u.disarmed.is_empty() {
            let who = unit_name(u);
            done.extend(std::mem::take(&mut u.disarmed).into_iter().map(|e| (e, who.clone())));
        }
    }
    let mut sounds = vec![];
    for (e, who) in done {
        let Ok((g, m, tr)) = mines.get(e) else { continue };
        commands.entity(e).remove::<(Grenade, Mine)>().insert(Disarmed { kind: g.kind, name: m.name });
        placed.list.retain(|&(x, _)| x != e);
        let sound = kits.as_ref().and_then(|k| k.0.get(g.kind)).map_or(0, |k| k.def.use_sound);
        if sound != 0 {
            sounds.push(WorldSound { id: sound, at: Some(tr.translation), volume: None, pitch: 0.0, kind: KIND_NONE, gait: 0.0 });
        }
        if log {
            println!("t {now:.2}: {who} disarms the mine {e} h_{:08x} at {:.2}: a pickup now, its use sound {}", m.name, tr.translation,
                     if sound != 0 { format!("h_{sound:08x}") } else { "none".to_string() });
        }
    }
    player.world_sounds.extend(sounds);
}

/// The walk-over of the disarmed mines (#145: FUN_0011c540's scan and FUN_0011c170's item path, as
/// play_item_pickups.rs `take_items` has them; todo/145-tex-disarm answers Q7): the controlled
/// character first, then each living squad member in reach (`powerups::in_reach`; Tex, who stops
/// within 1.0 m of it, always is) puts its pickup-amount (1) into the squad's stack of its kind
/// (FUN_0014ce90, held to the type's stack-limit, 10; the squad's one pool lives on the player),
/// its pickup sound plays at him (FUN_0014a490 -> FUN_00146190: h_e4097f62), PICKUP_OBJECT goes from
/// it (0x11c4ea: on the tutorial router446 has it show "Use Sentry Bombs to mine an area."), the
/// line "Sentry" (its type's display name, FUN_0011c6a0) and it's gone (FUN_000db3e0). With the
/// stack full nothing goes in: the controlled character is told "Sentry (full)" in red and it
/// stays. Run before `disarm` in `SpecialUpdate`, so a mine is taken the frame after its disarm
/// (take20: the end clip at 89.99 s, the pickup sound at 90.05, "Sentry" at 90.12).
#[allow(clippy::too_many_arguments)]
pub(super) fn take_disarmed(mut commands: Commands, mut player: ResMut<Player>, mut squad: ResMut<Squad>, kits: Option<Res<GrenadeKits>>,
                            mut feed: ResMut<pickups::PickupFeed>, mut events: ResMut<triggers::TriggerEvents>, lying: Query<(Entity, &Disarmed, &Transform)>) {
    let Some(kits) = kits else { return };
    let log = std::env::var("BF_SENTRY_LOG").is_ok();
    for (e, d, tr) in &lying {
        let Some(kit) = kits.0.get(d.kind) else { continue };
        let at = tr.translation;
        for k in 0..=squad.0.len() {
            let u = if k == 0 { &*player } else { &squad.0[k - 1] };
            if u.dead || u.absent || !u.in_squad() || u.loaded.is_none() || !powerups::in_reach(u.position, at) {
                continue;
            }
            // (the pool is stocked once its counts are one a kit: play_inventory.rs `stock`)
            if player.grenades.len() != kits.0.len() {
                break;
            }
            // (FUN_0014bfe0's clamp, play_item_pickups.rs `fit`)
            let added = kit.def.pickup_amount.max(1).min(kit.def.stack_limit - player.grenades[d.kind]).max(0);
            player.grenades[d.kind] += added;
            let have = player.grenades[d.kind];
            let u = if k == 0 { &mut *player } else { &mut squad.0[k - 1] };
            if added == 0 {
                // (FUN_0011c6a0 with AL clear: the player's own character alone, each frame)
                if k == 0 {
                    feed.add(kit.def.display.clone(), 0);
                }
                continue;
            }
            if kit.def.pickup_sound != 0 {
                u.sound_queue.push((kit.def.pickup_sound, 1.0));
            }
            if d.name != 0 {
                events.0.push(triggers::ObjectEvent { from: d.name, signal: bf_viewer::bf::triggers::sig::PICKUP_OBJECT, subject: u.trigger_name, data: -1 });
            }
            feed.add(kit.def.display.clone(), added);
            commands.entity(e).despawn();
            if log {
                println!("t {:.2}: {} takes the disarmed mine {e} h_{:08x} at {at:.2}: {added}x {}, the stack now {have}", u.sim_time, unit_name(u), d.name,
                         kit.def.display);
            }
            break;
        }
    }
}

/// The test hooks (see `reset`): the hostile and the friend held where they're put round the
/// first mine, out of the squad AI.
fn test_rig(mut player: ResMut<Player>, mut squad: ResMut<Squad>, kits: Option<Res<GrenadeKits>>, mut rig: ResMut<TestRig>,
            mines: Query<(Entity, &Grenade, &Transform)>) {
    if rig.hostile.is_none() && rig.friend.is_none() && rig.shoot.is_none() {
        return;
    }
    let Some(kits) = kits else { return };
    let now = player.sim_time;
    if rig.first.is_none() {
        let first = mines.iter().find(|(_, g, _)| g.landed && kits.0.get(g.kind).is_some_and(|k| k.def.function_type == PROXIMITY_EXPLOSIVE));
        if let Some((e, g, tr)) = first {
            let from = std::iter::once(&*player).chain(squad.0.iter()).find(|u| u.character == g.thrower).map_or(Vec3::ZERO, |u| u.position);
            let dir = Vec3::new(tr.translation.x - from.x, 0.0, tr.translation.z - from.z).normalize_or(Vec3::X);
            rig.first = Some((e, tr.translation, dir, now));
            if std::env::var("BF_SENTRY_LOG").is_ok() {
                println!("t {now:.2}: first mine {e} down at {:.2}", tr.translation);
            }
        }
    }
    let gone = rig.first.is_some_and(|(e, ..)| !mines.contains(e));
    // (where it lies now: one set down on the run slides a little after it's down)
    if let Some((e, at, ..)) = rig.first.as_mut() {
        if let Ok((_, _, tr)) = mines.get(*e) {
            *at = tr.translation;
        }
    }
    let hostile = rig.hostile;
    let friend = rig.friend;
    let first = rig.first;
    let mut held_at = rig.held_at;
    for m in squad.0.iter_mut() {
        let goal = if let Some((c, from, to, speed, _)) = hostile.filter(|h| h.0 == m.character) {
            m.team = 1;
            m.test_hold = true;
            first.and_then(|(_, at, dir, down)| {
                let d = match held_at {
                    Some(d) => d,
                    None => (from - speed * (now - down - RIG_WAIT).max(0.0)).max(to),
                };
                if gone && held_at.is_none() {
                    held_at = Some(d);
                    println!("{} held at {d:.2} m from where the mine was", CHARACTERS[c]);
                }
                Some((at + dir * d, -dir))
            })
        } else if let Some((_, dist, until)) = friend.filter(|f| f.0 == m.character) {
            m.test_hold = first.is_some_and(|(_, _, _, down)| now - down < until);
            first.filter(|_| m.test_hold).map(|(_, at, dir, _)| {
                let side = Vec3::new(-dir.z, 0.0, dir.x);
                (at + side * dist, -side)
            })
        } else {
            None
        };
        if m.test_hold {
            m.move_input = Vec2::ZERO;
            m.sprint = false;
            m.aim = false;
        }
        // stood there
        if let Some((p, face)) = goal.filter(|_| !m.dead) {
            m.position.x = p.x;
            m.position.z = p.z;
            m.position.y = floor_y(p.x, p.z, p.y + 2.0, world::Body::Character) - GROUND;
            m.prev_xz = Vec2::new(p.x, p.z);
            m.yaw = (-face.x).atan2(-face.z);
        }
    }
    rig.held_at = held_at;
    // the player aims at the mine and fires: the crosshair ray turned onto its middle (a few
    // steps, as the camera's place depends on where it looks)
    if let (Some(after), Some((e, at, _, down))) = (rig.shoot, first) {
        if now - down >= after && !gone {
            let target = mines.get(e).map_or(at, |(_, g, tr)| tr.transform_point(kits.0[g.kind].bounds.0));
            for _ in 0..4 {
                let (cam, ray) = aim_ray(&player);
                let want = (target - cam).normalize_or(ray);
                let yaw = |v: Vec3| (-v.x).atan2(-v.z);
                player.cam_yaw += wrap_angle(yaw(want) - yaw(ray));
                player.cam_pitch = (player.cam_pitch + want.y.clamp(-1.0, 1.0).asin() - ray.y.clamp(-1.0, 1.0).asin()).clamp(-camera::PITCH_LIMIT, camera::PITCH_LIMIT);
            }
            // (from the hip, as take10's burst: the camera stays behind)
            player.aim = false;
            player.fire = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #145 (the review's case): the user of a mine is its friend (FUN_00146e00's slot 4, 0x1474f0)
    /// from his use's start, and still in the frame his countdown ends, when the step has left his
    /// use in its end clip (no link: here no use at all) and queued the mine on `Player::disarmed`
    /// for `disarm`, which runs after `trip`: a follower within the 3 m doesn't set it off then.
    /// With nobody at it, or at another mine, the follower does.
    #[test]
    fn a_mine_stays_quiet_for_its_disarmer_through_the_end_frame() {
        let (mine, other) = (Entity::from_raw(7), Entity::from_raw(8));
        // a level's mine (owned by nobody, the enemies' team 1) at the origin; Tex 0.9 m off its
        // node, a follower 2 m off on the other side
        let feet = -GROUND - BODY_CENTRE;
        let mut tex = Player::new(1);
        tex.position = Vec3::new(0.0, feet, 0.9);
        let mut follower = Player::new(0);
        follower.position = Vec3::new(0.0, feet, -2.0);
        let goes = |tex: &Player, e: Entity| check(Vec3::ZERO, DEFAULT_RADIUS, OTHER, 1, &[tex, &follower], |_| false, |u| disarming(u, e));
        assert!(goes(&tex, mine), "nobody at it");
        special_use::start(&mut tex, special_use::Object::mine(mine, 0, Vec3::ZERO, LEVEL_TIME, false, "Sentry"), true);
        assert!(!goes(&tex, mine), "his use has it");
        assert!(goes(&tex, other), "another mine");
        tex.special = None;
        tex.disarmed.push(mine);
        assert!(!goes(&tex, mine), "the end frame, before `disarm` takes it");
        tex.disarmed.clear();
        assert!(goes(&tex, mine), "the link alone, as before the fix");
    }
}
