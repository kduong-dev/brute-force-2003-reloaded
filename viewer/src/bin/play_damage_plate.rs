//! The damage triggers: the damage plate (#228, the tutorial's step 9 of #28; its box #487;
//! viewer/docs/triggers/the-damage-plate.md) and the damage sphere (#488; viewer/docs/triggers/
//! the-damage-sphere.md): detectors that hurt what's in them while they're enabled. A child of
//! play_triggers.rs: their class is the runtime's detector (`ClassState::Detector` with its
//! `damage`), and its system deals the hits to the characters. Written from default.xbe's code;
//! take15 (B2) measures the plate and #82's take01 the sphere.
//!
//! The damage plate, the class h_130818c0 (`trigger_damage_plate`, 0xf7cee13f, made by the factory
//! FUN_0020a620: a 0x134-byte object, FUN_001fa890, vtable 0x3967c8; its parser FUN_001fa8f0 runs the
//! plate detector's, FUN_001f9d40, which reads `size`, then `damage-type` +0x130, h_e022d922 +0x12c and
//! h_18499bb9 +0x128; its constructor: amount 0, falloff 0, damage-type 1): a plate detector (its
//! box of half-extents `size` in the trigger's frame, its occupants (the bodies touching it:
//! play_triggers.rs `touches`, a guess for the game's bone bodies) and their ENTER / EXIT as any
//! detector's), whose update (0x1fa990) runs the detector's (FUN_001f9680) and then, while it's
//! enabled, FUN_001f8510: for every occupant in its list (+0xdc: from its first frame in the
//! volume, until 0.2 s after it leaves) that's in the world and not dead, the amount x the falloff
//! (FUN_001f8420: by the distance from the trigger to the occupant against the falloff radius,
//! the larger of the box's x and z half-extents, vtable +0x64 0x1f8830) x dt, as a damage record
//! (FUN_00222f60) of `damage-type` from the trigger's place to the character's handler (0x125600:
//! its difficulty step and its factor for the type, play_damage.rs), with no attacker. A negative
//! amount heals instead: the hit points raised by it x dt, at most to the most, with no falloff and
//! no test of the occupant (FUN_001f8510's other branch). (#228 read the class as the damage
//! sphere's, vtable 0x396530, a 5 m ball; #487 corrected it.)
//!
//! The damage sphere, the class h_0adb4e81 (`damage-proximity-detector`, `trigger_damage`
//! 0x1e966ec0, the same factory: a 0x12c-byte object, FUN_001fa680, vtable 0x396530; its parser
//! FUN_001fa740 runs the proximity detector's, FUN_001fa520, which reads `radius`, then the same three
//! attributes into a damage block at +0x11c; its constructor: radius 5, amount 0, falloff 0, damage-type
//! 1) is the same thing on a proximity detector: a ball of `radius` at the trigger's place (its
//! phantom, always made by its link 0x1fa2c0: an Ipion sphere, FUN_001fa330; the demo's stand-in
//! for the bodies in it is the proximity detector's `inside`, the body's axis against the ball),
//! the same occupant list and, from its update 0x1fa7e0, the same FUN_001f8510 on its block; its
//! falloff radius (0x1f8890) is its `radius`. Everything below holds for both. The 41 in the data
//! (BALLISTIC, BLADED, FLAME and EXPLOSION, 0 to 1000 a second, radius 3 to 18): m09_b's seven
//! and m09_c's six (the blade doors' pairs, a weak and a strong one, and m09_b's bug swarm's),
//! m02_a's ten, m04_a's four, m04_c's, m07_b's and m07_c's three each, e05's two, m01_b's, m02_c's
//! and m05_y's one each.
//!
//! Who is hurt is the trigger's filter (FUN_001fb980, `Filter`): squad types (the player and the
//! AI squad mates alike, whatever their team; an enemy or an NPC of another type takes nothing:
//! the blade doors', the fire pits') or any character (m09_b's B1, e40's h_fae4392a: the enemies
//! and NPCs of `Squad` too, with their own side's step, `Hit::on`).
//!
//! The tutorial's plate, trigger_damage_plate524 at (27.9, 17.4, 67.6): BALLISTIC 20 a second, flat,
//! a box of half-extents 4 2 4, squad types. The show_patrol_2 script's 103s at 0.108 s start
//! timer528 (1 s) and enable the plate (USER1 -> ENABLE); the timer's pulse disables it. Tex,
//! warped to direction_point2 at 0.09 s, 2.6 m from its middle, takes 20 x 0.6 (STANDARD's step on
//! the squad) = 12 a second for the second: take15 measured 115 -> 102.7 over clk 182803-183813
//! (12.2 a second). The script has no 122, so the world's cutscene bit is off and the handler deals it.
//! m09_b's `trigger_damage614` (BALLISTIC 10 a second, radius 5, squad types), which the level's
//! m09_b_bug_path script carries over the squad for 30 s, takes 10 x 0.6 = 6 a second off Brutus
//! standing at the start: #82's take01 watched 105 -> 92.34 over 2.17 s (5.5-6.6 a second).
//!
//! The hit isn't a weapon's: no hit part, no damage-multiplier (FUN_00125940 is the weapons' record
//! builder's), no push of its own (the constructor's 1.0); the death it causes is thrown straight up
//! (`deal`, #366: a body-less record with no way, merged with the up-kick). The first hit on a
//! character goes through play.rs `hurt` (but no blood:
//! take15 shows none); the rest of its frames' small amounts come off its hit points directly, as
//! play_scenery.rs's damage areas do, unless one would kill it. Each asks its hurt line of the
//! chatter gate (play_chatter.rs: a bare record, no attacker, the line by the hit points; the
//! replay delays keep it to the first or two). Not done: the HUD's
//! damage direction indicator (FUN_000b2ef0, FUN_000b3010), which take15 shows on all four sides,
//! and the health bar's flash (viewer/docs/triggers/not-done-here.md, "Not done").
//!
//! Test hook: BF_COMBAT_LOG=1 prints each hit from a plate or a sphere (this frame's, the total so
//! far and the hit points left), the first with its factors (`Hit::report`); the triggers are named
//! as the level's editor did (trigger_damage622) when it is set, and BF_TRIGGER_LOG=1 lists each
//! detector with what it deals.

use super::*;
use super::super::damage::{Difficulty, Hit};
use super::super::{editor, placed_doors};

/// One frame's hit from a damage plate or sphere, waiting for the world (`deal`): the character by
/// its detector name (`actor_name`), the amount this frame (negative: healing) and the trigger's
/// amount a second it comes of (for the log), its damage-type, where it came from (the trigger's
/// place), which trigger (for the log) and what kind it is ("a damage plate", "a damage sphere":
/// the hit's name in the combat log).
pub(crate) struct PlateHit {
    victim: u32,
    amount: f32,
    rate: f32,
    damage_type: i64,
    from: Vec3,
    by: String,
    kind: &'static str,
}

/// The characters a damage plate or sphere has hurt since it was enabled (by detector name and
/// trigger), for the first-hit rule and the log: the amount dealt so far and when the last hit was.
/// A trigger enabled again starts its list again, on the frame it is enabled and whether or not anyone
/// is in it yet (`Triggers::plate_restarts`, which `plate_damage` fills and `deal` takes first: a
/// victim that comes in later, as at B0 and B1, whose spheres are enabled while empty, starts afresh);
/// all of it is reset as each map starts.
#[derive(Resource, Default)]
struct PlateVictims(HashMap<(u32, String), (f32, f32)>);

/// The plates' and spheres' frame: after the triggers' (`super::run`), which collected the hits.
pub fn plugin(app: &mut App) {
    app.init_resource::<PlateVictims>()
        .add_systems(OnEnter(AppState::Playing), |mut commands: Commands| commands.insert_resource(PlateVictims::default()))
        // (held with the triggers in the map editor's edit mode, #230: an NPC left in the plate
        // takes nothing meanwhile)
        .add_systems(Update, deal.after(super::run)
            .run_if(in_state(AppState::Playing).and(not(in_state(super::super::editor::EditorMode::Edit)))));
}

/// FUN_001f8420: the share of a damage plate's or sphere's amount at distance `d` from its middle, its
/// falloff radius `r` (vtable +0x64, the plate's 0x1f8830, the sphere's 0x1f8890:
/// `Volume::falloff_radius`), by its falloff h_e022d922: 0 all of it; 1 (1 - d / r) and
/// 2 (1 - d / r)^2 within r; 3 all of it to r / 2, then 1 - 2 (d / r - 0.5) to r; none beyond r for
/// 1-3, and none for any other mode.
fn falloff(mode: i64, d: f32, r: f32) -> f32 {
    let within = d <= r && r > 0.0;
    match mode {
        0 => 1.0,
        1 if within => 1.0 - d / r,
        2 if within => (1.0 - d / r) * (1.0 - d / r),
        3 if within && d <= r * 0.5 => 1.0,
        3 if within => 1.0 - 2.0 * (d / r - 0.5),
        _ => 0.0,
    }
}

impl Triggers {
    /// FUN_001f8510, from the update of damage plate or sphere `i` while it's enabled (the plate's
    /// 0x1fa990, the sphere's 0x1fa7e0): each occupant that's a living character in the world
    /// (`actors`) takes this frame's share, its amount x the falloff at its distance x dt, as a hit
    /// for `deal`. A plain detector has no damage and does nothing here.
    pub(super) fn plate_damage(&mut self, i: usize, dt: f32, actors: &[Actor]) {
        let ClassState::Detector { volume, occupants, damage: Some(d), .. } = &self.live[i].state else { return };
        let Some(at) = self.live[i].t.transform else { return };
        let middle = at.w_axis.truncate();
        // (vtable +0x64: the plate's 0x1f8830, the larger of the box's x and z half-extents; the
        // sphere's 0x1f8890, its radius)
        let radius = volume.falloff_radius();
        let kind = if self.live[i].t.tag == data::H_DAMAGE_SPHERE { "a damage sphere" } else { "a damage plate" };
        let by = self.label(self.live[i].t.name);
        // (enabled since its last frame: its victims' list starts again, `PlateVictims`; asked
        // whether or not anyone is in it yet)
        if self.plates_on.insert(i) {
            self.plate_restarts.push(by.clone());
        }
        let mut hits = vec![];
        for o in occupants {
            let Some(a) = actors.iter().find(|a| a.name == o.name) else { continue };
            // FUN_001f8510's two branches: a negative amount heals each occupant by it x dt, with
            // no falloff and no test (+0x54 raised, at most to +0x50); else the amount x the
            // falloff at its distance (the object's place, its transform's +0x24: a character's
            // feet here) x dt
            let amount = if d.amount < 0.0 { d.amount * dt } else { d.amount * falloff(d.falloff, a.feet.distance(middle), radius) * dt };
            if amount != 0.0 {
                hits.push(PlateHit { victim: o.name, amount, rate: d.amount, damage_type: d.damage_type, from: middle, by: by.clone(), kind });
            }
        }
        self.plate_hits.extend(hits);
    }
}

/// #999 uses the campaign sphere contact and damage rules for placed axes. A campaign
/// sphere's own trigger record can count the squad alone; a placed one hits every living character, enemies
/// too: Reloaded's own choice (#999 asks for it). The two spheres
/// move with the ring, never with its spinning joint.
fn blade_hits(hits: &mut Vec<PlateHit>, actors: &[Actor], root: &Transform, blade: &placed_doors::Blade, id: u32, dt: f32) {
    for (i, &(offset, radius, damage)) in blade.rig.zones.iter().enumerate() {
        let from = root.transform_point(offset);
        let at = Mat4::from_translation(from);
        let inv = Mat4::from_translation(-from);
        for a in actors {
            if !inside(Volume::Sphere(radius), &at, &inv, a) { continue }
            let amount = damage.amount * falloff(damage.falloff, a.feet.distance(from), radius) * dt;
            if amount > 0.0 {
                hits.push(PlateHit { victim: a.name, amount, rate: damage.amount, damage_type: damage.damage_type,
                                     from, by: format!("placed blade {id}/{i}"), kind: "a damage sphere" });
            }
        }
    }
}

/// The plates' and spheres' hits this frame on the characters (see the module notes): healing raises
/// the hit points (at most to the most); damage goes through the character's handler (`Hit::on`: the
/// difficulty step and the factor for its type; none during a cutscene), the first hit from a
/// trigger through play.rs `hurt`, the rest straight off the hit points unless it would kill.
/// The record has no attacker (`Cause::trigger`: FUN_001f8510's +0x14 is 0), so a brain that knows
/// no enemy draws no stun or knock-down from the first hit (play_enemies.rs `posted_event`, #488).
/// Not done: the game sends every frame's share through the handler, so a brain that knows an
/// enemy would see the run of hits fill its damage record and draw EVT_DAMAGE_HEAVY, which the
/// demo's one hit doesn't.
/// The victims are looked up among the controlled character and `Squad`, which holds the AI squad
/// mates and every NPC and enemy the test tools and the spawn-triggers made: a trigger whose filter
/// takes any character (m09_b's B1) hurts them all.
#[allow(clippy::too_many_arguments)]
fn deal(mut tr: ResMut<Triggers>, mut player: ResMut<Player>, mut squad: ResMut<Squad>, game: Res<GameData>, difficulty: Res<Difficulty>,
        mut victims: ResMut<PlateVictims>, time: Res<Time>, placements: Res<editor::Placements>,
        blades: Query<(Entity, &editor::PlacedId, &Transform, &placed_doors::Blade)>) {
    // (a plate or sphere enabled this frame: its victims' list starts again, hits or none)
    for by in std::mem::take(&mut tr.plate_restarts) {
        victims.0.retain(|(_, b), _| b != &by);
    }
    let mut hits = std::mem::take(&mut tr.plate_hits);
    if !blades.is_empty() && !super::super::editor_freeze::on() && frame_dt(&time) > 0.0 {
        let actors = actors(&player, &squad, &game.0);
        for (root, id, at, blade) in &blades {
            if placed_doors::blade_on(&placements, id.0, root) {
                blade_hits(&mut hits, &actors, at, blade, id.0, frame_dt(&time));
            }
        }
    }
    if hits.is_empty() {
        return;
    }
    let now = player.sim_time;
    let log = std::env::var("BF_COMBAT_LOG").is_ok();
    for h in hits {
        let Some(u) = std::iter::once(&mut *player).chain(squad.0.iter_mut()).find(|u| actor_name(u) == h.victim && !u.dead && !u.absent) else { continue };
        if h.amount < 0.0 {
            u.health = (u.health - h.amount).min(u.max_health);
            continue;
        }
        // (the handler's early exit, 0x125600: nobody is hurt while a cutscene has the world)
        if super::super::script::in_cutscene() {
            continue;
        }
        let mut hit = Hit::new(h.amount, h.kind, h.damage_type);
        // (FUN_001f8510's record: no attacker at all, so a brain that knows no enemy draws no reaction from it)
        let cause = chatter::Cause::trigger(h.damage_type);
        let amount = hit.on(u, &game.0, &difficulty);
        if amount <= 0.0 {
            continue;
        }
        let key = (h.victim, h.by.clone());
        let first = !victims.0.contains_key(&key);
        let middle = u.position + Vec3::Y * (GROUND + BODY_HEIGHT * 0.5);
        if first || amount >= u.health {
            if first {
                hit.report(u, &game.0, now);
            }
            // (no push: the record's is 0, FUN_00222f60's; and no blood: take15 shows none on Tex
            // through the plate's second, 7.25-8.3 s, as the demo's burning liquids draw none)
            let bled = u.blood.len();
            hurt(u, &game.0, amount, cause, Vec3::ZERO, middle, -1);
            u.blood.truncate(bled);
            // (a kill's own shoves, #366: FUN_001f8510's record has no body and a zero way, its push
            // the constructor's 1.0 and the gate open, so the hit request is body-less with no way
            // and the up-kick merges into it: straight up, the all-body share of 0.5 x (2 x the
            // frame's share + 1) x 37, at most 75 -- a hop of ~5 m/s for a 20 HP/s plate, the full
            // 12 m/s from ~70 HP/s: not filmed, take03 of #307's trainer kill is the same shape)
            if u.dead {
                let root = super::super::missile::root_point(u);
                super::super::ragdoll::death_shoves(u, super::super::ragdoll::Target::None, root, Vec3::ZERO, amount, h.damage_type, 1.0);
            }
        } else {
            // (a hit through the handler all the same: its hurt line, FUN_00125ad0)
            chatter::hurt_line(u, cause, amount);
            u.lose_health(amount);
        }
        let entry = victims.0.entry(key).or_insert((0.0, now));
        entry.0 += amount;
        entry.1 = now;
        if log {
            // (its distance to the trigger's middle, feet to place: the falloff's d)
            let d = (u.position + Vec3::Y * GROUND).distance(h.from);
            println!("t {now:.2}: {} ({} a second, type {}) hurts {} by {:.2} this frame ({:.2} so far, {d:.2} m from {:.1}): {:.1} / {:.0}", h.by, h.rate, h.damage_type,
                     unit_name(u), amount, entry.0, h.from, u.health, u.max_health);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// e16's h_eb804541 (half-extents 2 2 2, FLAME 20, falloff 1: data): its falloff radius is
    /// the larger of x and z (0x1f8830), 2 m, so 1 m from its middle it deals half its amount;
    /// a box wider in z takes z (m14_c's kill floor 88 5 8: 88 would be x).
    #[test]
    fn falloff_radius_is_the_larger_of_x_and_z() {
        let r = Volume::Plate(Vec3::new(2.0, 2.0, 2.0)).falloff_radius();
        assert_eq!(r, 2.0);
        assert!((falloff(1, 1.0, r) - 0.5).abs() < 1e-6);
        assert_eq!(Volume::Plate(Vec3::new(4.0, 9.0, 3.0)).falloff_radius(), 4.0);
        assert_eq!(Volume::Plate(Vec3::new(1.0, 9.0, 6.0)).falloff_radius(), 6.0);
        assert_eq!(Volume::Sphere(5.0).falloff_radius(), 5.0);
    }

    /// A character standing at `feet`, as `actors` makes one (the demo's cylinder).
    fn actor_at(feet: Vec3) -> Actor {
        Actor { name: 1, kind: 0, squad_type: true, human: true, team: 0, feet, height: BODY_HEIGHT, radius: BODY_RADIUS }
    }

    /// The tutorial's plate (4 2 4 at (27.88, 17.43, 67.59): data): 4.7 m along x is outside its
    /// box (the demo's #228 5 m sphere had it inside), 3 m inside; and m14_c's kill floor 284
    /// (88 5 12, its x axis turned to +z: the data's transform) reaches 50 m along its long side,
    /// not along the short one.
    #[test]
    fn the_box_is_the_plate_in_its_own_frame() {
        let at = Mat4::from_translation(Vec3::new(27.88, 17.43, 67.59));
        let (volume, inv) = (Volume::Plate(Vec3::new(4.0, 2.0, 4.0)), at.inverse());
        assert!(!inside(volume, &at, &inv, &actor_at(Vec3::new(27.88 + 4.7, 17.43, 67.59))));
        assert!(inside(volume, &at, &inv, &actor_at(Vec3::new(27.88 + 3.0, 17.43, 67.59))));
        let at = Mat4::from_translation(Vec3::new(-96.4, 29.6, -1.1)) * Mat4::from_rotation_y(-std::f32::consts::FRAC_PI_2);
        let (volume, inv) = (Volume::Plate(Vec3::new(88.0, 5.0, 12.0)), at.inverse());
        assert!(inside(volume, &at, &inv, &actor_at(Vec3::new(-96.4, 29.6, -1.1 + 50.0))));
        assert!(!inside(volume, &at, &inv, &actor_at(Vec3::new(-96.4 + 50.0, 29.6, -1.1))));
    }

    /// m09_b's door B2 and its two damage spheres, radius 5 (the door at (2.33, 10.59, -327.03), its x
    /// axis (-0.705, 0, -0.710), the open side along it; trigger_damage622 at (3.70, 10.68, -326.41),
    /// trigger_damage591 at (4.80, 10.58, -325.51): data), for a character walking the door's axis on
    /// the floor the demo has under it (y 6.39: the ground a test NPC finds there): the demo's body
    /// (`inside`: its axis against the ball grown by its 0.4 radius) is in the weak ball from 3.0 m in
    /// front of the door's plane and not at 3.3 m, in the strong one from 1.7 m and not at 2.1 m. The
    /// edges stand for the game's own, which no footage has measured yet (#488's M2): this pins the
    /// demo's, so a change to the body test shows here.
    #[test]
    fn the_blade_doors_balls_reach_so_far_in_front_of_the_plane() {
        let (door, axis) = (Vec3::new(2.33, 10.59, -327.03), Vec3::new(-0.705, 0.0, -0.710));
        let at_s = |s: f32| actor_at(Vec3::new(door.x + axis.x * s, 6.39, door.z + axis.z * s));
        let in_ball = |centre: Vec3, s: f32| {
            let at = Mat4::from_translation(centre);
            inside(Volume::Sphere(5.0), &at, &at.inverse(), &at_s(s))
        };
        let (weak, strong) = (Vec3::new(3.70, 10.68, -326.41), Vec3::new(4.80, 10.58, -325.51));
        assert!(in_ball(weak, 3.0) && !in_ball(weak, 3.3));
        assert!(in_ball(strong, 1.7) && !in_ball(strong, 2.1));
        // (a character 1 m in front of the plane is in both: B2's kill zone)
        assert!(in_ball(weak, 1.0) && in_ball(strong, 1.0));
        // (and 6 m out, in neither)
        assert!(!in_ball(weak, 6.0) && !in_ball(strong, 6.0));
    }

    /// The damage sphere's falloff radius is its `radius` and the three modes cut at it as the
    /// plate's do (FUN_001f8420 is the one function): a ball of radius 5 with falloff 1 deals half
    /// its amount 2.5 m from its middle, none beyond 5 m; falloff 0 deals all of it anywhere.
    #[test]
    fn the_ball_falls_off_to_its_radius() {
        let r = Volume::Sphere(5.0).falloff_radius();
        assert!((falloff(1, 2.5, r) - 0.5).abs() < 1e-6);
        assert_eq!(falloff(1, 5.1, r), 0.0);
        assert_eq!(falloff(0, 99.0, r), 1.0);
    }

    /// sdm_m07's lava strip (10 1 3 at (-141.3, 49.17, 50.38), x axis (0.90, 0, -0.43): data): a
    /// character standing 1 cm above its top face (feet 50.182, top 50.1715) is in it (`touches`),
    /// one 10 cm above is not, and 8 m across is not.
    #[test]
    fn a_body_resting_on_the_top_face_touches_the_box() {
        let at = Mat4::from_cols(Vec3::new(0.90, 0.0, -0.43).normalize().extend(0.0), Vec4::Y, Vec3::new(0.43, 0.0, 0.90).normalize().extend(0.0),
                                 Vec3::new(-141.3, 49.17, 50.38).extend(1.0));
        let (volume, inv) = (Volume::Plate(Vec3::new(10.0, 1.0, 3.0)), at.inverse());
        assert!(touches(volume, &inv, &actor_at(Vec3::new(-141.3, 50.182, 50.38))));
        assert!(!touches(volume, &inv, &actor_at(Vec3::new(-141.3, 50.27, 50.38))));
        assert!(!touches(volume, &inv, &actor_at(Vec3::new(-141.3 + 0.43 * 8.0, 50.182, 50.38 + 0.90 * 8.0))));
    }
}
