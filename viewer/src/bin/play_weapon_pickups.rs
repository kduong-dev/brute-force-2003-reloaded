//! Weapon pickups (#17): the guns that lie in the world, the use prompt that offers one, the swap
//! that takes it, and the ammo a squad member takes from one by walking over it. Written from
//! default.xbe's code (the addresses are in the comments and in viewer/docs/code-map/README.md; the
//! reading is todo/17-weapon-pickups/leads.md's) and checked against the takes: todo/28-tutorial
//! take11 (the tutorial's L-Shot-50), todo/61-l-shot-50 take04 (Tex: the refusal, then the swap),
//! todo/52-confed-lzr-50 take04 (Brutus: the switch, then the swap) and todo/DNA + Weapon
//! Pickups.mp4 (refusals and the walk-over's lines).
//!
//!  - **A lying gun** (`LyingGun`) is a level's weapon-object placement (object type 20 WEAPON,
//!    reticule-action 2 RACT_PICKUP) that isn't a spawn-trigger's template, in its placement's
//!    pose; a spawn-trigger's copy of one (every multiplayer map's guns: play_pickup_spawns.rs,
//!    #278); or a gun a character let go of: the one a swap drops, and a dead character's (the
//!    ragdoll's start FUN_00127290 drops both slots' guns, FUN_0014dfd0; and release_weapon's
//!    dead path, FUN_00117660 at 0x118a64: play.rs `update_weapons`; not a creature's own attack,
//!    below), which fall and tumble as the loose pickups do (play_pickups.rs `Thrown`). Taken,
//!    it's gone: nothing puts a placed campaign weapon back (leads §4.6), and a copy's trigger
//!    makes the next.
//!  - **The vanish timers** (`Vanish`, the gun's +0x1a8; FUN_00157c40 counts it, at 0 the gun is
//!    taken out of the world): outside a mission 20 s on a gun a swap or a death drops and 10 s
//!    on one a walk-over takes rounds from; in a mission 300 s on a dead squad member's only
//!    (`vanish`, `death_vanish`). A pickup under way on a gun holds its timer: **Reloaded's own**
//!    (#946), so one that ends without the grab counts on. The game stops it at the use's start
//!    (FUN_00121670 at 0x121827) and nothing sets it again, so there an abandoned gun lies for good.
//!  - **A creature's own attack** (class 7 WTYPE_NATURAL: the Seers' and the Shadoon's Psionic
//!    Blast, the hounds' Breath Attack; ammo-count -1, the 7 mm dummy model h_ff18f12d) goes with
//!    the character who dies (#956, **Reloaded's own rule**, the product owner's choice,
//!    `goes_with_the_dead`): no lying gun, prompt, ring, walk-over or vanish timer, and a creature
//!    made again has it again with its new body. The game drops it as any gun: the dead's slot
//!    guns go whatever they are (FUN_0014dfd0), the object update hands every unheld weapon to the
//!    use candidates (FUN_00157c40 -> FUN_000ba1c0: reticule-action set, +0x71 bit 0x10 from the
//!    weapon's constructor 0x22b757 and bit 0x20 out of a holder), and neither the candidate loop
//!    (FUN_000bd180) nor the tracker (FUN_000bf1e0, FUN_000bf2f0) looks at a class, a model or the
//!    rounds; the squad's holders refuse class 7 (FUN_000a9910), so the game shows the refusal and
//!    the red ring over next to nothing. The three m04_a places on the ground as pickups (Psionic
//!    Blast x2, Breath Attack at (-207, 44.5, 76.8): a placement whose h_1cb7d5f2 is false becomes
//!    a pickup whatever its class, 0x14a0f7 -> FUN_0014a170) still lie there.
//!  - **The target** (the HUD's use tracker FUN_000bf2f0 and its caller 0xbf110): of the lying
//!    guns at most HEIGHT above or below the controlled character's position (its node, the hips)
//!    and REACH across (last frame's at KEEP of its distance), in the front half of its aim
//!    (a pickup needs no more: other targets the dot's 0.5) and in its line of sight, the one most
//!    in front (the dot of the aim's heading with the way to it: the tracker keeps the lowest
//!    1 - dot). Not while scoped, in a cutscene or dead, nor a gun another character is picking up
//!    (`another_takes`, #930). A gate panel's or console's prompt (play_usables.rs, the same
//!    tracker's reach and hold) stays unless a gun is more in front.
//!  - **The prompt** (play_hints.rs `draw_prompt`, FUN_000aa600's weapon case): the character can
//!    take it when one of its two slots' holders takes the gun's class (FUN_000aad20 ->
//!    FUN_000a9910 -> the holders' 0x14baa0: `CharacterType::slot_classes`, the squad's
//!    `limit-weapon`): "Hold [X] to swap %s." (or "... (%d shots)" for a gun with no magazine prop
//!    and no ammo-regen: the iKhan-GPL), with the blue ring; if not, "%s cannot pick up %s." with
//!    the red ring (0xa9bf0's colours). An unarmed character is refused too, Reloaded's own
//!    (`can_take`, #930). While the use runs, no prompt, and the ring stays on the gun in its
//!    lighter blue (take11 300.6-301.1 s).
//!  - **The ring** (`ring`; the ring widget 0x3a02e8, its update 0xa9bf0 and the reticle
//!    controller's 0xa9510): it zooms in on a target from about 2.4 times its size, fading in
//!    (`Ring::open`, `RING_IN`), and out again when there's none (`RING_OUT`); a new target takes it
//!    at once if it was shown, and at half open at least if not (take11 291.8-292.4 s). It sits on
//!    the point the tracker keeps for its target (its +0x1c, FUN_000bf2f0's last argument):
//!    FUN_0015a480's, the target's hardpoint h_10f81d34 if its model has one (a gate panel's
//!    button), else its position. No weapon model has one (none of the 59 weapon types' meshes or
//!    their parts, over every level), so it's the gun's position; the reach and the line of sight
//!    are measured from FUN_0015a500's, h_ee389721 or the position, the same for a gun.
//!  - **The hold**: X (E; `BF_TEST_SWAP`, `BF_TEST_USE`) held HOLD on a target that can be taken
//!    starts the use (the player controller 0x1332a0 -> FUN_000a9710 -> FUN_0014a410 ->
//!    FUN_00121670); once per press. On one that can't, the press only grumbles: the chatter line
//!    f2ce8278, one time in ten (FUN_000a9910 with its argument 1).
//!  - **The use** (`GunUse`, `step`; FUN_00121670 and FUN_00120290): the slot the gun goes to by
//!    the type's pickup mode (`slot_for`, FUN_00121ac0), or, Reloaded's own, the slot in hand for a
//!    character with one gun (`pickup_slot`, #930); that slot is switched into the hand first
//!    if it isn't there (the normal switch clip, re-asked every frame: #52 take04's both panels);
//!    then, with no other overlay playing and the character free, the type's drop-and-pickup
//!    overlay (`pickup_motion`, FUN_00121920; the motion set's `<overlay>` of that motion type,
//!    at its `speed`), laid over the whole body, its root bone too, with the character held where
//!    it stands while it plays (its h_f6a410e6, `GunUse::holds_still`; play.rs `apply_overlay`
//!    and `step_player`, #293). An undefined one, or a use that can't start, gives up after
//!    USE_TIMEOUT.
//!  - **The clip's events** (FUN_00117660; `swap`): at release_weapon the gun in hand's rounds go
//!    into the squad's reserve of its ammo type as far as the stack takes them, and the gun drops
//!    as a lying gun with the rest; at grab_weapon PICKUP_OBJECT goes from the lying gun to the
//!    level's triggers (the tutorial's sniper hint, router h_fa7e22af), a new gun of its type takes
//!    the slot and the hand with the lying gun's rounds, loaded at once from the reserve
//!    (FUN_0022daf0 with 0), the HUD shows its name over its count (play_ammo.rs `HeldName`), and
//!    the lying gun is gone. The weapon panel is empty from the release to the grab, and the
//!    crosshair hidden (take11 300.8-301.1 s).
//!  - **Walking over a lying gun** (`walk_over`, FUN_0011c540 -> FUN_0011c170, every squad member
//!    alive, AI ones too): within WALK_DOWN below and WALK_UP above its position and under
//!    sqrt(WALK_ACROSS_SQ) across, a gun with rounds whose ammo type some squad member's gun uses
//!    gives them to the reserve (the rest kept), with the ammo item's pickup sound, PICKUP_OBJECT
//!    from it and the line "<n>x <ammo>"; with the stack full nothing goes and the line reads
//!    "<ammo> (full)" in red (the DNA video's "Bio Ammo (full)", then "2x Sonic Ammo"). The guns
//!    that count are what the members' slots hold (FUN_00122ed0 through FUN_0014dc50, the hand
//!    holder for the slot in hand): not a slot a release has emptied until its grab. It runs
//!    before the clips' events (`swap`), so it sees the frame's lying guns before a grab takes
//!    one; and a gun a pickup has grabbed is gone for it (FUN_000db3e0 at the grab), the frame it
//!    goes too.
//!  - The AI never swaps guns (no goal of the game's does: leads §9).
//!
//! Test hooks: BF_TEST_GUN=<weapon>[,<ahead m>[,<right m>[,<rounds>]]][;...] lays those guns on
//! the ground round the controlled character's start (3.5 m ahead by default, as the takes' carrier
//! was put, with a full clip), as a dead carrier's guns would lie; BF_TEST_SWAP=<s>[,<s>...] holds
//! X from each of those times for SWAP_HOLD s; BF_WEAPON_LOG=1 prints the lying guns, the target
//! changes, each use, its events, the walk-overs and the vanish timers.

use super::*;
use bevy::ecs::schedule::{ExecutorKind, ScheduleLabel};
use bf_viewer::bf::hash::h;
use bf_viewer::level_scene::Placed;

/// The use tracker's reach (FUN_000bf2f0; the tracker at the HUD's +0x30, built at 0xbcb90, sets
/// +0x50 = 1.7 and +0x54 = 2.5 at 0xbcbbb): a target at most HEIGHT m above or below the
/// character's position and REACH m away across. The target it already has is measured at KEEP of
/// its distance across ([0x3a5154] 0.7), so it's kept out to 2.5 / 0.7 = 3.6 m.
pub(super) const HEIGHT: f32 = 1.7;
pub(super) const REACH: f32 = 2.5;
pub(super) const KEEP: f32 = 0.7;
/// X held this long (s) on a target uses it: the player controller's hold time, +0x50 =
/// 0x3e99999a, set once by its constructor (0x132f0c); take11: X down at 300.08 s, the prompt gone
/// by 300.6 through xemu's picture lag.
pub(super) const HOLD: f32 = 0.3;
/// A use gives up when its clip hasn't started this long (s) after it began (FUN_00120290's
/// +0x620, 5.0 at the use's start).
const USE_TIMEOUT: f32 = 5.0;
/// The ring's zoom (`Ring::open`, the ring widget's +0x8c, eased to its +0x88: 1 with a target, 0
/// without, 0xa9569 / 0xa95f8): up at +0x90 (2.0) x 0.6 ([0x3a5038]) a second, down at 2.0 (its
/// update 0xa9bf0); a new target with the ring under half open sets it to a half ([0x3a4f74],
/// 0xa958e), so a ring that was out zooms in from 2.4 times its size over 0.42 s.
const RING_IN: f32 = 1.2;
const RING_OUT: f32 = 2.0;
const RING_NEW: f32 = 0.5;
/// The walk-over's reach (FUN_0011c170): the gun at most WALK_DOWN below the character's position
/// and WALK_UP above it ([-1.8, 1.0]), and dx^2 + dz^2 under WALK_ACROSS_SQ (1.8, about 1.34 m).
/// (FUN_0011c540 gathers the candidates within 2.0 m of the world grid first.) The power-ups'
/// walk-over is the same function's item path (play_powerups.rs `in_reach`).
pub(super) const WALK_DOWN: f32 = 1.8;
pub(super) const WALK_UP: f32 = 1.0;
pub(super) const WALK_ACROSS_SQ: f32 = 1.8;
/// The pickup clips' events, named by hashing (leads §4.3): release_weapon (the gun in hand let
/// go) and grab_weapon (the new one taken). Clip times where a clip lacks one: the demo's.
const EV_RELEASE_WEAPON: u32 = 0xE85F_3539;
const EV_GRAB_WEAPON: u32 = 0x1303_B7C4;
/// The refusal's grumble: the chatter line f2ce8278 (FUN_000a9910 with its argument 1, the X
/// press, -> FUN_00140a60), through the chatter gate (play_chatter.rs): every squad chatter file's
/// block has `probability` 100 and `replay-delay` 10 s (the 10 was read as a 10% chance before
/// #155), priority 1 and a 0.5 s wait. Asked at the hold's end here; todo/36-squad-voice
/// leads.md §2.3 places FUN_000a9910's call at the X press (#36's use lines settle it).
pub(super) const REFUSE_CHATTER: u32 = 0xF2CE_8278;
/// WTYPE_NONE: a `limit-weapon` class that takes nothing, and the class FUN_00121920 gives an
/// empty hand.
const WTYPE_NONE: i64 = 8;
/// WTYPE_NATURAL: the class of a creature's own attack (Psionic Blast, Breath Attack; the WTYPE_
/// name table at 0x3bf714, records of 12 bytes: 0 pistol, 1 rifle, 2 cannon ... 7 natural, 8 none).
pub(super) const WTYPE_NATURAL: i64 = 7;
/// IFSET_AMMO_BOX (the IFSET_ name table 0x3be3cc): an ammo item's function-type; its
/// h_e5f51266 is the ammo-type it holds (play_ammo.rs).
const AMMO_ITEM: i64 = 14;
/// BF_TEST_GUN's default place: 3.5 m ahead (the xemu playbook's carrier, placed so and killed),
/// let go from 0.5 m up, a little turned (the demo's).
const TEST_AHEAD: f32 = 3.5;
const TEST_DROP: f32 = 0.5;
/// BF_TEST_SWAP holds X this long (s) from each time: past HOLD, short of a second use.
const SWAP_HOLD: f32 = 0.5;
/// A dropped gun's spin as it leaves the hand (rad/s): the demo's, the drop's physics isn't traced
/// (FUN_0014a1d0 -> FUN_00210630; leads §4.6).
const DROP_SPIN: f32 = 2.0;
/// The vanish time (s, `Vanish`) outside a mission of a gun a swap lets go (release_weapon,
/// 0x41a00000 stored at 0x1189e5) or a dead character drops (FUN_0014dfd0, 0x14e062 / 0x14e0d0),
/// each only when the gun's timer isn't running.
const VANISH_DROPPED: f32 = 20.0;
/// The vanish time (s) in a mission of a gun a dead member of a player's squad drops
/// (FUN_0014dfd0, 0x43960000 at 0x14e072 / 0x14e0e4); anyone else's gets none there.
const VANISH_SQUAD_DEAD: f32 = 300.0;
/// The vanish time (s) outside a mission of a lying gun a walk-over takes rounds from
/// (FUN_0011c170, 0x41200000 at 0x11c3fd, whether it's running or not).
const VANISH_WALKED: f32 = 10.0;

/// A lying gun's vanish timer, the weapon's +0x1a8 (s): while it isn't 0 the object's update
/// counts it down by dt (FUN_00157c40 at 0x157d66-0x157da1, plain dt for an object of type 20
/// WEAPON), and once it's 0 or less the update returns 0 and the world takes the gun out
/// (FUN_000d9840 collects the objects whose update said so and hands each to FUN_000db3e0).
/// Started outside a mission (the session's level kind isn't 0x17506391: the multiplayer maps)
/// on a gun a swap lets go or a dead character drops (VANISH_DROPPED) and on one a walk-over
/// takes rounds from (VANISH_WALKED), in a mission on a dead squad member's (VANISH_SQUAD_DEAD).
/// A pickup under way on the gun holds it (`vanish`, Reloaded's own, #946: the game's use start
/// zeroes it, FUN_00121670 at 0x121827, and no give-up path sets it again). A gun without one
/// stays: a level's, a spawn-trigger's copy, the campaign's dropped guns (as every take has them).
#[derive(Component, Clone, Copy, Debug)]
pub struct Vanish(pub f32);

/// The vanish timer (s) FUN_0014dfd0 starts on a gun a dead character drops: outside a
/// `mission` VANISH_DROPPED; in one VANISH_SQUAD_DEAD for a member of a player's squad (`squad`:
/// char+0x59c's squad, FUN_0005c0a0), else none.
pub fn death_vanish(mission: bool, squad: bool) -> Option<f32> {
    match (mission, squad) {
        (false, _) => Some(VANISH_DROPPED),
        (true, true) => Some(VANISH_SQUAD_DEAD),
        (true, false) => None,
    }
}

/// Whether a gun of weapon `class` goes with the character who dies rather than lying on the
/// ground (#956): a creature's own attack (`WTYPE_NATURAL`). **Reloaded's own rule**, the product
/// owner's choice: the game drops whatever the dead's slots hold (FUN_0014dfd0), this too, and
/// offers it over next to nothing. play.rs `update_weapons` asks it of each gun as a character
/// dies; a placed one (m04_a's three) isn't asked.
pub(super) fn goes_with_the_dead(class: i64) -> bool {
    class == WTYPE_NATURAL
}

/// A lying gun the walk-over leaves alone (`walk_over`): the test map's rack, whose guns keep
/// their full clips for the swap (play_testmap.rs). Not the game's: a test convenience.
#[derive(Component)]
pub struct KeepClip;

/// A gun lying in the world (see the module notes): the game's weapon object out of any holder
/// (its +0x1b0 clear, reticule-action +0x79 = 2: FUN_0014a170). Its entity is a root (a placed
/// object, or a gun taken off a character), so its `Transform` is where it is in the world.
#[derive(Component, Clone, Copy, Debug)]
pub struct LyingGun {
    /// its weapon type (a `Game::weapons` key)
    pub kind: u32,
    /// its rounds (the weapon's +0x1f8): a placed one's its type's ammo-count (take11's "6 / 0";
    /// the shot list's F would settle whether the game leaves it unset, -1, which the grab reads
    /// the same), a dropped one's what it had
    pub clip: i64,
    /// its placement's name, the object the level's triggers know (taking it posts PICKUP_OBJECT
    /// from it); 0 for a dropped one
    pub name: u32,
}

/// A weapon pickup under way (`Player::gun_use`): the game's use of a lying gun (char+0x640 the
/// gun, char+0x1ec its state 4-6, char+0x7e0 the slot it goes to; FUN_00121670 starts it,
/// FUN_00120290 runs it, the clip's events finish it).
pub struct GunUse {
    /// the lying gun
    pub target: Entity,
    /// the slot it goes to (0 the first: char+0x7e0 less one)
    pub slot: usize,
    /// its weapon type's class (WTYPE: 0 pistol, 1 rifle, 2 cannon)
    class: i64,
    /// seconds left for the clip to start (`USE_TIMEOUT`)
    timeout: f32,
    /// the drop-and-pickup clip, once it's started
    clip: Option<PickupClip>,
    /// time into the clip (the clip's own seconds: the frame's time x its rate)
    pub time: f32,
    /// release_weapon and grab_weapon have come (`step`), and `swap` has yet to act on them
    pub released: bool,
    pub grabbed: bool,
    release_due: bool,
    grab_due: bool,
}

impl GunUse {
    /// A use just begun on no real gun (a test's: play_skills.rs's #647 tests).
    #[cfg(test)]
    pub(super) fn begun() -> GunUse {
        GunUse { target: Entity::PLACEHOLDER, slot: 0, class: 1, timeout: USE_TIMEOUT, clip: None, time: 0.0, released: false, grabbed: false,
                 release_due: false, grab_due: false }
    }

    /// The use is the character's still (char+0x640 set): from its start to the grab, which ends
    /// it (FUN_000c4f10), though the clip plays on.
    pub fn using(&self) -> bool {
        !self.grabbed
    }

    /// Between release_weapon and grab_weapon: nothing in the hand, the weapon panel empty.
    pub fn hand_empty(&self) -> bool {
        self.released && !self.grabbed
    }

    /// Its clip's overlay and time into it, while it plays (play.rs `step_player` poses it).
    pub(super) fn overlay(&self) -> Option<(&OverlayClip, f32)> {
        self.clip.as_ref().map(|c| (&c.overlay, self.time))
    }

    /// Whether its clip plays and holds the character where it stands (its `<overlay>`'s
    /// h_f6a410e6, `Overlay::holds`, which every motion set's pickup overlays have): the stick's
    /// move FUN_001195c0 skips the move and the turn while the playing overlay (char+0x214) has
    /// it (0x11982f-0x11986b). play.rs `step_player` (#293).
    pub fn holds_still(&self) -> bool {
        self.clip.as_ref().is_some_and(|c| c.holds && self.time < c.overlay.duration)
    }
}

/// A drop-and-pickup clip as it plays: the overlay, its rate (the `<overlay>`'s speed), its
/// release_weapon and grab_weapon times (the clip's own seconds), and whether it holds the
/// character still (the `<overlay>`'s h_f6a410e6, `GunUse::holds_still`).
struct PickupClip {
    overlay: OverlayClip,
    name: String,
    speed: f32,
    release: f32,
    grab: f32,
    holds: bool,
}

/// The lying guns' state: whether the level's have been found, the target last frame (its
/// entity), the hold on it, and whether X is armed (pressed and not yet used: the controller's
/// +0xa0 bit 4); `mission`: the map is played as a mission (the session's level kind 0x17506391,
/// play_damage.rs `multiplayer_map`), which the vanish timers ask (`Vanish`).
#[derive(Resource, Default)]
pub(super) struct Guns {
    ready: bool,
    target: Option<Entity>,
    held: f32,
    armed: bool,
    was_down: bool,
    log: bool,
    pub(super) mission: bool,
}

impl Guns {
    /// X this frame (`down`: the use key held, the character free to act) into the hold's arming (`use_target`): armed on its press
    /// (down now, not last frame), disarmed on its release (0x134b4e, 0x134be3).
    fn button(&mut self, down: bool) {
        if down && !self.was_down {
            self.armed = true;
            self.held = 0.0;
        }
        if !down {
            self.armed = false;
            self.held = 0.0;
        }
        self.was_down = down;
    }

    /// A ride or a turret's session ended this frame (#826's review; play_vehicles.rs `control`, play_turret_control.rs `control`,
    /// beside play_usables.rs `Usables::hold_over`): X counts as down last frame and nothing is armed, so the use key held now, the E
    /// that got the player out among them, arms no pickup until it is let go and pressed again. Without it the E held on out of a
    /// hummer armed the hold (the ride's frames read no use key, play.rs `read_input`, so X was up), and one held through a turret's
    /// session kept the arming of the press that took it over, so HOLD (0.3 s) later the player swapped his gun for one lying within
    /// REACH in front of him with no press of his own. Reloaded's own rule, as the get-out by E is.
    pub(super) fn hold_over(&mut self) {
        (self.was_down, self.armed, self.held) = (true, false, 0.0);
    }
}

/// A squad deathmatch's next round (#800, play_match.rs `restart_world`): every lying gun whose
/// vanish timer runs taken out of the world, whatever it has left (the sweep FUN_00088cf0 removes
/// each object with a vanish timer above 0, 0x88d86-0x88da7: a death's or a swap's dropped gun, a
/// walked-over one; #800 take04's 9.73 s Saryl-99 gone at the cut). A level's own and a
/// spawn-trigger's copies have none and stay. The use target goes with it. One whose pickup was
/// abandoned goes too: its timer was held, not zeroed (Reloaded's own, #946; the game's sweep
/// keeps one, at 0 from its use's start).
pub(super) fn round_sweep(world: &mut World) -> usize {
    let going: Vec<Entity> = world.query::<(Entity, &Vanish)>().iter(world).filter(|(_, v)| v.0 > 0.0).map(|(e, _)| e).collect();
    for &e in &going {
        let _ = world.try_despawn(e);
    }
    let mut guns = world.resource_mut::<Guns>();
    if guns.target.is_some_and(|t| going.contains(&t)) {
        (guns.target, guns.held) = (None, 0.0);
    }
    going.len()
}

/// What else offers the use key on foot, once the panels, the consoles and the lying guns have had their turn: a system here puts
/// its prompt on the panel if nothing has it (play_ship_flight.rs `station`, the large ships' controls and seats, which goes before a
/// lying gun in one case, its `goes_first`; play_chopper_board.rs `door_prompt`, a transport's doors). `use_target` runs the schedule with its commands, at the sync point bevy keeps after it, and so before all that is ordered after `use_target`: the
/// usables' hold (`usables::activate`), the prompt's drawing (`hints::draw`) and the characters' step (`update_player`).
/// **Reloaded's own.** It is a schedule of its own because bevy sorts `Update` anew for each system added there, and others then
/// change places with each other (viewer/docs/testtools/captures.md).
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct UseOffers;

/// The lying guns found once the level's objects are in; each frame after the panels' and
/// consoles' target (play_usables.rs `target`) and before the characters' step, the target, the
/// prompt, the ring and the hold (`use_target`); after the step, the walk-overs (`walk_over`), the clips' events (`swap`) and
/// the vanish timers (`vanish`), before the frame's sounds play and the guns are placed on the
/// bodies. The walk-over goes first: after a grab the new gun's ammo type counts, while the
/// lying gun it came from is only queued to go, and the walk-over would take its rounds a second
/// time (#17 review).
pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(AppState::Playing), (|mut commands: Commands, game: Res<GameData>, current: Res<CurrentMap>| {
        commands.insert_resource(Guns { log: std::env::var("BF_WEAPON_LOG").is_ok(), mission: !damage::multiplayer_map(&game.0, &current.0), ..default() });
    }).after(setup))
        .add_systems(Update, (find_guns, use_target).chain().after(doors).before(update_player).run_if(in_state(AppState::Playing)))
        .add_systems(Update, (walk_over, swap, vanish).chain().after(update_player).before(play_sounds).before(update_weapons)
            .run_if(in_state(AppState::Playing)))
        // (one thread: a few small systems, always in the same order)
        .edit_schedule(UseOffers, |s| {
            s.set_executor_kind(ExecutorKind::SingleThreaded);
        });
}

/// The level's lying guns, once its objects are in (as play_pickups.rs `find_pickups` waits for
/// the character): every weapon-object placement that isn't a spawn-trigger's template (out of
/// the world, `SpawnTemplate`: its copies are made lying guns by play_pickup_spawns.rs, #278),
/// with a full clip, in its placement's pose but raised where the ground under it covers part of
/// it (`lowest`). The arena's `settle_pickups` seats a pickup's model bottom on the floor as if it
/// stood upright, which sinks one lying on its side: the tutorial's L-Shot-50 (up axis along x),
/// placed 4.5 cm above the ground there, came out 1 cm under it, half buried; raised, it rests on
/// the ground as take11 shows it. And BF_TEST_GUN's (module notes).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn find_guns(mut commands: Commands, mut guns: ResMut<Guns>, mut game: ResMut<GameData>, player: Res<Player>,
             mut placed: Query<(Entity, &Placed, &mut Transform), (Without<LyingGun>, Without<bf_viewer::level_scene::SpawnTemplate>)>,
             mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>,
             mut images: ResMut<Assets<Image>>, mut bindposes: ResMut<Assets<bevy::render::mesh::skinning::SkinnedMeshInverseBindposes>>,
             (children, parts): (Query<&Children>, Query<(&Transform, Option<&Mesh3d>), Without<Placed>>)) {
    if guns.ready || player.loaded.is_none() {
        return;
    }
    guns.ready = true;
    for (e, p, mut t) in &mut placed {
        if p.tag != h("weapon-object") {
            continue;
        }
        let Some(def) = game.0.weapons.get(&p.kind) else { continue };
        commands.entity(e).insert(LyingGun { kind: p.kind, clip: def.ammo, name: p.name });
        let ground = floor_y(t.translation.x, t.translation.z, t.translation.y + 1.0, world::Body::Thing);
        let low = lowest(e, t.rotation, &children, &parts, &meshes);
        if let Some(low) = low.filter(|l| t.translation.y + l < ground) {
            t.translation.y = ground - low;
        }
        if guns.log {
            println!("lying gun {} (h_{:08x}, placement h_{:08x}) at {:.2} (the ground {ground:.2}, its lowest point {:+.2}), {} rounds", def.label,
                     p.kind, p.name, t.translation, low.unwrap_or(0.0), def.ammo);
        }
    }
    // test hook: BF_TEST_GUN (see the module notes)
    let Ok(v) = std::env::var("BF_TEST_GUN") else { return };
    let mut assets = ModelAssets { meshes: &mut meshes, materials: &mut materials, images: &mut images, bindposes: &mut bindposes };
    for (k, entry) in v.split(';').map(str::trim).filter(|e| !e.is_empty()).enumerate() {
        let mut it = entry.split(',').map(str::trim);
        let name = it.next().unwrap_or_default();
        let Some(kind) = shots::test_weapon_key(&game.0.weapons, name) else {
            warn!("BF_TEST_GUN: no weapon {name}");
            continue;
        };
        let nums: Vec<f32> = it.filter_map(|x| x.parse().ok()).collect();
        let (ahead, right) = (nums.first().copied().unwrap_or(TEST_AHEAD), nums.get(1).copied().unwrap_or(0.0));
        let def = game.0.weapons[&kind].clone();
        let clip = nums.get(2).map_or(def.ammo, |&n| n as i64);
        let (fwd, side) = (Vec3::new(-player.yaw.sin(), 0.0, -player.yaw.cos()), Vec3::new(player.yaw.cos(), 0.0, -player.yaw.sin()));
        let feet = player.position + Vec3::Y * GROUND + fwd * ahead + side * right;
        let at = Vec3::new(feet.x, floor_y(feet.x, feet.z, feet.y + 1.0, world::Body::Thing) + TEST_DROP, feet.z);
        // (lying across the way ahead, a little tipped and turned apart from each other)
        let turn = Quat::from_rotation_y(player.yaw + 1.3 + 0.7 * k as f32) * Quat::from_rotation_z(1.4);
        let Some(e) = gun_model(&mut commands, &mut game.0, &mut assets, &def, Transform::from_translation(at).with_rotation(turn)) else { continue };
        commands.entity(e).insert((LyingGun { kind, clip, name: 0 }, pickups::Thrown { velocity: Vec3::ZERO, spin: Vec3::new(0.5, 0.0, -0.5) }));
        if guns.log {
            println!("BF_TEST_GUN: {} (h_{kind:08x}) laid at {at:.2}, {clip} rounds", def.label);
        }
    }
}

/// A gun's model in the world at `transform` (its parts as the hand's gun has them,
/// `WeaponModel`), for BF_TEST_GUN. None when it doesn't load.
fn gun_model(commands: &mut Commands, game: &mut Game, assets: &mut ModelAssets, def: &WeaponDef, transform: Transform) -> Option<Entity> {
    let wm = WeaponModel::load(game, def.archetype).ok()?;
    let e = commands.spawn((transform, Visibility::Inherited, Name::new(format!("lying {}", def.label)))).id();
    for part in &wm.parts {
        let pe = commands.spawn((Transform::from_translation(part.offset).with_rotation(part.rotation), Visibility::Inherited, ChildOf(e))).id();
        spawn_static(commands, game, &part.geosets, assets, pe, true);
    }
    Some(e)
}

/// How far a placed model's lowest point lies above its origin (negative: below), turned
/// `rotation`: its meshes' vertices through their parts' transforms (the entity's children, as
/// level_scene.rs spawns them). None without a mesh.
fn lowest(e: Entity, rotation: Quat, children: &Query<&Children>, parts: &Query<(&Transform, Option<&Mesh3d>), Without<Placed>>,
          meshes: &Assets<Mesh>) -> Option<f32> {
    let mut low: Option<f32> = None;
    let mut stack: Vec<(Entity, Transform)> = children.get(e).map(|k| k.iter().map(|c| (c, Transform::from_rotation(rotation))).collect()).unwrap_or_default();
    while let Some((c, at)) = stack.pop() {
        let Ok((t, mesh)) = parts.get(c) else { continue };
        let at = at * *t;
        if let Some(bevy::render::mesh::VertexAttributeValues::Float32x3(v)) =
            mesh.and_then(|m| meshes.get(&m.0)).and_then(|m| m.attribute(Mesh::ATTRIBUTE_POSITION)) {
            for p in v {
                let y = at.transform_point(Vec3::from(*p)).y;
                low = Some(low.map_or(y, |l| l.min(y)));
            }
        }
        if let Ok(kids) = children.get(c) {
            stack.extend(kids.iter().map(|k| (k, at)));
        }
    }
    low
}

/// The controlled character's type's slot classes and pickup mode (`CharacterType::slot_classes`,
/// `pickup_mode`); a type without `limit-weapon` takes every class in either slot (the front's
/// constructor 0x14c5d0 sets the holders' tables to 1 for each) and its mode is 0.
fn limits(game: &Game, kind: u32) -> ([[i64; 2]; 2], i64) {
    game.character_types.get(&kind).map_or(([[-1; 2]; 2], 0), |t| (t.slot_classes, t.pickup_mode))
}

/// The class bytes of the holder of slot `slot` (0 or 1) of `p`'s type, as (pistols +0x34, rifles +0x35,
/// cannons +0x36: the table `slot_takes` reads): the weapon panel's no-gun icon picks by them
/// (0x14bb00 and 0xcbbd0, play_hud.rs `PLACEHOLDER_ICONS`, #86).
pub(super) fn holder_takes(game: &Game, p: &Player, slot: usize) -> [bool; 3] {
    let (classes, _) = limits(game, p.kind);
    [0, 1, 2].map(|class| slot_takes(classes, slot.min(1), class))
}

/// Whether slot `slot`'s holder takes a gun of `class` (0x14baa0: the byte at the holder's
/// +0x34 + the class): one of the slot's `limit-weapon` classes (not WTYPE_NONE), or any of the
/// nine the table holds (0-8, every byte set by the front's constructor 0x14c5d0) when the type
/// gives none.
fn slot_takes(classes: [[i64; 2]; 2], slot: usize, class: i64) -> bool {
    let c = classes[slot];
    if c == [-1, -1] {
        return (0..=WTYPE_NONE).contains(&class);
    }
    c.iter().any(|&x| x == class && x != WTYPE_NONE)
}

/// Whether a type picks up a gun of `class` at all: one of its two slots takes it (FUN_000a9910),
/// and its pickup `mode` isn't 4, whose types are offered no gun (FUN_000bf1e0).
fn takes_class(mode: i64, classes: [[i64; 2]; 2], class: i64) -> bool {
    mode != 4 && (slot_takes(classes, 0, class) || slot_takes(classes, 1, class))
}

/// The game's table: the slot a picked-up gun of `class` goes to, 1 or 2 (0: none), FUN_00121ac0 by
/// the type's pickup `mode` (+0x15c): 0 slot 1; 1 (Flint, Hawk) the first slot that takes the class;
/// 2 (Brutus, the ferals) a cannon to slot 2, a rifle to the slot in hand (with no gun stowed the slot
/// not in hand), no pistol; 3 (Tex) a rifle or a cannon to the slot in hand (with no gun stowed, the
/// slot not in hand), no pistol. `in_hand` the slot in hand (1 or 2), `stowed` whether each slot has a
/// gun put away (`stowed`). Neither has: a character with one gun, in the hand, whom Reloaded's own
/// rule keeps from here (`pickup_slot`).
fn slot_for(mode: i64, classes: [[i64; 2]; 2], class: i64, in_hand: usize, stowed: [bool; 2]) -> usize {
    let other = (in_hand == 1) as usize + 1;
    match mode {
        0 => 1,
        1 if slot_takes(classes, 0, class) => 1,
        1 if slot_takes(classes, 1, class) => 2,
        2 if class == 2 => 2,
        2 if class == 1 => if !stowed[0] && !stowed[1] { other } else { in_hand },
        3 if class == 1 || class == 2 => if !stowed[0] && !stowed[1] { other } else { in_hand },
        _ => 0,
    }
}

/// Whether each of the two slots has a gun put away, what the game's slot holders hold (slot 1's
/// FUN_0014d430, slot 2's FUN_0014d450): a gun, not the stand-in of an empty slot
/// (`HeldWeapon::empty`), and not the one in hand (`in_hand`, 0 the first slot), which has left its
/// slot's holder for the hand's (FUN_0014d020). (Tex's second gun in berserk has left its holder too,
/// for the second hand's, front+0x178. It counts as stowed here, which no pickup sees: one begun in
/// berserk is dropped in its first frame, `step`, #647.)
fn stowed(weapons: &[HeldWeapon], in_hand: usize) -> [bool; 2] {
    [0, 1].map(|i| i != in_hand && weapons.get(i).is_some_and(|w| !w.empty))
}

/// The slot a picked-up gun of `class` goes to, 1 or 2 (0: none): the game's table (`slot_for`) for a
/// character with a gun `stowed`. **Reloaded's own (#930, the product owner's rule)**: one with none
/// stowed takes the gun into the slot in hand (`in_hand`, 1 or 2) whatever that slot's own classes, as
/// long as one of the two takes the class: the new gun replaces the only one, and the character stays
/// with one. The game has no rule that works for every gun where the type has two slots (its table does
/// work for a cannon when the one gun is in slot 2, as the data has the Meancasts'). With the gun in
/// slot 1 the table sends a one-gun Brutus's, feral's or Tex's gun to the slot not in hand (a feral's cannon to slot 2, a rifle too),
/// the slot change FUN_0011e130 refuses a slot with no gun in it, no motion set has the overlay for a
/// slot not in hand (`pickup_motion`), and the use gives up after USE_TIMEOUT with the gun still on the
/// ground. None of the game's playable types meets it: each with two usable slots has two guns.
/// Reloaded's own do, all ferals (`mp_feral_meancast`, three members each of the Feral Outcast Pack and
/// the Feral Colonist Pack), and so do the campaign's one-gun ferals under the test map's control.
fn pickup_slot(mode: i64, classes: [[i64; 2]; 2], class: i64, in_hand: usize, stowed: [bool; 2]) -> usize {
    match stowed {
        [false, false] if takes_class(mode, classes, class) => in_hand,
        [false, false] => 0,
        _ => slot_for(mode, classes, class, in_hand, stowed),
    }
}

/// The slot (0 the first) whose stance a gun of `class` taken into `slot` is held in (`stance_for`'s):
/// `slot` itself, but on a type whose stances are its slots' (pickup `mode` 1: Flint, Hawk) the first
/// slot that takes the class, which is where the game's table puts the gun (`slot_for`). The two differ
/// only for one of them with one gun (`pickup_slot`): a rifle Flint takes in place of her pistol, in
/// her pistol's slot, is held as a rifle (#930, Reloaded's own). A new body asks it too (play.rs
/// `spawn_unit`, play_gun_choice.rs `put_gun`, #946), so she holds it so in a later zone.
pub(super) fn stance_slot(mode: i64, classes: [[i64; 2]; 2], class: i64, slot: usize) -> usize {
    [0, 1].into_iter().find(|&i| mode == 1 && slot_takes(classes, i, class)).unwrap_or(slot)
}

/// The slot a picked-up gun goes to (1 or 2) for the demo's Edward Kingman class (#410, **demo-own**:
/// the product owner's rule), the type with play_holster.rs's `Holsters`: **the slot of the pistol in
/// his hand** (`weapon`, 0 the first; or, mid-switch, the one the switch draws, `switching_to`), so
/// the gun he holds is the one let go and replaced, with no switch first. His data's
/// `<limit-weapon one="0 8" two="8 8" h_fb08d4c6="0">` (objecttypes-m03_c.xml) sends every pickup to
/// slot 1 (mode 0, `slot_for`): with the second Kman Auto in hand, the demo's own extra in a slot the
/// data lets take nothing (character_class.rs `ExtraGun`, #407), the use switched to slot 1 first
/// and replaced the pistol on his hip. Each of his guns belongs to a side and its hand (play.rs
/// `HeldWeapon::left`), so the one replaced is the one in the hand in use, right or left, and the new
/// one goes to that hand. In berserk the gun in hand's slot is the slot in hand, not the second's; the
/// use itself is dropped in its first frame there (`skills::use_runs`, #647).
fn slot_in_hand(weapon: usize, switching_to: Option<usize>) -> usize {
    switching_to.unwrap_or(weapon) + 1
}

/// The pickup overlay's motion type (FUN_00121920, the OMT_ name table 0x3bfae0), by the type's
/// pickup `mode`: the slot the gun goes to (`target`, 1 or 2), the slot in hand, the class of the
/// gun in hand (`hand`, WTYPE_NONE without one) and the picked gun's (`picked`). 33 PICKUP_W1, 34
/// PICKUP_W2, 13-16 DROP_<hand>_PICKUP_<picked> (13 cannon/cannon, 14 cannon/rifle, 15
/// rifle/cannon, 16 rifle/rifle); with the target not in hand the HOLSTER and W2_ types (17-25,
/// 48-51), which no squad set defines (the switch has put the slot in hand by then). Brutus's
/// mode 2 plays 33 for either slot in hand (0x1219f2): his Sc_w2_* pickup clips are never used.
fn pickup_motion(mode: i64, target: usize, in_hand: usize, hand: i64, picked: i64) -> i64 {
    let rifle = (picked == 1) as i64;
    match mode {
        0 => 33,
        1 if target != 1 => if in_hand != 1 { 34 } else { 20 },
        1 => if in_hand != 2 { 33 } else { 24 },
        2 if target == in_hand => 33,
        2 if in_hand == 1 => 0x16 - (picked != 1) as i64,
        2 if target != 1 => if hand != 1 { 49 } else { 51 - (picked != 1) as i64 },
        2 => if hand == 1 { 25 } else { 23 },
        3 if target != in_hand => if hand != 1 { 17 } else { 19 - (picked != 1) as i64 },
        3 if hand == 1 => 15 + rifle,
        3 => 13 + rifle,
        _ => 0,
    }
}

/// The type's drop-and-pickup clip for this use (FUN_00120c00 -> FUN_00121920's motion type,
/// looked up in its motion set's `<overlay>`s as the use queues it: FUN_0012e9d0): the overlay's
/// script (prefix-type 0: the clip's whole name; else after the stance's "Sc_w1_" / "Sc_w2_"),
/// its speed, and the clip's release_weapon and grab_weapon times. None when the set has no such
/// overlay or the model no such clip.
fn pickup_clip(p: &Player, l: &Loaded, game: &Game, u: &GunUse) -> Option<PickupClip> {
    let ty = game.character_types.get(&p.kind)?;
    let hand = l.weapons.get(p.weapon).filter(|_| p.holding).map_or(WTYPE_NONE, |w| w.def.weapon_type);
    let omt = pickup_motion(ty.pickup_mode, u.slot + 1, p.weapon + 1, hand, u.class);
    let o = game.motion_sets.get(&ty.motion_set)?.overlays.iter().find(|o| o.motion_type == omt)?;
    let name = if o.prefix == 0 { o.script.clone() } else { format!("Sc_w{}_{}", stance_of(l, p.weapon) + 1, o.script) };
    let overlay = overlay_clip(&l.model, game, &name, l.feet)?;
    let release = overlay.event(EV_RELEASE_WEAPON).unwrap_or(overlay.duration * 0.25);
    let grab = overlay.event(EV_GRAB_WEAPON).unwrap_or(overlay.duration * 0.55);
    Some(PickupClip { overlay, name, speed: o.speed.max(0.01), release, grab, holds: o.holds })
}

/// Whether `p` can take a gun of `class` now (FUN_000a9910 for a weapon): not scoped (char+0x7a8),
/// not using something (char+0x640), and one of its slots takes the class. **Reloaded's own (#930):**
/// nor an unarmed character (m04_a's Confed Marine h_13ee9801, under control through the test map's
/// squad menu), who is refused in words: the game reads the class lists alone, offers him the swap
/// and then plays no clip, with no slot in hand (FUN_00120c00). His slots are what's asked for, not
/// the guns in them: a character whose only slot a pickup has left empty can fill it.
fn can_take(p: &Player, game: &Game, class: i64) -> bool {
    let (classes, mode) = limits(game, p.kind);
    p.scope_level == 0 && p.gun_use.as_ref().is_none_or(|u| !u.using()) && takes_class(mode, classes, class)
        && p.loaded.as_ref().is_some_and(|l| !l.weapons.is_empty())
}

/// Whether one of the `others` is picking up gun `e` (its char+0x640, from its use's start to the
/// grab): no target then. The tracker drops such a gun before its reach test (FUN_000bf1e0, by the
/// list FUN_000bf040 makes of what the other characters are using); FUN_000a9910 would refuse it too.
/// Only the controlled character starts a pickup, but one that control has passed from finishes his
/// under the AI, and before this (#930) the one taken control of could take the same gun first: the
/// other had let his own go already and was left with an empty slot.
fn another_takes(others: &[Player], e: Entity) -> bool {
    others.iter().any(|m| picking(m, e))
}

/// Whether `u`'s pickup is under way on gun `e` (its char+0x640, from its use's start to the grab).
fn picking(u: &Player, e: Entity) -> bool {
    u.gun_use.as_ref().is_some_and(|g| g.using() && g.target == e)
}

/// The character's name for the refusal ("Tex cannot pick up Jax-iP."): its type's display name
/// (h_1dd3a49d), else its type's squad name, capitalised. The special use's order prompt names the
/// member by it too ("Hold [X] to order Hawk to bypass ...", play_special_use.rs, #145).
pub(super) fn character_name(p: &Player, game: &Game) -> String {
    if let Some(s) = game.character_types.get(&p.kind).and_then(|t| game.strings.get(&t.label)).filter(|s| !s.is_empty()) {
        return s.clone();
    }
    let mut c = p.data_name().chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// Each frame after `doors`: the controlled character's target among the lying guns (see the
/// module notes), the prompt for it, the ring, and the hold that starts a use; BF_TEST_SWAP's X.
/// Its one command runs what else offers the use key (`UseOffers`), and holds a sync point. A system
/// with a deferred parameter has bevy put one after it, ahead of the systems ordered after it
/// (`usables::activate`, `hints::draw`, `update_player`); without it (#946 took the vanish timer's
/// removal out of here) `Update` has a sync point less and runs in another order
/// (`BF_SCHEDULE_DUMP`, testtools/captures.md).
#[allow(clippy::too_many_arguments)]
pub(super) fn use_target(mut commands: Commands, time: Res<Time>, mut guns: ResMut<Guns>, mut player: ResMut<Player>, squad: Res<Squad>,
              game: Res<GameData>, mut use_panel: ResMut<UsePanel>, lying: Query<(Entity, &LyingGun, &Transform, &Visibility)>) {
    let dt = frame_dt(&time);
    let t = player.sim_time;
    // test hook: BF_TEST_SWAP=<s>[,<s>...]
    if let Ok(v) = std::env::var("BF_TEST_SWAP") {
        player.use_held |= v.split(',').filter_map(|x| x.trim().parse::<f32>().ok()).any(|s| t >= s && t < s + SWAP_HOLD);
    }
    // X armed on its press, disarmed on its release and by a use (0x134b4e, 0x134be3). Not while
    // the skill says the character isn't free to act (`skills::lets_act`: the Wrath of Garner on,
    // Flint's targeting): the demo's simplification, #208, where nothing arms. The game doesn't
    // gate the hold: the use update FUN_00120290 asks FUN_00117210 at 0x1207b9 only after the hold
    // has completed, and a refused use stays pending while char+0x620 is above 0, else it is
    // cancelled (0x12094c-0x12098c): it defers or cancels the completed use (#200's shot S1). That
    // holds for the Wrath, whose +0x9c says yes and which FUN_00117210 refuses; not for Flint's targeting:
    // her +0x9c is 0x13b980, so the use is reset in its first frame (`skills::use_runs`, #647)
    // (after a ride or a turret's session the key held through its end arms nothing, #826's review: `Guns::hold_over`)
    let down = player.use_held && skills::lets_act(&player);
    guns.button(down);
    let look = Vec2::new(-player.cam_yaw.sin(), -player.cam_yaw.cos());
    let at = player.position;
    let using = player.gun_use.as_ref().filter(|u| u.using()).map(|u| u.target);
    // the candidates: in reach, in front, in sight (FUN_000bf2f0), the most in front first; none
    // for a type that can't pick guns up (mode 4: FUN_000bf1e0), nor one another character is picking
    // up (the same), nor while a special use runs (its object stays the target to its end clip's end,
    // play_usables.rs; #145)
    let offered = !player.dead && player.loaded.is_some() && !script::blocks_input(&player) && player.scope < 0.5
        && limits(&game.0, player.kind).1 != 4 && player.special.is_none();
    let mut best: Option<(Entity, f32, Vec3, LyingGun)> = None;
    for (e, gun, g, vis) in &lying {
        if !offered || *vis == Visibility::Hidden || another_takes(&squad.0, e) {
            continue;
        }
        let p = g.translation;
        let d = Vec2::new(p.x - at.x, p.z - at.z);
        let across = d.length() * if guns.target == Some(e) { KEEP } else { 1.0 };
        if (p.y - at.y).abs() > HEIGHT || across > REACH {
            continue;
        }
        let dot = if d.length() > 1e-4 { d.normalize().dot(look) } else { 1.0 };
        if dot < 0.0 || best.as_ref().is_some_and(|b| b.1 >= dot) {
            continue;
        }
        // (the line of sight FUN_000de330 asks, from the character's position to it)
        let to = p - at;
        if ray_hit(at, to.normalize_or_zero(), (to.length() - 0.3).max(0.0)).is_some() {
            continue;
        }
        best = Some((e, dot, p, *gun));
    }
    // while a use runs, its gun stays the target (0xa9510 sets the tracker's lock while the use's
    // object is its target)
    if let Some(e) = using {
        best = lying.get(e).ok().map(|(e, gun, g, _)| (e, 1.0, g.translation, *gun));
    }
    // a gate panel's or console's prompt (play_usables.rs) keeps the frame unless the gun is more in
    // front
    let panel_dot = use_panel.target.map(|p| Vec2::new(p.x - at.x, p.z - at.z).normalize_or_zero().dot(look));
    if let Some((e, dot, p, gun)) = best.filter(|b| using.is_some() || panel_dot.is_none_or(|pd| b.1 > pd)) {
        let def = game.0.weapons.get(&gun.kind);
        let class = def.map_or(WTYPE_NONE, |d| d.weapon_type);
        let takes = can_take(&player, &game.0, class);
        let name = def.map_or_else(|| format!("h_{:08x}", gun.kind), |d| d.display.clone());
        use_panel.prompt = match (using.is_some(), takes) {
            (true, _) => None,
            // ("(%d shots)" for a gun with no magazine prop and no ammo-regen: data+0x174 the
            // null id and data+0x14c 0)
            (false, true) => Some(Prompt::Swap { shots: def.filter(|d| d.magazine == 0 && d.ammo_regen <= 0.0).map(|_| gun.clip), name: name.clone() }),
            (false, false) => Some(Prompt::Refuse { who: character_name(&player, &game.0), name: name.clone() }),
        };
        use_panel.target = Some(p);
        use_panel.target_id = e.to_bits();
        // (the panel isn't the target: its hold doesn't run)
        use_panel.held = 0.0;
        use_panel.ring.colour = if using.is_some() { RingColour::InUse } else if takes { RingColour::Usable } else { RingColour::Refused };
        if guns.target != Some(e) && guns.log {
            let (classes, mode) = limits(&game.0, player.kind);
            println!("t {t:.2}: target {} at {p:.2} ({:.2} m across, dot {dot:.2}): class {class}, {} (slots {classes:?}, mode {mode})", name,
                     Vec2::new(p.x - at.x, p.z - at.z).length(), if takes { "can take" } else { "refused" });
        }
        guns.target = Some(e);
        // the hold (0x1332a0): X down with a target, armed; at HOLD the use (FUN_000a9710)
        if guns.armed && using.is_none() && player.gun_use.is_none() {
            guns.held += dt;
            if guns.held >= HOLD {
                guns.armed = false;
                guns.held = 0.0;
                if takes {
                    start_use(&mut player, &game.0, e, class, guns.log);
                    // (in use from this frame: no prompt, the ring's lighter blue; the gun's
                    // vanish timer waits while the use is on it, `vanish`)
                    if player.gun_use.is_some() {
                        use_panel.prompt = None;
                        use_panel.ring.colour = RingColour::InUse;
                    }
                } else {
                    chatter::say(&mut player, REFUSE_CHATTER);
                }
            }
        }
    } else {
        if guns.target.is_some() && guns.log {
            println!("t {t:.2}: no gun target");
        }
        guns.target = None;
        guns.held = 0.0;
        // (a panel's or console's ring keeps the colour play_usables.rs gave it: a special use's is
        // red where nobody can or a member is on it, #145)
    }
    // (while the player runs a turret the ring stays as it was, play_turret_control.rs: #145's
    // take01 and take14 have it whole, at its size, on the frame the view comes back to the body,
    // where a ring closed meanwhile would zoom in again over 0.42 s. Whether the game's use
    // controller 0xa9510 runs on the left body meanwhile, or not at all, isn't traced: either keeps
    // it open on the console the body stands at)
    if !super::turret_control::connected() {
        ring(&mut use_panel, dt);
    }
    commands.run_schedule(UseOffers);
}

/// The ring's zoom (`Ring`, the widget's update 0xa9bf0 with the controller's 0xa9510): toward
/// open with a target (on it, at half open at least if it's a new one), toward closed without,
/// staying where it was last while it goes. A target that is found after the guns' turn has its own (play_ship_seats.rs `ring_on`).
pub(super) fn ring(use_panel: &mut UsePanel, dt: f32) {
    let (target, id) = (use_panel.target, use_panel.target_id);
    let r = &mut use_panel.ring;
    match target {
        Some(at) => {
            if r.on != id {
                r.open = r.open.max(RING_NEW);
                r.on = id;
            }
            r.at = Some(at);
            r.open = (r.open + RING_IN * dt).min(1.0);
        }
        None => {
            r.on = 0;
            r.open = (r.open - RING_OUT * dt).max(0.0);
            if r.open <= 0.0 {
                r.at = None;
            }
        }
    }
}

/// The use's start (FUN_00121670 for a weapon, through FUN_000a9710 and the item's +0x140,
/// FUN_0014a410): the slot the gun goes to (`pickup_slot`, or for Kingman's class `slot_in_hand`,
/// Reloaded's own); the gun lowered (char+0x7dc = 0); the clip comes once that slot is in hand
/// (`step`). No slot (0), or one past the character's list, starts no use; `can_take` lets neither by.
fn start_use(p: &mut Player, game: &Game, target: Entity, class: i64, log: bool) {
    let Some(l) = p.loaded.as_ref() else { return };
    let (classes, mode) = limits(game, p.kind);
    // (an empty hand drawing the stowed gun asks by the slot the draw brings into the hand, as Kingman's class does:
    // **Reloaded's own**, #946. The game's table goes by the slot in hand, front+0x1cc, the empty one until the draw's clip
    // brings the gun in (FUN_0014d020), so where it picks that slot (as for Tex and for Brutus's rifles) no switch goes back
    // to it and the use waits out USE_TIMEOUT, with no fire and no switch meanwhile. Here the gun being drawn is his only
    // one (`pickup_slot`): it is dropped and replaced and the empty slot stays empty. With the empty hand at rest the table
    // is asked as ever, and where it picks the empty slot the gun fills it and he has two)
    let drawing = p.switching.as_ref().filter(|_| l.weapons.get(p.weapon).is_some_and(|w| w.empty)).map(|s| s.to);
    let in_hand = drawing.unwrap_or(p.weapon);
    let slot = match l.holsters {
        Some(_) => slot_in_hand(p.weapon, p.switching.as_ref().map(|s| s.to)),
        None => pickup_slot(mode, classes, class, in_hand + 1, stowed(&l.weapons, in_hand)),
    };
    if slot == 0 || slot > l.weapons.len() {
        if log {
            println!("t {:.2}: {} can't put a class {class} gun in a slot (mode {mode}, slot {slot})", p.sim_time, unit_name(p));
        }
        return;
    }
    p.leave_scope();
    p.fire_state.lower();
    p.aim_hold = 0.0;
    if log {
        println!("t {:.2}: {} starts the pickup: class {class} to slot {slot} (slot {} in hand{}, mode {mode})", p.sim_time, unit_name(p), p.weapon + 1,
                 drawing.map_or(String::new(), |d| format!(", empty, drawing slot {}", d + 1)));
    }
    p.gun_use = Some(GunUse { target, slot: slot - 1, class, timeout: USE_TIMEOUT, clip: None, time: 0.0, released: false, grabbed: false,
                              release_due: false, grab_due: false });
}

/// The use's frame, from play.rs `step_player` (FUN_00120290 and the clip): the slot it goes to
/// switched into the hand (the switch asked again every frame until it's there), then the clip
/// once no other overlay plays and the character is free, then the clip's time and its two events
/// (acted on by `swap`). Gives up at USE_TIMEOUT if the clip hasn't started.
pub(super) fn step(p: &mut Player, l: &Loaded, game: &Game, dt: f32) {
    let Some(mut u) = p.gun_use.take() else { return };
    // the skill's vtable +0x9c says no (Tex's berserk, Flint's targeting on: 0x13b980, true only while the skill is off):
    // the use update's first test sends it to its reset branch (0x1202b4 -> 0x12035f), which empties the target links
    // at once, so the use is gone in its first frame and no wait, switch or clip comes of it (#647). (Only before the
    // clip: neither skill can come on in a pickup, `skills::use_in_progress` drops the toggle.)
    if u.clip.is_none() && !skills::use_runs(p) {
        if std::env::var("BF_WEAPON_LOG").is_ok() {
            println!("t {:.2}: {}'s pickup is dropped: the skill's +0x9c says no (0x13b980: the skill is on)", p.sim_time, unit_name(p));
        }
        return;
    }
    if let Some(c) = &u.clip {
        u.time += dt * c.speed;
        if !u.released && u.time >= c.release {
            // release_weapon: nothing in the hand from here to the grab
            u.released = true;
            u.release_due = true;
            p.holding = false;
            p.weapon_dirty = true;
        }
        if !u.grabbed && u.time >= c.grab {
            u.grabbed = true;
            u.grab_due = true;
        }
        // (kept to its end, and until `swap` has acted on its events)
        if u.time < c.overlay.duration || u.release_due || u.grab_due {
            p.gun_use = Some(u);
        }
        return;
    }
    u.timeout -= dt;
    if u.timeout <= 0.0 {
        if std::env::var("BF_WEAPON_LOG").is_ok() {
            println!("t {:.2}: {}'s pickup gives up (no clip in {USE_TIMEOUT} s)", p.sim_time, unit_name(p));
        }
        return;
    }
    // (nor while Kingman's hands are on their way to or from their hip holsters: the demo's own, #410,
    // play_reach.rs)
    if p.weapon != u.slot {
        if p.switching.is_none() {
            start_switch(p, l);
        }
    } else if p.switching.is_none() && p.reloading.is_none() && p.throwing.is_none() && p.using.is_none() && p.skill.toggling.is_none()
        && p.blade.is_none() && !skills::overlays_blocked(p) && skills::lets_act(p) && !p.reach.busy() {
        if let Some(c) = pickup_clip(p, l, game, &u) {
            if std::env::var("BF_WEAPON_LOG").is_ok() {
                println!("t {:.2}: {} plays {} ({:.2} s at x{}, release {:.2}, grab {:.2})", p.sim_time, unit_name(p), c.name, c.overlay.duration, c.speed,
                         c.release, c.grab);
            }
            u.clip = Some(c);
            u.time = 0.0;
        }
    }
    p.gun_use = Some(u);
}

/// The clips' events (FUN_00117660; see the module notes) for whoever's pickup is under way (the
/// controlled character's; one control passed from finishes it under the AI, as the game's use
/// update runs for any character): release_weapon's drop and grab_weapon's new gun, and a use whose
/// clip is over. A dead character's just ends, and a new round's fresh character has none; nothing
/// else cuts one short once its clip plays.
#[allow(clippy::too_many_arguments)]
fn swap(mut commands: Commands, mut player: ResMut<Player>, mut squad: ResMut<Squad>, mut game: ResMut<GameData>, mut reserve: ResMut<ammo::Reserve>,
        mut events: ResMut<triggers::TriggerEvents>, mut held_name: ResMut<ammo::HeldName>, lying: Query<&LyingGun>,
        globals: Query<&GlobalTransform>, guns: Res<Guns>,
        (mut meshes, mut materials, mut images, mut bindposes): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>, ResMut<Assets<Image>>,
                                                                 ResMut<Assets<bevy::render::mesh::skinning::SkinnedMeshInverseBindposes>>)) {
    for (k, p) in std::iter::once(&mut *player).chain(squad.0.iter_mut()).enumerate() {
        let Some(mut u) = p.gun_use.take() else { continue };
        if p.dead {
            continue;
        }
        let Some(mut l) = p.loaded.take() else {
            p.gun_use = Some(u);
            continue;
        };
        if std::mem::take(&mut u.release_due) {
            release(&mut commands, p, &mut l, &game.0, &mut reserve, &globals, guns.mission, guns.log);
        }
        if std::mem::take(&mut u.grab_due) {
            let mut assets = ModelAssets { meshes: &mut meshes, materials: &mut materials, images: &mut images, bindposes: &mut bindposes };
            grab(&mut commands, p, &mut l, &mut game.0, &mut assets, &mut reserve, &mut events, &lying, &u, guns.log);
            // (the HUD's name over the count is the controlled character's)
            if k == 0 {
                held_name.0 = ammo::NAME_TIME;
            }
        }
        let done = u.clip.as_ref().is_some_and(|c| u.time >= c.overlay.duration);
        p.loaded = Some(l);
        if !done {
            p.gun_use = Some(u);
        } else if guns.log {
            println!("t {:.2}: {}'s pickup ends", p.sim_time, unit_name(p));
        }
    }
}

/// release_weapon (FUN_00117660 at 0x118a2b): the gun in hand's rounds into the reserve of its
/// ammo type as far as its stack takes them (FUN_0022b580 the level's ammo item for the type,
/// FUN_0014ce90), the rest kept; the gun let go where the hand holds it (the hand holder's
/// +0x34(1), 0x14af20: its item set's drop, FUN_0014a170), falling and tumbling as a lying gun.
/// Its slot keeps an empty stand-in (`HeldWeapon::empty`) until the grab. The HUD's weapon row
/// leaving the hand plays the switch's first sound
/// (`SWITCH_SOUNDS`, FUN_000cbec0 through FUN_000bb220: the controlled character's only), as the
/// takes have it at the release: #52 take04 7.52 s, #61 take04 6.57 s, take11 300.73 s, matched
/// by spectrogram. Outside a `mission` the gun's vanish timer starts (VANISH_DROPPED: 0x1189e5,
/// the gun just left the hand, so its timer isn't running).
/// With nothing in the hand (an empty slot's stand-in, as a pickup that fills one finds it) there's
/// nothing to let go: no gun, no sound, no line, the stand-in kept for the grab to replace (#946; the
/// event acts on the gun the hand holder has, "with a gun in the hand holder").
#[allow(clippy::too_many_arguments)]
fn release(commands: &mut Commands, p: &mut Player, l: &mut Loaded, game: &Game, reserve: &mut ammo::Reserve, globals: &Query<&GlobalTransform>,
           mission: bool, log: bool) {
    let w = p.weapon;
    let Some(held) = l.weapons.get_mut(w).filter(|h| !h.empty) else {
        p.holding = false;
        p.weapon_dirty = true;
        return;
    };
    if p.controlled {
        p.sound_queue.push((SWITCH_SOUNDS[0], 0.9));
    }
    let ammo_type = held.def.ammo_type;
    let clip = release_rounds(reserve, ammo_type, p.ammo.get(w).map_or(0, |a| a[0]), ammo_item(game, ammo_type).is_some());
    let at = globals.get(held.entity).map_or(Transform::from_translation(p.position), |g| g.compute_transform());
    let spin = Vec3::new(p.random(100) as f32 - 50.0, p.random(100) as f32 - 50.0, p.random(100) as f32 - 50.0) * (DROP_SPIN / 50.0);
    commands.entity(held.entity).remove::<ChildOf>().insert((at, Visibility::Inherited, pickups::Thrown { velocity: Vec3::ZERO, spin },
                                                              LyingGun { kind: held.def.name, clip, name: 0 }));
    if !mission {
        commands.entity(held.entity).insert(Vanish(VANISH_DROPPED));
    }
    commands.entity(held.flash).despawn();
    commands.entity(held.light).despawn();
    if log {
        println!("t {:.2}: {} releases {} at {:.2}: {} rounds left in it, reserve type {ammo_type} now {}{}", p.sim_time, unit_name(p), held.def.label,
                 at.translation, clip, reserve.get(ammo_type), if mission { String::new() } else { format!(", gone in {VANISH_DROPPED} s") });
    }
    let empty = commands.spawn((Transform::default(), Visibility::Hidden, ChildOf(l.root))).id();
    (held.entity, held.flash, held.light) = (empty, empty, empty);
    held.spinners.clear();
    (held.in_hand, held.stow, held.second_hand) = (None, [None; 3], None);
    held.empty = true;
    if let Some(a) = p.ammo.get_mut(w) {
        *a = [0, 0];
    }
    p.holding = false;
    p.weapon_dirty = true;
}

/// grab_weapon (FUN_00117660 at 0x117f62): PICKUP_OBJECT from the lying gun (its placement's name)
/// to the level's triggers; a new gun of its type in the slot (FUN_0014ce00) and the hand
/// (FUN_0014d020), with the lying gun's rounds, loaded at once from the reserve (FUN_0022daf0 with
/// 0: the rounds the clip lacks, as far as the reserve has them); the lying gun gone
/// (FUN_000db3e0). The weapon row taking the hand plays the switch's second sound (as at the
/// release: #52 take04 7.95 s, #61 take04 6.88 s).
#[allow(clippy::too_many_arguments)]
fn grab(commands: &mut Commands, p: &mut Player, l: &mut Loaded, game: &mut Game, assets: &mut ModelAssets, reserve: &mut ammo::Reserve,
        events: &mut triggers::TriggerEvents, lying: &Query<&LyingGun>, u: &GunUse, log: bool) {
    let Ok(gun) = lying.get(u.target).map(|g| *g) else { return };
    if p.controlled {
        p.sound_queue.push((SWITCH_SOUNDS[1], 0.9));
    }
    if gun.name != 0 {
        events.0.push(triggers::ObjectEvent { from: gun.name, signal: bf_viewer::bf::triggers::sig::PICKUP_OBJECT, subject: p.trigger_name, data: -1 });
    }
    commands.entity(u.target).despawn();
    let Some(def) = game.weapons.get(&gun.kind).cloned() else { return };
    // (its stance by the type's pickup mode, `stance_for`: Tex's rifle in his cannon's slot held as
    // a rifle, #297; a one-gun Flint's in her pistol's slot too, `stance_slot`, #930)
    let (classes, mode) = limits(game, p.kind);
    let slot = stance_slot(mode, classes, def.weapon_type, u.slot);
    let Some(held) = build_weapon(commands, game, assets, &l.model, l.root, def, slot, mode, l.holsters.as_ref()) else { return };
    let (size, ammo_type, regen) = (held.def.ammo.max(1), held.def.ammo_type, held.def.ammo_regen);
    if let Some(old) = l.weapons.get(u.slot) {
        commands.entity(old.entity).despawn();
    }
    let (label, stance) = (held.def.label.clone(), held.stance);
    l.weapons[u.slot] = held;
    // the switch clips go by the guns' classes (Tex's Sc_wc_<from>2<to>, Brutus's w2rifle / cannon)
    l.switch_clips = switch_clips_of(&l.model, game, &l.weapons, l.holsters.is_some(), l.clips.loco.idle);
    let clip = grab_rounds(reserve, ammo_type, gun.clip, size, regen > 0.0, ammo_item(game, ammo_type).is_some());
    if let Some(a) = p.ammo.get_mut(u.slot) {
        *a = [clip, 0];
    }
    if let Some(c) = p.regen.get_mut(u.slot) {
        *c = Default::default();
    }
    p.weapon = u.slot;
    p.holding = true;
    p.weapon_dirty = true;
    p.fire_state.reset_burst(0);
    // (Kingman's new gun is in its side's hand at once, as the clip grabs it: his hands' reaches
    // follow the game's hold only after this frame's placing, play.rs `step_player`, #410)
    if l.reach.is_some() {
        let held = Some(u.slot);
        if l.weapons[u.slot].left { p.reach.left.held = held } else { p.reach.right.held = held }
    }
    if log {
        println!("t {:.2}: {} grabs {label} into slot {} (stance w{}): {clip} rounds (the lying gun's {}), reserve type {ammo_type} {}", p.sim_time,
                 unit_name(p), u.slot + 1, stance + 1, gun.clip, reserve.get(ammo_type));
    }
}

/// release_weapon's rounds (0x118a09-0x118a22): the gun's `clip` into the reserve of its
/// `ammo_type` as far as the stack takes them (FUN_0014ce90 returns how many went in), when the
/// level has an ammo item for the type (`stacked`, FUN_0022b580); what the gun keeps, the rest.
/// With the grab's `grab_rounds` and the walk-over's take a swap only moves rounds: the clip, the
/// reserve and the lying guns' clips add up to what they did (#299; `the_swap_moves_rounds`).
fn release_rounds(reserve: &mut ammo::Reserve, ammo_type: i64, clip: i64, stacked: bool) -> i64 {
    if stacked { clip - reserve.add(ammo_type, clip) } else { clip }
}

/// grab_weapon's rounds (0x117f62 on: the new gun's clip set to the lying gun's, then
/// FUN_0022daf0 with 0): the `lying` gun's clip, topped up at once from the reserve of its
/// `ammo_type` with what it lacks of the clip's `size`, as far as the reserve has it; nothing for
/// a recharging gun (the LZRs, `regen`) or a type without an ammo item (`stacked`). The new
/// gun's clip.
fn grab_rounds(reserve: &mut ammo::Reserve, ammo_type: i64, lying: i64, size: i64, regen: bool, stacked: bool) -> i64 {
    let clip = lying.max(0);
    if regen || !stacked || clip >= size {
        return clip;
    }
    clip + reserve.take(ammo_type, size - clip)
}

/// The level's ammo item for an ammo-type (FUN_0022b580: the world's ammo item table at
/// world+0xbe0, by the gun's ammo-type): the `<inventory>` entry of IFSET_AMMO_BOX whose
/// h_e5f51266 is that type. None when the data has none (the LZRs' 11).
fn ammo_item(game: &Game, ammo_type: i64) -> Option<(u32, &bf_viewer::bf::character::ItemType)> {
    game.items.iter().filter(|(_, i)| i.function == AMMO_ITEM && i.kind == ammo_type && ammo_type > 0)
        .min_by_key(|(k, _)| **k).map(|(k, i)| (*k, i))
}

/// The ammo types of the guns in these slots, for the walk-over (FUN_00122ed0: what each slot's
/// holder holds now, FUN_0014dc50 giving the hand holder for the slot in hand): a slot a release
/// has emptied (`HeldWeapon::empty`) holds none.
fn slot_ammo<'a>(weapons: impl Iterator<Item = &'a HeldWeapon>) -> Vec<i64> {
    weapons.filter(|w| !w.empty).map(|w| w.def.ammo_type).collect()
}

/// Whether lying gun `e` is there for a walk-over this frame: shown, with rounds (FUN_0011c170:
/// +0x1f8 above 0), and not one a pickup has grabbed (`grabbed`: gone at the grab, FUN_000db3e0,
/// though its entity waits for the frame's commands).
fn walkable(e: Entity, gun: &LyingGun, vis: Visibility, grabbed: &[Entity]) -> bool {
    gun.clip > 0 && vis != Visibility::Hidden && !grabbed.contains(&e)
}

/// Squad members walking over a lying gun (FUN_0011c540 -> FUN_0011c170; see the module notes):
/// its rounds into the reserve when someone in the squad has a gun of its ammo type, the pickup
/// line, the ammo's pickup sound and PICKUP_OBJECT, and outside a mission its vanish timer
/// (VANISH_WALKED); "(full)" when nothing goes in. Before `swap`. Not the test map's rack
/// (`KeepClip`).
#[allow(clippy::too_many_arguments)]
fn walk_over(mut commands: Commands, mut player: ResMut<Player>, mut squad: ResMut<Squad>, game: Res<GameData>, mut reserve: ResMut<ammo::Reserve>,
             mut feed: ResMut<pickups::PickupFeed>, mut events: ResMut<triggers::TriggerEvents>, guns: Res<Guns>,
             mut lying: Query<(Entity, &mut LyingGun, &Transform, &Visibility), Without<KeepClip>>) {
    let units = || std::iter::once(&*player).chain(squad.0.iter());
    // the squad's ammo types (FUN_00122ed0 over the squad: each living member's slots)
    let types = slot_ammo(units().filter(|u| u.in_squad() && !u.dead).filter_map(|u| u.loaded.as_ref()).flat_map(|l| &l.weapons));
    let grabbed: Vec<Entity> = units().filter_map(|u| u.gun_use.as_ref()).filter(|g| g.grabbed).map(|g| g.target).collect();
    for k in 0..=squad.0.len() {
        let u = if k == 0 { &mut *player } else { &mut squad.0[k - 1] };
        if u.dead || u.absent || !u.in_squad() || u.loaded.is_none() {
            continue;
        }
        let at = u.position;
        // (the gun a pickup is about to take too: FUN_0011c170 makes no exception; its rounds then
        // come back from the reserve at the grab)
        for (e, mut gun, g, vis) in &mut lying {
            if !walkable(e, &gun, *vis, &grabbed) {
                continue;
            }
            let p = g.translation;
            let (dy, dx, dz) = (p.y - at.y, p.x - at.x, p.z - at.z);
            if !(-WALK_DOWN..=WALK_UP).contains(&dy) || dx * dx + dz * dz >= WALK_ACROSS_SQ {
                continue;
            }
            let Some(ammo_type) = game.0.weapons.get(&gun.kind).map(|d| d.ammo_type) else { continue };
            let Some((_, item)) = ammo_item(&game.0, ammo_type) else { continue };
            if !types.contains(&ammo_type) {
                continue;
            }
            let name = game.0.strings.get(&item.message).cloned().filter(|_| item.message != 0).unwrap_or_else(|| item.label.clone());
            let added = reserve.add(ammo_type, gun.clip);
            // (nothing fitting shows "(full)" to the player who controls the character alone,
            // FUN_0011c6a0 with AL clear at 0x11c40c, shared with the item path: an AI squadmate
            // on a full stack shows nothing, take08 of #18; rounds taken show on the HUD whoever
            // takes them)
            if added > 0 || k == 0 {
                feed.add(name.clone(), added);
            }
            if added == 0 {
                continue;
            }
            gun.clip -= added;
            if item.sound != 0 {
                u.sound_queue.push((item.sound, 1.0));
            }
            if gun.name != 0 {
                events.0.push(triggers::ObjectEvent { from: gun.name, signal: bf_viewer::bf::triggers::sig::PICKUP_OBJECT, subject: u.trigger_name, data: -1 });
            }
            // (0x11c3fd: outside a mission, running or not)
            if !guns.mission {
                commands.entity(e).insert(Vanish(VANISH_WALKED));
            }
            if guns.log {
                println!("t {:.2}: {} takes {added}x {name} from a lying gun at {p:.2} ({} left in it), reserve type {ammo_type} {}{}", u.sim_time, unit_name(u),
                         gun.clip, reserve.get(ammo_type), if guns.mission { String::new() } else { format!(", gone in {VANISH_WALKED} s") });
            }
        }
    }
}

/// The vanish timers (`Vanish`, FUN_00157c40 for a weapon): each running one down by the frame's
/// dt, and a gun whose time is out taken out of the world (FUN_000d9840 -> FUN_000db3e0). One a
/// character's pickup is under way on waits (#946): **Reloaded's own**, as the game's use zeroes
/// the timer at its start (FUN_00121670 at 0x121827) and no give-up path sets it again, leaving an
/// abandoned gun for good. Held so, a use that ends without the grab (its character dead, timed out,
/// its skill on, a new round) leaves the timer to run on where it was; the grab takes the gun.
fn vanish(mut commands: Commands, time: Res<Time>, guns: Res<Guns>, player: Res<Player>, squad: Res<Squad>,
          mut timed: Query<(Entity, &mut Vanish, &LyingGun)>) {
    let dt = frame_dt(&time);
    for (e, mut v, gun) in &mut timed {
        if picking(&player, e) || another_takes(&squad.0, e) {
            continue;
        }
        v.0 -= dt;
        if v.0 > 0.0 {
            continue;
        }
        commands.entity(e).try_despawn();
        if guns.log {
            println!("t {:.2}: a lying gun (h_{:08x}, {} rounds) vanishes: its timer ran out", player.sim_time, gun.kind, gun.clip);
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// FUN_0014dfd0's timers on a dead character's guns: 20 s outside a mission, 300 s in one for
    /// a squad member, none for the others there; release_weapon's and the walk-over's are 20 and
    /// 10 s (0x1189e5, 0x11c3fd).
    #[test]
    fn the_vanish_timers() {
        assert_eq!(death_vanish(false, false), Some(20.0));
        assert_eq!(death_vanish(false, true), Some(20.0));
        assert_eq!(death_vanish(true, true), Some(300.0));
        assert_eq!(death_vanish(true, false), None);
        assert_eq!((VANISH_DROPPED, VANISH_WALKED), (20.0, 10.0));
    }

    /// The squad's `limit-weapon` (objecttypes-common): Brutus 1 8 / 2 1, Flint 1 8 / 0 8, Hawk
    /// 0 8 / 1 8, Tex 2 1 / 2 1.
    const BRUTUS: [[i64; 2]; 2] = [[1, 8], [2, 1]];
    const FLINT: [[i64; 2]; 2] = [[1, 8], [0, 8]];
    const HAWK: [[i64; 2]; 2] = [[0, 8], [1, 8]];
    const TEX: [[i64; 2]; 2] = [[2, 1], [2, 1]];

    /// Who can take what (the takes: Brutus and Tex refuse the pistols, Hawk the cannons; an
    /// LZR-10 replaced Flint's Jax-iP, her pistol slot).
    #[test]
    fn the_slots_take_their_classes() {
        let takes = |c: [[i64; 2]; 2], class: i64| slot_takes(c, 0, class) || slot_takes(c, 1, class);
        assert!(!takes(BRUTUS, 0) && takes(BRUTUS, 1) && takes(BRUTUS, 2));
        assert!(!takes(TEX, 0) && takes(TEX, 1) && takes(TEX, 2));
        assert!(takes(HAWK, 0) && takes(HAWK, 1) && !takes(HAWK, 2));
        assert!(takes(FLINT, 0) && takes(FLINT, 1) && !takes(FLINT, 2));
        assert!(!slot_takes(FLINT, 0, 8));
        // no limit-weapon: every class of the nine bytes in either slot (0x14c5d0)
        assert!(slot_takes([[-1; 2]; 2], 1, 2));
        assert!(slot_takes([[-1; 2]; 2], 0, 7) && !slot_takes([[-1; 2]; 2], 0, 9));
        // a creature's weapon (class 7: m04_a's Psionic Blast) isn't the squad's to take
        assert!([BRUTUS, FLINT, HAWK, TEX].iter().all(|&c| !slot_takes(c, 0, 7) && !slot_takes(c, 1, 7)));
    }

    /// #956, Reloaded's own: a creature's own attack (class 7) goes with the character who dies, and no other class (the rule is by
    /// the class, not by a list of names).
    #[test]
    fn only_a_natural_weapon_goes_with_the_dead() {
        assert_eq!((0..=WTYPE_NONE).filter(|&c| goes_with_the_dead(c)).collect::<Vec<_>>(), [WTYPE_NATURAL]);
    }

    /// #956: a character who dies lets go of its guns (a lying gun with its vanish timer), but not of its own attack, which stays
    /// on the body (play.rs `update_weapons`).
    #[test]
    fn the_dead_keep_their_natural_weapon() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.init_resource::<Time>();
        world.init_resource::<Guns>();
        world.insert_resource(Fx { tracer: default(), tracer_mat: default(), spark: default(), spark_mat: default() });
        let root = world.spawn_empty().id();
        let mut gun = |class: i64| {
            let entity = world.spawn((Transform::default(), GlobalTransform::default(), Visibility::Inherited, ChildOf(root))).id();
            let flash = world.spawn((Transform::default(), Visibility::Hidden)).id();
            let light = world.spawn((Transform::default(), PointLight::default())).id();
            let mut w = held(1, false);
            (w.def.weapon_type, w.def.name, w.entity, w.flash, w.light) = (class, class as u32 + 1, entity, flash, light);
            (entity, w)
        };
        let ((attack, natural), (rifle, real)) = (gun(WTYPE_NATURAL), gun(1));
        let mut p = armed(vec![natural, real], 0);
        (p.dead, p.ammo) = (true, vec![[1, 0], [6, 0]]);
        world.insert_resource(p);
        world.insert_resource(Squad(vec![]));
        world.run_system_once(update_weapons).expect("update_weapons");
        assert!(world.get::<LyingGun>(attack).is_none() && world.get::<Vanish>(attack).is_none(), "the attack doesn't lie");
        assert_eq!(world.get::<ChildOf>(attack).map(|c| c.parent()), Some(root), "it stays on the body");
        assert_eq!(world.get::<LyingGun>(rifle).map(|g| (g.kind, g.clip)), Some((2, 6)), "the rifle lies with its rounds");
        assert_eq!(world.get::<Vanish>(rifle).map(|v| v.0), Some(VANISH_DROPPED));
        assert!(world.get::<ChildOf>(rifle).is_none());
        let p = world.resource::<Player>();
        assert!(!p.holding && p.loaded.as_ref().is_some_and(|l| l.weapon_dropped));
    }

    /// A gun of `ammo_type` in a slot, or the stand-in a release leaves (`empty`).
    pub(crate) fn held(ammo_type: i64, empty: bool) -> HeldWeapon {
        HeldWeapon { def: WeaponDef { ammo_type, ..default() }, stance: 0, entity: Entity::PLACEHOLDER, spinners: vec![], light: Entity::PLACEHOLDER,
                     data_light: false, flash: Entity::PLACEHOLDER, muzzle: Hardpoint { point: Vec3::ZERO, rot: Quat::IDENTITY }, shell: None,
                     fire_dir: Vec3::NEG_Z, grip: Vec3::ZERO, foregrip: None, left: false, in_hand: None, stow: [None; 3], second_hand: None, empty }
    }

    /// The one-slot types' `limit-weapon` too (pickup mode 0: a marine's rifle, the Hunter Lord's
    /// cannon), and that of the types that pick nothing up (mode 4: the hounds, the Seers).
    const MARINE: [[i64; 2]; 2] = [[1, 8], [8, 8]];
    const HUNTER_LORD: [[i64; 2]; 2] = [[2, 8], [8, 8]];
    const HOUND: [[i64; 2]; 2] = [[8, 8], [8, 8]];
    /// Each pickup mode with its types' slot classes (Brutus's are the ferals' too).
    const TYPES: [(i64, [[i64; 2]; 2]); 7] = [(0, MARINE), (0, HUNTER_LORD), (1, FLINT), (1, HAWK), (2, BRUTUS), (3, TEX), (4, HOUND)];

    /// #930, Reloaded's own: a character with one gun takes the new one into the slot in hand,
    /// whichever that is and whatever its classes, when one of its two slots takes the class. So a
    /// one-gun feral takes a cannon, a rifle and a cannon again into slot 1, where the game's table
    /// asks for slot 2 each time, which has no gun to switch to.
    #[test]
    fn a_one_gun_character_takes_it_into_the_slot_in_hand() {
        for (mode, classes) in TYPES {
            for class in 0..=WTYPE_NONE {
                let taken = class != WTYPE_NONE && classes.iter().flatten().any(|&c| c == class);
                for in_hand in [1, 2] {
                    let slot = pickup_slot(mode, classes, class, in_hand, [false, false]);
                    assert_eq!(slot, if taken { in_hand } else { 0 }, "mode {mode} {classes:?}, class {class}, slot {in_hand} in hand");
                }
            }
        }
        for class in [2, 1] {
            assert_eq!(pickup_slot(2, BRUTUS, class, 1, [false, false]), 1);
            assert_eq!(slot_for(2, BRUTUS, class, 1, [false, false]), 2, "the game's table");
        }
        assert_eq!(pickup_slot(2, BRUTUS, 0, 1, [false, false]), 0, "no pistol");
    }

    /// #930 leaves a character with two guns the game's table: every mode and class, either slot in
    /// hand, the slot is the one it was when the guns were counted with the one in hand among them.
    #[test]
    fn two_guns_keep_the_games_slots() {
        for (mode, classes) in TYPES {
            for class in 0..=WTYPE_NONE {
                for (in_hand, stowed) in [(1, [false, true]), (2, [true, false])] {
                    assert_eq!(pickup_slot(mode, classes, class, in_hand, stowed), slot_for(mode, classes, class, in_hand, [true, true]),
                               "mode {mode} {classes:?}, class {class}, slot {in_hand} in hand");
                }
            }
        }
        // (Brutus's cannon to slot 2 with slot 1 in hand, his rifle and Tex's either to the slot in hand)
        assert_eq!(pickup_slot(2, BRUTUS, 2, 1, [false, true]), 2);
        assert_eq!(pickup_slot(2, BRUTUS, 1, 1, [false, true]), 1);
        assert_eq!(pickup_slot(3, TEX, 2, 2, [true, false]), 2);
    }

    /// What the slot holders hold (FUN_0014d430, FUN_0014d450): not the gun in hand, nor an empty
    /// slot's stand-in.
    #[test]
    fn a_stowed_gun_is_not_the_one_in_hand_nor_a_stand_in() {
        let (gun, none) = (|| held(1, false), || held(1, true));
        assert_eq!(stowed(&[], 0), [false, false]);
        assert_eq!(stowed(&[gun()], 0), [false, false]);
        assert_eq!(stowed(&[gun(), gun()], 0), [false, true]);
        assert_eq!(stowed(&[gun(), gun()], 1), [true, false]);
        // (one gun and an empty slot: a zone's save, a pickup whose gun went)
        assert_eq!(stowed(&[none(), gun()], 1), [false, false]);
        assert_eq!(stowed(&[gun(), none()], 0), [false, false]);
        // (nothing in the hand, the one gun on the back)
        assert_eq!(stowed(&[none(), gun()], 0), [false, true]);
    }

    /// A body with no model and these guns, for what reads the guns alone (`can_take`, `start_use`,
    /// play.rs `start_switch`), and for what lights a character's parts (play_ships.rs's tests).
    pub(crate) fn body(weapons: Vec<HeldWeapon>) -> Loaded {
        let model = Character { bones: vec![], parent: vec![], bind_rows: vec![], bind_pos: vec![], parent_point: vec![], child_point: vec![],
                                inverse_bind: vec![], geosets: vec![], anims: vec![], face_anims: vec![], default_face: None, face: None,
                                hardpoints: default(), part_collision: default(), part_mass_centre: vec![], part_spheres: vec![], bounds: None };
        let seated = vehicle_seated::Body::new(&model, &Game::empty(default()), None, None, None, None);
        Loaded { index: 0, kind: 0, flesh: 0, root: Entity::PLACEHOLDER, joints: vec![], model, clips: default(), aim_chain: vec![], arm_chain: vec![], arm_aim: None,
                 mirror_arm: None, holsters: None, reach: None, feet: [0, 0], lift: 0.0, weapon_dropped: false, crouch_lift: default(),
                 foot_rest: [0.0; 2], foot_range: default(), footstep_type: 0, jump_sound: 0, ready_pc: (0.0, 0.0), ready_npc: (0.0, 0.0), weapons,
                 switch_clips: [None, None], reload_clips: [None, None], use_clips: [None, None], face_clips: [None, None], throw_clips: [None, None],
                 place_clips: [None, None], alert_clips: [None, None], throw_hand: None, skill_clips: default(), pose_clips: [None, None],
                 eat_clips: [None, None, None], special_clips: default(), blade_clips: default(), motions: default(), seated }
    }

    /// The controlled character of type `KIND` with these guns, slot `in_hand` (0 the first) in hand.
    pub(crate) fn armed(weapons: Vec<HeldWeapon>, in_hand: usize) -> Player {
        let mut p = Player::new(0);
        (p.kind, p.controlled, p.weapon, p.holding) = (KIND, true, in_hand, !weapons.is_empty());
        p.loaded = Some(body(weapons));
        p
    }

    /// The type `armed` makes, and the data with it alone: these slot classes and pickup mode.
    const KIND: u32 = 0x930;
    fn data(mode: i64, classes: [[i64; 2]; 2]) -> Game {
        let mut game = Game::empty(default());
        game.character_types.insert(KIND, bf_viewer::bf::character_type::CharacterType { slot_classes: classes, pickup_mode: mode, ..default() });
        game
    }

    /// The use a held X starts (#930): a one-gun feral's cannon (no use came of it before) and rifle to
    /// the slot in his hand, whether the list has one entry or a stand-in beside the gun; two guns as
    /// the game's table has them; and with nothing in the hand and a gun on the back the table too,
    /// which fills the hand's slot with a rifle and swaps the stowed gun for a cannon.
    #[test]
    fn a_held_x_starts_the_use_on_the_right_slot() {
        let feral = data(2, BRUTUS);
        let (gun, none) = (|| held(1, false), || held(1, true));
        let target = Entity::from_raw(930);
        let slot = |weapons: Vec<HeldWeapon>, in_hand: usize, class: i64| {
            let mut p = armed(weapons, in_hand);
            assert!(can_take(&p, &feral, class));
            start_use(&mut p, &feral, target, class, false);
            p.gun_use.map(|u| (u.target, u.slot))
        };
        for class in [2, 1] {
            assert_eq!(slot(vec![gun()], 0, class), Some((target, 0)), "one gun, class {class}");
            assert_eq!(slot(vec![gun(), none()], 0, class), Some((target, 0)), "the second slot empty, class {class}");
            assert_eq!(slot(vec![none(), gun()], 1, class), Some((target, 1)), "the first slot empty, class {class}");
        }
        assert_eq!(slot(vec![gun(), gun()], 0, 2), Some((target, 1)), "two guns: a cannon to slot 2");
        assert_eq!(slot(vec![gun(), gun()], 0, 1), Some((target, 0)), "two guns: a rifle to the slot in hand");
        assert_eq!(slot(vec![none(), gun()], 0, 1), Some((target, 0)), "an empty hand takes the rifle");
        assert_eq!(slot(vec![none(), gun()], 0, 2), Some((target, 1)), "the cannon goes to slot 2");
    }

    /// #946, Reloaded's own: a use started while an empty hand draws the stowed gun takes the slot the draw brings into the hand,
    /// so `step` has a switch to wait for and none back to the empty slot (which the switch refuses: 5 s with no fire and no
    /// switch). A switch between two guns keeps the slot it had.
    #[test]
    fn a_pickup_during_the_draw_takes_the_drawn_guns_slot() {
        let (gun, none) = (|| held(1, false), || held(1, true));
        let slot = |mode, classes, weapons: Vec<HeldWeapon>, in_hand: usize, class: i64| {
            let game = data(mode, classes);
            let mut p = armed(weapons, in_hand);
            p.switching = Some(Switching { to: 1 - in_hand, time: 0.0, dropped: false, grabbed: false });
            start_use(&mut p, &game, Entity::from_raw(946), class, false);
            p.gun_use.map(|u| u.slot)
        };
        for (mode, classes, class) in [(2, BRUTUS, 1), (2, BRUTUS, 2), (3, TEX, 1), (3, TEX, 2), (1, FLINT, 1), (1, FLINT, 0),
                                       (1, HAWK, 1), (1, HAWK, 0)] {
            assert_eq!(slot(mode, classes, vec![none(), gun()], 0, class), Some(1), "mode {mode}, class {class}: drawing slot 2");
            assert_eq!(slot(mode, classes, vec![gun(), none()], 1, class), Some(0), "mode {mode}, class {class}: drawing slot 1");
        }
        assert_eq!(slot(2, BRUTUS, vec![gun(), gun()], 0, 2), Some(1), "two guns: a cannon to slot 2, as before");
        assert_eq!(slot(2, BRUTUS, vec![gun(), gun()], 0, 1), Some(0), "two guns: a rifle to the slot in hand, as before");
    }

    /// #946: the "switch to <weapon>" hint names what the switch would draw (`switch_target`): not an empty slot's stand-in, which
    /// carries the next gun's name (the gun in hand's), and nothing where the key does nothing.
    #[test]
    fn the_switch_hint_names_a_gun_the_switch_draws() {
        let (gun, none) = (|| held(1, false), || held(1, true));
        assert_eq!(switch_target(&[gun(), gun()], 0), Some(1));
        assert_eq!(switch_target(&[gun(), gun()], 1), Some(0));
        assert_eq!(switch_target(&[none(), gun()], 0), Some(1), "an empty hand draws the gun on the back");
        for (weapons, in_hand) in [(vec![gun(), none()], 0), (vec![none(), gun()], 1), (vec![gun()], 0), (vec![], 0)] {
            assert_eq!(switch_target(&weapons, in_hand), None);
        }
    }

    /// #946: a release with an empty slot's stand-in in hand lets go of nothing: no lying gun, no sound, the stand-in kept for the
    /// grab to replace.
    #[test]
    fn a_release_with_nothing_in_hand_lets_go_of_nothing() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let stand_in = world.spawn((Transform::default(), GlobalTransform::default(), Visibility::Hidden)).id();
        let mut w = held(1, true);
        (w.entity, w.flash, w.light) = (stand_in, stand_in, stand_in);
        let mut p = armed(vec![w, held(1, false)], 0);
        p.holding = true;
        world.insert_resource(p);
        let let_go = |mut commands: Commands, mut p: ResMut<Player>, globals: Query<&GlobalTransform>| {
            let mut l = p.loaded.take().unwrap();
            release(&mut commands, &mut p, &mut l, &Game::empty(default()), &mut ammo::Reserve::with(&[]), &globals, false, false);
            p.loaded = Some(l);
        };
        world.run_system_once(let_go).expect("release");
        assert!(world.get_entity(stand_in).is_ok() && world.get::<LyingGun>(stand_in).is_none(), "nothing lies");
        let p = world.resource::<Player>();
        assert!(p.sound_queue.is_empty() && !p.holding && p.weapon_dirty);
        assert!(p.loaded.as_ref().is_some_and(|l| l.weapons[0].empty));
    }

    /// Who can take a gun (#930): a class neither slot takes is refused, and any to an unarmed
    /// character (or one with no body yet), but not to one whose only slot a pickup has left empty.
    #[test]
    fn an_unarmed_character_can_take_no_gun() {
        let marine = data(0, MARINE);
        assert!(can_take(&armed(vec![held(1, false)], 0), &marine, 1));
        assert!(!can_take(&armed(vec![held(1, false)], 0), &marine, 2));
        assert!(!can_take(&armed(vec![], 0), &marine, 1), "no weapon slot in use");
        assert!(can_take(&armed(vec![held(1, true)], 0), &marine, 1), "an emptied slot can be filled");
        let mut bodiless = armed(vec![], 0);
        bodiless.loaded = None;
        assert!(!can_take(&bodiless, &marine, 1));
        // (the types of mode 4 take none, whatever they hold)
        assert!((0..=WTYPE_NONE).all(|class| !can_take(&armed(vec![held(1, false)], 0), &data(4, HOUND), class)));
    }

    /// A gun another character is picking up is his from his use's start to his grab (#930,
    /// FUN_000bf1e0): not another gun, and not once he has it.
    #[test]
    fn a_gun_another_is_picking_up_is_his() {
        let (his, other) = (Entity::from_raw(1), Entity::from_raw(2));
        let mut m = armed(vec![held(1, false)], 0);
        assert!(!another_takes(&[], his) && !another_takes(std::slice::from_ref(&m), his));
        m.gun_use = Some(GunUse { target: his, ..GunUse::begun() });
        assert!(another_takes(std::slice::from_ref(&m), his));
        assert!(!another_takes(std::slice::from_ref(&m), other));
        m.gun_use.as_mut().unwrap().released = true;
        assert!(another_takes(std::slice::from_ref(&m), his), "his own gun let go, the new one not yet in his hand");
        m.gun_use.as_mut().unwrap().grabbed = true;
        assert!(!another_takes(std::slice::from_ref(&m), his));
    }

    /// A world with `p` controlled, holding the use key, and a gun of `class` lying in front of him (too near for anything
    /// between), `others` making the squad's other members from that gun; and the gun.
    fn lying_before(p: Player, mut game: Game, class: i64, others: impl Fn(Entity) -> Vec<Player>) -> (World, Entity) {
        let mut def = held(1, false).def;
        (def.weapon_type, def.magazine, def.display) = (class, 1, "gun".into());
        game.weapons.insert(KIND, def);
        let mut world = World::new();
        let at = p.position + Vec3::new(0.0, 0.0, -0.25);
        let gun = world.spawn((LyingGun { kind: KIND, clip: 1, name: 0 }, Transform::from_translation(at), Visibility::Visible)).id();
        world.insert_resource(Squad(others(gun)));
        world.insert_resource(GameData(game));
        world.insert_resource(Player { use_held: true, cam_yaw: 0.0, ..p });
        world.init_resource::<Guns>();
        world.init_resource::<Time>();
        (world, gun)
    }

    /// One frame of `use_target`, 100 ms on.
    fn use_frame(world: &mut World) {
        use bevy::ecs::system::RunSystemOnce;
        world.resource_mut::<Time>().advance_by(std::time::Duration::from_millis(100));
        // (play_usables.rs `target` runs before it every frame and leaves no target without a panel)
        world.insert_resource(UsePanel::default());
        world.run_system_once(use_target).expect("use_target");
    }

    /// `use_target` over half a second of X held (`lying_before`): the prompt and the ring's colour of the first frame, and the slot
    /// of the pickup it has started.
    fn asked(p: Player, game: Game, class: i64, others: impl Fn(Entity) -> Vec<Player>) -> (Option<Prompt>, Option<RingColour>, Option<usize>) {
        let (mut world, gun) = lying_before(p, game, class, others);
        let mut first = None;
        for _ in 0..5 {
            use_frame(&mut world);
            let panel = world.resource::<UsePanel>();
            first.get_or_insert((panel.prompt.clone(), panel.target.map(|_| panel.ring.colour)));
        }
        let (prompt, ring) = first.unwrap();
        (prompt, ring, world.resource::<Player>().gun_use.as_ref().filter(|u| u.target == gun).map(|u| u.slot))
    }

    /// What else offers the use key (`UseOffers`) has its turn after the lying guns and before all that is ordered after `use_target`:
    /// its prompt is on the panel for that, and a gun's stays where there is one.
    #[test]
    fn what_else_offers_the_use_key_comes_before_what_follows() {
        #[derive(Resource, Default)]
        struct Drawn(Option<Prompt>);
        let offered = || Some(Prompt::Special { glyph: true, text: "to close the door.".into() });
        let (mut world, gun) = lying_before(armed(vec![held(1, false)], 0), data(0, MARINE), 1, |_| vec![]);
        world.init_resource::<Drawn>();
        let mut offers = Schedule::new(UseOffers);
        offers.add_systems(move |mut panel: ResMut<UsePanel>| {
            if panel.prompt.is_none() {
                panel.prompt = offered();
            }
        });
        world.add_schedule(offers);
        let mut update = Schedule::default();
        update.add_systems((use_target, (|panel: Res<UsePanel>, mut drawn: ResMut<Drawn>| drawn.0 = panel.prompt.clone()).after(use_target)));
        let mut frame = |world: &mut World| {
            // (play.rs `doors` clears the panel each frame)
            world.insert_resource(UsePanel::default());
            update.run(world);
            world.resource::<Drawn>().0.clone()
        };
        assert!(matches!(frame(&mut world), Some(Prompt::Swap { .. })), "the gun's own");
        world.despawn(gun);
        assert_eq!(frame(&mut world), offered());
    }

    /// #946, Reloaded's own: a pickup under way on a lying gun holds its vanish timer, a squad member's as his does, and one that
    /// ends without the grab leaves it running on where it was, so the gun goes when its time is out, and a new round's sweep takes
    /// it. The game zeroes the timer at the use's start (FUN_00121670) and sets it nowhere again.
    #[test]
    fn an_abandoned_pickup_still_lets_the_gun_vanish() {
        use bevy::ecs::system::RunSystemOnce;
        let (mut world, gun) = lying_before(armed(vec![held(1, false)], 0), data(2, BRUTUS), 1, |_| vec![]);
        world.entity_mut(gun).insert(Vanish(5.0));
        let left = |world: &World| world.get::<Vanish>(gun).map(|v| v.0);
        let tick = |world: &mut World| {
            world.resource_mut::<Time>().advance_by(std::time::Duration::from_millis(100));
            world.run_system_once(vanish).expect("vanish");
        };
        // (as the schedule: `use_target` before the characters' step, `vanish` after it; 4 s of it, the use's own timeout aside)
        for _ in 0..40 {
            use_frame(&mut world);
            world.run_system_once(vanish).expect("vanish");
        }
        assert!(world.resource::<Player>().gun_use.as_ref().is_some_and(|u| u.target == gun), "the use is under way");
        let kept = left(&world).expect("the gun keeps its timer through the use");
        assert!(kept > 4.0, "held from the use's start, not run down over its 4 s: {kept}");
        // (a squad member's use holds it the same: control passed on mid-use)
        let mut member = armed(vec![held(1, false)], 0);
        member.gun_use = world.resource_mut::<Player>().gun_use.take();
        world.insert_resource(Squad(vec![member]));
        for _ in 0..20 {
            tick(&mut world);
        }
        assert_eq!(left(&world), Some(kept));
        // abandoned (a death, a timeout: the use goes without the grab): it runs on from where it was, and goes at its time
        world.resource_mut::<Squad>().0.clear();
        tick(&mut world);
        assert!((left(&world).unwrap() - (kept - 0.1)).abs() < 1e-4);
        for _ in 0..60 {
            tick(&mut world);
        }
        assert!(world.get_entity(gun).is_err(), "gone");
        // and the sweep of a new round takes one abandoned with time left
        let (mut world, gun) = lying_before(armed(vec![held(1, false)], 0), data(2, BRUTUS), 1, |_| vec![]);
        world.entity_mut(gun).insert(Vanish(5.0));
        for _ in 0..5 {
            use_frame(&mut world);
        }
        world.resource_mut::<Player>().gun_use = None;
        assert_eq!(round_sweep(&mut world), 1);
        assert!(world.get_entity(gun).is_err(), "swept");
    }

    /// What a held X does at a lying gun (#930): a one-gun feral is offered a cannon and a rifle and
    /// swaps the gun in his hand, a pistol is refused in words with the red ring; an unarmed marine is
    /// refused a rifle the same way; and a gun another character is picking up is no target, no prompt,
    /// no ring, no use, until he has it in his hand.
    #[test]
    fn a_held_x_at_a_lying_gun() {
        let feral = || armed(vec![held(1, false)], 0);
        let swap = Some(Prompt::Swap { name: "gun".into(), shots: None });
        let refused = |p: &Player, game: &Game| Some(Prompt::Refuse { who: character_name(p, game), name: "gun".into() });
        for class in [2, 1] {
            assert_eq!(asked(feral(), data(2, BRUTUS), class, |_| vec![]), (swap.clone(), Some(RingColour::Usable), Some(0)), "class {class}");
        }
        assert_eq!(asked(feral(), data(2, BRUTUS), 0, |_| vec![]), (refused(&feral(), &data(2, BRUTUS)), Some(RingColour::Refused), None));
        let unarmed = || armed(vec![], 0);
        assert_eq!(asked(unarmed(), data(0, MARINE), 1, |_| vec![]), (refused(&unarmed(), &data(0, MARINE)), Some(RingColour::Refused), None));
        let on_it = |grabbed: bool| move |gun: Entity| {
            let mut m = armed(vec![held(1, false)], 0);
            m.gun_use = Some(GunUse { target: gun, grabbed, ..GunUse::begun() });
            vec![m]
        };
        assert_eq!(asked(feral(), data(2, BRUTUS), 2, on_it(false)), (None, None, None));
        assert_eq!(asked(feral(), data(2, BRUTUS), 2, on_it(true)), (swap, Some(RingColour::Usable), Some(0)));
    }

    /// A switch never draws an empty slot (#930; the game's FUN_00122da0, FUN_00122940 and
    /// FUN_00122b20 ask the slot holders for a gun), by the key or a script's CT_TOGGLE_WEAPON: no
    /// sound, no weapon list, no switch. An empty hand draws the gun on the back, and two guns switch
    /// as ever.
    #[test]
    fn a_switch_never_draws_an_empty_slot() {
        let (gun, none) = (|| held(1, false), || held(1, true));
        for (weapons, in_hand) in [(vec![gun(), none()], 0), (vec![none(), gun()], 1), (vec![gun()], 0), (vec![], 0)] {
            let mut p = armed(weapons, in_hand);
            let l = p.loaded.take().unwrap();
            assert!(!start_switch(&mut p, &l));
            p.loaded = Some(l);
            assert!(!toggle_weapon(&mut p) && p.loaded.is_some());
            assert!(p.sound_queue.is_empty() && p.switch_sound_in < 0.0, "a sound");
            assert_eq!((p.weapon, p.hud_list, p.switching.is_some()), (in_hand, 0.0, false));
        }
        for (weapons, in_hand, to) in [(vec![none(), gun()], 0, 1), (vec![gun(), gun()], 0, 1), (vec![gun(), gun()], 1, 0)] {
            let mut p = armed(weapons, in_hand);
            assert!(toggle_weapon(&mut p));
            // (these bodies have no switch clip: the other gun is in the hand at once)
            assert_eq!((p.weapon, p.hud_list, p.sound_queue.len()), (to, HUD_LIST_TIME, 1));
        }
    }

    /// The first draw (play.rs `first_drawn`, FUN_00123fa0): slot 1 when it holds a gun, else slot 2.
    #[test]
    fn the_first_draw_takes_the_first_gun() {
        let (gun, none) = (|| held(1, false), || held(1, true));
        assert_eq!(first_drawn(&[gun(), gun()]), 0);
        assert_eq!(first_drawn(&[gun(), none()]), 0);
        assert_eq!(first_drawn(&[none(), gun()]), 1);
        assert_eq!(first_drawn(&[none()]), 0);
        assert_eq!(first_drawn(&[]), 0);
    }

    /// The stance a taken gun is held in (#930): for a one-gun Flint or Hawk, whose stances are their
    /// slots', the one of the slot its class belongs to; wherever the game's table puts a gun, and for
    /// every other type, the slot it goes to.
    #[test]
    fn a_gun_in_the_other_classes_slot_keeps_its_stance() {
        let stance = |mode, classes, class, slot| stance_for(mode, class, stance_slot(mode, classes, class, slot));
        assert_eq!([0, 1].map(|slot| stance(1, FLINT, 1, slot)), [0, 0], "Flint's rifle, in either slot");
        assert_eq!([0, 1].map(|slot| stance(1, FLINT, 0, slot)), [1, 1], "her pistol");
        assert_eq!([0, 1].map(|slot| stance(1, HAWK, 1, slot)), [1, 1], "Hawk's rifle");
        for (mode, classes) in TYPES {
            for class in (0..WTYPE_NONE).filter(|&c| takes_class(mode, classes, c)) {
                for (in_hand, stowed) in [(1, [false, true]), (2, [true, false])] {
                    let slot = pickup_slot(mode, classes, class, in_hand, stowed) - 1;
                    assert_eq!(stance_slot(mode, classes, class, slot), slot, "mode {mode}, class {class}: two guns, as before");
                }
            }
        }
        // (by the class for the ferals: a cannon in slot 1 low in both hands, a rifle in the first stance)
        assert_eq!((stance(2, BRUTUS, 2, 0), stance(2, BRUTUS, 1, 0)), (1, 0));
    }

    /// The demo's Kingman class (#410) takes a pickup into the slot in his hand, slot 2 too (where
    /// his data's mode 0 sends every pickup to slot 1), and mid-switch into the slot the switch draws.
    #[test]
    fn kingman_replaces_the_pistol_in_his_hand() {
        assert_eq!(slot_for(0, [[0, 8], [8, 8]], 0, 2, [true, true]), 1, "the data's rule");
        assert_eq!(slot_in_hand(0, None), 1);
        assert_eq!(slot_in_hand(1, None), 2);
        assert_eq!(slot_in_hand(0, Some(1)), 2);
    }

    /// The walk-over's ammo types are what the slots hold (FUN_00122ed0): between a release and
    /// its grab the emptied slot's gun doesn't count (#17 review 2: a full stack's "(full)" line
    /// every frame over the gun just dropped).
    #[test]
    fn an_emptied_slot_uses_no_ammo() {
        let guns = [held(2, false), held(1, true)];
        assert_eq!(slot_ammo(guns.iter()), vec![2]);
        assert_eq!(slot_ammo([held(1, false)].iter()), vec![1]);
    }

    /// A gun a pickup has grabbed is gone for the walk-over that frame, though its entity waits
    /// for the frame's commands (#17 review 1: the #61 recreation with 10 rounds in reserve read
    /// "6 / 16", the L-Shot-50's 6 taken twice); a gun without rounds or hidden isn't there either.
    #[test]
    fn a_grabbed_gun_is_gone_for_the_walk_over() {
        let (a, b) = (Entity::from_raw(1), Entity::from_raw(2));
        let gun = LyingGun { kind: 0, clip: 6, name: 0 };
        assert!(walkable(a, &gun, Visibility::Inherited, &[b]));
        assert!(!walkable(a, &gun, Visibility::Inherited, &[a]));
        assert!(!walkable(a, &LyingGun { clip: -1, ..gun }, Visibility::Inherited, &[]));
        assert!(!walkable(a, &gun, Visibility::Hidden, &[]));
    }

    /// The clip holds the character where it stands while it plays, when its overlay says so
    /// (h_f6a410e6, FUN_001195c0; #293): not before it starts (the switch before it moves
    /// freely), nor once it's over, nor for an overlay without the flag.
    #[test]
    fn the_clip_holds_the_character_while_it_plays() {
        let clip = |holds| PickupClip { overlay: OverlayClip { clip: 0, duration: 1.0, events: vec![], mask: vec![], upper: vec![], whole: vec![] },
                                        name: String::new(), speed: 1.0, release: 0.2, grab: 0.6, holds };
        let mut u = GunUse { target: Entity::PLACEHOLDER, slot: 0, class: 1, timeout: USE_TIMEOUT, clip: None, time: 0.0, released: false,
                             grabbed: false, release_due: false, grab_due: false };
        assert!(!u.holds_still());
        u.clip = Some(clip(true));
        assert!(u.holds_still());
        u.time = 0.99;
        assert!(u.holds_still());
        u.time = 1.0;
        assert!(!u.holds_still());
        u.time = 0.5;
        u.clip = Some(clip(false));
        assert!(!u.holds_still());
    }

    /// FUN_00121ac0's slot: Flint's pistol to slot 2 and rifle to 1; Brutus's cannon to 2 and rifle
    /// to the slot in hand; Tex's either to the slot in hand.
    #[test]
    fn a_gun_goes_to_its_slot() {
        let both = [true, true];
        assert_eq!(slot_for(1, FLINT, 0, 1, both), 2);
        assert_eq!(slot_for(1, FLINT, 1, 2, both), 1);
        assert_eq!(slot_for(1, HAWK, 0, 2, both), 1);
        assert_eq!(slot_for(2, BRUTUS, 2, 1, both), 2);
        assert_eq!(slot_for(2, BRUTUS, 1, 2, both), 2);
        assert_eq!(slot_for(2, BRUTUS, 0, 1, both), 0);
        assert_eq!(slot_for(3, TEX, 1, 1, both), 1);
        assert_eq!(slot_for(3, TEX, 2, 2, both), 2);
        assert_eq!(slot_for(3, TEX, 2, 1, [false, false]), 2);
    }

    /// FUN_00121920's motion types: Tex's DROP_<hand>_PICKUP_<picked> (take11: MK-ASLT in hand,
    /// L-Shot-50 picked: 16 DROP_RIFLE_PICKUP_RIFLE), Brutus's 33 for either slot, Flint's and
    /// Hawk's 33 / 34 by the slot.
    #[test]
    fn the_clip_follows_the_mode() {
        assert_eq!(pickup_motion(3, 1, 1, 1, 1), 16);
        assert_eq!(pickup_motion(3, 1, 1, 1, 2), 15);
        assert_eq!(pickup_motion(3, 2, 2, 2, 1), 14);
        assert_eq!(pickup_motion(3, 2, 2, 2, 2), 13);
        assert_eq!(pickup_motion(2, 2, 2, 1, 2), 33);
        assert_eq!(pickup_motion(2, 1, 1, 1, 1), 33);
        assert_eq!(pickup_motion(1, 1, 1, 1, 1), 33);
        assert_eq!(pickup_motion(1, 2, 2, 0, 0), 34);
        // the target not in hand: types no squad set defines
        assert_eq!(pickup_motion(1, 2, 1, 1, 0), 20);
        assert_eq!(pickup_motion(3, 2, 1, 1, 2), 18);
    }

    /// #299: a swap moves rounds and makes none. Swapping back and forth over the same two guns
    /// (release_weapon's `release_rounds`, grab_weapon's `grab_rounds`), with the walk-over's
    /// take and some firing between, keeps the clip in hand, the lying gun's and the reserve
    /// adding up to what they did: with room in the stack, with the stack full (the gun let go
    /// keeps what it can't take), for a type without an ammo item (the LZRs: no reserve, the
    /// clips go with the guns) and with the lying clip already full (no reload).
    #[test]
    fn the_swap_moves_rounds() {
        // (ammo-type, its clip size, whether the level has its ammo item, the reserve's rounds
        // and stack limit, the clips in hand and lying)
        for (ammo_type, size, stacked, have, limit, hand, lying) in
            [(2, 48, true, 30, 600, 44, 20), (2, 48, true, 600, 600, 48, 48), (2, 48, true, 590, 600, 40, 7), (11, 99, false, 0, 0, 50, 99),
             (1, 6, true, 0, 50, 6, 6)] {
            let stacks = [(ammo_type, have, limit)];
            let mut reserve = ammo::Reserve::with(if stacked { &stacks[..] } else { &[] });
            let (mut hand, mut lying) = (hand, lying);
            let total = |hand: i64, lying: i64, reserve: &ammo::Reserve| hand + lying + reserve.get(ammo_type);
            let mut start = total(hand, lying, &reserve);
            for k in 0..12 {
                // a few rounds fired between swaps leave the count
                if k % 4 == 2 {
                    let shots = hand.min(5);
                    hand -= shots;
                    start -= shots;
                }
                // the swap: the gun in hand let go, the lying one taken
                let dropped = release_rounds(&mut reserve, ammo_type, hand, stacked);
                assert!((0..=hand).contains(&dropped));
                hand = grab_rounds(&mut reserve, ammo_type, lying, size, !stacked, stacked);
                assert!(hand <= size.max(lying));
                lying = dropped;
                assert_eq!(total(hand, lying, &reserve), start, "type {ammo_type}, swap {k}");
                // standing on it: the walk-over takes the lying gun's rounds as far as the stack has room
                if stacked && k % 3 == 1 {
                    lying -= reserve.add(ammo_type, lying);
                    assert_eq!(total(hand, lying, &reserve), start, "type {ammo_type}, walk-over after swap {k}");
                }
            }
        }
        // a full lying clip takes nothing from the reserve; an empty one what it lacks
        let mut reserve = ammo::Reserve::with(&[(2, 30, 600)]);
        assert_eq!(grab_rounds(&mut reserve, 2, 48, 48, false, true), 48);
        assert_eq!(reserve.get(2), 30);
        assert_eq!(grab_rounds(&mut reserve, 2, 0, 48, false, true), 30);
        assert_eq!(reserve.get(2), 0);
        // the stack full: the gun let go keeps its rounds
        let mut reserve = ammo::Reserve::with(&[(2, 595, 600)]);
        assert_eq!(release_rounds(&mut reserve, 2, 48, true), 43);
        assert_eq!(reserve.get(2), 600);
    }

    /// #946: a body made again holds a one-gun Flint's or Hawk's gun in the stance of its class's slot, whichever slot the list has
    /// it in (`stance_slot`, `spawn_unit`), as her pickup held it. Ignored: it needs the game's data (BF_DATA_DIR, else
    /// ../Brute Force/data); run it with `cargo test --bin bf_play -- --ignored a_new_body_holds_a_one_gun`.
    #[test]
    #[ignore = "needs the game's data"]
    fn a_new_body_holds_a_one_gun_characters_gun_by_its_class() {
        use bevy::ecs::world::CommandQueue;
        let dir = std::env::var_os("BF_DATA_DIR").map(std::path::PathBuf::from).unwrap_or_else(|| "../Brute Force/data".into());
        let mut game = Game::load(&dir).expect("the game's data");
        // (m02_b's level data defines the guns of the squad's common types)
        game.load_level(&dir, "m02_b").expect("m02_b");
        // (Flint's rifle and pistol, Hawk's pistol and rifle: the stance by the class's slot, Flint's rifle 0 and Hawk's 1)
        for (character, class, stance) in [(1, 1, 0), (1, 0, 1), (2, 0, 0), (2, 1, 1)] {
            let loadout = inventory_of(&Player::new(character), &game, false);
            let gun = *loadout.iter().find(|&w| game.weapons.get(w).is_some_and(|d| d.weapon_type == class)).expect("the loadout's gun");
            for list in [vec![gun, 0], vec![0, gun]] {
                let mut p = Player::new(character);
                p.enemy.weapons = Some(list.clone());
                let (mut meshes, mut materials, mut images, mut bindposes) = (Assets::default(), Assets::default(), Assets::default(),
                                                                              Assets::default());
                let mut assets = ModelAssets { meshes: &mut meshes, materials: &mut materials, images: &mut images, bindposes: &mut bindposes };
                let (world, mut queue) = (World::new(), CommandQueue::default());
                spawn_unit(&mut Commands::new(&mut queue, &world), &mut p, &mut game, &mut assets);
                let l = p.loaded.expect("a body");
                let gun = l.weapons.iter().find(|w| !w.empty).expect("its gun");
                assert_eq!(gun.stance, stance, "character {character}, class {class}, {list:?}");
            }
        }
    }

    /// X's press arms the pickup's hold and its release disarms it; after a ride or a turret's session (#826's review,
    /// `Guns::hold_over`) the use key held through its end arms nothing until it is let go and pressed again, whether the session's
    /// frames left X up (a ride: the parked body reads no use key) or down and armed (a turret taken over by the press's own hold).
    #[test]
    fn the_use_key_held_out_of_a_ride_arms_no_pickup() {
        let mut g = Guns::default();
        g.button(true);
        assert!(g.armed, "a press arms");
        g.button(true);
        assert!(g.armed, "held: still armed");
        g.button(false);
        assert!(!g.armed, "let go: disarmed");
        // (a ride: X up through it; then the E that gets out is held on)
        g.button(false);
        g.hold_over();
        for _ in 0..30 {
            g.button(true);
            assert!(!g.armed && g.held == 0.0, "held on out of the ride: nothing");
        }
        g.button(false);
        g.button(true);
        assert!(g.armed, "let go and pressed again: a press");
        // (a turret taken over while X was held: the press armed it and the session's frames kept X down; the E held on past the
        // release arms nothing)
        let mut t = Guns::default();
        t.button(true);
        assert!(t.armed);
        t.hold_over();
        t.button(true);
        assert!(!t.armed, "the take-over's arming is gone with the session");
        // (without the hold-over the ride's case arms at once: the trap it closes)
        let mut v = Guns::default();
        v.button(false);
        v.button(true);
        assert!(v.armed);
    }
}
