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
//!  - **The hummer** the map editor puts down (#662, play_placed_vehicles.rs) falls past the edge as
//!    the rest: its wheels and body meet the faces round it, and past the edge there's no floor's
//!    plane among them (arena.rs `faces_near_except`). Gone over the edge (`gone_over`: its origin
//!    past it), it takes everyone in it down with it (`down_with`): the riders in their seats, who
//!    die there DEATH_DEPTH under the floor (play_vehicle_riders.rs `seat`), and the driver's hidden
//!    body, put beside it in the air each frame (play_vehicles.rs `ride_along`), which play.rs's
//!    ground loop kills there as anyone gone over the edge, ending the ride (`End::Dead`); a rider
//!    getting out comes out beside its seat in the air (play_vehicle_riders.rs `get_out`). Before,
//!    the driver's body stayed on the last ground the hummer was over and every rider was set down
//!    there, alive, once the hummer left the world 500 m down (play_driving.rs `OUT_OF_WORLD`,
//!    play_vehicles.rs `End::Gone`), which the empty hummer still does. A rider it throws out as it
//!    rolls over (#668) lies limp with its place going down with its body while it falls past the
//!    edge, doesn't get up, and dies DEATH_DEPTH under the floor as anyone else (`place_thrown`). Those
//!    it carries die at the floor's line (`death_line`: their seat's and their ride's teleport each
//!    frame doesn't count as where their fall began), and so do those it lets go of there (`let_go`):
//!    one that gets out on its feet in the air (a Move To, the driver's body dead first, the ride's end)
//!    falls from where it got out, as one off a ledge, where the AI's holds kept it standing.
//!  - **Something hung over the void** (#1022, #1045): a rock or a platform of the scenery tool's can be
//!    put past the edge, or over a hole, and some made maps have most of their floor there; one of
//!    Reloaded's own models is up to 800 m long, more than most grounds, so its decks go on past the edge.
//!    What stands on one isn't in the void: it has a floor under it (`over_nothing`), so it doesn't
//!    die for how deep that floor is, the squad and an NPC put on it stay there (`off_void`; a formation
//!    place off its side is brought back toward its leader on it), what lies on it lies still, and its
//!    bodies stay. Only what stands still counts: the hummer going over the edge holds nobody up, nor
//!    does a piece as the editor drags it, nor anything that fell out of the world or is parked there
//!    (`floor_under`). How far down it may be is the caller's: at any depth for what
//!    falls, which lands on it, but a step for what lies at rest and PUT_DROP for who is put there, or a
//!    medkit would hang in the air over a rock or a ship far below, and a mate be put down on it.
//!  - **No systems**: what's here is called from the systems that move each thing, so the schedule is
//!    the one it was without the module (a system added to `Update` can move unrelated ones: play.rs
//!    `BARE_FLOOR`, testtools/captures.md).
//!  - **Holes** (#692, the map editor's Cut brush, play_editor_ground.rs): a hole in the ground is
//!    the void as past the edge is, on any map with the editor's ground (a created map's or TEST
//!    LEVEL's): nothing is under it (`Arena::over_void`: past the edge, or over a hole), so every
//!    rule here holds there too. What walks or is thrown into one falls and dies DEATH_DEPTH down
//!    (under the floor, or under where its fall began if that was lower: a hole in a pit's floor,
//!    `death_line`); the AI stops at its rim, the player's ledge grace holds at it; one the AI
//!    steers standing where a hole is cut falls through it (`falls_through`: no hold keeps it over
//!    nothing); a place the squad is put at over one (F5's spot, a formation's, the respawn, and
//!    where it stands when a map file's ground comes, `squad_off_holes`) is brought onto the ground
//!    beside it (`onto_ground`: the middle of the nearest cell INSET clear of every hole), and the
//!    respawn of one dead deep under the ground round one is brought up onto it (`out_of_void`); a hummer
//!    driven into one goes down as over the edge, with all it carries (`gone_over`, `down_with`,
//!    `place_thrown`: in the void, `in_void`); what falls through is taken out as past the edge. On
//!    a ground with a hole, deep under the ground is the void too (more than UNDER_GROUND under its
//!    top: the rim has no side to stop what's under it, the product owner's hollow cut): a grenade,
//!    pickup, gun or body that fell in and drifted under the rim falls on (`void_below`, play.rs
//!    `floor_y`'s fallback, and `void_under`, a ragdoll's), where the flat floor's height had put
//!    it back up on the ground, and so does a falling character (`void_under_rim`), dying as over
//!    the hole (`in_void`); a thing only a little into the ground comes up onto the ground's top
//!    there. When the ground's last hole goes (filled, undone) what's deep under it is taken out at
//!    once, not put back up on it (`seal`, `buried`): a character still falling there dies, with
//!    its guns and with no splash (`take_out_buried`). A ground with no hole is as #674 made it.
//!
//! Test hook: BF_EDGE_LOG=1 prints a line for each thing the edge deals with: a character put on the
//! ground from past it (or a place brought from over a hole, or from under the ground round one,
//! #692), one dead under it (or through a hole), a body, grenade, pickup or gun taken out, the
//! ground's last hole gone.

use super::*;

/// How far (m) a character that went over the edge, or into a hole in the ground (#692), falls before
/// it's dead (`fell_to_death`): under the floor's height (play.rs GROUND), or under where its fall
/// began if that was lower (`death_line`: the editor's pits go 25 m under the floor, play_editor_ground.rs
/// DEPTH_RANGE, so a hole in a pit's floor is under the floor's line already). **A guess**, #674's
/// example of 20 m, about 1.5 s into the fall at the game's gravity (play.rs GRAVITY, 18 m/s^2). The
/// game has no such death: its world has no edge and its terrain no holes, and a living character
/// under OUT_OF_WORLD hangs there (FUN_0011caa0 returns before its physics step, maps/holes.md).
pub(super) const DEATH_DEPTH: f32 = 20.0;

/// How far (m) under the floor's height (play.rs GROUND) a body on a map with the void in it (one that
/// ends at its ground, or whose ground has a hole, #692: `Arena::has_void`) is taken out
/// (`take_out_fallen_body`): only one that went over the edge or through a hole gets there (the
/// ground's pits are 25 m deep at most, play_editor_ground.rs DEPTH_RANGE, and one dead in a hole in
/// the deepest one's floor is 45 m under the floor's height). **A guess**, the demo's own, deep enough
/// that its fall is seen and the body is far down when it goes (the death camera stays where the
/// character died, play_camera.rs `update_dead`, so the dead one's own view has lost it by then). Not
/// OUT_OF_WORLD: the game's
/// -500 m leaves a dead character out (FUN_00157c40 takes a body out by its vanish timer instead,
/// 3 s outside a mission, FUN_00115d50), and the demo's ragdoll slows down in a long fall
/// (BF_RAGDOLL_LOG: a body that died 20 m down at 27.6 m/s was 100 m down 4 s later and 270 m down
/// 16 s later, then fell at about 1.7 m/s, at -340 m a minute after its death).
pub(super) const BODY_DEPTH: f32 = 100.0;

/// The floor's height past the edge (play.rs `floor_y`, and the ground loop's floor for a character
/// there): the demo's, twice OUT_OF_WORLD's depth, so whatever falls past the edge is taken out
/// (`fallen_out`) before it could come down on it.
pub(super) const VOID_FLOOR: f32 = 2.0 * driving::OUT_OF_WORLD;

/// How far (m) under the height it's put at, over the void, the floor of one of the squad or an NPC may be
/// (`off_void`, `beside`): one farther down isn't what the place is on (a rock or a ship's hull 40 m under the
/// edge its leader stands at), so it goes where it would with nothing there. **A guess**, Reloaded's own:
/// the longest drop that hurts nobody (play.rs FALL_HURT), so the squad can get together on foot.
const PUT_DROP: f32 = FALL_HURT.0;

/// How far inside the edge (m) a character brought onto the ground from past it stands
/// (`onto_ground`): the demo's, more than a body's radius (BODY_RADIUS, 0.4 m), so its circle is on
/// the ground; no more than half the ground's width.
const INSET: f32 = 1.0;

/// The floor's height at (x, z) over the void of `a` (`Arena::over_void`): past the edge of a map that
/// ends at its ground (#674), or over a hole in its ground (#692, any map with the editor's ground):
/// VOID_FLOOR. None on the ground, and anywhere on any other map. Where play.rs `floor_y` (`void_below`)
/// and the ground loop (play.rs `update_player`) find no floor.
pub(super) fn void_at(a: &world::Arena, x: f32, z: f32) -> Option<f32> {
    a.over_void(x, z).then_some(VOID_FLOOR)
}

/// How far under the ground's top (m) a thing may look for its floor from and still be only a little
/// into the ground, put back up on it as on any map; from deeper, on a ground with a hole, it's under
/// the ground, in the void (`deep`, #692). **The demo's choice, a guess** between the two cases
/// measured on the flat test map with a hole cut in its ground: the test map's grid drops its tallest
/// pickup (474v1 in BF_PICKUP_LOG, at rest with its origin 1.00 m over its lowest point) from 0.3 m
/// with that point 0.7 m into the floor, so a corner looks for its floor (play_pickups.rs `rigid_step`,
/// 0.5 m over it) from 0.2 m under the floor's top, and comes up onto it as on main; a Frag thrown
/// across a 10 m hole from 2.14 m up at 25.6 m/s goes under its far rim from 0.7 to 1.2 m under the
/// ground's top (the frame before, which its floor is looked for from; its arc at 9.81 m/s^2).
pub(super) const UNDER_GROUND: f32 = 0.5;

/// Whether a point looking for its floor from `top` is deep under the ground's top `ground` there:
/// more than UNDER_GROUND under it. On a ground with a hole (#692) that's the void (`under_ground`,
/// `in_void`), what fell through a hole and drifted under its rim, which has no side to stop it.
fn deep(ground: f32, top: f32) -> bool {
    top < ground - UNDER_GROUND
}

/// `deep` at (x, z) of `a` for a point looking for its floor from `top`, if the map editor's ground is
/// there (its terrain's top, `Arena::ground`). Over the cells its volume ground has taken (#714,
/// `Arena::over_volume`, play_editor_volume.rs) the terrain's top is the rock's over any cave under it,
/// so there it's deep in the rock: in it, and UNDER_GROUND over it in it still (`Arena::in_rock`). A
/// cave's air under a hill isn't the void, on a ground with a hole as on any other, nor is a point in
/// it under its ceiling by however little: #714's first build asked only UNDER_GROUND over the point,
/// so an Energy grenade going off within that under a ceiling was in the void and let its bolts go
/// at its own height (play_grenade.rs `fly_grenades`), not on the floor.
fn deep_at(a: &world::Arena, x: f32, z: f32, top: f32) -> Option<bool> {
    let ground = a.ground(x, z)?;
    Some(if a.over_volume(x, z) {
        a.in_rock(Vec3::new(x, top, z)) && a.in_rock(Vec3::new(x, top + UNDER_GROUND, z))
    } else {
        deep(ground, top)
    })
}

/// The floor under a point looking for it from `top` that found none there, under the ground of a map
/// whose ground has a hole (#692, `void_below`), `ground` the ground's top there: VOID_FLOOR deep under
/// it (`deep`), else that top: a thing a little into the ground comes up onto it, as on any map on the
/// flat floor (GROUND, the flat floor's fallback height), and in a lowered pit onto the pit's floor,
/// where the flat floor's height had put a Frag reaching the far rim of a hole in it up at GROUND, over
/// the rim (#692's review).
fn under_ground(ground: f32, top: f32) -> f32 {
    if deep(ground, top) { VOID_FLOOR } else { ground }
}

/// `under_ground` at (x, z) of `a`, if the map editor's ground is there. Over the cells its volume
/// ground has taken (#714, `deep_at`): VOID_FLOOR deep in its rock, else the rock's top a little over
/// `top` (the floor UNDER_GROUND over it, a cave's floor a thing is a little under, or the rock's face
/// too steep to stand on there where that's higher, `Arena::slope_below`, which leaves out a ceiling:
/// a tunnel's curved side by its floor), not the hill's over the cave. The hill's, the terrain's top,
/// only with neither under it (a face so steep it's a wall).
fn under_terrain(a: &world::Arena, x: f32, z: f32, top: f32) -> Option<f32> {
    let ground = a.ground(x, z)?;
    if !a.over_volume(x, z) {
        return Some(under_ground(ground, top));
    }
    if deep_at(a, x, z, top)? {
        return Some(VOID_FLOOR);
    }
    let over = top + UNDER_GROUND;
    Some([a.floor_below(x, z, over, world::Body::Thing), a.slope_below(x, z, over)].into_iter().flatten().map(|f| f.0).reduce(f32::max).unwrap_or(ground))
}

/// The floor under (x, z) of `a` for a point looking for it from `top` that found none there: over the
/// void VOID_FLOOR (`void_at`); on a ground with a hole (#692) under the ground `under_ground`'s
/// (VOID_FLOOR deep under it, the ground's top a little under it; over the volume ground's rock, #714,
/// `under_terrain`'s). None elsewhere: on a ground with no
/// hole a thing under it comes up onto the flat floor's height, as #674 made it (its created maps are
/// as they were, #692's review), and on any other map. The fallback of play.rs `floor_y` (a grenade's,
/// a loose pickup's or gun's, a decal's: play_grenade.rs `fly_grenades`, play_pickups.rs `rigid_step`,
/// play_fx.rs; one thrown across a hole that went under the far rim had the flat floor's GROUND there,
/// over it, and was put back up on the ground, and a body dead 20 m down in a hole that drifted under
/// the rim had its blood laid on the ground beside the hole), and on a ground with a hole of a
/// ragdoll's (`void_under`). Not every point under the ground: the test map's tall pickup, dropped
/// 0.7 m into the floor, comes up onto it on a map with a hole as on any other (with VOID_FLOOR under
/// the ground wherever, a build of #692's sank it into the floor). The hole count is looked at before
/// the ground: a map with none pays nothing more than #674's check.
pub(super) fn void_below(a: &world::Arena, x: f32, z: f32, top: f32) -> Option<f32> {
    void_at(a, x, z).or_else(|| if a.holes() > 0 { under_terrain(a, x, z, top) } else { None })
}

/// The floor under (x, z) of `a` for a ragdoll's point looking for it from `top` that found none there
/// (play_ragdoll.rs `floor_under`): on a ground with a hole (#692) `void_below`'s, else on a map that
/// ends at its ground VOID_FLOOR wherever (#674: past the edge, or under the ground), and None on any
/// other map: its own fallback is the floor its character died over, so a body thrown over the edge,
/// or dead in the fall there (`settle_body`), came down on it in the air (its thud, `Ragdoll::landed`).
pub(super) fn void_under(a: &world::Arena, x: f32, z: f32, top: f32) -> Option<f32> {
    if a.holes() > 0 { void_below(a, x, z, top) } else { a.edge().map(|_| VOID_FLOOR) }
}

/// Whether a point at (x, z) of `a` looking for its floor from `top` (a character's feet: its death,
/// `fell_to_death`) is in the void: over it (`Arena::over_void`) with nothing there under it to land on
/// (`over_nothing`, #1022), or on a ground with a hole (#692) deep under the ground (`deep`: what fell
/// through a hole and drifted under its rim) with nothing under it there either (`held_up`, #1045). Over
/// the void alone on a ground with no hole, as #674 had
/// it. Where a character falling dies (`fell_to_death`, `settle_body`, `died_falling`), and where a blast
/// and the Energy's bolts go off in the air (play_grenade.rs `blast`, `fly_grenades`).
pub(super) fn in_void(a: &world::Arena, x: f32, z: f32, top: f32) -> bool {
    over_nothing(a, Vec3::new(x, top, z), f32::INFINITY) || (a.holes() > 0 && deep_at(a, x, z, top).unwrap_or(false) && !held_up(a, x, z, top))
}

/// The highest floor at (x, z) of `a` no higher than `top` that holds someone over the void, or under the
/// ground, up: one that stands still (`Arena::still_floor_below`), and none under the world's floor
/// (`driving::OUT_OF_WORLD`): a hummer that fell there keeps its collision, and the editor parks what it
/// deletes there (#1045).
fn floor_under(a: &world::Arena, x: f32, z: f32, top: f32) -> Option<f32> {
    a.still_floor_below(x, z, top, world::Body::Character, driving::OUT_OF_WORLD)
}

/// Whether a thing at `at` (its feet, or where it lies) is over the void of `a` (`Arena::over_void`: past the
/// edge of a map that ends at its ground, or over a hole in its ground) with nothing there that stands still
/// (`floor_under`) from a step up from it to `drop` m under it: a scenery piece or one of Reloaded's own
/// models placed there holds it up (#1022). `drop` is any depth for what falls (`in_void`: it
/// lands there), a step for a loose pickup or gun at rest (play_pickups.rs `physics`) and PUT_DROP for who
/// is put there. The floor is only looked for over the void, so it costs nothing anywhere else.
pub(super) fn over_nothing(a: &world::Arena, at: Vec3, drop: f32) -> bool {
    a.over_void(at.x, at.z)
        && floor_under(a, at.x, at.z, at.y + STEP_UP).is_none_or(|y| y < at.y - drop)
}

/// Whether one deep under the ground of `a`, a map whose ground has a hole (`in_void`), has something under
/// it that holds it up, looked for from `top` (`floor_under`): a piece placed down there holds it up beside a
/// hole as under one (#1045: without this `in_void` had one beside the hole in the void for its depth alone).
/// Not in the rock of the volume ground (#714), whose next floor down is a cave's under it.
fn held_up(a: &world::Arena, x: f32, z: f32, top: f32) -> bool {
    !a.over_volume(x, z) && floor_under(a, x, z, top + STEP_UP).is_some()
}

/// The floor of a character at (x, z) of `a`, a map whose ground has a hole (#692), that found none
/// there (no floor, face or flank under it: play.rs `update_player`'s ground loop): one falling
/// (`airborne`) whose floor was the void's (`floor`: VOID_FLOOR, over a hole or under the ground by
/// then), its move taking it under the ground round the hole it fell below the rim of. VOID_FLOOR: it
/// falls on under the ground, which has no side at a hole's rim to stop it (the product owner's
/// hollow cut), and dies as it would have over the hole (`in_void`). Before, the ground loop held it
/// at the hole's side and it died late (#692's test: 30 and 44 m down, not 21). None for any other: one
/// walking or jumping into a hill's side is held where it was, as before, and so is every character on
/// a ground with no hole (#674's edge as it was).
pub(super) fn void_under_rim(a: &world::Arena, airborne: bool, floor: f32) -> Option<f32> {
    (airborne && floor < VOID_FLOOR + 1.0 && a.holes() > 0).then_some(VOID_FLOOR)
}

/// How many times the map editor's ground has lost its last hole (#692: filled, or undone, or a ground
/// with none put in its place), counted by play_editor_ground.rs `draw_ground` in the frame the arena
/// loses it (`seal`). What's deep under the ground then fell through a hole and is falling still, and
/// with no hole left the rules that kept it falling are gone (`void_below`, `in_void`): the flat
/// floor's height put it back up on the ground (#692's test: a medkit that fell through a hole came
/// back up beside it, on its side, when the cut was undone). So each system that moves such a thing
/// takes out what's deep under the ground the first time it sees a new count (`sealed`, `buried`): a
/// loose pickup or gun (play_pickups.rs `physics`), a grenade (play_grenade.rs `fly_grenades`), a body
/// and a falling character (play.rs `update_player`, `take_out_buried`).
static SEALS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// The ground's last hole is gone this frame (`SEALS`), at `now` (s, for the log).
pub(super) fn seal(now: f32) {
    SEALS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    log(Some(now), "the ground's last hole is gone: what fell through is taken out");
}

/// Whether the ground has lost its last hole (`seal`) since `seen`, a system's own count (its `Local`),
/// was brought up to date; it is now.
pub(super) fn sealed(seen: &mut u32) -> bool {
    let now = SEALS.load(std::sync::atomic::Ordering::Relaxed);
    std::mem::replace(seen, now) != now
}

/// Whether a thing at `at` is under the map editor's ground of `a` with nothing under it, as what fell
/// through a hole is when the last hole goes (`seal`): over the ground seen from above
/// (`GroundGrid::covers`), deep under its top (`deep`), and with no floor under it (a placed thing's
/// under the ground would hold it). What the seal takes out, and a death that makes no splash there
/// (`died_falling`).
pub(super) fn buried(a: &world::Arena, at: Vec3) -> bool {
    a.ground_grid().is_some_and(|g| g.covers(at.x, at.z)) && deep_at(a, at.x, at.z, at.y).unwrap_or(false)
        && a.floor_below(at.x, at.z, at.y + 0.5, world::Body::Thing).is_none()
}

/// Where feet at (x, z) over the void of the current map (`Arena::over_void`) are brought onto the ground
/// (`ground_spot`), standing on what's there for `body` (play.rs `stand_y`: the ground's terrain, or a
/// floor on it). None on the ground, on any other map, or with nowhere clear (a ground cut away whole).
pub(super) fn onto_ground(at: Vec2, body: world::Body) -> Option<Vec3> {
    onto_ground_on(&*world::arena()?, at, body)
}

/// `onto_ground` on the arena `a` (the current map's, or a test's own).
fn onto_ground_on(a: &world::Arena, at: Vec2, body: world::Body) -> Option<Vec3> {
    if !a.over_void(at.x, at.y) {
        return None;
    }
    let xz = ground_spot(a, at)?;
    let to = Vec3::new(xz.x, stand_y_on(Some(a), xz.x, xz.y, GROUND + STEP_UP, body), xz.y);
    let what = if a.past_edge(at.x, at.y) { "past the edge" } else { "over a hole" };
    log(None, &format!("({:.2}, {:.2}) is {what}: brought onto the ground at {to:.2}", at.x, at.y));
    Some(to)
}

/// Where one put down with its feet at `at`, over the void of the current map with nothing under it down to
/// PUT_DROP (`over_nothing`), goes instead: in the formation of a `leader` who stands on something over the void
/// himself (#1022: a platform or a ship's deck hung past the edge), toward him till that's under it (`beside`); else
/// onto the ground (`onto_ground`). None where `at` has something under it, on the ground, and on any other
/// map: it goes where it was asked to.
pub(super) fn off_void(at: Vec3, leader: Option<Vec3>, body: world::Body) -> Option<Vec3> {
    off_void_on(&*world::arena()?, at, leader, body)
}

/// `off_void` on the arena `a` (the current map's, or a test's own).
pub(super) fn off_void_on(a: &world::Arena, at: Vec3, leader: Option<Vec3>, body: world::Body) -> Option<Vec3> {
    if !over_nothing(a, at, PUT_DROP) {
        return None;
    }
    leader.and_then(|l| beside(a, at, l)).or_else(|| onto_ground_on(a, at.xz(), body))
}

/// The first of eight places from `at` to `leader` on `a` that something is under (the last is his own), no
/// more than PUT_DROP under his feet, standing on it: a formation's place off the side of what its leader
/// stands on over the void (`off_void`). None for a leader on the ground, or with nothing under him either.
fn beside(a: &world::Arena, at: Vec3, leader: Vec3) -> Option<Vec3> {
    if !a.over_void(leader.x, leader.z) || over_nothing(a, leader, PUT_DROP) {
        return None;
    }
    (1..=8).map(|k| at.lerp(leader, k as f32 / 8.0)).find_map(|p| {
        floor_under(a, p.x, p.z, leader.y + STEP_UP).filter(|y| *y >= leader.y - PUT_DROP).map(|y| Vec3::new(p.x, y, p.z))
    })
}

/// The place (x, z) on the ground of `a` that a place at `at` in its void is brought to (`onto_ground`,
/// `out_of_void`): past the edge of a map that ends at its ground, the nearest point INSET inside the edge
/// (or the ground's middle, for a ground narrower than twice that); then on a ground with a hole (#692),
/// where that is within INSET of a hole or the edge, the middle of the nearest cell INSET clear of every
/// hole and the edge (`Arena::nearest_clear`). Anywhere else, `at` as it is. None with nowhere clear.
fn ground_spot(a: &world::Arena, at: Vec2) -> Option<Vec2> {
    let mut xz = at;
    if let Some((lo, hi)) = a.edge().filter(|_| a.past_edge(at.x, at.y)) {
        let inset = Vec2::splat(INSET).min((hi - lo) * 0.5);
        xz = at.clamp(lo + inset, hi - inset);
    }
    if a.holes() > 0 && !a.clear_of_void(xz, INSET) {
        xz = a.nearest_clear(xz, INSET)?;
    }
    Some(xz)
}

/// Where on the ground of `a` (x, z) a character whose feet were at `feet`, in the void (`in_void`), is
/// brought back to (`ground_spot`): over the void (past the edge, over a hole) as `onto_ground` brings it,
/// and on a ground with a hole (#692) from deep under the ground too, where a fall through a hole took it
/// under the rim. None where it isn't in the void, and with nowhere clear.
fn back_on_ground(a: &world::Arena, feet: Vec3) -> Option<Vec2> {
    in_void(a, feet.x, feet.z, feet.y).then(|| ground_spot(a, feet.xz())).flatten()
}

/// Where a character that died with its feet at `feet` in the void of the current map (`in_void`) comes
/// back: the test map's respawn (play_testsquad.rs `fresh`). Over the void as `onto_ground` brings it; deep
/// under a ground with a hole (#692), where a fall through a hole took it under the rim, over where it
/// died on the ground's top (`back_on_ground`: INSET clear of the hole), standing on what's there for
/// `body` (play.rs `stand_y`). Before, one dead there looked for its floor from where it died, under the
/// ground, and found the void's (`void_below`, VOID_FLOOR): it came back 1000 m down and stayed there
/// (#692's test: Tex dead under the far rim of a hole at (-0.50, -14.76) came back at -1000 m, and so did
/// the driver of a hummer driven into a hole). None where it isn't in the void, on any other map, and with
/// nowhere clear.
pub(super) fn out_of_void(feet: Vec3, body: world::Body) -> Option<Vec3> {
    let a = world::arena().filter(|a| in_void(a, feet.x, feet.z, feet.y))?;
    if a.over_void(feet.x, feet.z) {
        return onto_ground(feet.xz(), body);
    }
    let xz = back_on_ground(&a, feet)?;
    let to = Vec3::new(xz.x, stand_y(xz.x, xz.y, GROUND + STEP_UP, body), xz.y);
    log(None, &format!("{feet:.2} is under the ground round a hole: brought onto the ground at {to:.2}"));
    Some(to)
}

/// Puts `u`, one the AI steers with no floor under its move, on the ground inside the edge
/// (`onto_ground`), standing there, if where it stood is past the edge of `a`, a map that ends at its
/// ground, by more than a ledge holds a body up (its ledge grace, `Player::ledge_grace`, #870:
/// `Arena::floor_around`): a squad put in formation round the floor's middle before a map file's
/// ground came, which the ground loop's hold (play.rs `update_player`) would keep standing on nothing.
/// One nearer the edge (control taken from it as it stood at the edge in the grace) is held there,
/// as at any ledge. Whether it was put on the ground. Not over a hole (#692): one standing where a
/// hole is cut falls through it (`falls_through`).
pub(super) fn put_on_ground(a: &world::Arena, u: &mut Player) -> bool {
    let Some((lo, hi)) = a.edge() else { return false };
    let grace = Vec2::splat(u.ledge_grace);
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

/// Whether `u`, one the AI steers with no floor under its move, stood over a hole in the map editor's
/// ground (#692, `Arena::over_hole`) with no floor under where it stood, nor within the ledge's grace
/// (`Player::ledge_grace`, #870: `Arena::floor_around`; a floor no higher than a step
/// over its feet, as the ground loop looks for one): the ground was cut from under it. It falls
/// through, as everything does (the ticket: the NPCs fall through a hole), so the ground loop's holds
/// (play.rs `update_player`: no floor under it, a drop ahead) don't keep it standing on nothing: it
/// walks off a ledge there onto the void's floor (`void_at`). One that walks up to a hole stood on the
/// ground, so it's held at the rim as at any drop. False on a ground with no holes.
pub(super) fn falls_through(a: &world::Arena, u: &Player) -> bool {
    let (x, z) = (u.prev_xz.x, u.prev_xz.y);
    if !a.over_hole(x, z) {
        return false;
    }
    let (top, who) = (u.position.y + GROUND + u.height.max(0.0) + STEP_UP, world::Mover::of(u.controlled));
    a.floor_at(x, z, top, who).is_none() && a.floor_around(x, z, u.ledge_grace, f32::MIN, top, who).is_none()
}

/// Brings each of the squad, the controlled one among them (`player`, and `squad`'s members), standing
/// over a hole in the map editor's ground onto the ground beside it (`onto_ground`), in the frame a map
/// file's ground is put in the arena (play_editor_ground.rs `draw_ground`, #692's review): the squad
/// stood where the map's start put it before that ground came (play.rs `player_at_start`, and
/// `place_in_formation`, whose `onto_ground` had no hole to see), and over a hole the ones the AI steers
/// fell through it (`falls_through`) and the controlled one walked off a ledge into it. The living
/// alone, and none in a hummer. One past the edge of a map that ends at its ground is #674's
/// (`put_on_ground`, as it was). Nothing on a ground with no hole.
pub(super) fn squad_off_holes(player: &mut Player, squad: &mut Squad) {
    let Some(a) = world::arena().filter(|a| a.holes() > 0) else { return };
    for u in std::iter::once(player).chain(squad.0.iter_mut()) {
        if u.dead || vehicle_riders::rides(u) || !a.over_hole(u.position.x, u.position.z) {
            continue;
        }
        let body = if u.controlled { world::Body::Player } else { world::Body::Character };
        let Some(to) = onto_ground(u.position.xz(), body) else { continue };
        log(Some(u.sim_time), &format!("{} stood over a hole as the map file's ground came: put on the ground at {to:.2}", unit_name(u)));
        u.position = to - Vec3::Y * GROUND;
        u.prev_xz = to.xz();
        u.height = 0.0;
        u.vy = 0.0;
        u.fall_from = to.y;
        u.was_air = false;
    }
}

/// The height under which `u`, over the void (`Arena::over_void`), is dead from its fall: DEATH_DEPTH
/// under the floor's height (#674), or under where its fall began (`Player::fall_from`: where it walked
/// off, jumped or was thrown from) if that was lower: a hole cut in the floor of a pit up to 25 m deep
/// (#692, play_editor_ground.rs DEPTH_RANGE) is under the floor's line already, and one that stepped
/// into it died there at once. The demo's rule. Past the edge it's #674's line: the editor holds the
/// ground's edge at the floor's height, so a fall over it begins there or higher (lower only off the
/// slope of an edge cell, by the few metres a walkable slope drops across one). A body the hummer
/// carries (#662: a rider in its seat, the driver's body parked beside it, `vehicle_riders::aboard`)
/// has the floor's line: its seat or its ride puts it where it sits each frame (play_vehicle_riders.rs
/// `sit`, play_vehicles.rs `ride_along`: `testtools::teleport`, a standing start, sets where its fall
/// began there), so the line went down with the hummer and was never met; they died 520 m down, when
/// the ride ended (#692's review of #662). One the hummer lets go of in the void keeps that line
/// (`let_go`). The demo's limit: a hummer driven into a hole in the floor of a pit deeper than
/// DEATH_DEPTH kills those it carries as it goes in.
fn death_line(u: &Player) -> f32 {
    // (the riders' and the parked body's locks only asked under the floor's height, where it counts)
    line(u.fall_from, u.fall_from < GROUND && vehicle_riders::aboard(u))
}

/// DEATH_DEPTH under the floor's height (play.rs GROUND), or under `fall_from`, where a fall began, if
/// that was lower and the body isn't `carried` by the hummer (`death_line`).
fn line(fall_from: f32, carried: bool) -> f32 {
    let from = if carried { GROUND } else { GROUND.min(fall_from) };
    from - DEATH_DEPTH
}

/// Kills `u`, a living character falling in the void with its feet at `at`, by its fall (`Cause::fall`,
/// `enemies::lethal`: its hit points and a stamina shield's), through the invincibility switch too
/// (`invincible::deliberately`: out of the world, nothing holds it, play_invincible.rs). No blood:
/// nothing hit it. Whether it's dead: not when the hit refuses the kill (play.rs `take_hit`: a
/// cutscene has the world).
fn kill_by_fall(u: &mut Player, game: &Game, at: Vec3) -> bool {
    let (bled, all) = (u.blood.len(), enemies::lethal(u));
    invincible::deliberately(|| hurt(u, game, all, chatter::Cause::fall(FALL_DAMAGE_TYPE), Vec3::ZERO, at, -1));
    u.blood.truncate(bled);
    u.dead
}

/// Whether `u`, a living character on the map `a`, went over the edge of a map that ends at its
/// ground, or into a hole in its ground (#692), and died in the void there (`in_void`: over it, or deep
/// under a ground with a hole, where its fall took it under the rim, `void_under_rim`) at its death line
/// (`death_line`: DEATH_DEPTH under the floor), from its fall (`kill_by_fall`). Its place is put where
/// its body is (`settle_body`), and the body falls on (the ragdoll keeps its fall, play.rs
/// `death_velocity`) until `take_out_fallen_body` takes it. When the hit refuses the kill it falls on,
/// the kill asked again each frame it's down there.
pub(super) fn fell_to_death(a: &world::Arena, u: &mut Player, game: &Game) -> bool {
    let (feet, line) = (u.position.y + GROUND + u.height.max(0.0), death_line(u));
    if feet >= line || !in_void(a, u.position.x, u.position.z, feet) {
        return false;
    }
    let at = Vec3::new(u.position.x, feet, u.position.z);
    if !kill_by_fall(u, game, at) {
        return false;
    }
    settle_body(u);
    let what = if a.past_edge(at.x, at.z) { "past the edge" } else { "through a hole" };
    // (the line's own: a body the hummer carried has the floor's, whatever its `fall_from`)
    let under = if line < GROUND - DEATH_DEPTH { "where its fall began" } else { "the floor" };
    log(Some(u.sim_time), &format!("{} fell {what} to {at:.2}, {DEATH_DEPTH} m under {under}: dead", unit_name(u)));
    true
}

/// Puts the place of `u`, a rider thrown out of a hummer and lying limp (#668, play_vehicle_seated.rs
/// `tumble`), where its ragdoll lies on the map `a`: over its ragdoll's `root`, on `floor`, the
/// ragdoll's floor under it (play_ragdoll.rs `floor_at_root`), where it gets up. In the void (`in_void`:
/// past the edge of a map that ends at its ground, in a hole in its ground or deep under that ground,
/// #692) with nothing under it (that floor is the void's, `void_under`), its place goes down with its
/// body instead, at the root's height, its height over it none: on the void's floor 1000 m down it
/// stood up there and died at once (#662's note on #674). DEATH_DEPTH under the floor it dies as anyone
/// gone over the edge does (`fell_to_death`), and its ragdoll goes on as its corpse's
/// (play_vehicle_seated.rs `corpse`) until `take_out_fallen_body` takes it. Whether it is falling
/// there: it doesn't get up while it is.
pub(super) fn place_thrown(a: Option<&world::Arena>, u: &mut Player, root: Vec3, floor: f32, game: &Game) -> bool {
    let falling = floor <= VOID_FLOOR && a.is_some_and(|a| in_void(a, root.x, root.z, root.y));
    u.position = Vec3::new(root.x, if falling { root.y } else { floor } - GROUND, root.z);
    u.prev_xz = root.xz();
    if let Some(a) = a.filter(|_| falling) {
        u.height = 0.0;
        fell_to_death(a, u, game);
    }
    falling
}

/// Whether the hummer placed at `place` has gone over the edge of `a`, a map that ends at its ground
/// (#662's check of #674's "the hummer driven off it falls, and its riders with it"), or into a hole in
/// its ground (#692): its origin is in the void (`in_void`: past the edge, over a hole, or deep under a
/// ground with a hole, where its fall through one took it under the rim). False on any other map.
pub(super) fn gone_over(a: &world::Arena, place: Mat4) -> bool {
    in_void(a, place.w_axis.x, place.w_axis.z, place.w_axis.y)
}

/// Where a body that goes down with the hummer placed at `place`, gone over the edge of `a` or into a
/// hole in its ground (`gone_over`), is put: the driver's hidden body each frame the hummer moves
/// (play_vehicles.rs `ride_along`), and a rider that gets out of it where neither door has ground
/// (play_vehicle_riders.rs `get_out`). At `spot` (beside the hummer, in the air) where that is in the
/// void too (`in_void`), else over the hummer's origin at `spot`'s height, so its feet are in the void
/// whichever way the hummer went over or in, and it dies DEATH_DEPTH under the floor as anyone gone
/// over the edge does (`fell_to_death`). Before, the driver's body stayed on the last ground the
/// hummer was over, and every rider was set down there: the ride went on to OUT_OF_WORLD, 500 m down,
/// and they all got out alive at the edge. None where the hummer hasn't gone over the edge or into a
/// hole, and on any other map: there a body with no ground beside the hummer stays where it was.
pub(super) fn down_with(a: &world::Arena, place: Mat4, spot: Vec3) -> Option<Vec3> {
    if !gone_over(a, place) {
        return None;
    }
    Some(if in_void(a, spot.x, spot.z, spot.y) { spot } else { Vec3::new(place.w_axis.x, spot.y, place.w_axis.z) })
}

/// Lets go of `u` in the void, where the hummer that carried it there (#662 on #674, #692) put it as it
/// got out: a rider put out beside its seat in the air (play_vehicle_riders.rs `get_out`, `in_the_air`;
/// `seat` and `all_out` call this once it's thrown or stood up), or the driver's body as the ride ends,
/// left where it was parked beside the hummer or set down at the spot the end gives (play_vehicles.rs
/// `leave`: a controlled rider comes out where the driver's body is; `control` for the body of a driver
/// the player handed over from, at the wheel still). Its fall began where the hummer's
/// did, as while the hummer carried it (`death_line`): at the floor's height or over it, not where the
/// ride's teleport put it (`testtools::teleport`, a standing start, sets where a fall began there). So it
/// dies DEATH_DEPTH under the floor as the rest of the hummer's load, its death making no splash
/// (`died_falling`). One left on its feet, living, is set falling there, from rest: in the air (JUMP_FALL)
/// over the void's floor (VOID_FLOOR, its height over that floor), as the ground loop sets one walking off
/// a ledge (play.rs `update_player`) but with that line kept, its place the same (`vehicle_riders::
/// place_root` draws it where it got out). Standing, as the teleport left it (#692's review of #662): the
/// walk-off over a hole began its fall where it stood, so it died 20 m under that, not under the floor
/// (#692's test: Brutus, let go of 2.8 m under the ground, dead at -24.97 m; by that rule one let go of
/// 20 m down would die 40 m under the floor); one the AI steers deep under the ground beside a hole,
/// which has no floor or face under it, was held there each frame by the ground loop's hold (no floor
/// under it) and lived on under the ground; and one the AI steers past the edge was put back on the
/// ground (`put_on_ground`) and lived. In the air, none of the AI's holds keeps it (play.rs: they're for
/// one on its feet), and the void's floor under it (`void_at`, `void_under_rim`) keeps it falling. A
/// dead one, one thrown limp (play_vehicle_seated.rs `throw`: its ragdoll carries its place,
/// `place_thrown`), one out of the world and one already in the air keep their place, with the line.
/// Nothing for one not in the void, which stands or lands where it was put.
pub(super) fn let_go(a: &world::Arena, u: &mut Player) {
    let feet = u.position.y + GROUND + u.height.max(0.0);
    if !in_void(a, u.position.x, u.position.z, feet) {
        return;
    }
    u.fall_from = u.fall_from.max(GROUND);
    if u.dead || u.absent || u.thrown_out.is_some() || u.action.airborne() {
        return;
    }
    u.action = Action::JumpFall;
    u.vy = 0.0;
    u.air_velocity = Vec3::ZERO;
    u.height = feet - VOID_FLOOR;
    u.position.y = VOID_FLOOR - GROUND;
    u.was_air = true;
}

/// Puts the place of `u`, a character dead in the void (`in_void`: past the edge of a map that ends at
/// its ground, over a hole in its ground or deep under that ground, #692), where its body went down:
/// falling there its place's height was the void floor's (VOID_FLOOR, 1000 m down), its height over
/// that floor apart (play.rs `update_player`: an airborne character's), and a dead one's place stays as
/// it died, so through the death camera's 4 s the hand-over (play_orders.rs `hand_over`), the squad's
/// sounds (play.rs `play_sounds`) and the chatter's gates (play_chatter.rs) had it 1000 m down. Its
/// height goes into its place's (0 after): where it's drawn and where its ragdoll starts stay the same
/// (play.rs `update_player`'s bodies). At the death (`fell_to_death`), and each frame for one killed in
/// the fall there by anything else (play.rs's bodies). Nothing for a body on the ground, or on any
/// other map.
pub(super) fn settle_body(u: &mut Player) {
    if !u.dead || u.height <= 0.0 {
        return;
    }
    let feet = u.position.y + GROUND + u.height;
    if !world::arena().is_some_and(|a| in_void(&a, u.position.x, u.position.z, feet)) {
        return;
    }
    u.position.y += u.height;
    u.height = 0.0;
}

/// Whether `u` is dead from a fall past the edge of a map that ends at its ground, or through a hole in
/// its ground (#692): dead, in the void (`in_void`: over it, or deep under a ground with a hole) with
/// its feet under its death line (`death_line`: DEATH_DEPTH under the floor's height; `fell_to_death`'s
/// death; its place is its body's by then, `settle_body`). Its death makes no splash (play_fx.rs
/// `spawn_fx`, as a death by a liquid makes none): nothing hit it ("no blood", #674), and nothing is
/// under it for the splash's splats. Before `settle_body` the splash was there too, 1000 m down at the
/// place's height, out of sight; settled, it showed in the death camera for about 0.4 s (#674's
/// review). A death from a hit in the fall's first 20 m makes the hit's blood as anywhere. Nor does
/// the death of one taken out under the ground as its last hole went (`take_out_buried`, #692's
/// review: dead `buried`, wherever its fall had got to): with the hole filled the splats found the
/// ground over it, and lay round the spot where it had fallen in.
pub(super) fn died_falling(u: &Player) -> bool {
    let feet = u.position.y + GROUND + u.height.max(0.0);
    let at = Vec3::new(u.position.x, feet, u.position.z);
    u.dead && world::arena().is_some_and(|a| (feet < death_line(u) && in_void(&a, at.x, at.z, feet)) || buried(&a, at))
}

/// Takes `u` out of the world when the ground of `a` has lost its last hole (`seal`, play.rs
/// `update_player` asks in the first frame it sees it) if it's down where it fell through one: deep
/// under the ground with nothing under it (`buried`). A living one falling there (its floor the void's,
/// VOID_FLOOR) is dead from its fall (`kill_by_fall`), its place put where its body is; its body, or a
/// dead one's, is taken out as `take_out_fallen_body` takes one (`Player::vaporised`: no ragdoll, none
/// made, its model hidden). A living one's guns go with it, in its hidden hands (`Loaded::
/// weapon_dropped` set with nothing let go: play.rs `update_weapons` would drop them where the body
/// is, under the ground, and the loose pickups' physics would put them up on it; the dead one's were
/// let go as it died and fell with it, play_pickups.rs takes them out), and its death makes no splash
/// (`died_falling`). With no hole left nothing would end the fall: the ground loop holds a
/// character found with no floor under it, and its death waited on the void (`in_void`); a body's
/// floor is the flat floor's height, where it would lie under the ground. `now` is the latest of the
/// squad's clocks, for the log.
pub(super) fn take_out_buried(a: &world::Arena, u: &mut Player, game: &Game, now: f32) {
    if u.vaporised || vehicle_riders::rides(u) {
        return;
    }
    let feet = u.position.y + GROUND + u.height.max(0.0);
    let at = match &u.ragdoll {
        Some(r) if u.dead => r.root(),
        _ => Vec3::new(u.position.x, feet, u.position.z),
    };
    if !buried(a, at) {
        return;
    }
    if !u.dead {
        if u.position.y + GROUND >= VOID_FLOOR + 1.0 || !kill_by_fall(u, game, at) {
            return;
        }
        u.position.y += u.height.max(0.0);
        u.height = 0.0;
        if let Some(l) = u.loaded.as_mut() {
            l.weapon_dropped = true;
        }
        u.holding = false;
    }
    u.ragdoll = None;
    u.vaporised = true;
    log(Some(now), &format!("{} was down at {at:.2} under the ground as its last hole went: taken out", unit_name(u)));
}

/// Whether a thing at `at` has fallen out of the world on the current map, if it ends at its ground or
/// its ground has a hole (#692, `Arena::has_void`): under OUT_OF_WORLD (the game's -500 m, 0x3a5524:
/// FUN_00157c40 refuses an object under it), which on such a map only what went over the edge or
/// through a hole gets to (the ground goes 25 m under the floor at most, play_editor_ground.rs
/// DEPTH_RANGE), wherever it has drifted. What a grenade, a loose pickup or a gun is taken out at.
/// False on any other map.
pub(super) fn fallen_out(at: Vec3) -> bool {
    at.y < driving::OUT_OF_WORLD && world::arena().is_some_and(|a| a.has_void())
}

/// Takes `u`'s body out of the world if the current map ends at its ground or its ground has a hole
/// (#692, `Arena::has_void`) and its ragdoll's root is BODY_DEPTH under the floor, which on such a map
/// only a body that went over the edge or through a hole gets to (as `fallen_out`): as a vaporised one
/// is (`Player::vaporised`: no ragdoll, none made again, its model hidden, ragdoll::hide_vaporised; as
/// the game's FUN_001252b0 takes a body out). Each frame for each dead one with a ragdoll (play.rs
/// `update_player`); `now` is the latest of the squad's clocks, for the log (a dead one's own stopped
/// at its death). Not one on something that deep, over the void or under the ground (#1022: a
/// platform or a ship hung low), which lies there as on any floor.
pub(super) fn take_out_fallen_body(u: &mut Player, now: f32) {
    let Some(at) = u.ragdoll.as_ref().map(|r| r.root()) else { return };
    let Some(a) = world::arena().filter(|a| at.y < GROUND - BODY_DEPTH && a.has_void()) else { return };
    if floor_under(&a, at.x, at.z, at.y + STEP_UP).is_some() {
        return;
    }
    u.ragdoll = None;
    u.vaporised = true;
    // (by where it is now: one that fell through a hole may have drifted under the ground round it)
    let what = if a.past_edge(at.x, at.z) || a.holes() == 0 { "past the edge" } else { "through a hole" };
    log(Some(now), &format!("{}'s body fell {what} to {at:.2}, {BODY_DEPTH} m under the floor: taken out", unit_name(u)));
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

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::arena::GroundGrid;
    use bf_viewer::bf::bxml::SchemaSet;

    /// A 16 m ground at the floor's height, as CREATE LEVEL makes one, on a map that ends at it
    /// (`Arena::ending_at_ground`), not put in as the current map's: -8..8 m along x and z.
    fn edge_map() -> world::Arena {
        let grid = GroundGrid { origin: Vec2::splat(-8.0), spacing: 1.0, cells: 16 };
        world::Arena::ending_at_ground(grid, &vec![GROUND; grid.side().pow(2)], GROUND)
    }

    /// A deck's faces, a box between two corners, for `Arena::with_piece`.
    fn deck(lo: Vec3, hi: Vec3) -> Vec<([Vec3; 3], u8)> {
        let c = |k: usize| Vec3::new([lo.x, hi.x][k & 1], [lo.y, hi.y][k >> 1 & 1], [lo.z, hi.z][k >> 2 & 1]);
        let faces = [[0, 4, 6, 2], [1, 3, 7, 5], [0, 1, 5, 4], [2, 6, 7, 3], [0, 2, 3, 1], [4, 5, 7, 6]];
        faces.into_iter().flat_map(|q: [usize; 4]| {
            [[c(q[0]), c(q[1]), c(q[2])], [c(q[0]), c(q[2]), c(q[3])]].map(|t| (t, 1))
        }).collect()
    }

    /// #1022: a deck hung past the edge of a map that ends at its ground, 60 m under the floor, from 10 m
    /// to 30 m out. One on it, or falling over it, isn't in the void, one beside it, under it or past its
    /// end is; a formation place off its side goes back toward the leader on it, one round a leader on the
    /// ground doesn't.
    #[test]
    fn a_deck_past_the_edge_is_no_void() {
        let (a, _) = edge_map().with_piece(&deck(Vec3::new(10.0, -61.0, -4.0), Vec3::new(30.0, -60.0, 4.0)), Mat4::IDENTITY);
        assert!(a.over_void(20.0, 0.0) && !over_nothing(&a, Vec3::new(20.0, -60.0, 0.0), STEP_UP));
        assert!(!in_void(&a, 20.0, 0.0, -60.0) && !in_void(&a, 20.0, 0.0, 40.0));
        assert!(in_void(&a, 20.0, 5.0, -60.0) && in_void(&a, 20.0, 0.0, -62.0) && in_void(&a, 31.0, 0.0, 0.0));
        assert!(!in_void(&a, 0.0, 0.0, -60.0), "over the ground");
        // (a mate's place 2 m off the deck's side, round a leader 1 m in from it)
        let leader = Vec3::new(20.0, -60.0, 3.0);
        let p = beside(&a, Vec3::new(20.0, -60.0, 6.0), leader).expect("on the deck");
        assert!(p.y == -60.0 && p.z < 4.0 && p.z >= 3.0, "{p}");
        assert_eq!(beside(&a, Vec3::new(9.0, GROUND, 0.0), Vec3::new(7.0, GROUND, 0.0)), None);
        assert_eq!(beside(&a, Vec3::new(40.0, -60.0, 0.0), Vec3::new(35.0, -60.0, 0.0)), None);
        // (its dead lie where they fell on it)
        assert!(floor_under(&a, 20.0, 0.0, -59.0).is_some());
    }

    /// #1022's review: that deck dragged into place in the map editor (`Arena::movable`, `move_object`) holds
    /// what's on it again once it stands still, where it is now, and not while it moves or in the frame after
    /// (`Arena::settle_moves`, once a frame). One that moves every frame, as the hummer that goes over the
    /// edge does, never does: before, neither did a piece that had ever been moved, till the map was loaded
    /// again.
    #[test]
    fn a_deck_holds_again_once_it_stands_still() {
        let (a, object) = edge_map().with_piece(&deck(Vec3::new(10.0, -61.0, -4.0), Vec3::new(30.0, -60.0, 4.0)), Mat4::IDENTITY);
        let (on, off) = (Vec3::new(20.0, -60.0, 3.0), Vec3::new(20.0, -60.0, -3.0));
        let held = |at: Vec3| !over_nothing(&a, at, PUT_DROP) && !in_void(&a, at.x, at.z, at.y);
        assert_eq!(a.movable(object, Mat4::IDENTITY), Ok(()));
        assert!(held(on) && held(off), "not moved yet");
        // (6 m to the side)
        assert!(a.move_object(object, Mat4::from_translation(Vec3::Z * 6.0)));
        assert!(!held(on), "as it moves");
        assert!(a.floor_below(on.x, on.z, on.y + STEP_UP, world::Body::Character).is_some());
        a.settle_moves();
        assert!(!held(on), "the frame after");
        a.settle_moves();
        assert!(held(on) && !held(off), "once it stands still");
        for k in 1..=5 {
            assert!(a.move_object(object, Mat4::from_translation(Vec3::new(0.0, -0.01 * k as f32, 6.0))));
            assert!(!held(on), "falling, move {k}");
            a.settle_moves();
            assert!(!held(on), "falling, the frame after move {k}");
        }
    }

    /// #1022's review: how far down a deck may be is by what's over it. What falls lands on one at any depth
    /// (`in_void`); a pickup or gun at rest where the ground was taken from under it doesn't hang there over
    /// one far below, nor over one more than a step under it; one of the squad isn't put down on one far
    /// below his leader, on the ground's edge or on a deck of his own, where he's brought back onto that
    /// (`beside`).
    #[test]
    fn a_deck_far_down_holds_only_what_falls() {
        let (a, _) = edge_map().with_piece(&deck(Vec3::new(10.0, -61.0, -4.0), Vec3::new(30.0, -60.0, 4.0)), Mat4::IDENTITY);
        let at = Vec3::new(12.0, GROUND, 0.0);
        assert!(!in_void(&a, at.x, at.z, at.y) && over_nothing(&a, at, STEP_UP) && over_nothing(&a, at, PUT_DROP));
        let over = |up: f32| Vec3::new(12.0, up - 60.0, 0.0);
        assert!(!over_nothing(&a, over(0.4), STEP_UP) && over_nothing(&a, over(0.6), STEP_UP));
        assert!(!over_nothing(&a, over(PUT_DROP - 0.1), PUT_DROP) && over_nothing(&a, over(PUT_DROP + 0.1), PUT_DROP));
        // (a deck at the floor's height, 10 m to 20 m out, its leader 1 m from its end, his mate's place 2 m past it)
        let (a, _) = a.with_piece(&deck(Vec3::new(10.0, GROUND - 1.0, -4.0), Vec3::new(20.0, GROUND, 4.0)), Mat4::IDENTITY);
        let place = Vec3::new(22.0, GROUND, 0.0);
        assert!(!in_void(&a, place.x, place.z, place.y) && over_nothing(&a, place, PUT_DROP));
        let p = beside(&a, place, Vec3::new(19.0, GROUND, 0.0)).expect("on his leader's deck");
        assert!(p.y == GROUND && p.x <= 20.01 && p.x >= 19.0, "{p}");
    }

    /// #1045: a deck 60 m under a ground with a hole, from under the hole to 3 m past its rim. One saved on it
    /// lives as the map loads, under the hole and beside it under the ground (`held_up`; before, the one under
    /// the ground died there), and one falling toward it isn't in the void. Beside the deck, and under it, it's
    /// the void as before.
    #[test]
    fn a_deck_under_a_holed_ground_holds_beside_the_hole_too() {
        let (a, _) = hole_map().with_piece(&deck(Vec3::new(-2.0, -61.0, -2.0), Vec3::new(5.0, -60.0, 2.0)), Mat4::IDENTITY);
        assert!(a.over_void(0.0, 0.0) && !a.over_void(4.0, 0.0) && deep_at(&a, 4.0, 0.0, -60.0) == Some(true));
        for x in [0.0, 4.0] {
            assert!(!in_void(&a, x, 0.0, -60.0) && !in_void(&a, x, 0.0, -30.0), "over the deck at {x}");
            assert!(in_void(&a, x, 0.0, -62.0), "under it at {x}");
        }
        assert!(in_void(&a, 4.0, 5.0, -60.0) && in_void(&a, 6.0, 0.0, -60.0), "beside it");
        let game = Game::empty(SchemaSet::default());
        for (at, dies) in [(Vec3::new(4.0, -60.0, 0.0), false), (Vec3::new(4.0, -60.0, 5.0), true)] {
            let mut u = Player::new(3);
            testtools::teleport(&mut u, at, 0.0);
            // (its fall began at the floor: `death_line` is 20 m under that)
            u.fall_from = GROUND;
            assert_eq!(fell_to_death(&a, &mut u, &game), dies, "{at}");
            assert_eq!(u.dead, dies, "{at}");
        }
    }

    /// #1045's review: a map's start, with no leader for the formation's origin, looked for a place's floor from a
    /// step over the floor in `off_void` and from the floor in `stand_y`: a plate between the two, over a hole or
    /// past the edge, held the place and was then missed, and the mate was put at VOID_FLOOR and died there.
    #[test]
    fn a_plate_just_over_the_floor_drops_nobody_at_a_maps_start() {
        // (a 16 m ground with a hole under the first formation place and a plate over it, and a plate past the edge
        // under the third)
        let grid = GroundGrid { origin: Vec2::splat(-8.0), spacing: 1.0, cells: 16 };
        let holes: Vec<bool> = (0..256).map(|k| (3..7).contains(&(k % 16)) && k / 16 < 3).collect();
        let a = world::Arena::ending_at_ground(grid, &vec![GROUND; grid.side().pow(2)], GROUND).with_holes(&holes);
        let plate = |at: Vec2| deck(Vec3::new(at.x - 2.0, GROUND + 0.15, at.y - 2.0), Vec3::new(at.x + 2.0, GROUND + 0.25, at.y + 2.0));
        let (a, _) = a.with_piece(&plate(FORMATION[0]), Mat4::IDENTITY);
        let (a, _) = a.with_piece(&plate(FORMATION[2]), Mat4::IDENTITY);
        assert!(a.over_void(FORMATION[0].x, FORMATION[0].y) && a.over_void(FORMATION[2].x, FORMATION[2].y));
        for place in 0..FORMATION.len() {
            // (its y is GROUND under the feet: 0 for feet on the ground)
            let p = formation_place_on(Some(&a), None, place);
            assert!(p.y.abs() < 0.01 && !a.over_void(p.x, p.z), "place {place} at {p}");
        }
    }

    /// #1045's review: a hummer that fell out of the world stops just under `OUT_OF_WORLD` and keeps its collision,
    /// its roof maybe over it, and the editor's deletion parks what it deletes down there: neither is a floor to one
    /// falling in that column, nor is any floor under the world's.
    #[test]
    fn what_fell_out_of_the_world_is_no_floor() {
        // (a hummer's stand-in, 3 m tall past the edge, moved to 1 m under the world's floor)
        let (a, object) = edge_map().with_piece(&deck(Vec3::new(10.0, -1.0, -4.0), Vec3::new(30.0, 2.0, 4.0)), Mat4::IDENTITY);
        assert_eq!(a.movable(object, Mat4::IDENTITY), Ok(()));
        assert!(a.move_object(object, Mat4::from_translation(Vec3::Y * (driving::OUT_OF_WORLD - 1.0))));
        a.settle_moves();
        a.settle_moves();
        assert!(a.floor_below(20.0, 0.0, 0.0, world::Body::Character).is_some_and(|f| f.0 > driving::OUT_OF_WORLD), "its roof");
        assert!(in_void(&a, 20.0, 0.0, -100.0) && over_nothing(&a, Vec3::new(20.0, 0.0, 0.0), f32::INFINITY));
        // (and a floor under the world's is none)
        let (a, _) = edge_map().with_piece(&deck(Vec3::new(10.0, -601.0, -4.0), Vec3::new(30.0, -600.0, 4.0)), Mat4::IDENTITY);
        assert!(in_void(&a, 20.0, 0.0, -100.0));
    }

    /// #662's note on #674: a rider thrown out of a hummer lies limp with its place over its
    /// ragdoll's root (`place_thrown`, play_vehicle_seated.rs `tumble`). Over the ground, and past the
    /// edge on something, it lies on the floor under it and gets up there; past the edge with nothing
    /// under it (the floor the void's) its place goes down with its body, alive, and it doesn't get
    /// up; DEATH_DEPTH under the floor it dies as anyone gone over the edge does (`fell_to_death`: its
    /// hit points all taken, no blood), its place where its body is (what `died_falling` reads: no
    /// death splash). On a map with no edge nothing changes.
    #[test]
    fn a_rider_thrown_over_the_edge_falls_and_dies() {
        let (a, game) = (edge_map(), Game::empty(SchemaSet::default()));
        let mut u = Player::new(3);
        let place = |u: &Player| u.position + Vec3::Y * GROUND;
        // (on the ground, and past the edge on something 2 m up: on the floor under it, alive)
        assert!(!place_thrown(Some(&a), &mut u, Vec3::new(1.0, GROUND + 0.2, 2.0), GROUND, &game));
        assert!(!u.dead && place(&u).distance(Vec3::new(1.0, GROUND, 2.0)) < 1e-5 && u.prev_xz == Vec2::new(1.0, 2.0));
        assert!(!place_thrown(Some(&a), &mut u, Vec3::new(12.0, 2.2, 0.0), 2.0, &game));
        assert!(!u.dead && place(&u).distance(Vec3::new(12.0, 2.0, 0.0)) < 1e-5);
        // (past the edge over nothing, 5 m under the floor: falling, alive, its place at its body)
        u.height = 0.4;
        let root = Vec3::new(12.0, GROUND - 5.0, 0.0);
        assert!(place_thrown(Some(&a), &mut u, root, VOID_FLOOR, &game));
        assert!(!u.dead && place(&u).distance(root) < 1e-5 && u.height == 0.0);
        // (DEATH_DEPTH under it: dead there, its place at its body, no blood)
        let root = Vec3::new(12.0, GROUND - DEATH_DEPTH - 0.5, 0.0);
        assert!(place_thrown(Some(&a), &mut u, root, VOID_FLOOR, &game));
        assert!(u.dead && u.health <= 0.0 && u.blood.is_empty() && place(&u).distance(root) < 1e-4);
        assert!(place(&u).y < GROUND - DEATH_DEPTH && a.past_edge(u.position.x, u.position.z));
        // (a map with no edge, or none: the floor under it as before, however deep the root)
        let mut v = Player::new(3);
        let flat = world::Arena::flat(GROUND);
        for a in [Some(&flat), None] {
            assert!(!place_thrown(a, &mut v, root, VOID_FLOOR, &game));
            assert!(!v.dead && (place(&v).y - VOID_FLOOR).abs() < 1e-3);
        }
    }

    /// #674's "the hummer driven off it falls, and its riders with it", with #662's hummer: over the
    /// ground (its origin on it, a side over the edge) nothing goes down with it (`down_with` None);
    /// gone over the edge, a body beside it is put at its spot past the edge, else over the
    /// hummer's origin, and dies DEATH_DEPTH under the floor as anyone gone over the edge
    /// (`fell_to_death`), not before. On a map with no edge, never.
    #[test]
    fn a_hummer_gone_over_the_edge_takes_its_riders_down() {
        let (a, game) = (edge_map(), Game::empty(SchemaSet::default()));
        let at = |x: f32, y: f32, z: f32| Mat4::from_translation(Vec3::new(x, y, z));
        // (its origin on the ground at 7.5 m, its side 1.7 m out past the edge at 8 m)
        assert!(!gone_over(&a, at(7.5, GROUND, 0.0)));
        assert_eq!(down_with(&a, at(7.5, GROUND, 0.0), Vec3::new(9.2, GROUND, 0.0)), None);
        // (gone over: a spot past the edge kept; one over the ground taken over the origin, x and z,
        // at the spot's height)
        let place = at(10.0, GROUND - 3.0, 0.0);
        assert!(gone_over(&a, place));
        assert_eq!(down_with(&a, place, Vec3::new(12.0, GROUND - 3.0, 1.0)), Some(Vec3::new(12.0, GROUND - 3.0, 1.0)));
        assert_eq!(down_with(&a, place, Vec3::new(7.0, GROUND - 2.0, 1.0)), Some(Vec3::new(10.0, GROUND - 2.0, 0.0)));
        // (a body there: alive above DEATH_DEPTH, dead under it, with no blood)
        let mut u = Player::new(4);
        let put = |u: &mut Player, feet: Vec3| {
            u.position = feet - Vec3::Y * GROUND;
            u.height = 0.0;
        };
        put(&mut u, down_with(&a, place, Vec3::new(7.0, GROUND - 3.0, 1.0)).unwrap());
        assert!(!fell_to_death(&a, &mut u, &game) && !u.dead);
        let deep = at(11.0, GROUND - DEATH_DEPTH - 0.5, 0.0);
        put(&mut u, down_with(&a, deep, Vec3::new(13.0, GROUND - DEATH_DEPTH - 0.5, 0.0)).unwrap());
        assert!(fell_to_death(&a, &mut u, &game) && u.dead && u.health <= 0.0 && u.blood.is_empty());
        // (no edge: nothing goes down with it, however deep)
        assert!(!gone_over(&world::Arena::flat(GROUND), deep));
        assert_eq!(down_with(&world::Arena::flat(GROUND), deep, Vec3::ZERO), None);
    }

    /// #692's review of #662: a body the hummer carries down into the void is put where it sits each frame
    /// by `testtools::teleport` (a rider in its seat, play_vehicle_riders.rs `sit`; the driver's body,
    /// play_vehicles.rs `ride_along`), which sets where its fall began there, so a line under that went
    /// down with it and was never met: they died 520 m down as the ride ended. Carried (`death_line`:
    /// `vehicle_riders::aboard`), the line is the floor's: frame by frame down past the edge, `fall_from`
    /// set as the teleport sets it, the body is over the line until its feet are DEATH_DEPTH under the
    /// floor. Let go of in the void (`let_go`: a rider put out beside its seat in the air) it falls from
    /// where it was put, in the air over the void's floor, its place the same, and dies DEATH_DEPTH under
    /// the floor (`fell_to_death`), not under where it was put; on a pit's floor, on the ground, let go
    /// keeps where the teleport began its fall (no drop counted from the floor's height on landing) and
    /// stands. A dead one keeps its place.
    #[test]
    fn a_body_the_hummer_carries_dies_under_the_floor() {
        let game = Game::empty(SchemaSet::default());
        let grid = GroundGrid { origin: Vec2::splat(-8.0), spacing: 1.0, cells: 16 };
        // (edge_map's, with a pit 12 m deep within 3 m of the middle)
        let heights: Vec<f32> = (0..grid.side().pow(2)).map(|k| {
            let (i, j) = ((k % grid.side()) as f32 - 8.0, (k / grid.side()) as f32 - 8.0);
            if i.abs() <= 3.0 && j.abs() <= 3.0 { GROUND - 12.0 } else { GROUND }
        }).collect();
        let a = world::Arena::ending_at_ground(grid, &heights, GROUND);
        let mut u = Player::new(3);
        for k in 0..40 {
            let feet = Vec3::new(12.0, GROUND - 0.75 * k as f32, 0.0);
            testtools::teleport(&mut u, feet, 0.0);
            assert_eq!(u.fall_from, feet.y);
            assert!(feet.y >= line(u.fall_from, false), "the line under the teleport's spot is never met");
            assert_eq!(feet.y < line(u.fall_from, true), feet.y < GROUND - DEATH_DEPTH, "carried at {feet}");
        }
        // (let go 10 m down: falling from rest over the void's floor, its place where it was put, alive; put 20.5 m down by a
        // teleport, alive by its line; let go there, dead, no blood, its place where its body is)
        let mut v = Player::new(3);
        let place = |u: &Player| u.position + Vec3::Y * (GROUND + u.height);
        let spot = Vec3::new(12.0, GROUND - 10.0, 0.0);
        testtools::teleport(&mut v, spot, 0.0);
        let_go(&a, &mut v);
        assert!(matches!(v.action, Action::JumpFall) && v.was_air && v.vy == 0.0 && v.air_velocity == Vec3::ZERO);
        assert!(place(&v).distance(spot) < 1e-3 && (v.position.y + GROUND - VOID_FLOOR).abs() < 1e-3 && v.height > 0.0, "{}", place(&v));
        assert!(v.fall_from == GROUND && !fell_to_death(&a, &mut v, &game) && !v.dead);
        let spot = Vec3::new(12.0, GROUND - DEATH_DEPTH - 0.5, 0.0);
        testtools::teleport(&mut v, spot, 0.0);
        assert!(!fell_to_death(&a, &mut v, &game) && !v.dead);
        let_go(&a, &mut v);
        // (its place where its body is: `settle_body` asks the current map's arena, none here, so its height is left over the
        // void's floor)
        assert!(fell_to_death(&a, &mut v, &game) && v.dead && v.blood.is_empty());
        assert!(place(&v).distance(spot) < 1e-3);
        // (dead, let go again: its place kept)
        let before = (v.position, v.height);
        let_go(&a, &mut v);
        assert_eq!((v.position, v.height), before);
        // (on the pit's floor: on the ground, kept, standing)
        let mut w = Player::new(3);
        testtools::teleport(&mut w, Vec3::new(0.5, GROUND - 12.0, 0.5), 0.0);
        let_go(&a, &mut w);
        assert!(w.fall_from == GROUND - 12.0 && matches!(w.action, Action::None) && w.height == 0.0);
    }

    /// #692's review of #662: a rider the hummer lets go of on its feet deep under the ground beside a hole (its
    /// spot out beside its seat past the hole's rim, as the hummer went in: a Move To, or the driver's body dead
    /// first) is set falling (`let_go`), so nothing holds it there: in the air, the ground loop's hold for one the
    /// AI steers (no floor under it) isn't asked, and its floor is the void's (`void_under_rim`, as for one whose
    /// fall took it under the rim). Before, it stood there under the ground, held each frame, for good.
    #[test]
    fn a_rider_let_go_under_the_ground_falls() {
        let a = hole_map();
        let mut u = Player::new(3);
        let spot = Vec3::new(2.4, GROUND - 1.5, 0.0);
        assert!(!a.over_void(spot.x, spot.z) && in_void(&a, spot.x, spot.z, spot.y));
        testtools::teleport(&mut u, spot, 0.0);
        let_go(&a, &mut u);
        assert!(u.action.airborne() && u.fall_from == GROUND && (u.position.y + GROUND + u.height - spot.y).abs() < 1e-3);
        assert_eq!(void_under_rim(&a, u.action.airborne(), u.position.y + GROUND), Some(VOID_FLOOR));
        // (a little into the ground: not the void, it stands and comes up onto the ground as anywhere)
        let mut w = Player::new(3);
        testtools::teleport(&mut w, Vec3::new(2.4, GROUND - 0.3, 0.0), 0.0);
        let_go(&a, &mut w);
        assert!(!w.action.airborne() && w.fall_from == GROUND - 0.3);
    }

    /// edge_map's 16 m ground with a 4 m hole in its middle (#692): x and z from -2 to 2.
    fn hole_map() -> world::Arena {
        let grid = GroundGrid { origin: Vec2::splat(-8.0), spacing: 1.0, cells: 16 };
        let n = grid.cells as usize;
        let holes: Vec<bool> = (0..n * n).map(|k| (6..10).contains(&(k % n)) && (6..10).contains(&(k / n))).collect();
        world::Arena::ending_at_ground(grid, &vec![GROUND; grid.side().pow(2)], GROUND).with_holes(&holes)
    }

    /// #692's test of the test map's respawn (play_testsquad.rs `fresh`): one dead deep under the ground round a hole
    /// (its fall took it under the far rim) is in the void (`in_void`), its floor looked for from where it died the
    /// void's (`void_below`: it came back 1000 m down and stayed there), and it is brought back onto the ground
    /// (`back_on_ground`, `out_of_void`): over where it died when that is INSET clear of the hole, else the nearest
    /// place that is. One over the hole or past the edge as `onto_ground` brings it. One on the ground, or a little
    /// into it, isn't brought (play_testsquad.rs stands it on its floor there), nor one under a ground with no hole
    /// (#674's: its floor there is the flat floor's height, its ground's).
    #[test]
    fn one_dead_under_the_ground_comes_back_on_it() {
        let a = hole_map();
        assert_eq!(a.holes(), 16);
        let down = GROUND - DEATH_DEPTH - 1.0;
        // (under the far rim, 0.5 m past it: brought INSET clear of the hole, near it, on the ground)
        let rim = Vec3::new(0.0, down, 2.5);
        assert!(in_void(&a, rim.x, rim.z, rim.y) && !a.over_void(rim.x, rim.z));
        assert_eq!(void_below(&a, rim.x, rim.z, rim.y + STEP_UP), Some(VOID_FLOOR));
        let to = back_on_ground(&a, rim).expect("brought onto the ground");
        assert!(a.clear_of_void(to, INSET) && a.ground(to.x, to.y) == Some(GROUND) && to.distance(rim.xz()) < 1.5, "{to}");
        // (far from the hole: over where it died)
        let far = Vec3::new(5.0, down, -5.0);
        assert_eq!(back_on_ground(&a, far), Some(far.xz()));
        // (over the hole, and past the edge: as onto_ground brings them)
        let over = back_on_ground(&a, Vec3::new(0.5, down, 0.5)).expect("brought out of the hole");
        assert!(a.clear_of_void(over, INSET) && a.ground(over.x, over.y) == Some(GROUND), "{over}");
        assert_eq!(back_on_ground(&a, Vec3::new(12.0, down, 0.0)), Some(Vec2::new(7.0, 0.0)));
        // (on the ground, and a little into it: not brought)
        assert_eq!(back_on_ground(&a, Vec3::new(5.0, GROUND, -5.0)), None);
        assert_eq!(back_on_ground(&a, Vec3::new(5.0, GROUND - 0.3, -5.0)), None);
        // (no hole: under the ground isn't the void)
        assert_eq!(back_on_ground(&edge_map(), far), None);
    }

    /// #692: under a ground with a hole, the floor of a point that found none is the void only deep down
    /// (`under_ground`, `deep`: more than UNDER_GROUND under the ground's top), and the ground's top a
    /// little under it. On the flat test map (its ground's top at GROUND) the test map's tall pickup, its
    /// corner 0.7 m into the floor, looks for its floor from 0.2 m under the top and comes up onto it; a
    /// Frag under the far rim (from 0.7 to 1.2 m under) and a body 20 m down are in the void. A raised
    /// rim and a lowered pit's are measured from their own tops: a Frag 0.3 m into a pit's far rim, 4 m
    /// under the floor, comes up onto the pit's floor, not to the flat floor's height (#692's review).
    #[test]
    fn deep_under_the_ground_is_the_void() {
        let top = |under: f32| GROUND - under;
        assert_eq!(under_ground(GROUND, top(0.7) + 0.5), GROUND);
        assert_eq!(under_ground(GROUND, GROUND + 0.5), GROUND);
        assert_eq!(under_ground(GROUND, top(UNDER_GROUND)), GROUND);
        for under in [0.7, 1.2, 20.0] {
            assert_eq!(under_ground(GROUND, top(under)), VOID_FLOOR);
            assert!(deep(GROUND, top(under)));
        }
        assert!(!deep(GROUND, top(0.2)) && !deep(GROUND, GROUND));
        // (a raised rim's, a lowered pit's)
        assert_eq!(under_ground(GROUND + 3.0, GROUND + 3.0 - 0.2), GROUND + 3.0);
        assert_eq!(under_ground(GROUND + 3.0, GROUND + 2.0), VOID_FLOOR);
        let pit = GROUND - 4.0;
        for under in [0.1, 0.3, 0.5] {
            assert_eq!(under_ground(pit, pit - under), pit);
        }
        assert_eq!(under_ground(pit, pit - 0.6), VOID_FLOOR);
    }
}
