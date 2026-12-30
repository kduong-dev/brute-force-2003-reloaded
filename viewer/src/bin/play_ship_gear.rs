//! Pilot-operated gear for the two ships with interiors (#1043). The parked kit remains open.
use super::*;
use bf_viewer::ship_rooms::{pieces, Sheet, Triangle};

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
        if let Some(i) = PARTS.iter().position(|&n| n == name) { self.parts.push((i, e)); }
    }

    /// Settlement may change the open angle after landing on a slope.
    pub(super) fn fitted(&mut self, down: f32) {
        self.down = down;
        self.refit = self.ramp > 0. || self.legs > 0.;
    }

    /// Atlas uses e10's ramp time. Phoenix and the undercarriage use the #1043 timings.
    fn step(&mut self, model: Model, dt: f32) -> bool {
        let old = (self.ramp, self.legs);
        let step = if self.closed { dt } else { -dt };
        let duration = if model == Model::Atlas { 1.47 } else { 2.5 };
        self.ramp = (self.ramp + step / duration).clamp(0., 1.);
        self.legs = (self.legs + step / 3.).clamp(0., 1.);
        old != (self.ramp, self.legs)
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

/// Operate only the occupied ship. An empty ship opens again so its crew can board.
#[allow(clippy::too_many_arguments)]
pub(super) fn animate(mut commands: Commands, pilot: Res<ship_flight::Pilot>, keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>, blocks: driving::Blocks, mut ships: Query<(Entity, &mut Ship, Has<ship_flight::Airborne>)>,
    frames: Query<&Transform>, kits: Query<&Kit>, mut meshes: ResMut<Assets<Mesh>>) {
    let dt = frame_dt(&time);
    if dt <= 0. { return; }
    let toggle = keys.just_pressed(KeyCode::KeyG) && blocks.held() == driving::Held::None && !score_board::is_open();
    for (root, mut ship, airborne) in &mut ships {
        let ship = &mut *ship;
        let gear = &mut ship.gear;
        if pilot.aircraft() != Some(root) { gear.closed = false; }
        else if toggle {
            gear.closed = !gear.closed;
            if std::env::var_os("BF_VEHICLE_LOG").is_some() {
                println!("ship gear: {:?} target {}", ship.model, if gear.closed { "stowed" } else { "deployed" });
            }
        }
        let changed = gear.step(ship.model, dt);
        if !changed && !gear.refit { continue; }
        let Some(stock) = kits.iter().find(|k| k.model == ship.model).and_then(Kit::ready) else { continue };
        let body = &stock.body;
        let down = gear.down * (1. - eased(gear.ramp));
        for (&e, (mesh, at)) in ship.ramp.iter().zip(body.ramp.drawn(down)) {
            commands.entity(e).insert((Mesh3d(meshes.add(mesh)), at));
        }
        for &(i, e) in &gear.parts {
            commands.entity(e).insert(pose(ship.model, i, eased(gear.legs)));
        }
        let end = gear.legs == if gear.closed { 1. } else { 0. };
        if end || gear.refit {
            gear.refit = false;
            let Ok(&at) = frames.get(root) else { continue };
            let place = if ship.frame == root { at } else {
                let Ok(&local) = frames.get(ship.frame) else { continue };
                at.mul_transform(local)
            };
            fit_collision(ship.object, body, ship.model, place, at, down, gear.closed, airborne);
            if std::env::var_os("BF_VEHICLE_LOG").is_some() {
                println!("ship gear: {:?} ramp {:.1} degrees, legs {:.2}", ship.model, down.to_degrees(), gear.legs);
            }
        }
    }
}

/// Refit the ship under its existing arena number at each stop, retaining flight and editor movement.
#[allow(clippy::too_many_arguments)]
fn fit_collision(object: u32, body: &Body, model: Model, place: Transform, root: Transform, down: f32, closed: bool, airborne: bool) {
    let mut solid = body.solid.clone();
    if closed {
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
