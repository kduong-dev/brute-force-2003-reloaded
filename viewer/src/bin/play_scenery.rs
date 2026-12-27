//! Interactive scenery (issue #85): placed objects that break, explode and hurt, from the game's
//! data and code, checked against the xemu takes in todo/85-interactive-scenery/ (and the first
//! capture, todo/interactive scenery objects.mp4).
//!
//! Which objects: a placed game object whose type has hit points (`Game::shootable`, #263). Those
//! whose type has a debris list (h_197caf14, `Game::breakable`; 467 game types have one) break: on
//! sdm_e34 23 radiation barrels (h_e04e5a0e, 1 hp), 6 supply crates (h_09a6856d, 25 hp) and a
//! missile rack (h_fbdcd828, 1 hp), among others. The others die and stay as they are (State::
//! Dead): FUN_00157260 sends their DESTROYED and hides nothing, queues nothing, when the type has
//! no list, so only their listeners act (e23's door h_054428e4, 40 hp, opens on its own DESTROYED:
//! its anim-trigger listens to it). Whether a placed object's +0x1ac mode 1, which makes
//! FUN_00157260 take an object without a list away, is ever set isn't traced.
//!
//! Damage (FUN_002232d0, the combat-target's take-damage): value x the type's factor for its
//! damage-type (the combat-target's own h_142be76f list: the three above take Type 7 x5, 10 x10,
//! 2 x0.25, 3 / 4 / 9 x0), off its hitpoints; at 0 it breaks (message 0x4e). What does damage:
//!  - shots (anyone's): the weapon's Damage min..max at random, when the shot gets there (a
//!    bolt's roll made at its launch, on the sweep that meets it: play_bolts.rs), on the
//!    object's own collision (`Arena::ray_breakable`);
//!  - grenade blasts: the explosion's Damage max, falling to nothing at its radius, as the
//!    characters take a Frag's, on the same frame (play_grenade.rs hands them over,
//!    `ObjectBlasts`). Every damaging type is dealt so, the Energy and the Sonic too, whose
//!    characters' damage comes with their bolts and ring instead: a simplification;
//!  - the damage areas of other broken objects' effects (chain reactions, see below).
//!
//! Breaking (FUN_00157260 on message 0x4e, then the countdown FUN_0015af20 each frame): the
//! debris list is queued and a countdown starts at its longest h_1b6a0ede; each frame it drops
//! by the frame's time and the first queued entry whose h_1b6a0ede is at least what's left is
//! spawned (FUN_0015ac90; one a frame); on a frame with nothing left to spawn and the countdown
//! at 0 the object goes (FUN_0015ae30). So the longest delay comes first: the missile rack's
//! effect (0.2) at once, its pieces and stand (0) from 0.2 s on, a frame apart, then the model
//! goes; the take's light and fireball come before the model goes (take13: 0.067 s apart; the
//! first capture: ~0.17 s). A barrel: its pieces on the first frame, its effect on the next, the
//! model gone on the third. Its collision and level blocker go at once (a blast from where it stood
//! sees past it), what it leaves behind blocks from then on (`Arena::set_broken`).
//! (The game's countdown is another: FUN_0015af20's loop has no break, so every due entry spawns
//! in one call, and the break ends in that call once the countdown is out; and nothing counts
//! while the dead object waits on the world's dead-object queue, which lets max(1, n / 4) go a
//! frame before the objects' ticks, FUN_000d9a20: the frame after the death. The scenery keeps
//! the one entry a frame from the death frame on, as #85 fitted it; the turrets break the game's
//! way, `Breakable::at_once`.)
//!
//! The turrets (object-type 29, `turret-object`, #475; play_turrets.rs) are breakable objects
//! too: the turret's message handler 0x22a450 hands its damage to the same take-damage and its
//! death to the same set dead (FUN_00157260) and cash (FUN_00157070) as a game object's. Each of
//! the four types has three debris entries at delay 0: its pieces (a compound), what stays (a game
//! object) and its death effect, whose damage area is 80 EXPLOSION within 3 m for 0.5 s (the human
//! turret's h_fbb764a6, the Shrike's h_0e2865cd). So the frame after its death the three spawn at
//! once and the turret leaves the world (`at_once`).
//! What each entry spawns, by its type's object-type:
//!  - 0, a compound (archetype-type 9): its parts fly apart as loose tumbling bodies
//!    (play_pickups.rs' rigid bodies) and are gone after DEBRIS_LIFE;
//!  - 2, a game object: it stays, with its collision (the missile rack's stand h_f77cc3a0);
//!  - 17, an effect object: its ALE effects and light effect where the object stood, its
//!    sounds, and its `<Damage>` areas and shakes: a request for play_effects.rs
//!    (`EffectSpawn`, #373), which starts the effect as it does any effect type.
//!
//! Damage areas (an effect's `<Damage amount Type duration range falloff>`) are play_effects.rs's
//! since #373 (the barrels' were this module's before it generalised them): from AREA_DELAY
//! after the effect, for `duration` s, everyone within `range` of the object's centre (3D,
//! to their point CENTRE_UP above the feet) loses amount x dt x their factor a frame, with no
//! line-of-sight test: amount x duration in all (the barrel's 80 x 0.5 = 40 HP, the rack's 200 x
//! 0.5 = 100). Breakable objects in range take it too, times their own factor
//! (`Scenery::area_at_work`): the rack's explosion (Type 10, x10) sets off barrels 4-5 m away at
//! once, the barrel's (Type 3, x0) does nothing to barrels or crates. The rest of what the
//! effect object's damage code does (FUN_0021ade0), the push h_ed582b3c and the character's
//! difficulty step are in play_effects.rs's notes. The objects aren't stepped.
//!
//! Who did it (#492; todo/492-object-attacker leads §2). Every hit on an object carries its
//! attacker as a character's hit does: the damage record's +0x14 (the attacker object) and +0x1c
//! (his player slot), which the weapon code fills (FUN_0022c4d0 from the hit's +0x34 / +0x38,
//! 0x22c7bb-0x22c7d0). An object that dies keeps both (FUN_00156e50 on CBT_DEAD, the handles at
//! object+0xd8 / +0xe0, 0x157005-0x157041; a turret's 0x22a450 the same, 0x22a4a5-0x22a4e0), pays
//! its award with the record (FUN_00157070: the popup is the player's own when the attacker is his
//! character, `Scenery::killer`, play_turrets.rs `pay_rewards`), and hands them to each effect
//! object its break spawns (FUN_00156300, from FUN_0015ac90 at 0x15acf2-0x15acff: the effect's
//! owner, +0xcc / +0xd4), whose damage areas put them in every record they send (FUN_0021ade0). So
//! an explosion chain keeps its first attacker: a barrel the player's shot breaks kills as the
//! player, through any number of barrels (`break_scenery`: `EffectSpawn::owner`). The demo keeps
//! the attacker as a character (`Breakable::killer`, `Who`): the shooter of a shot, a bolt or a ray,
//! the missile's, the grenade's thrower, the effect's owner; none for a turret's bolt (its record
//! names the turret object, which every reader the demo has drops for not being a character:
//! play_bolts.rs `Launcher::turret`) and for a hit by nobody (`BF_TEST_HIT`, as the trainer's
//! `hit`). The slot isn't kept: FUN_00157070 reads it only outside a campaign, where the demo pays
//! nothing.
//!
//! The test map's object tool (play_testtools.rs) puts these down on the flat floor too
//! (`LateBreakable`): they join the list after the map's, and with no arena their model's box
//! stands in for their collision (`ray_placed`, which play.rs's `ray_hit` stops at). A turret it
//! puts down (#538, play_placed_turrets.rs) joins the list too (`Scenery::add_turret`), with its real
//! collision in the arena under the same number, so every path to a level's turret reaches it.

use super::*;
use bf_viewer::bf::character::{AreaDamage, Debris, OBJECT_COMPOUND, OBJECT_EFFECT, OBJECT_GAME};
use bf_viewer::bf::turret::OBJECT_TURRET;
use bf_viewer::level_scene::Placed;

/// How long a broken object's loose pieces stay (s), and the last part of that over which they
/// shrink away. A guess: the takes lose them out of frame (crate panels leave it 0.4-0.6 s
/// after the break, still whole); the first capture's crate pieces are gone after ~0.8 s,
/// fading over ~0.13 s (low confidence).
const DEBRIS_LIFE: f32 = 1.2;
const DEBRIS_SHRINK: f32 = 0.13;
/// A broken object's pieces fly off (m/s): out from where it was hit (DEBRIS_OUT), along the
/// hit (DEBRIS_ALONG) and up (DEBRIS_UP), each up to DEBRIS_JITTER more or less, tumbling at up
/// to DEBRIS_SPIN rad/s. An explosive one's (with a damage area) are thrown out from its centre
/// instead by DEBRIS_BLAST x (1.2 - d / range)^2, the push the area tick gives loose bodies
/// (FUN_00224a90: (1.2 - d / range)^2 x damage x 1.5), and up by DEBRIS_BLAST_UP: take26's
/// barrel pieces go low and fast. Fitted to take25 (the crate's panels go 2-3 m to the
/// side and ~1 m up, out of frame by 0.5 s) and take26 (the barrel's pieces low and fast, out of
/// frame by 0.45 s); not the game's numbers (the push on the pieces is the hit's direction x
/// its damage, FUN_00156e50, on bodies of unknown mass).
const DEBRIS_OUT: f32 = 2.0;
const DEBRIS_ALONG: f32 = 4.0;
const DEBRIS_UP: f32 = 3.0;
const DEBRIS_JITTER: f32 = 0.35;
const DEBRIS_SPIN: f32 = 9.0;
const DEBRIS_BLAST: f32 = 6.0;
const DEBRIS_BLAST_UP: f32 = 1.0;
/// Test hook BF_TEST_HIT's hit: 50 ballistic (damage-type 1), what the takes' gdb call gave the
/// objects through the game's own take-damage (notes.md: `!hit <object> 50 1`).
const TEST_HIT_DAMAGE: f32 = 50.0;
const TEST_HIT_TYPE: i64 = 1;
/// A shot counts as hitting a breakable object when the object's collision is this close to
/// where the shot ended (m).
const SHOT_SLACK: f32 = 0.05;

/// A blast for the scenery (play_grenade.rs adds a grenade's when it goes off, play_missile.rs a
/// missile's): it lands after `left` s, with its Damage max at `at` falling to nothing at
/// `radius` (or `damage` flat, `flat`), of `damage_type`.
pub struct ObjectBlast {
    pub left: f32,
    pub at: Vec3,
    pub radius: f32,
    pub damage: f32,
    pub damage_type: i64,
    /// the grenade's label (BF_SCENERY_LOG)
    pub label: String,
    /// `damage` anywhere inside the radius, without the falloff: a missile's blast object, whose
    /// share is flat (play_missile.rs, FUN_0022c4d0 with Damage h_011cb154 false)
    pub flat: bool,
    /// who set it off, the record's attacker (#492): a grenade's thrower (grenade+0x1e4, the hit's
    /// +0x34 at 0x14954d-0x149569), a missile blast's shooter (FUN_0022bfc0 copies the hit's +0x34
    /// into the blast's +0x48); None for a grenade thrown by no one (`OTHER`)
    pub by: Option<Who>,
    /// the record's player slot with it (+0x1c, `damage::Hit::slot`, #214): the player's own throw,
    /// the player's missile
    pub slot: bool,
}

/// Grenade blasts on their way to the scenery.
#[derive(Resource, Default)]
pub struct ObjectBlasts(pub Vec<ObjectBlast>);

/// A direct hit on a breakable object that isn't found from a shot at its shot (play.rs's
/// `Shot`s find their own): a missile that strikes it (play_missile.rs, FUN_0022c4d0's roll on the
/// object struck), a bolt's sweep that meets it (play_bolts.rs: the roll made at its launch). Its
/// object (`Arena::breakable`'s number), the amount before the object's damage-type factor, the
/// damage type, where it struck and which way, and who dealt it.
pub struct ObjectHit {
    pub target: usize,
    pub amount: f32,
    pub damage_type: i64,
    pub at: Vec3,
    pub dir: Vec3,
    /// the record's attacker as a character (#492): the missile's shooter (projectile+0x1b4,
    /// FUN_002278e0 into the hit's +0x34), a bolt's or a pass-through ray's (bolt+0x48 through
    /// FUN_00224510, the hit's +0x34); None for a turret's bolt (play_bolts.rs `Strike::attacker`)
    pub by: Option<Who>,
    /// the record's player slot with it (+0x1c, `damage::Hit::slot`, #214): the player's missile, bolt
    /// or ray, his turret's bolt
    pub slot: bool,
    /// whether it is a gun's round (a bolt's or a ray's: play_vehicle_wreck.rs `damage_factor`, #677), not a missile's direct
    /// strike (an explosive's, as its blast; the demo's call)
    pub round: bool,
}

/// This frame's direct hits on breakable objects (`ObjectHit`).
#[derive(Resource, Default)]
pub struct ObjectHits(pub Vec<ObjectHit>);

/// Where a breaking object was hit and which way (the push its main debris gets, the object's
/// +0xe8..+0x100 that FUN_00156e50 fills from the damage message).
#[derive(Clone, Copy)]
struct Push {
    at: Vec3,
    dir: Vec3,
}

/// A breakable object's state.
enum State {
    Intact,
    /// dead without a debris list (#263): its DESTROYED sent, still drawn and solid
    Dead,
    /// broken: the countdown (s) and the debris entries not spawned yet
    Breaking { countdown: f32, queue: Vec<Debris> },
    /// broken, waiting on the world's dead-object queue (`Scenery::dead`): its countdown and
    /// debris as `Breaking`'s, neither counted nor spawned until it's let go (FUN_0015af20 skips
    /// an object whose +0x70 bit 7 is still set). Only an `at_once` breakable (a turret) waits so.
    Queued { countdown: f32, queue: Vec<Debris> },
    Gone,
}

/// A placed breakable object (in the arena's breakable order).
struct Breakable {
    /// its name, type and placement
    name: u32,
    kind: u32,
    place: Transform,
    /// where the game has it: its origin moved to its archetype's centre (`Game::
    /// archetype_centre`, the physics body's; the barrel's 0.435 m up). Its effects are spawned
    /// and its damage areas measured from here, and other blasts measured to it. An inference:
    /// at the origin, on the ground, the barrel's burst (exp-radio-flash and spray) was half
    /// buried and showed late and faint, where take26's is full on its first frame
    centre: Vec3,
    /// its drawn model (the placed root)
    entity: Option<Entity>,
    hp: f32,
    state: State,
    /// its type has a debris list (`Game::breakable`): it breaks at 0 hit points; else it dies
    /// and stays (`State::Dead`, #263)
    breaks: bool,
    push: Push,
    /// it explodes (an effect in its debris list has a damage area)
    explosive: bool,
    /// its model's box (its own frame) for shots, when it has no collision in the arena: one
    /// put down by the test map's object tool (`LateBreakable`). None: the arena's, at the same
    /// index (`Arena::ray_breakable`, `Arena::set_broken`).
    bounds: Option<(Vec3, Vec3)>,
    /// the box (its own frame) of the invisible wall it was put down with (#1042, `walled`: the missile
    /// rack's), while that is on: what runs into it meets that first (`rammable`). None for a level's own,
    /// whose blocker is in the arena's box of it already (`Arena::breakable_boxes`)
    wall: Option<(Vec3, Vec3)>,
    /// it breaks the game's way (a turret's, #475): dead, it waits on the world's dead-object
    /// queue (`State::Queued`, FUN_000dff10) until FUN_000d9a20 lets it go (`release_dead`), the
    /// frame after its death; then its countdown spawns every entry due in one call and ends the
    /// break in that same call (FUN_0015af20, `break_scenery`). With every delay 0 (all four
    /// turret types) its debris comes and it leaves the world together, the frame after it died.
    /// The scenery's own break keeps #85's one entry a frame from the death frame on.
    at_once: bool,
    /// who dealt the hit that killed it (#492): the record's attacker, which FUN_00156e50 keeps
    /// at CBT_DEAD in the handle at object+0xd8 (pointer +0xdc; 0x157005-0x157041), whatever dealt
    /// the earlier hits. A character, or None for a death by nobody or by a turret's bolt (see the
    /// module notes). Its break's effects are its (FUN_00156300: `break_scenery`), and so is its
    /// award (`Scenery::killer`). None while it lives
    killer: Option<Who>,
    /// whether that hit's record had the player's slot (+0x1c), which FUN_00156e50 keeps beside the
    /// attacker (object+0xe0, 0x157005-0x157041) and FUN_00156300 hands its effects (+0xd4): a chain
    /// the player set off kills as his, even one his turret's bolt started (#214, `EffectSpawn::slot`)
    killer_slot: bool,
}

/// A breakable object put down after the map started (the test map's object tool,
/// play_testtools.rs), its type (a `Game::breakable` key): `late_scenery` adds it to the list
/// with its placed Transform. It has no collision (the flat test floor has no arena): shots
/// meet its model's box instead, characters walk through it and what it leaves behind. One whose type has
/// a blocker in the levels, the missile rack, brings that (#1042, play_editor_piece_walls.rs): it holds
/// the characters until the rack breaks.
#[derive(Component)]
pub struct LateBreakable(pub u32);

/// A shot on its way to a breakable object: lands after `delay` s, dealt by `by` (`ObjectHit::by`) with the player's slot or
/// not (`slot`, `ObjectHit::slot`); `round` whether it is a gun's round (`ObjectHit::round`; a hitscan shot is).
struct PendingHit {
    delay: f32,
    target: usize,
    amount: f32,
    damage_type: i64,
    push: Push,
    by: Option<Who>,
    slot: bool,
    round: bool,
}

/// One part of a debris model: its placement in the model, the middle of its meshes (part
/// frame) and its meshes.
struct PieceModel {
    offset: Vec3,
    rotation: Quat,
    middle: Vec3,
    meshes: Vec<(Handle<Mesh>, Handle<StandardMaterial>)>,
}

/// The map's breakable objects and what's going on with them.
#[derive(Resource, Default)]
pub(super) struct Scenery {
    list: Vec<Breakable>,
    hits: Vec<PendingHit>,
    /// debris models by object type (compounds and the game objects left behind)
    models: HashMap<u32, Vec<PieceModel>>,
    ready: bool,
    /// BF_TEST_HIT's hits done so far
    test_hits: usize,
    /// grenade blasts on their way (from `ObjectBlasts`, from the frame after they went off)
    blasts: Vec<ObjectBlast>,
    /// this frame's grenade blasts landing and areas at work: (where, how far, damage-type), for
    /// `set_off_mines`
    reach: Vec<(Vec3, f32, i64)>,
    /// the world's dead-object queue (the list at world+0xc, FUN_000dff10 adds to it at a death): the
    /// `at_once` breakables that died and wait to break (`State::Queued`), oldest first
    dead: Vec<usize>,
}

impl Scenery {
    /// The drawn model of breakable `b` (its list index: the arena's breakable number, or past
    /// them a test tool's) until it's gone: whole, dead without a debris list (#263), or breaking
    /// until its countdown ends (`break_scenery`). What a decal laid on it goes with (play_fx.rs
    /// `tie_decals`, #301): the game's object lives until then (FUN_0015ae30), so the shot that
    /// breaks it lays its hole on it too.
    pub(super) fn model(&self, b: usize) -> Option<Entity> {
        self.list.get(b).filter(|x| !matches!(x.state, State::Gone)).and_then(|x| x.entity)
    }

    /// Whether breakable `b` is gone: its break over (`break_scenery`), or taken away by a
    /// destroyer-trigger as the level started (`find_scenery`). A shot's hole laid on it
    /// afterwards goes at once (play_fx.rs `tie_decals`).
    pub(super) fn gone(&self, b: usize) -> bool {
        self.list.get(b).is_some_and(|x| matches!(x.state, State::Gone))
    }

    /// The character that killed breakable `b`, if one did (`Breakable::killer`: the record's
    /// attacker FUN_00156e50 keeps at its death, #492). None while it lives. What its award's
    /// popup is told (play_turrets.rs `pay_rewards`: FUN_00157070 passes it on).
    pub(super) fn killer(&self, b: usize) -> Option<Who> {
        self.list.get(b).and_then(|x| x.killer)
    }

    /// Whether the hit that killed breakable `b` had the player's slot (`Breakable::killer_slot`,
    /// #214): what its effects are handed with its killer (play_vehicle_wreck.rs's hummer too).
    pub(super) fn killer_slot(&self, b: usize) -> bool {
        self.list.get(b).is_some_and(|x| x.killer_slot)
    }

    /// The hit points breakable `b` has now (`Breakable::hp`: object+0x54), or None for a number
    /// the list doesn't have. What a turret's self-destruct takes 10 x of (play_turret_reprogram.rs).
    pub(super) fn hit_points(&self, b: usize) -> Option<f32> {
        self.list.get(b).map(|x| x.hp)
    }

    /// Damage `amount` of `damage_type` to breakable `b` from **no one**, dealt now, in the caller's
    /// frame: a turret's self-destruct, FUN_00223160 at 0x22ac6d (no attacker: EDI 0). Its record's
    /// direction is (0, 0, 0) and its point the victim's vtable +0x40 position (the code map's row), which
    /// for a turret is its root, the placement origin (0x22a610 puts the view's pivot 1.0 m over it): the
    /// push is that point with no way. (The debris takes only the point's x and z, to fly out from; the
    /// demo's `Push` is read from the placement, not from the game's record: an inference.) The
    /// shots' and blasts' paths (`hit_scenery`) deal theirs at the start of the next frame through
    /// `ObjectHits`; the game's chain from the press to the hand-over is one frame (todo/233 spec479
    /// §2.4, take40), so this one doesn't wait. It dies, breaks and keeps no killer as `damage` has it:
    /// the break's debris is let go by the dead-object queue at the next frame's start, as for any other
    /// kill.
    pub(super) fn hurt_now(&mut self, game: &Game, b: usize, amount: f32, damage_type: i64, round: bool, now: f32) {
        let Some(at) = self.list.get(b).map(|x| x.place.translation) else { return };
        damage(self, game, b, amount, damage_type, round, Push { at, dir: Vec3::ZERO }, None, false, now);
    }

    /// The breakable objects a moving thing can break by running into them (#557, play_vehicle_impacts.rs): the intact
    /// ones whose type has a debris list (what the game breaks, `Breakable::breaks`; one that only dies and stays, a
    /// door say, isn't set off by a bump), but not a turret (`Breakable::at_once`: its own take-over, AI and wreck are
    /// another ticket's). What each stands for: its number, its type, where it stands and the box of its model if it
    /// has no collision in the arena (`LateBreakable`: then the box is all there is of it), with its own invisible wall's
    /// (#1042: a hummer is held by that, 0.45 m from a missile rack, as by a level's, whose box has its blocker in it too).
    pub(super) fn rammable(&self) -> impl Iterator<Item = Rammable> + '_ {
        let both = |a: (Vec3, Vec3), b: (Vec3, Vec3)| (a.0.min(b.0), a.1.max(b.1));
        self.list.iter().enumerate().filter(|(_, b)| matches!(b.state, State::Intact) && b.breaks && !b.at_once)
            .map(move |(index, b)| Rammable { index, kind: b.kind, place: b.place, bounds: b.bounds.map(|m| b.wall.map_or(m, |w| both(m, w))) })
    }

    /// Breakable `b`'s own invisible wall (#1042, play_editor_piece_walls.rs): its box in the breakable's frame while it's
    /// on, None once it's switched off.
    pub(super) fn walled(&mut self, b: usize, wall: Option<(Vec3, Vec3)>) {
        if let Some(x) = self.list.get_mut(b) {
            x.wall = wall;
        }
    }

    /// Damage `amount` of `damage_type` to breakable `b` from something that ran into it (#557): as a shot's, a blast's or
    /// the hook's hit goes through `damage` (its type's factor, its hit points, its death and break, its killer `by`), with
    /// the push its debris flies by: the place it was struck, `at`, and the way the thing was going, `dir`. A hit that
    /// doesn't kill it leaves it standing, as a shot does. `slot`: whether `by` is the player's ride's driver (the player's
    /// slot on the record, #214).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn ram(&mut self, game: &Game, b: usize, amount: f32, damage_type: i64, at: Vec3, dir: Vec3, by: Option<Who>, slot: bool, now: f32) {
        damage(self, game, b, amount, damage_type, false, Push { at, dir }, by, slot, now);
    }

    /// A damage area at work this frame (play_effects.rs `area_damage`, #373), for what the
    /// scenery holds: its reach is noted for the Sentries that are down (`set_off_mines`), and
    /// every intact breakable object but `source` (the one the effect came from) within
    /// `area.range` of `at`, measured to the object's centre, is noted in `hits` to take `value`
    /// (the area's amount x the part of the frame it was at work) by the area's falloff
    /// (`effects::falloff`), dealt by `by`, the effect's owner (FUN_0021ade0 puts effect+0xcc in
    /// each record's +0x14: a skill's caster, a breaking object's killer, #492), with the player's
    /// slot or not (`slot`, effect+0xd4 into +0x1c, #214): FUN_0021ade0 deals
    /// to every target in range, objects included. It's what sets off the barrels around a
    /// missile rack. `deal_area_hits` deals them, once every area at work this frame has been
    /// looked at (the objects' states are the frame's start's).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn area_at_work(&mut self, area: &AreaDamage, at: Vec3, value: f32, source: Option<usize>, by: Option<Who>, slot: bool, hits: &mut AreaHits) {
        self.reach.push((at, area.range, area.damage_type));
        for (i, b) in self.list.iter().enumerate() {
            let d = b.centre.distance(at);
            if Some(i) != source && d < area.range && matches!(b.state, State::Intact) {
                hits.0.push((i, super::effects::falloff(area, value, d), area.damage_type, Push { at, dir: (b.centre - at).normalize_or(Vec3::Y) }, by, slot));
            }
        }
    }

    /// The breakable objects' share of this frame's damage areas (`AreaHits`), dealt: each takes
    /// its value times its factor for the damage type (`damage`), and breaks at 0 hit points,
    /// killed by the area's owner.
    pub(super) fn deal_area_hits(&mut self, game: &Game, hits: AreaHits, now: f32) {
        for (i, value, kind, push, by, slot) in hits.0 {
            damage(self, game, i, value, kind, false, push, by, slot, now);
        }
    }
}

/// A breakable object as something that runs into it sees it (`Scenery::rammable`): its number in the list (the arena's
/// breakable number), its type (`Breakable::kind`), its placement and, for one put down without collision
/// (`LateBreakable`), the box of its model in its own frame, with its own invisible wall's while that is on (#1042).
#[derive(Clone, Copy, Debug)]
pub(super) struct Rammable {
    pub index: usize,
    pub kind: u32,
    pub place: Transform,
    pub bounds: Option<(Vec3, Vec3)>,
}

/// What the damage areas at work in a frame do to the breakable objects (`Scenery::area_at_work`
/// notes it, `Scenery::deal_area_hits` deals it): per object, its list index, the amount, the
/// damage type, the push, who dealt it (the effect's owner) and whether with the player's slot (#214).
#[derive(Default)]
pub(super) struct AreaHits(Vec<(usize, f32, i64, Push, Option<Who>, bool)>);

/// A loose piece of a broken object: seconds left, and its own scale (it shrinks away at the end).
#[derive(Component)]
struct DebrisPiece {
    left: f32,
    scale: Vec3,
}

/// The scenery's systems on a frame (`plugin`): what hangs on an object taken out of the world
/// (play_placed_fx.rs, play_lamps.rs) runs after them, on the frame the object goes.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct SceneryStep;

pub fn plugin(app: &mut App) {
    app.init_resource::<Scenery>()
        .init_resource::<ObjectBlasts>()
        .init_resource::<ObjectHits>()
        .add_systems(OnEnter(AppState::Playing), (|mut commands: Commands| {
            commands.insert_resource(Scenery::default());
            PLACED_BOXES.lock().unwrap().clear();
            commands.insert_resource(ObjectBlasts::default());
            commands.insert_resource(ObjectHits::default());
        }).after(setup))
        // (after the grenades: a blast's damage reaches the scenery on the frame the
        // characters take it)
        // (before the hit effects: this frame's hits are dealt before their holes are laid, as
        // the game's damage handler does, 0x22d0b0, and a model taken away takes its decals on
        // the same frame, play_fx.rs `tie_decals`, `untie_decals`, #301)
        // (the mines set off before they're handed to the next frame's shots)
        // (the effects started and their damage areas at work, play_effects.rs, run between
        // `break_scenery`, which asks for them, and `set_off_mines`, which reads their reach)
        .add_systems(Update, (find_scenery, late_scenery, hit_scenery, break_scenery, set_off_mines, debris_life).chain()
            .in_set(SceneryStep).after(super::grenade::GrenadeSystems).before(super::fx::FxSystems).before(super::sentry::publish_targets).before(play_sounds)
            .run_if(in_state(AppState::Playing)));
}

/// Test hook BF_SCENERY_HP=<hp>[,<object>...] (#443), read: the hit points the map's breakable objects
/// start with in place of their type's, and which objects (`only`: the placed objects named, a name,
/// hashed, or h_xxxxxxxx; `None`, none named: all of them).
struct HpHook {
    hp: f32,
    only: Option<Vec<u32>>,
}

/// BF_SCENERY_HP=<hp>[,<object>...] (#443): it stages what todo/443-looped-scripts take04 did with a
/// memory write: m05_a's three barrels (1 hp) set to 100000, so the outcasts' fire at them can't end
/// the looped script before its lap. `None` when unset, or when the hit points aren't a number (said).
/// A name that isn't one (an `h_` that isn't hex) is said and left out; objects were named, so the
/// ones left decide: if none is valid no object is changed, not every one.
fn hp_hook() -> Option<HpHook> {
    parse_hp_hook(&std::env::var("BF_SCENERY_HP").ok()?)
}

/// `hp_hook` on a value (the hook's text, so a test can read it without the environment).
fn parse_hp_hook(v: &str) -> Option<HpHook> {
    let mut parts = v.split(',').map(str::trim);
    let hp = parts.next().and_then(|x| x.parse::<f32>().ok());
    let Some(hp) = hp else {
        eprintln!("BF_SCENERY_HP={v:?}: the first value is the hit points, a number: no hit points changed");
        return None;
    };
    let named: Vec<&str> = parts.filter(|s| !s.is_empty()).collect();
    let only = (!named.is_empty()).then(|| named.iter().filter_map(|&s| {
        let name = match s.strip_prefix("h_") {
            Some(x) => u32::from_str_radix(x, 16).ok(),
            None => Some(bf_viewer::bf::hash::h(s)),
        };
        if name.is_none() {
            eprintln!("BF_SCENERY_HP: {s:?} isn't a name or h_ and eight hex digits: left out");
        }
        name
    }).collect());
    Some(HpHook { hp, only })
}

/// The map's breakable objects, once its objects are spawned: their placed models, hitpoints,
/// and their debris models and effects made ready (the effects' render pipelines built ahead,
/// as the grenades' are).
#[allow(clippy::too_many_arguments)]
fn find_scenery(mut commands: Commands, mut scenery: ResMut<Scenery>, mut game: ResMut<GameData>, map: Res<MapLevel>,
                placed: Query<(Entity, &Placed, &Transform)>, mut meshes: ResMut<Assets<Mesh>>,
                mut materials: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>,
                mut bindposes: ResMut<Assets<SkinnedMeshInverseBindposes>>, mut ale: Option<ResMut<bf_viewer::ale_fx::AleAssets>>) {
    if scenery.ready {
        return;
    }
    let (Some(level), Some(arena)) = (map.0.as_ref(), world::arena()) else {
        scenery.ready = true;
        return;
    };
    // (the level's objects are spawned by `setup`; wait for them)
    if placed.is_empty() {
        return;
    }
    let log = std::env::var("BF_SCENERY_LOG").is_ok();
    let hp_hook = hp_hook();
    let mut list = vec![];
    // (the placed models by type: thousands of objects have hit points, #263)
    let mut models: HashMap<u32, Vec<(Entity, Vec3)>> = HashMap::new();
    for (e, p, tr) in &placed {
        models.entry(p.kind).or_default().push((e, tr.translation));
    }
    for (i, o) in level.objects.iter().enumerate() {
        let Some(b) = arena.breakable(i) else { continue };
        let Some(t) = game.0.shootable(o.kind).cloned() else { continue };
        let place = Transform::from_matrix(o.transform);
        let entity = models.get(&o.kind).and_then(|m| m.iter().find(|(_, at)| at.distance(place.translation) < 0.01)).map(|(e, _)| *e);
        let explosive = t.debris.iter().any(|d| game.0.object_types.get(&d.kind).is_some_and(|k| k.object_type == OBJECT_EFFECT)
            && game.0.effect_type_defs.get(&d.kind).is_some_and(|e| !e.damage.is_empty()));
        let hp = match &hp_hook { Some(HpHook { hp, only }) if only.as_ref().is_none_or(|n| n.contains(&o.name)) => *hp, _ => t.hitpoints };
        if log {
            println!("breakable {b}: h_{:08x} type h_{:08x} at {:.2}, {} hp, factors {:?}, debris {:?}{}", o.name, o.kind, place.translation, hp,
                     t.factors, t.debris.iter().map(|d| format!("h_{:08x} ({}{}, delay {})", d.kind,
                         game.0.object_types.get(&d.kind).map_or(-1, |k| k.object_type), if d.main { ", main" } else { "" }, d.delay)).collect::<Vec<_>>(),
                     if entity.is_none() { ", no model" } else { "" });
        }
        debug_assert_eq!(b, list.len());
        let centre = place.transform_point(game.0.object_meshes.get(&o.kind).and_then(|&a| game.0.archetype_centre(a)).unwrap_or(Vec3::ZERO));
        // (one a destroyer-trigger removed as the level started is gone already: the tutorial's
        // four h_0247aefb props, play_triggers.rs)
        let state = if arena.is_broken(b) { State::Gone } else { State::Intact };
        list.push(Breakable { name: o.name, kind: o.kind, place, centre, entity, hp, state, breaks: !t.debris.is_empty(),
                              push: Push { at: centre, dir: Vec3::ZERO }, explosive, bounds: None, wall: None, at_once: t.object_type == OBJECT_TURRET,
                              killer: None, killer_slot: false });
        let mut assets = ModelAssets { meshes: &mut meshes, materials: &mut materials, images: &mut images, bindposes: &mut bindposes };
        prepare_debris(&mut commands, &mut scenery, &mut game.0, &mut assets, ale.as_deref_mut(), &t.debris);
    }
    println!("{} breakable objects", list.len());
    scenery.list = list;
    scenery.ready = true;
}

/// What a breakable object breaks into, made ready: its effects compiled (their render pipelines
/// built ahead) and its pieces' and remains' models.
fn prepare_debris(commands: &mut Commands, scenery: &mut Scenery, game: &mut Game, assets: &mut ModelAssets,
                  ale: Option<&mut bf_viewer::ale_fx::AleAssets>, debris: &[Debris]) {
    let mut ale = ale;
    for d in debris {
        let Some(k) = game.object_types.get(&d.kind).map(|k| k.object_type) else { continue };
        if k == OBJECT_EFFECT {
            if let Some(ale) = ale.as_deref_mut() {
                let fx = game.effect_type_defs.get(&d.kind).cloned().unwrap_or_default();
                for &e in fx.effects.iter().chain([&fx.light]).filter(|&&e| e != 0) {
                    if ale.cached_recorded(e).is_none() {
                        if let Some(c) = ale.load_recorded(game, assets.images, assets.materials, e) {
                            bf_viewer::ale_fx::warm_up(commands, ale, &c);
                        }
                    }
                }
            }
        } else if !scenery.models.contains_key(&d.kind) {
            let model = debris_model(game, assets, d.kind);
            scenery.models.insert(d.kind, model);
        }
    }
}

/// Breakable objects put down since the map started (`LateBreakable`), once the map's are in:
/// each joins the list as a level's would (its hitpoints, centre, debris made ready), with its
/// model's box for shots, and its own invisible wall on its root if its type has one (#1042).
#[allow(clippy::too_many_arguments)]
fn late_scenery(mut commands: Commands, mut scenery: ResMut<Scenery>, mut game: ResMut<GameData>,
                placed: Query<(Entity, &LateBreakable, &Transform)>, mut meshes: ResMut<Assets<Mesh>>,
                mut materials: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>,
                mut bindposes: ResMut<Assets<SkinnedMeshInverseBindposes>>, mut ale: Option<ResMut<bf_viewer::ale_fx::AleAssets>>) {
    if !scenery.ready {
        return;
    }
    for (e, late, &place) in &placed {
        commands.entity(e).remove::<LateBreakable>();
        let kind = late.0;
        let Some(t) = game.0.breakable(kind).cloned() else {
            println!("h_{kind:08x} doesn't break");
            continue;
        };
        let arch = game.0.object_meshes.get(&kind).copied();
        let centre = place.transform_point(arch.and_then(|a| game.0.archetype_centre(a)).unwrap_or(Vec3::ZERO));
        let bounds = arch.and_then(|a| WeaponModel::load(&game.0, a).ok()).map(|m| m.parts.iter()
            .flat_map(|p| p.geosets.iter().flat_map(move |g| g.positions.iter().map(move |v| p.offset + p.rotation * Vec3::from(*v))))
            .fold((Vec3::MAX, Vec3::MIN), |(l, u), v| (l.min(v), u.max(v)))).filter(|(l, u)| l.x <= u.x);
        let explosive = t.debris.iter().any(|d| game.0.object_types.get(&d.kind).is_some_and(|k| k.object_type == OBJECT_EFFECT)
            && game.0.effect_type_defs.get(&d.kind).is_some_and(|e| !e.damage.is_empty()));
        if std::env::var("BF_SCENERY_LOG").is_ok() {
            println!("breakable {} (placed): type h_{kind:08x} at {:.2}, {} hp, box {:.2?}", scenery.list.len(), place.translation, t.hitpoints, bounds);
        }
        if let Some(bx) = bounds {
            PLACED_BOXES.lock().unwrap().push((scenery.list.len(), place, bx));
        }
        if let Some(wall) = arch.and_then(|a| super::editor_piece_walls::OwnWall::of(&game.0, a, false)) {
            commands.entity(e).insert(wall);
        }
        scenery.list.push(Breakable { name: kind, kind, place, centre, entity: Some(e), hp: t.hitpoints, state: State::Intact, breaks: true,
                                      push: Push { at: centre, dir: Vec3::ZERO }, explosive, bounds, wall: None, at_once: false, killer: None, killer_slot: false });
        let mut assets = ModelAssets { meshes: &mut meshes, materials: &mut materials, images: &mut images, bindposes: &mut bindposes };
        prepare_debris(&mut commands, &mut scenery, &mut game.0, &mut assets, ale.as_deref_mut(), &t.debris);
    }
}

impl Scenery {
    /// A turret the map editor placed (#538, play_placed_turrets.rs), or a stand (#614: the static base
    /// under a human turret, a game object with hit points and no debris, which dies and stays), joins
    /// the list as a level's turret or object is in it (`find_scenery`): its type's hit points and debris (made ready), its centre
    /// (its archetype's, in `place`), breaking as a turret does (`Breakable::at_once`), with the
    /// model root `entity`. Its collision is the arena's (`Arena::place_turret` is given the
    /// number returned here, so it stands as breakable number `Breakable`'s index), so shots and
    /// blasts reach it as they reach a level's: no box (`Breakable::bounds`). Its place in the list
    /// (the arena's breakable number), None for a type that has no hit points.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn add_turret(&mut self, commands: &mut Commands, game: &mut Game, assets: &mut ModelAssets, ale: Option<&mut bf_viewer::ale_fx::AleAssets>,
                             kind: u32, name: u32, place: Transform, entity: Entity) -> Option<usize> {
        let t = game.shootable(kind).cloned()?;
        let arch = game.object_meshes.get(&kind).copied();
        let centre = place.transform_point(arch.and_then(|a| game.archetype_centre(a)).unwrap_or(Vec3::ZERO));
        let explosive = t.debris.iter().any(|d| game.object_types.get(&d.kind).is_some_and(|k| k.object_type == OBJECT_EFFECT)
            && game.effect_type_defs.get(&d.kind).is_some_and(|e| !e.damage.is_empty()));
        let i = self.list.len();
        self.list.push(Breakable { name, kind, place, centre, entity: Some(entity), hp: t.hitpoints, state: State::Intact, breaks: !t.debris.is_empty(),
                                   push: Push { at: centre, dir: Vec3::ZERO }, explosive, bounds: None, wall: None, at_once: t.object_type == OBJECT_TURRET, killer: None, killer_slot: false });
        prepare_debris(commands, self, game, assets, ale, &t.debris);
        Some(i)
    }

    /// Whether the scenery's list is made (the map's own breakable objects are in it): what a
    /// breakable put down after the map started waits for (`late_scenery`, play_placed_turrets.rs).
    pub(super) fn is_ready(&self) -> bool {
        self.ready
    }

    /// Breakable `b` has moved to `place` (#553, play_moving.rs: its collision went with it,
    /// `Arena::move_object`; #187, the map editor's selection: one the object tool put down, whose
    /// model's box stands in for its collision, `LateBreakable`, that box going with it): its
    /// placement, its centre (where its effects start and blasts are measured to and from) and where
    /// its last hit landed go with it, so its break and its blasts happen where it is drawn. A broken
    /// one stays where it broke: its debris and remains are made from here (`break_scenery`), where
    /// the arena keeps what it leaves behind (`Arena::move_object` moves a broken object no more).
    pub(super) fn moved(&mut self, b: usize, place: Transform) {
        let Some(x) = self.list.get_mut(b).filter(|x| matches!(x.state, State::Intact | State::Dead)) else { return };
        let by = place.compute_matrix() * x.place.compute_matrix().inverse();
        x.centre = by.transform_point3(x.centre);
        x.push = Push { at: by.transform_point3(x.push.at), dir: by.transform_vector3(x.push.dir).normalize_or_zero() };
        x.place = place;
        for p in PLACED_BOXES.lock().unwrap().iter_mut().filter(|p| p.0 == b) {
            p.1 = place;
        }
    }

    /// The breakable whose drawn model is `entity` (its list index), if one is: the map editor's
    /// selection finds a breakable it moves or deletes so (#187, play_editor_select.rs).
    pub(super) fn index_of(&self, entity: Entity) -> Option<usize> {
        self.list.iter().position(|b| b.entity == Some(entity))
    }

    /// Breakable `b` made whole again where `place` has it (#800: a squad deathmatch's next round puts the map's hummers back,
    /// play_round_hummers.rs): intact, with the hit points it started the map with (its type's, or BF_SCENERY_HP's, as `find_scenery`
    /// gives them), no killer and no hit waiting for it, drawn by `entity` where one is given (its model made again after its wreck's
    /// swap took it away), and moved to `place` (`moved`).
    pub(super) fn mend(&mut self, game: &Game, b: usize, place: Transform, entity: Option<Entity>) {
        let hook = hp_hook();
        let Some(x) = self.list.get_mut(b) else { return };
        let Some(t) = game.shootable(x.kind) else { return };
        x.hp = match &hook { Some(HpHook { hp, only }) if only.as_ref().is_none_or(|n| n.contains(&x.name)) => *hp, _ => t.hitpoints };
        x.state = State::Intact;
        (x.killer, x.killer_slot) = (None, false);
        if entity.is_some() {
            x.entity = entity;
        }
        self.hits.retain(|h| h.target != b);
        self.dead.retain(|&d| d != b);
        self.moved(b, place);
    }

    /// Breakable `b` taken off the map by the map editor's selection (#187): gone, as one whose
    /// break has ended is (`State::Gone`: its decals go with it, play_fx.rs `tie_decals`, and nothing
    /// hits or sets it off any more), its box with it. Its model is the caller's to take away, and
    /// a level object's collision the caller's to take out of the arena.
    pub(super) fn take_off(&mut self, b: usize) {
        if let Some(x) = self.list.get_mut(b) {
            x.state = State::Gone;
        }
        self.hits.retain(|h| h.target != b);
        PLACED_BOXES.lock().unwrap().retain(|p| p.0 != b);
    }
}

/// The boxes of the intact breakable objects put down without collision (`LateBreakable`): their
/// list index, placement and box. The flat floor's `ray_hit` (play.rs) stops at them as it does
/// at the pillars, so shots and the crosshair meet them as a map's collision would.
static PLACED_BOXES: std::sync::Mutex<Vec<(usize, Transform, (Vec3, Vec3))>> = std::sync::Mutex::new(Vec::new());

/// How many placed breakables' boxes are in `PLACED_BOXES`, and how many breakable objects the
/// map has (its own and the placed): for the test tools' log of what each map starts with
/// (play_testworld.rs: nothing carried over from the map before).
pub(super) fn counts(scenery: &Scenery) -> (usize, usize) {
    (PLACED_BOXES.lock().unwrap().len(), scenery.list.len())
}

/// How far along a ray (from `origin` along unit `dir`) it meets a placed breakable's box
/// (`PLACED_BOXES`) within `max`, if it does.
pub(super) fn ray_placed(origin: Vec3, dir: Vec3, max: f32) -> Option<f32> {
    rays_placed(origin, dir, max).into_iter().map(|(t, _)| t).min_by(|a, b| a.total_cmp(b))
}

/// Every placed breakable's box a ray (from `origin` along unit `dir`) meets within `max`, how far
/// along, with the breakable (its list index, as `ObjectHit::target` takes it): a bolt's sweep
/// strikes them there (play_bolts.rs).
pub(super) fn rays_placed(origin: Vec3, dir: Vec3, max: f32) -> Vec<(f32, usize)> {
    PLACED_BOXES.lock().unwrap().iter().filter_map(|(i, place, bx)| ray_box(place, *bx, origin, dir).map(|(t, _)| (t, *i)))
        .filter(|&(t, _)| t > 0.0 && t <= max).collect()
}

/// The breakable object a shot's ray (from `origin` along unit `dir`) met where it met the world,
/// `t` m on, if it was one: its list index, as `ObjectHit::target` takes it. The arena's
/// (`Arena::ray_breakable`) or on the flat test floor a test tool's box (`rays_placed`), within
/// SHOT_SLACK of `t`. Found with the shot (play.rs `Shot::breakable`), as the game's hit record
/// holds the object struck, which FUN_0022ca20 lays the shot's hole on (FUN_0022c4a0): the hole
/// goes with it (play_fx.rs `tie_decals`, #301).
pub(super) fn struck_at(origin: Vec3, dir: Vec3, t: f32) -> Option<usize> {
    let there = |x: f32| (x - t).abs() <= SHOT_SLACK;
    world::arena().and_then(|a| a.ray_breakable(origin, dir, t + SHOT_SLACK)).filter(|&(x, _)| there(x)).and_then(|(_, b)| b)
        .or_else(|| rays_placed(origin, dir, t + SHOT_SLACK).into_iter().filter(|&(x, _)| there(x)).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, i)| i))
}

/// Where breakable `b`'s object stands now, if it moves (#553, `Arena::breakable_place`): what a
/// shot that meets it keeps with its hit (play.rs `Shot::struck_pose`, play_bolts.rs `deal`), so
/// its hole is laid on the face the shot met wherever that has gone by then (play_fx.rs
/// `tie_decals`).
pub(super) fn struck_pose(b: usize) -> Option<Transform> {
    world::arena()?.breakable_place(b).map(Transform::from_matrix)
}

/// Every crossing of a placed breakable's box a ray (from `origin` along unit `dir`) makes within
/// `max`: where it goes in and where it comes out, each with the breakable and whether it's the
/// way out. A pass-through ray's multi-hit query meets a closed object at both (play_rays.rs,
/// `Arena::ray_shot_all`, #287).
pub(super) fn crossings_placed(origin: Vec3, dir: Vec3, max: f32) -> Vec<(f32, usize, bool)> {
    PLACED_BOXES.lock().unwrap().iter().filter_map(|(i, place, bx)| ray_box(place, *bx, origin, dir).map(|(t0, t1)| (t0, t1, *i)))
        .flat_map(|(t0, t1, i)| [(t0, i, false), (t1, i, true)]).filter(|&(t, _, _)| t > 0.0 && t <= max).collect()
}

/// How far along a ray (from `origin` along unit `dir`) it enters a box (`lo`..`hi` in the frame
/// `place`) and leaves it, if it meets it.
fn ray_box(place: &Transform, (lo, hi): (Vec3, Vec3), origin: Vec3, dir: Vec3) -> Option<(f32, f32)> {
    let inv = place.compute_affine().inverse();
    let (o, d) = (inv.transform_point3(origin), inv.transform_vector3(dir));
    let (mut t0, mut t1) = (0.0f32, f32::MAX);
    for k in 0..3 {
        if d[k].abs() < 1e-8 {
            if o[k] < lo[k] || o[k] > hi[k] {
                return None;
            }
        } else {
            let (a, b) = ((lo[k] - o[k]) / d[k], (hi[k] - o[k]) / d[k]);
            t0 = t0.max(a.min(b));
            t1 = t1.min(a.max(b));
        }
    }
    // (the local ray's length per world metre is |d|: the same t, as the transform has no scale
    // but the object's own; a scaled one's t is in its units, close enough for a hit test)
    (t0 <= t1).then_some((t0, t1))
}

/// A debris type's model: each part's placement, middle and meshes.
fn debris_model(game: &mut Game, assets: &mut ModelAssets, kind: u32) -> Vec<PieceModel> {
    let Some(&arch) = game.object_meshes.get(&kind) else { return vec![] };
    let Ok(m) = WeaponModel::load(game, arch) else { return vec![] };
    m.parts.iter().map(|p| {
        let (lo, hi) = p.geosets.iter().flat_map(|g| &g.positions).fold((Vec3::MAX, Vec3::MIN), |(l, u), v| (l.min(Vec3::from(*v)), u.max(Vec3::from(*v))));
        let middle = if lo.x <= hi.x { (lo + hi) * 0.5 } else { Vec3::ZERO };
        PieceModel { offset: p.offset, rotation: p.rotation, middle, meshes: bf_viewer::scene::static_meshes(game, &p.geosets, assets, true) }
    }).filter(|p| !p.meshes.is_empty()).collect()
}

/// Who BF_TEST_HIT's hits are dealt by: nobody, as the trainer's `hit` (its record's +0x14 and
/// +0x1c are 0), unless BF_TEST_HIT_BY=<character> names a squad member (brutus, flint, hawk or
/// tex, or its number 0-3, as BF_CHARACTER takes it), as #492's shot list stages a kill by one
/// with that `hit` and an attacker (todo/492-object-attacker shotlist A2): the controlled one's
/// kill is the player's own, another's an AI squad member's. A value that is neither is warned of
/// and deals as nobody.
fn test_hit_by() -> Option<Who> {
    let v = std::env::var("BF_TEST_HIT_BY").ok()?.trim().to_lowercase();
    let c = CHARACTERS[..SQUAD].iter().position(|c| *c == v).or_else(|| v.parse::<usize>().ok().filter(|&n| n < SQUAD));
    if c.is_none() {
        eprintln!("BF_TEST_HIT_BY={v:?} is neither a squad name nor a number 0-3: the hits are dealt by nobody");
    }
    c.map(Who::Squad)
}

/// Damage reaching the scenery this frame: the test hook's hits, shots (when they get there)
/// and grenade blasts, each with who dealt it (#492: the object keeps its killer, `damage`).
///
/// Test hook: BF_TEST_HIT=<s>[,<s>...] hits the intact breakable object nearest the controlled
/// character (or BF_TEST_HIT_NEAR=<x>,<z>) at those times with TEST_HIT_DAMAGE ballistic, as the
/// takes' gdb call did: one with a debris list, or with BF_TEST_HIT_ANY=1 any with hit points
/// (#263: e23's door). Dealt by nobody, or by BF_TEST_HIT_BY's squad member (`test_hit_by`).
fn hit_scenery(time: Res<Time>, mut scenery: ResMut<Scenery>, mut player: ResMut<Player>, mut squad: ResMut<Squad>, game: Res<GameData>,
               mut blasts: ResMut<ObjectBlasts>, mut direct: ResMut<ObjectHits>) {
    let dt = frame_dt(&time);
    let direct = std::mem::take(&mut direct.0);
    let s = &mut *scenery;
    // grenade blasts: Damage max at the blast, nothing at the radius (as the characters take
    // it), to the object's origin. Their countdown starts on the frame after the blast, as the
    // characters' does (play_grenade.rs counts its pending damage down before new blasts), so
    // both land on the same frame
    let mut landed = vec![];
    s.blasts.retain_mut(|b| {
        b.left -= dt;
        if b.left <= 0.0 {
            landed.push((b.at, b.radius, b.damage, b.damage_type, b.label.clone(), b.flat, b.by, b.slot));
        }
        b.left > 0.0
    });
    s.blasts.append(&mut blasts.0);
    // (on every map: they reach the Sentries too, `set_off_mines`)
    for &(at, radius, _, kind, _, _, _, _) in &landed {
        s.reach.push((at, radius, kind));
    }
    if !s.ready || s.list.is_empty() {
        return;
    }
    let log = std::env::var("BF_SCENERY_LOG").is_ok();
    let now = player.sim_time;
    // the dead-object queue lets its oldest go before this frame's damage, as the world update
    // does before the objects' ticks (`release_dead`): one that dies this frame waits for the next
    release_dead(s, log, now);
    // the test hook's hits
    if let Some(times) = std::env::var("BF_TEST_HIT").ok().map(|v| v.split(',').filter_map(|x| x.trim().parse::<f32>().ok()).collect::<Vec<_>>()) {
        if s.test_hits < times.len() && now >= times[s.test_hits] {
            s.test_hits += 1;
            let near = std::env::var("BF_TEST_HIT_NEAR").ok().and_then(|v| {
                let f: Vec<f32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                (f.len() >= 2).then(|| Vec2::new(f[0], f[1]))
            }).unwrap_or(player.position.xz());
            let any = std::env::var("BF_TEST_HIT_ANY").is_ok();
            let target = s.list.iter().enumerate().filter(|(_, b)| matches!(b.state, State::Intact) && (b.breaks || any))
                .min_by(|a, b| a.1.place.translation.xz().distance(near).total_cmp(&b.1.place.translation.xz().distance(near))).map(|(i, _)| i);
            if let Some(i) = target {
                let at = s.list[i].place.translation;
                let dir = Vec3::new(at.x - player.position.x, 0.0, at.z - player.position.z).normalize_or(Vec3::X);
                if log {
                    println!("t {now:.2}: test hit on breakable {i} (h_{:08x}), {:.1} m away", s.list[i].name, at.xz().distance(player.position.xz()));
                }
                // (with the player's slot when BF_TEST_HIT_BY names the controlled character, #214)
                let by = test_hit_by();
                damage(s, &game.0, i, TEST_HIT_DAMAGE, TEST_HIT_TYPE, true, Push { at: at + Vec3::Y * 0.5, dir }, by, by == Some(player.who()), now);
            }
        }
    }
    // shots: each stops on the first breakable object's collision in its way (a bolt strikes one
    // on its sweep, play_bolts.rs, `ObjectHits`), dealt by its shooter (the holder's character:
    // FUN_00230040's hit+0x34, 0x2300fa-0x2301ba)
    if let Some(arena) = world::arena() {
        for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
            let shots: Vec<Shot> = u.shots.iter().filter(|s| !s.swept()).copied().collect();
            for shot in shots {
                let Some((t, Some(b))) = arena.ray_breakable(shot.origin, shot.dir, shot.dist + SHOT_SLACK) else { continue };
                if t > shot.dist + SHOT_SLACK || !matches!(s.list.get(b).map(|b| &b.state), Some(State::Intact)) {
                    continue;
                }
                let [lo, hi] = if shot.damage[1] > 0.0 { shot.damage } else { [8.0, 10.0] };
                // (the roll x the shooter's skill's factor, FUN_0022c940: Flint's doubled and
                // scoped rolls, and its power-ups', BRUTE's x2; the gun's falloff over its
                // range, play_shots.rs)
                let amount = (lo + (hi - lo) * u.random(1000) as f32 / 1000.0) * super::skills::roll_factor(u) * super::powerups::roll_factor(u)
                    * shot.falloff_at(t);
                let push = Push { at: shot.origin + shot.dir * t, dir: shot.dir };
                // (with the player's slot for the controlled character's shot, #214)
                s.hits.push(PendingHit { delay: shot.delay(t), target: b, amount, damage_type: shot.damage_type, push, by: Some(u.who()),
                                         slot: u.controlled && !u.stand_in, round: true });
            }
        }
    }
    // missiles that struck one (`ObjectHits`), at once
    for h in direct {
        if matches!(s.list.get(h.target).map(|b| &b.state), Some(State::Intact)) {
            s.hits.push(PendingHit { delay: 0.0, target: h.target, amount: h.amount, damage_type: h.damage_type, push: Push { at: h.at, dir: h.dir },
                                     by: h.by, slot: h.slot, round: h.round });
        }
    }
    // ... or on the box of one put down without collision (`LateBreakable`)
    for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
        let shots: Vec<Shot> = u.shots.iter().filter(|s| !s.swept()).copied().collect();
        for shot in shots {
            let first = s.list.iter().enumerate().filter(|(_, b)| matches!(b.state, State::Intact))
                .filter_map(|(i, b)| b.bounds.and_then(|bx| ray_box(&b.place, bx, shot.origin, shot.dir)).map(|(t, _)| (i, t)))
                .filter(|&(_, t)| t <= shot.dist + SHOT_SLACK).min_by(|a, b| a.1.total_cmp(&b.1));
            let Some((b, t)) = first else { continue };
            let [lo, hi] = if shot.damage[1] > 0.0 { shot.damage } else { [8.0, 10.0] };
            let amount = (lo + (hi - lo) * u.random(1000) as f32 / 1000.0) * super::skills::roll_factor(u) * super::powerups::roll_factor(u)
                * shot.falloff_at(t);
            let push = Push { at: shot.origin + shot.dir * t, dir: shot.dir };
            s.hits.push(PendingHit { delay: shot.delay(t), target: b, amount, damage_type: shot.damage_type, push, by: Some(u.who()),
                                     slot: u.controlled && !u.stand_in, round: true });
        }
    }
    let mut due = vec![];
    s.hits.retain_mut(|h| {
        h.delay -= dt;
        if h.delay <= 0.0 {
            due.push((h.target, h.amount, h.damage_type, h.push, h.by, h.slot, h.round));
        }
        h.delay > 0.0
    });
    for (b, amount, kind, push, by, slot, round) in due {
        damage(s, &game.0, b, amount, kind, round, push, by, slot, now);
    }
    // ... to the objects' centres
    for (at, radius, max, kind, label, flat, by, slot) in landed {
        for i in 0..s.list.len() {
            let o = s.list[i].centre;
            let d = o.distance(at);
            if d >= radius || !matches!(s.list[i].state, State::Intact) {
                continue;
            }
            if log {
                println!("t {now:.2}: {label} blast {d:.1} m from breakable {i} (h_{:08x})", s.list[i].name);
            }
            let dir = (o - at).normalize_or(Vec3::Y);
            // (a missile's blast object deals its share flat, play_missile.rs)
            let amount = if flat { max } else { max * (1.0 - d / radius) };
            damage(s, &game.0, i, amount, kind, false, Push { at, dir }, by, slot, now);
        }
    }
}

/// Who `by` is, for the scenery's log: a character's name, or "nobody".
fn by_name(by: Option<Who>, game: &Game) -> String {
    by.map_or_else(|| "nobody".to_string(), |w| who_name(w, game))
}

/// Damage `amount` of `damage_type` to breakable `i` (times its type's factor, play_vehicle_wreck.rs
/// `damage_factor`: the type's own, but the hummer's BALLISTIC, LASER and PARTICLE x0.25 from a `round`,
/// a gun's shot, bolt or ray or the test hit, not a blast or an area: the demo's, #677), dealt by
/// `by` (the record's attacker as a character) with the player's slot or not (`slot`, the record's
/// +0x1c, #214): it breaks at 0 hitpoints, hit as `push` says, and keeps `by` as its killer
/// (`Breakable::killer`) and `slot` with it (`Breakable::killer_slot`).
#[allow(clippy::too_many_arguments)]
fn damage(s: &mut Scenery, game: &Game, i: usize, amount: f32, damage_type: i64, round: bool, push: Push, by: Option<Who>, slot: bool, now: f32) {
    let Some(b) = s.list.get_mut(i) else { return };
    if !matches!(b.state, State::Intact) {
        return;
    }
    let factor = super::vehicle_wreck::damage_factor(game, b.kind, damage_type, round);
    let value = amount * factor;
    if value <= 0.0 {
        return;
    }
    b.hp -= value;
    let log = std::env::var("BF_SCENERY_LOG").is_ok();
    if log {
        println!("t {now:.2}: breakable {i} (h_{:08x}) takes {amount:.2} x {factor} (type {damage_type}) from {} -> {:.2} hp", b.name,
                 by_name(by, game), b.hp.max(0.0));
    }
    if b.hp > 0.0 {
        return;
    }
    // dead: it keeps the killing hit's attacker and slot (FUN_00156e50 at CBT_DEAD, 0x157005-0x157041:
    // object+0xdc, +0xe0), then its DESTROYED (FUN_00157260, the trigger runtime's from `Arena::is_dead`)
    b.killer = by;
    b.killer_slot = slot;
    if log {
        println!("t {now:.2}: breakable {i} (h_{:08x}) killed by {}", b.name, by_name(by, game));
    }
    // (one put down by the map editor's tools has a flag there only if it brought an invisible wall, #1042)
    if let Some(a) = world::arena() {
        a.set_dead(i);
    }
    // without a debris list it stays, drawn and solid (#263)
    if !b.breaks {
        b.state = State::Dead;
        if std::env::var("BF_SCENERY_LOG").is_ok() {
            println!("t {now:.2}: breakable {i} (h_{:08x}) dies (no debris list): it stays", b.name);
        }
        return;
    }
    // broken: its debris queued, the countdown from the longest delay (FUN_00157260); a turret
    // waits on the world's dead-object queue first (FUN_000dff10, `at_once`)
    let queue = game.object_types.get(&b.kind).map(|t| t.debris.clone()).unwrap_or_default();
    let countdown = queue.iter().map(|d| d.delay).fold(0.0, f32::max);
    b.state = if b.at_once { State::Queued { countdown, queue } } else { State::Breaking { countdown, queue } };
    b.push = push;
    if b.at_once {
        s.dead.push(i);
    }
    let b = &s.list[i];
    // (its collision and its blocker stop blocking: of one put down by the map editor's tools, its own
    // invisible wall, #1042, if it has one)
    if let Some(a) = world::arena() {
        a.set_broken(i, true);
    }
    PLACED_BOXES.lock().unwrap().retain(|p| p.0 != i);
    if std::env::var("BF_SCENERY_LOG").is_ok() {
        println!("t {now:.2}: breakable {i} (h_{:08x}) breaks; debris over {countdown:.2} s{}", b.name,
                 if b.at_once { ", on the dead-object queue" } else { "" });
    }
}

/// FUN_000d9a20's dead-object queue step, before the objects' ticks: the first max(1, n / 4) of
/// the n objects on the world's dead-object queue (world+0x10; 0x40d5fc = 4) are let go (their
/// +0x70 bit 7 cleared, 0xd9c28-0xd9cb6), and from then on their countdown runs (`State::Queued`
/// to `State::Breaking`). Only the `at_once` breakables (the turrets) wait on it here.
fn release_dead(s: &mut Scenery, log: bool, now: f32) {
    if s.dead.is_empty() {
        return;
    }
    let n = (s.dead.len() / 4).max(1);
    for i in s.dead.drain(..n).collect::<Vec<_>>() {
        let Some(b) = s.list.get_mut(i) else { continue };
        if let State::Queued { countdown, queue } = std::mem::replace(&mut b.state, State::Gone) {
            b.state = State::Breaking { countdown, queue };
            if log {
                println!("t {now:.2}: breakable {i} (h_{:08x}) let go by the dead-object queue", b.name);
            }
        }
    }
}

/// Breaking objects: the countdown, spawning a debris entry a frame when it's due (the longest
/// delay first), and the object gone once it's done (see the module notes); an `at_once` one (a
/// turret) spawns every entry due in the one call and goes in it once the countdown is out
/// (FUN_0015af20). An effect entry is handed to play_effects.rs (`EffectSpawn`), which starts it
/// later this frame, before the damage areas are at work. The debris and remains of one the map
/// editor's switch lit indoors or outdoors keep that light (#705, play_editor_indoor.rs `LitAs`).
pub(super) fn break_scenery(mut commands: Commands, time: Res<Time>, mut scenery: ResMut<Scenery>, player: Res<Player>, game: Res<GameData>,
                            mut spawns: ResMut<super::effects::EffectSpawns>, switched: Option<Res<super::editor_indoor::Indoor>>) {
    let dt = frame_dt(&time);
    let s = &mut *scenery;
    let log = std::env::var("BF_SCENERY_LOG").is_ok();
    let now = player.sim_time;
    for i in 0..s.list.len() {
        let at_once = s.list[i].at_once;
        let State::Breaking { countdown, queue } = &mut s.list[i].state else { continue };
        *countdown -= dt;
        let left = *countdown;
        let (due, done): (Vec<Debris>, bool) = if at_once {
            // every entry due spawns in the one call, in the list's order, and the countdown
            // out, the object goes in that call too (FUN_0015af20, `Breakable::at_once`)
            let (due, rest) = std::mem::take(queue).into_iter().partition(|d| d.delay >= left);
            *queue = rest;
            (due, left <= 0.0 && queue.is_empty())
        } else {
            // the scenery's: the first entry due spawns (one a frame); none due and the
            // countdown run out, the object goes
            let due: Vec<Debris> = queue.iter().position(|d| d.delay >= left).map(|k| queue.remove(k)).into_iter().collect();
            let done = due.is_empty() && left <= 0.0;
            (due, done)
        };
        let (place, centre, push, explosive, name) = (s.list[i].place, s.list[i].centre, s.list[i].push, s.list[i].explosive, s.list[i].name);
        let (killer, killer_slot) = (s.list[i].killer, s.list[i].killer_slot);
        // (a placed one's light, the map editor's switch's: its debris and remains keep it)
        let lit = s.list[i].entity.and_then(|e| switched.as_ref().and_then(|w| w.light_of(e))).map(super::editor_indoor::LitAs);
        for d in due {
            let kind = game.0.object_types.get(&d.kind).map_or(-1, |k| k.object_type);
            if log {
                println!("t {now:.2}: breakable {i} (h_{name:08x}) spawns h_{:08x} (object-type {kind})", d.kind);
            }
            match kind {
                // (its ALE effects and light effect at the object's centre in the object's turn, its
                // sounds, and its damage areas and shakes measured from the centre, a kill's shove
                // from the object's origin, the object itself not hurt by them: all of an effect
                // spawn's, play_effects.rs)
                // (by the checked rules: its debris list's chain before the effect, play_effects.rs
                // `Rules::Checked`)
                // (the effect is its killer's: FUN_0015ac90 hands each entry to FUN_00156300 with the
                // object's +0xdc and +0xe4, 0x15acf2-0x15acff, which makes them an effect object's
                // owner, +0xcc and +0xd4, with no character test; its areas' records carry it, so a
                // chain keeps its first attacker, #492, and his slot, #214)
                // (a chopper destroyed with its pilot in it leaves him alone, #562: play_chopper.rs `spared`, Reloaded's own, as a wrecked
                // hummer's blast spares its driver, #649)
                OBJECT_EFFECT => spawns.0.push(super::effects::EffectSpawn {
                    origin: place.translation, rotation: place.rotation, source: Some(i), owner: killer, slot: killer_slot,
                    spares: super::chopper::spared(name), ..super::effects::EffectSpawn::new(d.kind, centre).checked()
                }),
                OBJECT_COMPOUND => {
                    let Some(model) = s.models.get(&d.kind) else { continue };
                    let range = explosive_range(&game.0, s.list[i].kind).unwrap_or(1.0);
                    for (k, part) in model.iter().enumerate() {
                        let at = place * Transform::from_translation(part.offset).with_rotation(part.rotation);
                        let middle = at.transform_point(part.middle);
                        let r = |n: u32| {
                            let x = ((i * 31 + k * 7 + n as usize) as f32 * 12.9898).sin() * 43758.547;
                            x - x.floor()
                        };
                        let jitter = |n: u32| 1.0 + DEBRIS_JITTER * (2.0 * r(n) - 1.0);
                        // out from where it was hit (an explosive one: from between that and
                        // its centre, FUN_00157260), along the hit, and up; an explosive one's
                        // thrown out from its centre instead, low (the barrel's) or up (the
                        // rack's missiles, above it), by (1.2 - d / range)^2
                        let from = if explosive { (centre + push.at) * 0.5 } else { push.at };
                        let out = Vec3::new(middle.x - from.x, 0.0, middle.z - from.z).normalize_or(Vec3::new(r(1) - 0.5, 0.0, r(2) - 0.5).normalize_or(Vec3::X));
                        let along = Vec3::new(push.dir.x, 0.0, push.dir.z);
                        let velocity = if explosive {
                            let d = middle.distance(centre);
                            let k = (1.2 - d / range).max(0.0);
                            let blast = (middle - centre).normalize_or(out);
                            out * DEBRIS_OUT * jitter(3) + blast * DEBRIS_BLAST * k * k * jitter(4) + Vec3::Y * DEBRIS_BLAST_UP * jitter(5)
                        } else {
                            out * DEBRIS_OUT * jitter(3) + along * DEBRIS_ALONG * jitter(4) + Vec3::Y * DEBRIS_UP * jitter(5)
                        };
                        let spin = Vec3::new(r(6) - 0.5, r(7) - 0.5, r(8) - 0.5) * 2.0 * DEBRIS_SPIN;
                        let e = commands.spawn((at, Visibility::default(), Name::new(format!("debris h_{:08x}", d.kind)),
                                                super::pickups::Thrown { velocity, spin }, DebrisPiece { left: DEBRIS_LIFE, scale: at.scale })).id();
                        if let Some(l) = lit {
                            commands.entity(e).insert(l);
                        }
                        for (mesh, mat) in &part.meshes {
                            commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), Transform::default(), ChildOf(e)));
                        }
                    }
                }
                OBJECT_GAME => {
                    // left behind where it stood (its collision is the arena's already)
                    let Some(model) = s.models.get(&d.kind) else { continue };
                    let e = commands.spawn((place, Visibility::default(), Name::new(format!("remains h_{:08x}", d.kind)))).id();
                    if let Some(l) = lit {
                        commands.entity(e).insert(l);
                    }
                    for part in model {
                        for (mesh, mat) in &part.meshes {
                            commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), NotShadowCaster,
                                            Transform::from_translation(part.offset).with_rotation(part.rotation), ChildOf(e)));
                        }
                    }
                }
                _ => {}
            }
        }
        if done {
            if let Some(e) = s.list[i].entity.take() {
                commands.entity(e).despawn();
            }
            // (taken out of the world, FUN_0015ae30 -> FUN_000db3e0: what hangs on it goes, #308)
            if let Some(a) = world::arena() {
                a.set_gone(i);
            }
            s.list[i].state = State::Gone;
            if log {
                println!("t {now:.2}: breakable {i} (h_{name:08x}) gone");
            }
        }
    }
}

/// The range of the first damage area among `kind`'s debris effects.
fn explosive_range(game: &Game, kind: u32) -> Option<f32> {
    game.breakable(kind)?.debris.iter().filter_map(|d| game.effect_type_defs.get(&d.kind)).flat_map(|e| e.damage.iter()).map(|d| d.range).next()
}

/// Sentries that are down (play_sentry.rs' mines) inside a grenade blast landing this frame, or
/// inside a damage area at work, go off (their fuse set to 0: the next frame's `fly_grenades`
/// sets them off) if their own combat-target takes that damage-type (the Sentry h_e5f1f063: 1
/// hp, Type 3 / 4 x0, 9 / 2 x0.25, 7 x5, 10 x10; so not in the barrel's Type 3 cloud). The
/// demo's: one blast setting off another, as it sets off barrels; the game's handling of a
/// Sentry in a blast isn't traced (no take shows one).
pub(super) fn set_off_mines(mut scenery: ResMut<Scenery>, player: Res<Player>, game: Res<GameData>, kits: Option<Res<super::grenade::GrenadeKits>>,
                            mut mines: Query<(Entity, &mut super::grenade::Grenade, &Transform), With<super::sentry::Mine>>) {
    let reach = std::mem::take(&mut scenery.reach);
    let Some(kits) = kits else { return };
    for (e, mut g, tr) in &mut mines {
        let takes = |kind: i64| kits.0.get(g.kind).and_then(|k| game.0.object_types.get(&k.def.name)).map_or(1.0, |t| t.factor(kind)) > 0.0;
        if g.fuse > 0.0 && reach.iter().any(|(at, r, kind)| tr.translation.distance(*at) < *r && takes(*kind)) {
            g.fuse = 0.0;
            g.set_off = true;
            if std::env::var("BF_SCENERY_LOG").is_ok() {
                println!("t {:.2}: a blast sets off the Sentry {e}", player.sim_time);
            }
        }
    }
}

/// Loose pieces of broken objects shrink away and go at the end of their DEBRIS_LIFE.
fn debris_life(mut commands: Commands, time: Res<Time>, mut pieces: Query<(Entity, &mut DebrisPiece, &mut Transform)>) {
    let dt = frame_dt(&time);
    for (e, mut p, mut tr) in &mut pieces {
        p.left -= dt;
        if p.left <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        if p.left < DEBRIS_SHRINK {
            tr.scale = p.scale * (p.left / DEBRIS_SHRINK);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// BF_SCENERY_HP's value (#443): the hit points alone are for every object; names after them
    /// (a name, hashed, or h_xxxxxxxx) are for those only; a name that isn't one is left out and
    /// never widens the hook to every object; hit points that aren't a number are no hook.
    #[test]
    fn the_hit_point_hook_reads_its_names_and_never_widens_on_a_bad_one() {
        let hook = parse_hp_hook("100000").expect("a number is a hook");
        assert_eq!((hook.hp, hook.only), (100000.0, None));
        let hook = parse_hp_hook(" 5 , fo_barrel_burnt_0, h_e5cd9b29 ,").expect("named objects");
        assert_eq!((hook.hp, hook.only), (5.0, Some(vec![bf_viewer::bf::hash::h("fo_barrel_burnt_0"), 0xe5cd9b29])));
        let hook = parse_hp_hook("5,h_zz,h_eccaabbf").expect("one bad name");
        assert_eq!(hook.only, Some(vec![0xeccaabbf]), "the bad one is left out, the good one stays");
        let hook = parse_hp_hook("5,h_zz").expect("only a bad name");
        assert_eq!(hook.only, Some(vec![]), "objects were named and none is valid: no object, not every one");
        assert!(parse_hp_hook("lots").is_none() && parse_hp_hook("").is_none(), "no number, no hook");
    }

    /// A damage area at work (play_effects.rs, #373) reaches the intact breakable objects within
    /// its range by its falloff, but not the one it came from nor the ones out of range or
    /// already broken, and notes its reach for the Sentries: the rack's explosion sets off the
    /// barrels around it, not itself.
    #[test]
    fn a_damage_area_reaches_the_objects_in_range_but_its_source() {
        let at = |x: f32, state| Breakable { name: 0, kind: 0, place: Transform::from_xyz(x, 0.0, 0.0), centre: Vec3::new(x, 0.0, 0.0), entity: None, hp: 100.0,
                                             state, breaks: true, push: Push { at: Vec3::ZERO, dir: Vec3::ZERO }, explosive: false, bounds: None, wall: None,
                                             at_once: false, killer: None, killer_slot: false };
        let mut s = Scenery {
            list: vec![at(1.0, State::Intact), at(3.5, State::Intact), at(9.0, State::Intact), at(0.5, State::Intact), at(2.0, State::Gone)],
            ..default()
        };
        // the Molotov's cloud as the data has it: 78 FLAME a second, 7 m, falloff 1; the frame's
        // share 10
        let area = AreaDamage { amount: 78.0, damage_type: 5, push: 1.0, delay: 0.0, duration: 1.0, range: 7.0, falloff: 1 };
        let mut hits = AreaHits::default();
        s.area_at_work(&area, Vec3::ZERO, 10.0, Some(3), None, false, &mut hits);
        let got: Vec<(usize, f32, i64)> = hits.0.iter().map(|h| (h.0, h.1, h.2)).collect();
        assert_eq!(got.len(), 2, "{got:?}");
        assert_eq!((got[0].0, got[0].2), (0, 5));
        assert!((got[0].1 - 10.0 * (1.0 - 1.0 / 7.0)).abs() < 1e-4);
        assert_eq!(got[1].0, 1);
        assert!((got[1].1 - 5.0).abs() < 1e-4);
        assert_eq!(s.reach, vec![(Vec3::ZERO, 7.0, 5)]);
        assert!(hits.0.iter().all(|h| h.4.is_none()), "an area with no owner deals as nobody");
    }

    /// #492: an area's hits on the objects carry the effect's owner (FUN_0021ade0 puts effect+0xcc
    /// in each record's +0x14) and his slot (+0xd4 into +0x1c, #214), so a barrel that the player's
    /// shot broke sets off the next one as the player; and a dead object answers with the killer it
    /// kept (FUN_00156e50's object+0xdc), a living one with none.
    #[test]
    fn an_areas_hits_are_its_owners_and_a_dead_object_keeps_its_killer() {
        let at = |x: f32, killer: Option<Who>| Breakable { name: 0, kind: 0, place: Transform::from_xyz(x, 0.0, 0.0), centre: Vec3::new(x, 0.0, 0.0),
                                                           entity: None, hp: 1.0, state: State::Intact, breaks: true, push: Push { at: Vec3::ZERO, dir: Vec3::ZERO },
                                                           explosive: true, bounds: None, wall: None, at_once: false, killer, killer_slot: killer.is_some() };
        let mut s = Scenery { list: vec![at(0.0, Some(Who::Squad(3))), at(4.4, None)], ..default() };
        s.list[0].state = State::Breaking { countdown: 0.2, queue: vec![] };
        // the rack's explosion: 200 EXPLOSION a second for 0.5 s within 7 m, falloff 3 (in full)
        let area = AreaDamage { amount: 200.0, damage_type: 10, push: 2.0, delay: 0.0, duration: 0.5, range: 7.0, falloff: 3 };
        let mut hits = AreaHits::default();
        s.area_at_work(&area, Vec3::ZERO, 200.0 / 30.0, Some(0), s.killer(0), s.killer_slot(0), &mut hits);
        assert_eq!(hits.0.iter().map(|h| (h.0, h.4, h.5)).collect::<Vec<_>>(), vec![(1, Some(Who::Squad(3)), true)]);
        assert_eq!((s.killer(0), s.killer(1), s.killer(9)), (Some(Who::Squad(3)), None, None));
        assert_eq!((s.killer_slot(0), s.killer_slot(1), s.killer_slot(9)), (true, false, false));
    }

    /// #492: `damage` keeps the killing hit's attacker as the object dies (FUN_00156e50 on CBT_DEAD,
    /// 0x157005-0x157041: object+0xdc), and its player slot (+0xe0, #214), and a later hit on the dead
    /// object, by another or by nobody, doesn't take their place: a hit that leaves it standing names
    /// no killer, and once it is dead, breaking or on the dead-object queue it is no longer
    /// `State::Intact`, so it takes no damage. The three ways an object dies: with a debris list
    /// (breaking), without (it stays), and a turret's (queued, `at_once`).
    #[test]
    fn a_dead_object_keeps_the_hit_that_killed_it() {
        let game = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        let push = Push { at: Vec3::ZERO, dir: Vec3::X };
        let object = |breaks, at_once| Breakable { name: 0, kind: 0, place: Transform::IDENTITY, centre: Vec3::ZERO, entity: None, hp: 10.0,
                                                   state: State::Intact, breaks, push, explosive: false, bounds: None, wall: None, at_once, killer: None, killer_slot: false };
        let mut s = Scenery { list: vec![object(true, false), object(false, false), object(true, true)], ..default() };
        for i in 0..3 {
            // (no type for kind 0: the factor is 1 for every damage type)
            damage(&mut s, &game, i, 4.0, 1, true, push, Some(Who::Squad(1)), true, 0.0);
            assert_eq!((s.killer(i), s.killer_slot(i)), (None, false), "breakable {i} still stands");
            damage(&mut s, &game, i, 8.0, 1, true, push, Some(Who::Squad(3)), true, 0.1);
            assert_eq!((s.killer(i), s.killer_slot(i)), (Some(Who::Squad(3)), true), "breakable {i}'s killing hit");
            let hp = s.list[i].hp;
            damage(&mut s, &game, i, 50.0, 1, true, push, Some(Who::Squad(0)), false, 0.2);
            damage(&mut s, &game, i, 50.0, 1, true, push, None, false, 0.3);
            assert_eq!((s.killer(i), s.killer_slot(i)), (Some(Who::Squad(3)), true), "breakable {i} hit when dead");
            assert_eq!(s.list[i].hp, hp, "breakable {i} takes nothing when dead");
        }
        assert!(matches!(s.list[0].state, State::Breaking { .. }));
        assert!(matches!(s.list[1].state, State::Dead));
        assert!(matches!(s.list[2].state, State::Queued { .. }));
        assert_eq!(s.dead, vec![2]);
    }

    /// A breakable keeps its model for the decals laid on it (play_fx.rs `tie_decals`) until it's
    /// gone: whole, dead without a debris list, and breaking, as the shot that breaks it lays its
    /// hole after the break (#301). Gone, it has none, and a hole laid on it then goes at once.
    #[test]
    fn a_breaking_object_holds_its_decals_until_it_goes() {
        let model = Entity::from_raw(7);
        let breakable = |state, entity| Breakable { name: 0, kind: 0, place: Transform::IDENTITY, centre: Vec3::ZERO, entity, hp: 0.0, state,
                                                    breaks: true, push: Push { at: Vec3::ZERO, dir: Vec3::ZERO }, explosive: false, bounds: None, wall: None,
                                                    at_once: false, killer: None, killer_slot: false };
        let s = Scenery {
            list: vec![breakable(State::Intact, Some(model)), breakable(State::Dead, Some(model)),
                       breakable(State::Breaking { countdown: 0.1, queue: vec![] }, Some(model)),
                       // (its break over, `break_scenery` took its model; one a destroyer-trigger
                       // removed as the level started keeps its hidden model)
                       breakable(State::Gone, None), breakable(State::Gone, Some(model))],
            ..default()
        };
        for b in 0..3 {
            assert_eq!(s.model(b), Some(model), "breakable {b}");
            assert!(!s.gone(b), "breakable {b}");
        }
        for b in 3..5 {
            assert_eq!(s.model(b), None, "breakable {b}");
            assert!(s.gone(b), "breakable {b}");
        }
        assert_eq!(s.model(9), None);
        assert!(!s.gone(9));
    }

    /// FUN_000d9a20 lets max(1, n / 4) of the n dead objects on its queue go a frame, oldest
    /// first, and only those start breaking (#475's turrets): one dead alone goes the next frame;
    /// of five, one a frame (5 / 4 and less round down to 1), in the order they died.
    #[test]
    fn the_dead_object_queue_lets_a_quarter_go_a_frame() {
        let queued = || Breakable { name: 0, kind: 0, place: Transform::IDENTITY, centre: Vec3::ZERO, entity: None, hp: 0.0,
                                    state: State::Queued { countdown: 0.0, queue: vec![] }, breaks: true, push: Push { at: Vec3::ZERO, dir: Vec3::ZERO },
                                    explosive: true, bounds: None, wall: None, at_once: true, killer: None, killer_slot: false };
        let mut s = Scenery { list: (0..5).map(|_| queued()).collect(), dead: vec![3, 0, 1, 2, 4], ..default() };
        let breaking = |s: &Scenery| s.list.iter().enumerate().filter(|(_, b)| matches!(b.state, State::Breaking { .. })).map(|(i, _)| i).collect::<Vec<_>>();
        release_dead(&mut s, false, 0.0);
        assert_eq!(breaking(&s), vec![3]);
        release_dead(&mut s, false, 0.0);
        assert_eq!(breaking(&s), vec![0, 3]);
        release_dead(&mut s, false, 0.0);
        release_dead(&mut s, false, 0.0);
        release_dead(&mut s, false, 0.0);
        assert_eq!(breaking(&s), vec![0, 1, 2, 3, 4]);
        assert!(s.dead.is_empty());
    }
}
