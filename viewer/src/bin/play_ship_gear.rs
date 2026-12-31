//! Pilot-operated gear and the Atlas hold panel (#1043).
use super::*;
use bf_viewer::ship_rooms::{pieces, Sheet, Triangle};

use bf_viewer::troop_ship::{rooms::{DOOR, HOLD_BACK, HOLD_END, MAIN_DECK}, LEAF_SLID};

/// Child names match the positive and negative halves of the picture in troop_ship::hold_parts.
pub(crate) const LEAVES: [&str; 2] = ["Atlas starboard door", "Atlas port door"];

/// Centre of the 15 cm square on #1043's wall panel, measured in the assembled
/// Atlas at the four corners of material h_0d0b1e6d. Also the use ring's target.
pub(crate) const PANEL: Vec3 = Vec3::new(1.7055, 5.355, 2.976);

/// A separate draw of the existing square so each Atlas can tint it independently.
pub(crate) const SWITCH: &str = "Atlas ramp switch";

/// Slide the picture back to its seam, keeping the open offset of the original interior.
pub(crate) fn leaf_pose(i: usize, shut: f32) -> Transform {
    let side = if i == 0 { 1. } else { -1. };
    Transform::from_translation(Vec3::new(side * LEAF_SLID.x, 0., LEAF_SLID.y) * (1. - eased(shut)))
}

/// Only the exposed part of each leaf needs collision. The wall covers the rest.
fn door_solid(shut: f32) -> Vec<([Vec3; 3], u8)> {
    let mut solid = Vec::new();
    if shut <= 0. { return solid; }
    for i in 0..2 {
        let offset = leaf_pose(i, shut).translation;
        let edge = if i == 0 { DOOR.0 } else { -DOOR.0 };
        let a = Vec3::new(offset.x, DOOR.1, HOLD_END + offset.z);
        let b = a.with_x(edge);
        let c = b.with_y(DOOR.2);
        let d = a.with_y(DOOR.2);
        for tri in [[a, b, c], [a, c, d], [c, b, a], [d, c, a]] {
            solid.push((tri, bf_viewer::ship_rooms::HOLLOW_METAL));
        }
    }
    solid
}

/// Reach is Reloaded tuning. Stay on this deck and on the panel side of the wall.
/// A person caught in the hold can open from the other side at the seam (#1043).
fn reach(feet: Vec3, closing: bool) -> Option<Vec3> {
    if (feet.y - MAIN_DECK).abs() > 0.85 { return None; }
    if feet.z >= HOLD_BACK && feet.xz().distance(Vec2::new(1.36, 2.98)) < 1.65 {
        Some(PANEL)
    } else if closing && (HOLD_END - 1.5..=HOLD_END).contains(&feet.z) && feet.x.abs() < 1.25 {
        Some(Vec3::new(0., PANEL.y, HOLD_END))
    } else { None }
}

/// Conservative crew envelope from the deck extents in maps/troop-ship.md.
/// Empty parked ships must be boardable again even if the last occupant respawns.
fn aboard(p: Vec3) -> bool {
    (2.2..11.9).contains(&p.y) && p.x.abs() < 5. && (-20.0..10.9).contains(&p.z)
}

/// Leave shoulder room at the seam. A player standing beside the panel clears it.
fn in_door(p: Vec3) -> bool {
    p.x.abs() < DOOR.0 + 0.4 && (HOLD_END - 0.48..HOLD_BACK + 0.48).contains(&p.z)
        && p.y < DOOR.2 && p.y + BODY_HEIGHT > DOOR.1
}

/// Test the sweep from the folded ramp to the ground. The margin allows for the
/// player's radius and the arc of the foot between poses (Reloaded estimates).
fn in_ramp(p: Vec3, body: &Body, down: f32) -> bool {
    if p.x.abs() > 2.5 || p.z > -3. || p.y > 4. { return false; }
    let mut low = Vec3::MAX;
    let mut high = Vec3::MIN;
    for angle in [0., down] {
        for (tri, _) in body.ramp.solid(angle) {
            for v in tri { low = low.min(v); high = high.max(v); }
        }
    }
    p.x.abs() < high.x + 0.45 && (low.z - 0.55..high.z + 0.55).contains(&p.z)
        && p.y <= high.y + 0.35 && p.y + BODY_HEIGHT > low.y - 0.5
}

impl Ship {
    /// Offer a single press on this ship only. The caller owns the normal E/X prompt priority.
    pub(crate) fn ramp_panel(&mut self, feet: Vec3, press: bool) -> Option<(Vec3, bool)> {
        let gear = &mut self.gear;
        let point = reach(feet, gear.panel_closed)?;
        if press {
            gear.panel_closed = !gear.panel_closed;
            if std::env::var_os("BF_VEHICLE_LOG").is_some() {
                println!("Atlas panel: {}", if gear.panel_closed { "close" } else { "open" });
            }
        }
        Some((point, gear.panel_closed))
    }
}

/// The kit's named children. The Phoenix guns remain separate.
const PARTS: [&str; 5] = ["nose strut", "nose wheels", "left skid", "right skid", "Phoenix skid pads"];

/// Top of the Phoenix leg envelope, from the borrowed Atlas leg's upper bound in phoenix/hull.rs.
const LEG_TOP: f32 = -6.63 + (5.05 + 0.94) * 0.82;
/// Estimated attachment to the rigid pad, just above its sole. Travel matches the existing gear.
const LEG_FOOT: f32 = -6.63 + 0.25;
/// Upward travel in metres for the pads under the Phoenix side armour (#1043).
const PAD_RISE: f32 = 3.24;

/// Match welded parts against the boxes used to borrow the Atlas legs in phoenix/hull.rs.
/// Transform the bounds back to Atlas space for the Phoenix's mirrored wheels and scaled skids.
fn leg(model: Model, lo: Vec3, hi: Vec3) -> Option<usize> {
    let phoenix = model == Model::Phoenix;
    let delta = if phoenix { Vec3::new(0.19, 5.65, -7.4) } else { Vec3::ZERO };
    let nose = |p: Vec3| p + delta;
    if lo.x >= -1. && hi.x <= 1. && nose(lo).y >= -1.02 && nose(hi).y <= 2.72
        && nose(lo).z >= -17.82 && nose(hi).z <= -16.38 {
        return Some(if nose(hi).y <= 0.32 { 1 } else { 0 });
    }
    let skid = |p: Vec3| {
        let p = p.with_x(p.x.abs());
        if phoenix { (p - Vec3::new(4.15, -6.63, 10.2)) / 0.82 + Vec3::new(4., -0.94, -0.4) } else { p }
    };
    let (a, b) = (skid(lo), skid(hi));
    if lo.x * hi.x > 0. && a.x.max(b.x) <= 7.62 && a.y >= -1.02 &&
        ((a.x.min(b.x) >= 3.08 && b.y <= 5.07 && a.z >= -1.62 && b.z <= 1.22) ||
         (a.x.min(b.x) >= 5.88 && b.y <= 0.02 && a.z >= -4.72 && b.z <= 3.82)) {
        // Keep both long shoes rigid while the struts telescope. Use the pad box above.
        if phoenix && a.x.min(b.x) >= 5.88 && b.y <= 0.02 { return Some(4); }
        return Some(if lo.x < 0. { 2 } else { 3 });
    }
    None
}

/// Split the moving groups before uploading the shared kit, preserving materials and winding.
/// Use the same centimetre weld as phoenix/hull.rs. Only complete connected parts move.
pub(in crate) fn hull<R: Copy + PartialEq>(looks: &mut ship_kit::Looks<R>, hull: &[Sheet], model: Model) {
    let tris: Vec<_> = hull.iter().enumerate().flat_map(|(geoset, s)| s.tris.iter().map(move |&corners| Triangle { corners, geoset })).collect();
    let groups = pieces(&tris, 100.);
    let mut bounds = std::collections::HashMap::new();
    for (t, &g) in tris.iter().zip(&groups) {
        let (lo, hi) = bounds.entry(g).or_insert((Vec3::MAX, Vec3::MIN));
        for c in t.corners {
            *lo = lo.min(c.at);
            *hi = hi.max(c.at);
        }
    }
    let mut sheets: [Vec<Sheet>; PARTS.len() + 1] = std::array::from_fn(|_| hull.iter().map(|s| Sheet {
        material: s.material, indoor: s.indoor, tris: vec![],
    }).collect());
    for (t, g) in tris.into_iter().zip(groups) {
        let (lo, hi) = bounds[&g];
        sheets[leg(model, lo, hi).unwrap_or(PARTS.len())][t.geoset].tris.push(t.corners);
    }
    for (index, mut set) in sheets.into_iter().enumerate() {
        set.retain(|s| !s.tris.is_empty());
        if set.is_empty() { continue; }
        let parts = looks.dressed(&set, None, |m| {
            if model == Model::Phoenix { (m.cull_mode, m.double_sided) = (None, true); }
        });
        if let Some(&name) = PARTS.get(index) {
            if std::env::var_os("BF_VEHICLE_LOG").is_some() {
                println!("ship gear: {model:?} {name} {} triangles", ship_kit::count(&set));
            }
            looks.pieces.push(ship_kit::Piece { name, at: Transform::IDENTITY, parts });
        } else {
            looks.parts.extend(parts);
        }
    }
}

/// Travel from deployed (zero) to stowed (one). A second press reverses either motion in place.
#[derive(Default)]
pub(super) struct Gear {
    parts: Vec<(usize, Entity)>,
    down: f32,
    closed: bool,
    panel_closed: bool,
    door: f32,
    leaves: [Option<Entity>; 2],
    pub(super) square: Option<(Handle<LevelMaterial>, LinearRgba)>,
    blocked: bool,
    /// Previous direction per mechanism, so a held control only plays one start cue.
    motion: [i8; 2],
    ramp: f32,
    legs: f32,
    refit: bool,
}

impl Ship {
    /// The next action for the pilot's G hint is the opposite of the current target.
    pub(crate) fn stowing(&self) -> bool { self.gear.closed }
}

impl Gear {
    /// Keep each placement's own child handles, never the shared mesh assets.
    pub(super) fn attach(&mut self, name: &str, e: Entity) {
        if let Some(i) = LEAVES.iter().position(|&n| n == name) { self.leaves[i] = Some(e); }
        if let Some(i) = PARTS.iter().position(|&n| n == name) { self.parts.push((i, e)); }
    }

    /// Settlement may change the open angle after landing on a slope.
    pub(super) fn fitted(&mut self, down: f32) {
        self.down = down;
        self.refit = self.ramp > 0. || self.legs > 0.;
    }

    /// Atlas uses e10's ramp time. Phoenix and the undercarriage use the #1043 timings.
    fn step(&mut self, model: Model, dt: f32) -> bool {
        let old = (self.ramp, self.legs, self.door);
        let duration = if model == Model::Atlas { 1.47 } else { 2.5 };
        let leg_step = if self.closed { dt } else { -dt };
        self.legs = (self.legs + leg_step / 3.).clamp(0., 1.);
        // #1043 sequences the ramp and door. A second press retraces the same path.
        // The leaf time (0.75 s for 0.747 m) is a Reloaded estimate.
        if !self.panel_closed && self.door > 0. {
            self.door = (self.door - dt / 0.75).max(0.);
        } else if !self.blocked {
            if self.panel_closed && self.ramp == 1. {
                self.door = (self.door + dt / 0.75).min(1.);
            } else {
                let step = if self.closed || self.panel_closed { dt } else { -dt };
                self.ramp = (self.ramp + step / duration).clamp(0., 1.);
            }
        }
        old != (self.ramp, self.legs, self.door)
    }
}

/// Soft stops at both limits, with the same poses on the return stroke.
fn eased(t: f32) -> f32 { t * t * (3. - 2. * t) }

/// Hinge and travel estimates from the leg bounds above. Swing the nose leg aft, roll the axle
/// flat about its own centre and draw the main legs vertically into their wells.
fn pose(model: Model, i: usize, t: f32) -> Transform {
    let phoenix = model == Model::Phoenix;
    if i >= 2 {
        if !phoenix { return Transform::from_translation(Vec3::Y * t * 3.6); }
        let rise = t * PAD_RISE;
        if i == 4 { return Transform::from_translation(Vec3::Y * rise); }
        // Translating the full strut pushed its cap through the roof. Hold the upper
        // mount in the well while the lower end follows the shoe throughout a reversal.
        let scale = 1. - rise / (LEG_TOP - LEG_FOOT);
        return Transform::from_translation(Vec3::Y * LEG_TOP * (1. - scale))
            .with_scale(Vec3::new(1., scale, 1.));
    }
    let hinge = if phoenix { Vec3::new(0., -3.1, -9.6) } else { Vec3::new(0.19, 2.55, -17.) };
    let axle = hinge - Vec3::Y * 2.95;
    let swing = Quat::from_rotation_x(-t * std::f32::consts::FRAC_PI_2);
    let wheel = if i == 1 { Quat::from_rotation_z(t * std::f32::consts::FRAC_PI_2) } else { Quat::IDENTITY };
    let rotation = swing * wheel;
    let translation = hinge + swing * (axle - hinge) - rotation * axle;
    Transform { translation, rotation, ..default() }
}

/// Start the level's own cue when motion starts or reverses, never every frame.
fn motion_cue(last: &mut i8, delta: f32, ramp: bool, distance: f32, game: &Game, player: &mut Player) {
    let direction = (delta > 0.) as i8 - (delta < 0.) as i8;
    if std::mem::replace(last, direction) == direction || direction == 0 { return; }
    let (id, full, silent) = placed_doors::ship_noise(ramp, direction > 0);
    let gain = triggers::sounds::distance_gain(distance, full, silent) * game.sounds.params(id).map_or(1., |p| p.volume);
    if gain > 0. && game.sounds.has(id) {
        player.sound_queue.push((id, gain));
        if std::env::var_os("BF_SOUND_LOG").is_some() {
            println!("ship mechanism: ramp={ramp} direction={direction} h_{id:08x} gain {gain:.2}");
        }
    }
}

/// Pilot G controls the undercarriage. The Atlas switch can keep a parked ramp closed while occupied.
#[allow(clippy::too_many_arguments)]
pub(super) fn animate(mut commands: Commands, pilot: Res<ship_flight::Pilot>, keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>, blocks: driving::Blocks, mut ships: Query<(Entity, &mut Ship, Has<ship_flight::Airborne>)>,
    frames: Query<&Transform>, kits: Query<&Kit>, mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<LevelMaterial>>, mut player: ResMut<Player>, squad: Res<Squad>, game: Res<GameData>) {
    let dt = frame_dt(&time);
    if dt <= 0. { return; }
    let toggle = keys.just_pressed(KeyCode::KeyG) && blocks.held() == driving::Held::None && !score_board::is_open();
    for (root, mut ship, airborne) in &mut ships {
        let ship = &mut *ship;
        let gear = &mut ship.gear;
        let piloted = pilot.aircraft() == Some(root);
        if !piloted { gear.closed = false; }
        else if toggle {
            gear.closed = !gear.closed;
            gear.panel_closed = false;
            if std::env::var_os("BF_VEHICLE_LOG").is_some() {
                println!("ship gear: {:?} target {}", ship.model, if gear.closed { "stowed" } else { "deployed" });
            }
        }
        let Some(stock) = kits.iter().find(|k| k.model == ship.model).and_then(Kit::ready) else { continue };
        let body = &stock.body;
        let Ok(&at) = frames.get(root) else { continue };
        let place = if ship.frame == root { at } else {
            let Ok(&local) = frames.get(ship.frame) else { continue };
            at.mul_transform(local)
        };
        gear.blocked = false;
        if ship.model == Model::Atlas {
            let inv = place.compute_affine().inverse();
            let crew = std::iter::once(&*player).chain(&squad.0)
                .filter(|p| !p.dead && !p.absent && p.loaded.is_some())
                .map(|p| inv.transform_point3(p.position + Vec3::Y * (GROUND + p.height)));
            if gear.panel_closed && !piloted && !airborne && !crew.clone().any(aboard) {
                gear.panel_closed = false;
            }
            let raising = gear.panel_closed || gear.closed;
            if gear.panel_closed && gear.ramp == 1. && gear.door < 1. {
                gear.blocked = crew.clone().any(in_door);
            } else if (raising && gear.ramp < 1.) || (!raising && gear.door == 0. && gear.ramp > 0.) {
                gear.blocked = crew.clone().any(|p| in_ramp(p, body, gear.down));
            }
            // Blink the panel's own glow mask at 2 Hz (Reloaded tuning), including
            // while blocked. Keep its original red when shut and swap channels for green.
            let moving = if raising { gear.ramp < 1. || (gear.panel_closed && gear.door < 1.) }
                         else { gear.ramp > 0. || gear.door > 0. };
            let bright = !moving || (time.elapsed_secs() * 4.) as u32 % 2 == 0;
            if let Some((handle, red)) = &gear.square {
                let colour = if !bright { LinearRgba::BLACK } else if raising { *red }
                    else { LinearRgba::rgb(red.green, red.red, red.blue) };
                if materials.get(handle).is_some_and(|m| m.base.emissive != colour) {
                    if let Some(m) = materials.get_mut(handle) { m.base.emissive = colour; }
                }
            }
        }
        let old = (gear.ramp, gear.legs, gear.door);
        let changed = gear.step(ship.model, dt);
        if changed || gear.motion != [0, 0] {
            let ears = player.position + Vec3::Y * (GROUND + player.height);
            // Place the source at the hinge (Atlas estimate from the hold floor).
            let hinge = if ship.model == Model::Atlas { Vec3::new(0., 2.36, -4.9) } else { Vec3::new(0., -3.25, -5.95) };
            let ramp = place.transform_point(hinge);
            // The pilot hears the mechanism through the hull even on the longer Atlas.
            let distance = if piloted { 0. } else { ears.distance(ramp) };
            motion_cue(&mut gear.motion[0], gear.ramp - old.0, true, distance, &game.0, &mut player);
            motion_cue(&mut gear.motion[1], gear.door - old.2, false, ears.distance(place.transform_point(PANEL)), &game.0, &mut player);
        }
        if !changed && !gear.refit { continue; }
        let down = gear.down * (1. - eased(gear.ramp));
        if old.0 != gear.ramp || gear.refit {
            for (&e, (mesh, at)) in ship.ramp.iter().zip(body.ramp.drawn(down)) {
                commands.entity(e).insert((Mesh3d(meshes.add(mesh)), at));
            }
        }
        if old.2 != gear.door {
            for (i, leaf) in gear.leaves.iter().enumerate() {
                if let Some(e) = leaf { commands.entity(*e).insert(leaf_pose(i, gear.door)); }
            }
        }
        if old.1 != gear.legs || gear.refit {
            for &(i, e) in &gear.parts {
                commands.entity(e).insert(pose(ship.model, i, eased(gear.legs)));
            }
        }
        let ramp_stop = old.0 != gear.ramp && (gear.ramp == 0. || gear.ramp == 1.);
        let legs_stop = old.1 != gear.legs && (gear.legs == 0. || gear.legs == 1.);
        if ramp_stop || legs_stop || old.2 != gear.door || gear.refit {
            gear.refit = false;
            fit_collision(ship.object, body, ship.model, place, at, down, gear, airborne);
            if std::env::var_os("BF_VEHICLE_LOG").is_some() {
                println!("ship gear: {:?} ramp {:.1} degrees, legs {:.2}, door {:.2}", ship.model, down.to_degrees(), gear.legs, gear.door);
            }
        }
    }
}

/// Refit the ship under its existing arena number at each stop, retaining flight and editor movement.
#[allow(clippy::too_many_arguments)]
fn fit_collision(object: u32, body: &Body, model: Model, place: Transform, root: Transform, down: f32, gear: &Gear, airborne: bool) {
    let mut solid = body.solid.clone();
    if gear.legs == 1. {
        for (tri, _) in &mut solid {
            let lo = tri[0].min(tri[1]).min(tri[2]);
            let hi = tri[0].max(tri[1]).max(tri[2]);
            if let Some(i) = leg(model, lo, hi) {
                let at = pose(model, i, 1.);
                *tri = tri.map(|p| at.transform_point(p));
            }
        }
    }
    solid.extend(body.ramp.solid(down));
    let mut blocker = body.blocker.clone();
    if gear.door > 0. { solid.extend(door_solid(gear.door)); }
    let closed = gear.ramp == 1.;
    if !closed { blocker.extend(body.ramp.walls(down)); }
    let (arena, _) = world::Arena::stand(&solid, &blocker, place.compute_matrix(), Some(object), GROUND);
    let _ = arena.movable(object, root.compute_matrix());
    let mut parked = SHIPS.write().unwrap_or_else(|e| e.into_inner());
    if let Some(entry) = parked.iter_mut().find(|s| s.object == object) {
        entry.ramp = if closed || airborne { None } else { body.ramp.way_round(down, place) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The panel moves the ramp alone, waits at the seam and reverses without a jump.
    #[test]
    fn atlas_panel_sequence() {
        for fps in [15, 60] {
            let dt = 1. / fps as f32;
            let mut g = Gear { panel_closed: true, ..default() };
            for _ in 0..fps { g.step(Model::Atlas, dt); }
            assert!(g.ramp > 0. && g.ramp < 1. && g.door == 0. && g.legs == 0.);
            g.blocked = true;
            assert!(!g.step(Model::Atlas, dt));
            g.blocked = false;
            for _ in 0..fps {
                if g.ramp == 1. { break; }
                g.step(Model::Atlas, dt);
            }
            assert_eq!(g.ramp, 1.);
            assert_eq!(g.door, 0.);
            for _ in 0..fps / 3 { g.step(Model::Atlas, dt); }
            let door = g.door;
            g.panel_closed = false;
            g.step(Model::Atlas, dt);
            assert!(g.door < door && g.ramp == 1.);
            g.panel_closed = true;
            for _ in 0..fps { g.step(Model::Atlas, dt); }
            assert_eq!((g.ramp, g.door, g.legs), (1., 1., 0.));
            g.panel_closed = false;
            for _ in 0..fps * 3 { g.step(Model::Atlas, dt); }
            assert_eq!((g.ramp, g.door, g.legs), (0., 0., 0.));
        }
    }

    /// The switch cannot be used from the deck above or through the closed wall.
    #[test]
    fn atlas_panel_reach_and_escape() {
        let feet = Vec3::new(1.3, MAIN_DECK, 4.);
        assert_eq!(reach(feet, false), Some(PANEL));
        assert_eq!(reach(feet.with_y(8.3), false), None);
        let hold = Vec3::new(0., 3.85, 2.);
        assert_eq!(reach(hold, false), None);
        assert!(reach(hold, true).is_some());
        assert!(in_door(hold.with_z(HOLD_END)));
        assert!(!in_door(feet));
        assert!(door_solid(0.).is_empty());
        assert_eq!(door_solid(1.).len(), 8);
    }

    /// A held selection reaches each stop once and a reversal retraces the same poses.
    #[test]
    fn reversible_travel() {
        for model in Model::ALL {
            for fps in [15, 30, 60] {
                let dt = 1. / fps as f32;
                let mut g = Gear { closed: true, ..default() };
                for _ in 0..fps { g.step(model, dt); }
                assert!((g.legs - 1. / 3.).abs() < 1e-5);
                let midway = (g.ramp, g.legs);
                g.closed = false;
                g.step(model, dt);
                assert!(g.ramp < midway.0 && g.legs < midway.1);
                g.closed = true;
                g.step(model, dt);
                assert!((g.ramp - midway.0).abs() < 1e-5 && (g.legs - midway.1).abs() < 1e-5);
                for _ in 0..fps * 3 { g.step(model, dt); }
                assert_eq!((g.ramp, g.legs), (1., 1.));
                assert!(!g.step(model, dt));
                g.closed = false;
                for _ in 0..fps * 4 { g.step(model, dt); }
                assert_eq!((g.ramp, g.legs), (0., 0.));
            }
        }
    }

    /// The two mounts must stay under the roof throughout the stroke, including partial retraction.
    #[test]
    fn phoenix_mounts_stay_in_the_wells() {
        for step in 0..=45 {
            let t = eased(step as f32 / 45.);
            let pad = pose(Model::Phoenix, 4, t);
            assert_eq!(pad.scale, Vec3::ONE);
            for i in [2, 3] {
                let leg = pose(Model::Phoenix, i, t);
                assert!((leg.transform_point(Vec3::Y * LEG_TOP).y - LEG_TOP).abs() < 1e-5);
                let foot = Vec3::Y * LEG_FOOT;
                assert!(leg.transform_point(foot).distance(pad.transform_point(foot)) < 1e-5);
            }
        }
    }

    /// The pads move up on both sides and all parts return to the original hull coordinates.
    #[test]
    fn stow_and_deploy() {
        for model in Model::ALL {
            for i in 0..4 {
                assert_eq!(pose(model, i, 0.), Transform::IDENTITY);
                let raised = pose(model, i, 1.);
                if i >= 2 {
                    let foot = Vec3::Y * LEG_FOOT;
                    assert!(raised.transform_point(foot).y - foot.y > 3.);
                }
                else {
                    let axle = if model == Model::Phoenix { Vec3::new(0., -6.05, -9.6) } else { Vec3::new(0.19, -0.4, -17.) };
                    assert!(raised.transform_point(axle).y > axle.y + 2.);
                }
            }
        }
    }
}
