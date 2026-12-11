//! The edge of a map made with the map editor's CREATE LEVEL (#674): such a map is its ground and
//! nothing round it, and what goes over the ground's edge falls. The product owner's choice, a drop
//! at the edge over an invisible wall or a dark floor round it (#674). **Demo-own**: the game has no
//! map editor, and its levels' terrain runs on behind their mountains with no edge of its own
//! (maps/holes.md), so the rules and the depths here are the demo's.
//!
//!  - **Where**: the flat test map with a bare floor (#309, play.rs `bare_floor`: CREATE LEVEL, a map
//!    file saved from one, a level switch onto one) and the editor's ground (#194). Its arena ends at
//!    the ground's edge (`Arena::set_ground`'s `ends`, `Arena::edge`): past it there's no floor's
//!    plane to stand on, come down on or meet with a ray, and the plane isn't drawn
//!    (play_editor_ground.rs `draw_ground`). A bare map with no ground (the ground tool's "No
//!    ground") has the whole plane back, as before. The test map with a ground (TEST LEVEL) and the
//!    levels are as they were.
//!  - **Characters** (play.rs `update_player`'s ground loop): one that walks, runs or is thrown over
//!    the edge falls (the floor past it is VOID_FLOOR, far down: it walks off a ledge, JUMP_FALL, as
//!    off any other), and dies DEATH_DEPTH under the floor (`fell_to_death`). The controlled one dies
//!    as from any other kill: the death camera, the hand-over to the next member, the test map's
//!    respawn (play_testsquad.rs `fresh`, brought onto the ground). A falling character's place has the
//!    void floor's height (its height over it apart, as in any fall): a dead one's is put where its body
//!    is (`settle_body`), and the hand-over measures a living one where its body is and a dead one at its
//!    place (play_orders.rs `body_at`). Its death makes no blood and no death splash (`died_falling`).
//!  - **The AI** doesn't walk off: past the edge there's no floor under it and nothing for its drop
//!    probe to meet, so the demo's stand-ins for its routes hold it there (play.rs: no floor under it;
//!    `ledge_ahead`, and #539's `ledge_slide` along the edge; nav/ledge-stop.md). One the AI steers
//!    found standing past the edge, beyond the ledge's grace, with nothing under it (a squad put in
//!    formation round the floor's middle before a map file's ground came: the back rank is past a
//!    16 m ground's edge) is put on the ground inside it (`put_on_ground`).
//!  - **Where the squad is put**: F5's spot (play_editor.rs `fresh_squad`: the edit camera flown out
//!    over the void), a formation place (play.rs `place_in_formation`) and the test map's respawn
//!    (play_testsquad.rs `fresh`) are brought onto the ground from past the edge (`onto_ground`).
//!  - **What lies past the edge** falls too: a loose pickup or gun at rest there (put down before the
//!    ground was made smaller, or come to rest with its middle over the edge) is set moving
//!    (play_pickups.rs `physics`), and an NPC made again from a map file there is put on the ground
//!    inside the edge (play_testtools.rs, as the squad is).
//!  - **What's taken out**: a grenade, or a loose pickup or gun under OUT_OF_WORLD (-500 m: the
//!    game's 0x3a5524, under which a game object's update refuses it, FUN_00157c40) is taken out of
//!    the world (`fallen_out`; on such a map only what went over the edge gets that deep, wherever it
//!    drifted): a grenade with no blast (play_grenade.rs `fly_grenades`), a pickup or gun despawned
//!    (play_pickups.rs `physics`, then `take_pickups`). A thrown grenade falls on unarmed: its fuse
//!    counts from its first contact. A body goes sooner, BODY_DEPTH under the floor, as a vaporised one
//!    is (no ragdoll, its model hidden: `take_out_fallen_body`, `Player::vaporised`): the game's -500 m
//!    isn't a dead character's (FUN_00157c40 leaves one out), and the ragdoll slows down in a long fall
//!    (play_ragdoll.rs), so a body took minutes to reach it. Until then its floor past the edge is the
//!    void's (`void_under`, play_ragdoll.rs `floor_under`), so it makes no thud in the air.
//!  - **The hummer** can't be put on such a map: the editor places none (#662), and play_vehicles.rs's
//!    come from a level's placements. Its own out-of-world rule is play_driving.rs's (`OUT_OF_WORLD`).
//!  - **No systems**: what's here is called from the systems that move each thing, so the schedule is
//!    the one it was without the module (a system added to `Update` can move unrelated ones: play.rs
//!    `BARE_FLOOR`, testtools/captures.md).
//!
//! Test hook: BF_EDGE_LOG=1 prints a line for each thing the edge deals with: a character put on the
//! ground from past it, one dead under it, a body, grenade, pickup or gun taken out.

use super::*;

/// How far (m) under the floor's height (play.rs GROUND) a character that went over the edge dies
/// (`fell_to_death`): **a guess**, #674's example of 20 m, about 1.5 s into the fall at the game's
/// gravity (play.rs GRAVITY, 18 m/s^2). The game has no such death: its world has no edge, and a
/// living character under OUT_OF_WORLD hangs there (FUN_0011caa0 returns before its physics step,
/// maps/holes.md). The editor's deepest pit is 25 m under the floor (play_editor_ground.rs
/// DEPTH_RANGE), but that one is on the ground, and this is past its edge alone.
pub(super) const DEATH_DEPTH: f32 = 20.0;

/// How far (m) under the floor's height (play.rs GROUND) a body on a map that ends at its ground is
/// taken out (`take_out_fallen_body`; only one that went over the edge gets there, the ground's pits
/// being 25 m deep at most): **a guess**, the demo's own, deep enough that its fall is seen and the
/// body is far down when it goes (the death camera stays where the character died, play_camera.rs
/// `update_dead`, so the dead one's own view has lost it by then). Not OUT_OF_WORLD: the game's
/// -500 m leaves a dead character out (FUN_00157c40 takes a body out by its vanish timer instead,
/// 3 s outside a mission, FUN_00115d50), and the demo's ragdoll slows down in a long fall
/// (BF_RAGDOLL_LOG: a body that died 20 m down at 27.6 m/s was 100 m down 4 s later and 270 m down
/// 16 s later, then fell at about 1.7 m/s, at -340 m a minute after its death).
pub(super) const BODY_DEPTH: f32 = 100.0;

/// The floor's height past the edge (play.rs `floor_y`, and the ground loop's floor for a character
/// there): the demo's, twice OUT_OF_WORLD's depth, so whatever falls past the edge is taken out
/// (`fallen_out`) before it could come down on it.
pub(super) const VOID_FLOOR: f32 = 2.0 * driving::OUT_OF_WORLD;

/// How far inside the edge (m) a character brought onto the ground from past it stands
/// (`onto_ground`): the demo's, more than a body's radius (BODY_RADIUS, 0.4 m), so its circle is on
/// the ground; no more than half the ground's width.
const INSET: f32 = 1.0;

/// The floor's height at (x, z) past the edge of `a`, a map that ends at its ground: VOID_FLOOR. None
/// on the ground, and anywhere on any other map. Where play.rs `floor_y` and the ground loop find no
/// floor.
pub(super) fn void_at(a: &world::Arena, x: f32, z: f32) -> Option<f32> {
    a.past_edge(x, z).then_some(VOID_FLOOR)
}

/// The floor under any point of `a`, a map that ends at its ground, that has nothing else under it
/// (past the edge, or under the ground): VOID_FLOOR. None on any other map. A ragdoll's, where the
/// arena has no floor under a point (play_ragdoll.rs `floor_under`): its own fallback is the floor its
/// character died over, so a body thrown over the edge, or dead in the fall there (`settle_body`),
/// came down on it in the air (its thud, `Ragdoll::landed`).
pub(super) fn void_under(a: &world::Arena) -> Option<f32> {
    a.edge().map(|_| VOID_FLOOR)
}

/// Where feet at (x, z) past the edge of the current map, if it ends at its ground, are brought onto
/// it: the nearest point INSET inside the edge (or the ground's middle, for a ground narrower than
/// twice that), standing on what's there for `body` (play.rs `stand_y`: the ground's terrain, or a
/// floor on it). None on the ground, or on any other map.
pub(super) fn onto_ground(at: Vec2, body: world::Body) -> Option<Vec3> {
    let (lo, hi) = world::arena().filter(|a| a.past_edge(at.x, at.y)).and_then(|a| a.edge())?;
    let inset = Vec2::splat(INSET).min((hi - lo) * 0.5);
    let xz = at.clamp(lo + inset, hi - inset);
    let to = Vec3::new(xz.x, stand_y(xz.x, xz.y, GROUND + STEP_UP, body), xz.y);
    log(None, &format!("({:.2}, {:.2}) is past the edge: brought onto the ground at {to:.2}", at.x, at.y));
    Some(to)
}

/// Puts `u`, one the AI steers with no floor under its move, on the ground inside the edge
/// (`onto_ground`), standing there, if where it stood is past the edge of `a`, a map that ends at its
/// ground, by more than a ledge holds a body up (play.rs LEDGE_GRACE x BODY_RADIUS, 0.32 m:
/// `Arena::floor_around`): a squad put in formation round the floor's middle before a map file's
/// ground came, which the ground loop's hold (play.rs `update_player`) would keep standing on nothing.
/// One nearer the edge (control taken from it as it stood at the edge in the grace) is held there,
/// as at any ledge. Whether it was put on the ground.
pub(super) fn put_on_ground(a: &world::Arena, u: &mut Player) -> bool {
    let Some((lo, hi)) = a.edge() else { return false };
    let grace = Vec2::splat(LEDGE_GRACE * BODY_RADIUS);
    if !(u.prev_xz.cmplt(lo - grace).any() || u.prev_xz.cmpgt(hi + grace).any()) {
        return false;
    }
    let Some(to) = onto_ground(u.prev_xz, world::Body::Character) else { return false };
    log(Some(u.sim_time), &format!("{} stood past the edge at ({:.2}, {:.2}), {:.2} m, with nothing under it: put on the ground at {to:.2}",
                                   unit_name(u), u.prev_xz.x, u.prev_xz.y, u.position.y + GROUND));
    u.position = to - Vec3::Y * GROUND;
    u.prev_xz = to.xz();
    u.height = 0.0;
    u.vy = 0.0;
    u.fall_from = to.y;
    u.was_air = false;
    true
}

/// Whether `u`, a living character on the map `a`, went over the edge of a map that ends at its
/// ground and died DEATH_DEPTH under the floor: from a fall with no landing (`Cause::fall`,
/// `enemies::lethal`: its hit points and a stamina shield's), and through the invincibility switch
/// too (`invincible::deliberately`: out of the world, nothing holds it, play_invincible.rs). No blood:
/// nothing hit it. Its place is put where its body is (`settle_body`), and the body falls on (the
/// ragdoll keeps its fall, play.rs `death_velocity`) until `take_out_fallen_body` takes it. Not when
/// the hit refuses the kill (play.rs `take_hit`: a cutscene has the world): it falls on, the kill
/// asked again each frame it's down there.
pub(super) fn fell_to_death(a: &world::Arena, u: &mut Player, game: &Game) -> bool {
    let feet = u.position.y + GROUND + u.height.max(0.0);
    if feet >= GROUND - DEATH_DEPTH || !a.past_edge(u.position.x, u.position.z) {
        return false;
    }
    let at = Vec3::new(u.position.x, feet, u.position.z);
    let (bled, all) = (u.blood.len(), enemies::lethal(u));
    invincible::deliberately(|| hurt(u, game, all, chatter::Cause::fall(FALL_DAMAGE_TYPE), Vec3::ZERO, at, -1));
    u.blood.truncate(bled);
    if !u.dead {
        return false;
    }
    settle_body(u);
    log(Some(u.sim_time), &format!("{} fell past the edge to {at:.2}, {DEATH_DEPTH} m under the floor: dead", unit_name(u)));
    true
}

/// Puts the place of `u`, a character dead past the edge of a map that ends at its ground, where its
/// body went down: falling there its place's height was the void floor's (VOID_FLOOR, 1000 m down),
/// its height over that floor apart (play.rs `update_player`: an airborne character's), and a dead
/// one's place stays as it died, so through the death camera's 4 s the hand-over (play_orders.rs
/// `hand_over`), the squad's sounds (play.rs `play_sounds`) and the chatter's gates (play_chatter.rs)
/// had it 1000 m down. Its height goes into its place's (0 after): where it's drawn and where its
/// ragdoll starts stay the same (play.rs `update_player`'s bodies). At the death (`fell_to_death`), and
/// each frame for one killed in the fall there by anything else (play.rs's bodies). Nothing for a body
/// on the ground, or on any other map.
pub(super) fn settle_body(u: &mut Player) {
    if !u.dead || u.height <= 0.0 || !world::arena().is_some_and(|a| a.past_edge(u.position.x, u.position.z)) {
        return;
    }
    u.position.y += u.height;
    u.height = 0.0;
}

/// Whether `u` is dead from a fall past the edge of a map that ends at its ground: dead, its place
/// past the edge and its feet DEATH_DEPTH or more under the floor's height (`fell_to_death`'s death;
/// its place is its body's by then, `settle_body`). Its death makes no splash (play_fx.rs `spawn_fx`,
/// as a death by a liquid makes none): nothing hit it ("no blood", #674), and nothing is under it for
/// the splash's splats. Before `settle_body` the splash was there too, 1000 m down at the place's
/// height, out of sight; settled, it showed in the death camera for about 0.4 s (#674's review). A
/// death from a hit in the fall's first 20 m makes the hit's blood as anywhere.
pub(super) fn died_falling(u: &Player) -> bool {
    let feet = u.position.y + GROUND + u.height.max(0.0);
    u.dead && feet < GROUND - DEATH_DEPTH && world::arena().is_some_and(|a| a.past_edge(u.position.x, u.position.z))
}

/// Whether a thing at `at` has fallen out of the world on the current map, if it ends at its ground:
/// under OUT_OF_WORLD (the game's -500 m, 0x3a5524: FUN_00157c40 refuses an object under it), which
/// on such a map only what went over the edge gets to (the ground goes 25 m under the floor at most,
/// play_editor_ground.rs DEPTH_RANGE), wherever it has drifted. What a grenade, a loose pickup or a
/// gun is taken out at. False on any other map.
pub(super) fn fallen_out(at: Vec3) -> bool {
    at.y < driving::OUT_OF_WORLD && world::arena().is_some_and(|a| a.edge().is_some())
}

/// Takes `u`'s body out of the world if the current map ends at its ground and its ragdoll's root is
/// BODY_DEPTH under the floor, which on such a map only a body that went over the edge gets to (as
/// `fallen_out`): as a vaporised one is (`Player::vaporised`: no ragdoll, none made again, its model
/// hidden, ragdoll::hide_vaporised; as the game's FUN_001252b0 takes a body out). Each frame for each
/// dead one with a ragdoll (play.rs `update_player`); `now` is the latest of the squad's clocks, for
/// the log (a dead one's own stopped at its death).
pub(super) fn take_out_fallen_body(u: &mut Player, now: f32) {
    let Some(at) = u.ragdoll.as_ref().map(|r| r.root()) else { return };
    if at.y >= GROUND - BODY_DEPTH || !world::arena().is_some_and(|a| a.edge().is_some()) {
        return;
    }
    u.ragdoll = None;
    u.vaporised = true;
    log(Some(now), &format!("{}'s body fell past the edge to {at:.2}, {BODY_DEPTH} m under the floor: taken out", unit_name(u)));
}

/// BF_EDGE_LOG=1: a line for what the edge dealt with, at `t` (s: the clock of the one it's about, or
/// for a body the latest of the squad's, `take_out_fallen_body`), if it's known.
pub(super) fn log(t: Option<f32>, what: &str) {
    if std::env::var("BF_EDGE_LOG").is_ok() {
        match t {
            Some(t) => println!("t {t:.2}: edge: {what}"),
            None => println!("edge: {what}"),
        }
    }
}
