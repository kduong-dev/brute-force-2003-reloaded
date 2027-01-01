//! Pilot-operated gear and hold panels (#1043).
use super::*;
use bf_viewer::phoenix::ramp::laid_down;
use bf_viewer::ship_rooms::furniture::Furniture;
use bf_viewer::ship_rooms::{pieces, Sheet, Triangle};

use bf_viewer::troop_ship::{rooms::{DOOR, HOLD_BACK, HOLD_END, MAIN_DECK}, LEAF_SLID};

/// Child names match the positive and negative halves of the picture in troop_ship::hold_parts.
pub(crate) const LEAVES: [&str; 2] = ["Atlas starboard door", "Atlas port door"];

/// Centre of the 15 cm square on #1043's wall panel, measured in the assembled
/// Atlas at the four corners of material h_0d0b1e6d. Also the use ring's target.
pub(crate) const PANEL: Vec3 = Vec3::new(1.7055, 5.355, 2.976);

/// The same of the Phoenix, on the panel on the left wall of its hold.
pub(crate) const PHOENIX_PANEL: Vec3 = bf_viewer::phoenix::props::SWITCH;

/// A separate draw of the existing square so each ship can tint it independently.
pub(crate) const SWITCH: &str = "ramp switch";

/// The material of the square (m08_a's wall panel).
const SQUARE: u32 = 0x0D0B_1E6D;

/// Takes the square of the ramp's switch, whose middle is at `at`, out of a ship's `furniture` and makes it a piece of its own, before that is drawn:
/// the furniture is batched by room and material, and other panels have such a square. Both its pictures stay.
pub(in crate) fn switch<R: Copy + PartialEq>(looks: &mut ship_kit::Looks<R>, furniture: &mut Furniture<R>, room: R, at: Vec3) {
    /// Farther from its middle (m) than any corner of it.
    const ROUND: f32 = 0.12;
    for part in &mut furniture.shapes.parts {
        if part.look != (room, SQUARE) { continue; }
        let mut square = part.clone();
        square.indices.clear();
        for tri in std::mem::take(&mut part.indices).chunks_exact(3) {
            let of_it = tri.iter().all(|&i| Vec3::from(part.positions[i as usize]).distance(at) < ROUND);
            if of_it { square.indices.extend_from_slice(tri); } else { part.indices.extend_from_slice(tri); }
        }
        if !square.indices.is_empty() {
            let look = looks.room_look(SQUARE, room);
            looks.pieces.push(ship_kit::Piece { name: SWITCH, at: Transform::IDENTITY, parts: vec![ship_kit::Part { mesh: square.mesh(), look }] });
        }
    }
    furniture.shapes.parts.retain(|part| !part.indices.is_empty());
}

/// What the square shows of the way in and out.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Glow {
    /// it is open: green
    Open,
    /// it is shut: red, as the game has the square
    Shut,
    /// it is on its way, and this is the dark half of a blink
    Off,
}

impl Glow {
    /// The square's own light for that, `red` being the game's: the same with its red and its green changed over, or none.
    fn colour(self, red: LinearRgba) -> LinearRgba {
        match self {
            Glow::Open => LinearRgba::rgb(red.green, red.red, red.blue),
            Glow::Shut => red,
            Glow::Off => LinearRgba::BLACK,
        }
    }
}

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

/// The same of the Phoenix, with the Atlas's reach and deck tolerance, from the middle of the panel on the left wall of its
/// rear hold (phoenix::props) and in the hold alone.
fn phoenix_reach(feet: Vec3) -> Option<Vec3> {
    use bf_viewer::phoenix::rooms::{DECK, HOLD, WAY_IN};
    let panel = Vec2::new(0.05 - WAY_IN.0, 4.5);
    ((feet.y - DECK).abs() <= 0.85 && (WAY_IN.1..HOLD.0).contains(&feet.z)
        && feet.xz().distance(panel) < 1.65).then_some(PHOENIX_PANEL)
}

/// Conservative crew envelope from the deck extents in maps/troop-ship.md.
/// Empty parked ships must be boardable again even if the last occupant respawns.
/// What lies in it goes along with a ship that moves (play_ship_cargo.rs).
pub(crate) fn aboard(model: Model, p: Vec3) -> bool {
    if model == Model::Phoenix {
        // Reloaded margins around the cockpit, deck and hold in maps/phoenix.md.
        return (-3.6..0.5).contains(&p.y) && p.x.abs() < 3. && (-11.0..7.0).contains(&p.z);
    }
    (2.2..11.9).contains(&p.y) && p.x.abs() < 5. && (-20.0..10.9).contains(&p.z)
}

/// Leave shoulder room at the seam. A player standing beside the panel clears it.
fn in_door(p: Vec3) -> bool {
    p.x.abs() < DOOR.0 + 0.4 && (HOLD_END - 0.48..HOLD_BACK + 0.48).contains(&p.z)
        && p.y < DOOR.2 && p.y + BODY_HEIGHT > DOOR.1
}

/// Test the sweep from the folded ramp to the ground. The margin allows for the
/// player's radius and the arc of the foot between poses (Reloaded estimates).
fn in_ramp(model: Model, p: Vec3, body: &Body, down: f32) -> bool {
    if model == Model::Phoenix {
        // Include the crew standing on the closed leaf and below the opening.
        if p.x.abs() > 1.3 || !(-6.6..1.9).contains(&p.z) { return false; }
    } else if p.x.abs() > 2.5 || p.z > -3. || p.y > 4. { return false; }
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
        let point = match self.model {
            Model::Atlas => reach(feet, gear.panel_closed)?,
            Model::Phoenix => phoenix_reach(feet)?,
        };
        if press {
            gear.panel_closed = !gear.panel_closed;
            if std::env::var_os("BF_VEHICLE_LOG").is_some() {
                println!("{:?} panel: {}", self.model, if gear.panel_closed { "close" } else { "open" });
            }
        }
        Some((point, gear.panel_closed))
    }
}

/// The kit's named children. The Phoenix guns remain separate.
const PARTS: [&str; 11] = ["nose strut", "nose wheels", "left skid", "right skid", "left shoe", "right shoe",
    "right wheel", "left wheel door", "right wheel door", "left skid flap", "right skid flap"];

/// Top of the Phoenix leg envelope, from the borrowed Atlas leg's upper bound in phoenix/hull.rs.
const LEG_TOP: f32 = -6.63 + (5.05 + 0.94) * 0.82;
/// Estimated attachment to the rigid pad, just above its sole. Travel matches the existing gear.
const LEG_FOOT: f32 = -6.63 + 0.25;


/// Match welded parts against the boxes used to borrow the Atlas legs in phoenix/hull.rs.
/// Transform the bounds back to Atlas space for the Phoenix's mirrored wheels and scaled skids.
fn leg(model: Model, lo: Vec3, hi: Vec3) -> Option<usize> {
    let phoenix = model == Model::Phoenix;
    let delta = if phoenix { Vec3::new(0.19, 5.65, -7.4) } else { Vec3::ZERO };
    let nose = |p: Vec3| p + delta;
    if lo.x >= -1. && hi.x <= 1. && nose(lo).y >= -1.02 && nose(hi).y <= 2.72
        && nose(lo).z >= -17.82 && nose(hi).z <= -16.38 {
        return Some(if nose(hi).y > 0.32 { 0 } else if phoenix && lo.x + hi.x > 0. { 6 } else { 1 });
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
        if phoenix && a.x.min(b.x) >= 5.88 && b.y <= 0.02 { return Some(if lo.x < 0. { 4 } else { 5 }); }
        return Some(if lo.x < 0. { 2 } else { 3 });
    }
    None
}

/// Split the moving groups before uploading the shared kit, preserving materials and winding.
/// Use the same centimetre weld as phoenix/hull.rs. Only complete connected parts move.
pub(in crate) fn hull<R: Copy + PartialEq>(looks: &mut ship_kit::Looks<R>, hull: &[Sheet], model: Model) {
    use bf_viewer::ship_rooms::clip::{fan, less, Cell};
    if model == Model::Phoenix { covers(looks); }
    // The wheel bay in rig.py stops below the cockpit floor.
    let bay = Cell::of_box(Vec3::new(-1.56,-3.6,-9.86),Vec3::new(1.56,-2.4,-7.21));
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
        let group = leg(model, lo, hi).unwrap_or(PARTS.len());
        let out = &mut sheets[group][t.geoset].tris;
        if model == Model::Phoenix && group == PARTS.len() && t.corners.iter().any(|v| v.at.y < -2.4)
            && t.corners.iter().any(|v| v.at.z < -7.21) && t.corners.iter().any(|v| v.at.z > -9.86) {
            for polygon in less(&t.corners, &bay) { out.extend(fan(&polygon)); }
        } else { out.push(t.corners); }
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

/// Static support of the folded hull relative to a normal wheels-down landing.
/// Positive drop lowers the root. Pitch is about the aircraft's local x axis.
#[derive(Clone, Copy, Default)]
struct Rest {
    drop: f32,
    pitch: f32,
}

/// Find the attitude at which the forward and aft halves of the actual collision
/// hull both bear weight. Use the origin as the balance point and limit rocking to
/// eight degrees (Reloaded estimates). Exclude the legs in their extended positions.
fn hull_rest(body: &Body, model: Model) -> Rest {
    let mut points = Vec::new();
    for (tri, _) in &body.solid {
        let lo = tri[0].min(tri[1]).min(tri[2]);
        let hi = tri[0].max(tri[1]).max(tri[2]);
        if let Some(i) = leg(model, lo, hi) {
            let stowed = pose(model, i, 1.);
            points.extend(tri.map(|v| stowed.transform_point(v)));
        } else {
            points.extend(*tri);
        }
    }
    points.extend(body.ramp.solid(0.).into_iter().flat_map(|(tri, _)| tri));
    let rest = balance(&points, body.sole);
    if std::env::var_os("BF_VEHICLE_LOG").is_some() {
        let rotation = Quat::from_rotation_x(rest.pitch);
        for forward in [true, false] {
            let contact = points.iter().filter(|p| (p.z < 0.) == forward).map(|p| rotation * *p)
                .min_by(|a,b| a.y.total_cmp(&b.y));
            if let Some(p) = contact {
                println!("ship support: {model:?} contact {p:.2}, clearance {:.4}", p.y - rest.drop - body.sole);
            }
        }
    }
    rest
}

/// At a given pitch the lower of the two supports sets the ground clearance.
fn balance(points: &[Vec3], sole: f32) -> Rest {
    let support = |pitch: f32| {
        let (sin, cos) = pitch.sin_cos();
        let mut ends = [f32::INFINITY; 2];
        for p in points {
            let i = (p.z >= 0.) as usize;
            ends[i] = ends[i].min(p.y * cos - p.z * sin);
        }
        ends
    };
    let limit = 8_f32.to_radians();
    let (mut lo, mut hi) = (-limit, limit);
    for _ in 0..16 {
        let mid = (lo + hi) * 0.5;
        let [nose, aft] = support(mid);
        if nose > aft { hi = mid; } else { lo = mid; }
    }
    let pitch = (lo + hi) * 0.5;
    let [nose, aft] = support(pitch);
    if !nose.is_finite() || !aft.is_finite() { return Rest::default(); }
    Rest { drop: (nose.min(aft) - sole).max(0.), pitch }
}

impl Ship {
    /// Current support transfer as the wheels retract. Hold the normal stance until
    /// the tires start moving, and return to it as the pilot extends the gear.
    pub(crate) fn landing(&self) -> (f32, f32) {
        self.gear.landing(self.model)
    }
}

impl Gear {
    /// Interpolate from the deployed tires to the folded hull over each rig's leg travel.
    fn landing(&self, model: Model) -> (f32, f32) {
        let gear = self;
        let rest = gear.rest.unwrap_or_default();
        let t = match model {
            Model::Atlas => eased(gear.legs),
            Model::Phoenix => phase(gear.legs, 0.35, 2.75),
        };
        (rest.drop * t, rest.pitch * t)
    }
}

/// Travel from deployed (zero) to stowed (one). A second press reverses either motion in place.
#[derive(Default)]
pub(super) struct Gear {
    parts: Vec<(usize, Entity)>,
    down: f32,
    closed: bool,
    // Shared by the hold switch and the pilot's R control.
    panel_closed: bool,
    // Ground clearance may shorten the open angle as the ship lowers onto its belly.
    drawn_down: f32,
    door: f32,
    leaves: [Option<Entity>; 2],
    pub(super) square: Option<(Handle<LevelMaterial>, LinearRgba)>,
    blocked: bool,
    /// Previous direction per mechanism, so a held control only plays one start cue.
    motion: [i8; 2],
    /// Someone under the hull holds the legs from folding on the ground.
    held_up: bool,
    /// The drawn ramp has moved on from its collision, which follows once it stops.
    stale: bool,
    ramp: f32,
    legs: f32,
    rest: Option<Rest>,
    refit: bool,
}

/// Whether the hull would come down on someone at `p` (feet, in the ship's frame) as it sinks by `drop`: a face of it over them,
/// within their height and the drop. The legs fold up out of the way and don't count.
fn beneath(solid: &[([Vec3; 3], u8)], model: Model, p: Vec3, drop: f32) -> bool {
    solid.iter().any(|(t, _)| {
        let (lo, hi) = (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]));
        lo.x - BODY_RADIUS < p.x && p.x < hi.x + BODY_RADIUS && lo.z - BODY_RADIUS < p.z && p.z < hi.z + BODY_RADIUS
            && hi.y > p.y + STEP_UP && lo.y < p.y + BODY_HEIGHT + drop && leg(model, lo, hi).is_none()
    })
}

impl Ship {
    /// The next action for the pilot's G hint is the opposite of the current target.
    pub(crate) fn stowing(&self) -> bool { self.gear.closed }

    /// The panel and pilot HUD show the same target for the entrance.
    pub(crate) fn ramp_closed(&self) -> bool { self.gear.panel_closed }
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
        self.drawn_down = down;
        self.refit = self.ramp > 0. || self.legs > 0.;
    }

    /// Atlas uses e10's ramp time. Phoenix and the undercarriage use the #1043 timings.
    fn step(&mut self, model: Model, dt: f32) -> bool {
        let old = (self.ramp, self.legs, self.door);
        let duration = if model == Model::Atlas { 1.47 } else { 2.5 };
        let leg_step = if !self.closed { -dt } else if self.held_up { 0. } else { dt };
        self.legs = (self.legs + leg_step / 3.).clamp(0., 1.);
        // #1043 sequences the ramp and door. A second press retraces the same path.
        // The leaf time (0.75 s for 0.747 m) is a Reloaded estimate.
        if !self.panel_closed && self.door > 0. {
            self.door = (self.door - dt / 0.75).max(0.);
        } else if !self.blocked {
            if model == Model::Atlas && self.panel_closed && self.ramp == 1. {
                self.door = (self.door + dt / 0.75).min(1.);
            } else {
                let step = if self.panel_closed { dt } else { -dt };
                self.ramp = (self.ramp + step / duration).clamp(0., 1.);
            }
        }
        old != (self.ramp, self.legs, self.door)
    }

    /// What the switch in the hold of a `model` shows at the time `clock` (s). Until the way in is as it was asked for last, red or green for
    /// what that was, it blinks at 2 Hz (Reloaded tuning), also while somebody is in its way. The Atlas's is shut once the door behind the ramp is.
    fn glow(&self, model: Model, clock: f32) -> Glow {
        let (shut, open) = (self.ramp == 1. && (model != Model::Atlas || self.door == 1.), self.ramp == 0. && self.door == 0.);
        let there = if self.panel_closed { shut } else { open };
        if !there && (clock * 4.) as u32 % 2 == 1 { Glow::Off } else if self.panel_closed { Glow::Shut } else { Glow::Open }
    }
}

/// Soft stops at both limits, with the same poses on the return stroke.
fn eased(t: f32) -> f32 { t * t * (3. - 2. * t) }

/// How far down a ramp is (of its whole way) that is `shut` so far (of its time): the Atlas's stops softly at both limits, the Phoenix's is laid down
/// as its design has it.
fn lowered(model: Model, shut: f32) -> f32 {
    match model {
        Model::Atlas => 1. - eased(shut),
        Model::Phoenix => laid_down(1. - shut),
    }
}

/// Ease one interval in the design's three-second retraction sequence. Deployment runs it backwards.
fn phase(g: f32, start: f32, end: f32) -> f32 {
    eased(((g * 3. - start) / (end - start)).clamp(0., 1.))
}

/// Rotate about a line in the ship frame without moving its first point.
fn hinge_pose(a: Vec3, axis: Vec3, angle: f32) -> Transform {
    let rotation = Quat::from_axis_angle(axis.normalize(), angle);
    Transform::from_translation(a - rotation * a).with_rotation(rotation)
}

/// The #1043 ramp-and-gear rig's wheel, trunnion and skid paths. The existing welded
/// leg meshes telescope as a whole between their attachments instead of sliding in sections.
fn phoenix_pose(i: usize, g: f32) -> Transform {
    if g == 0. { return Transform::IDENTITY; }
    let side = if matches!(i, 1 | 2 | 4 | 7 | 9) { -1. } else { 1. };
    if i >= 9 {
        let open = phase(g, 0., 0.40) - phase(g, 1.85, 2.20);
        return hinge_pose(Vec3::new(side * 3.17,-2.92,9.55), Vec3::new(-0.27 * side,0.35,1.8),
            -side * 128_f32.to_radians() * open);
    }
    if i >= 7 {
        let open = phase(g,0.,0.55) - phase(g,2.30,2.90);
        return hinge_pose(Vec3::new(side * 1.67,-2.667,-9.8), Vec3::new(0.,-0.645,2.5),
            side * 93_f32.to_radians() * open);
    }
    if (2..=5).contains(&i) {
        let t = phase(g,0.30,2.75);
        let ankle = Vec2::new(6.4,-5.92);
        let a = ankle.lerp(Vec2::new(4.75,-3.60),t);
        let b = Vec2::new(4.75,-3.60).lerp(Vec2::new(4.08,-2.60),t);
        let travel = a.lerp(b,t) - ankle;
        if i >= 4 { return Transform::from_xyz(side * travel.x, travel.y, 0.); }
        let scale = 1. - travel.y / (LEG_TOP - LEG_FOOT);
        return Transform::from_xyz(side * travel.x, LEG_TOP * (1. - scale), 0.)
            .with_scale(Vec3::new(1.,scale,1.));
    }
    let pivot = Vec3::new(0., -2.70, -9.31);
    let axle = Vec3::new(0., -6.02, -9.76);
    let axis = (axle - pivot).normalize();
    let reach = axle.distance(pivot);
    let length = reach + (1.285 - reach) * phase(g,0.35,1.35);
    let swing = hinge_pose(pivot, Vec3::X, -(79_f32.to_radians() + axis.z.abs().asin()) * phase(g,1.15,2.30));
    if i == 0 {
        let scale = length / reach;
        return swing.mul_transform(Transform::from_translation(pivot * (1. - scale) * Vec3::new(0.,1.,1.))
            .with_scale(Vec3::new(1.,scale,scale)));
    }
    let roll = phase(g,0.30,1.20);
    let out = eased((roll / 0.55).min(1.));
    let angle = eased(((roll - 0.25) / 0.75).max(0.)) * std::f32::consts::FRAC_PI_2;
    let mut wheel = hinge_pose(axle + Vec3::X * side * 0.46, axis, side * angle);
    wheel.translation += axis * (length - reach) + Vec3::X * side * 0.42 * out;
    swing.mul_transform(wheel)
}

/// The paired wheel doors and skid well flaps from the Phoenix rig. Shape the notch
/// round the extended strut and use the same underside plates as the ramp.
fn covers<R: Copy + PartialEq>(looks: &mut ship_kit::Looks<R>) {
    use bf_viewer::ship_rooms::clip::{fan, Vertex};
    // The inside of the bay follows the three steps under the pilots' feet.
    let mut bay = bf_viewer::ship_rooms::walls::Walls::default();
    let dark = bf_viewer::ship_rooms::walls::Look::new(0u8).hollow();
    for (front,back,y) in [(-9.86,-8.25,-2.32),(-8.25,-7.35,-2.62),(-7.35,-7.21,-2.92)] {
        let at = |x,z| Vec3::new(x,y,z);
        bay.face(&[at(-1.56,front),at(1.56,front),at(1.56,back),at(-1.56,back)],Vec3::NEG_Y,dark);
        let bottom = |z: f32| -3.30 + (-7.3-z).max(0.) * 0.8 / 3.1;
        for x in [-1.56,1.56] {
            bay.face(&[at(x,front),at(x,back),at(x,back).with_y(bottom(back)),at(x,front).with_y(bottom(front))],Vec3::X,dark);
        }
        let edge = if back == -7.21 { bottom(back) } else { y - 0.30 };
        bay.face(&[at(-1.56,back),at(1.56,back),at(1.56,back).with_y(edge),at(-1.56,back).with_y(edge)],Vec3::NEG_Z,dark);
    }
    for tris in ship_kit::faces(&bay.faces).values() {
        let look = looks.finish(ship_kit::Picture::Plain(ship_kit::DARK),None,true);
        looks.parts.push(ship_kit::Part { mesh: ship_kit::mesh(tris), look });
    }
    for i in 7..=10 {
        let s = if i % 2 == 1 { -1. } else { 1. };
        let mut triangles = vec![];
        let mut quad = |points: [Vec3; 4]| {
            let normal = (points[1] - points[0]).cross(points[2] - points[0]).normalize();
            triangles.extend(fan(&points.map(|at| Vertex { at, normal, uv: Vec2::new(at.x,-at.z) * 0.2 })));
        };
        if i <= 8 {
            let p = |x: f32,z: f32| Vec3::new(s*x, -3.026 - 11_f32.to_radians().tan() * (z+9.31), z);
            let rim = |z: f32| Vec3::new(s*1.67, -3.312 + (-7.3-z).max(0.) * 0.8 / 3.1,z);
            for (a,b,x) in [(-9.8,-9.65,0.),(-9.65,-9.04,0.275),(-9.04,-7.26,0.)] {
                quad([p(x,a),p(1.55,a),p(1.55,b),p(x,b)]);
                quad([p(1.55,a),rim(a),rim(b),p(1.55,b)]);
            }
            for z in [-9.80,-7.26] {
                quad([p(0.,z),p(1.55,z),rim(z),rim(z).with_x(0.)]);
            }
        } else {
            quad([Vec3::new(s*3.17,-2.92,9.55),Vec3::new(s*2.90,-2.57,11.35),
                Vec3::new(s*3.48,-2.67,11.35),Vec3::new(s*3.48,-2.67,9.55)]);
        }
        let look = looks.finish(ship_kit::Picture::Game(bf_viewer::phoenix::hull::PLATES, None), None, true);
        looks.pieces.push(ship_kit::Piece { name: PARTS[i], at: Transform::IDENTITY,
            parts: vec![ship_kit::Part { mesh: ship_kit::mesh(&triangles), look }] });
    }
}

/// Use each aircraft's own gear motion, keeping the Atlas leg timing from the original pilot control.
fn pose(model: Model, i: usize, t: f32) -> Transform {
    if model == Model::Phoenix { return phoenix_pose(i, t); }
    let t = eased(t);
    if i >= 2 { return Transform::from_translation(Vec3::Y * t * 3.6); }
    let hinge = Vec3::new(0.19, 2.55, -17.);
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

/// Pilot G controls the undercarriage. R and the hold switch can keep a parked ramp closed while occupied.
#[allow(clippy::too_many_arguments)]
pub(crate) fn animate(mut commands: Commands, pilot: Res<ship_flight::Pilot>, keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>, blocks: driving::Blocks, mut ships: Query<(Entity, &mut Ship, Has<ship_flight::Airborne>)>,
    frames: Query<&Transform>, kits: Query<&Kit>, mut materials: ResMut<Assets<LevelMaterial>>, mut player: ResMut<Player>,
    squad: Res<Squad>, game: Res<GameData>) {
    let dt = frame_dt(&time);
    if dt <= 0. { return; }
    let controls = blocks.held() == driving::Held::None && !score_board::is_open();
    for (root, mut ship, airborne) in &mut ships {
        let ship = &mut *ship;
        let gear = &mut ship.gear;
        let piloted = pilot.aircraft() == Some(root);
        if piloted && controls && keys.just_pressed(KeyCode::KeyR) {
            gear.panel_closed = !gear.panel_closed;
            if std::env::var_os("BF_VEHICLE_LOG").is_some() {
                println!("{:?} pilot ramp: {}", ship.model, if gear.panel_closed { "close" } else { "open" });
            }
        }
        if piloted && controls && keys.just_pressed(KeyCode::KeyG) {
            gear.closed = !gear.closed;
            if std::env::var_os("BF_VEHICLE_LOG").is_some() {
                println!("ship gear: {:?} target {}", ship.model, if gear.closed { "stowed" } else { "deployed" });
            }
        }
        let Some(stock) = kits.iter().find(|k| k.model == ship.model).and_then(Kit::ready) else { continue };
        let body = &stock.body;
        let Ok(&root_pose) = frames.get(root) else { continue };
        if gear.closed && gear.rest.is_none() {
            let rest = hull_rest(body, ship.model);
            if std::env::var_os("BF_VEHICLE_LOG").is_some() {
                println!("ship support: {:?} folded drop {:.3}, pitch {:.2}", ship.model, rest.drop, rest.pitch.to_degrees());
            }
            gear.rest = Some(rest);
        }
        let mut at = root_pose;
        let mut place = if ship.frame == root { at } else {
            let Ok(&local) = frames.get(ship.frame) else { continue };
            at.mul_transform(local)
        };
        gear.blocked = false;
        {
            let inv = place.compute_affine().inverse();
            // (who sits is where the deck is under his seat: his own place is his hips', lower than a standing man's)
            let crew = std::iter::once(&*player).chain(&squad.0)
                .filter(|p| !p.dead && !p.absent && p.loaded.is_some() && !(piloted && ship_flight::piloting(p)))
                .map(|p| ship_seats::deck_in(p, root).unwrap_or_else(|| inv.transform_point3(p.position + Vec3::Y * (GROUND + p.height))));
            // An empty ship opens its ramp again. Its legs stay as the pilot left them (the product owner's choice): only G moves
            // them, so a ship left on its belly can't be boarded again.
            if gear.panel_closed && !piloted && !airborne && !crew.clone().any(|p| aboard(ship.model, p)) {
                gear.panel_closed = false;
            }
            // On the ground folding the legs lets the whole hull down: not onto anyone, as with the ramp.
            let left = gear.rest.unwrap_or_default().drop - gear.landing(ship.model).0;
            gear.held_up = gear.closed && !airborne && gear.legs < 1.
                && crew.clone().any(|p| !aboard(ship.model, p) && beneath(&body.solid, ship.model, p, left));
            let raising = gear.panel_closed;
            if ship.model == Model::Atlas && raising && gear.ramp == 1. && gear.door < 1. {
                gear.blocked = crew.clone().any(in_door);
            } else if (raising && gear.ramp < 1.) || (!raising && gear.door == 0. && gear.ramp > 0.) {
                gear.blocked = crew.clone().any(|p| in_ramp(ship.model, p, body, gear.down));
            }
            if let Some((handle, red)) = &gear.square {
                let colour = gear.glow(ship.model, player.sim_time).colour(*red);
                if materials.get(handle).is_some_and(|m| m.base.emissive != colour) {
                    if let Some(m) = materials.get_mut(handle) { m.base.emissive = colour; }
                }
            }
        }
        let old = (gear.ramp, gear.legs, gear.door);
        let previous = gear.landing(ship.model);
        let changed = gear.step(ship.model, dt);
        // Follow changing support even if the pilot exits during the stroke.
        if !airborne && old.1 != gear.legs {
            let (drop, pitch) = gear.landing(ship.model);
            at.translation.y += previous.0 - drop;
            at.rotate_local_x(pitch - previous.1);
            place = at.mul_transform(under(&root_pose, &place));
            commands.entity(root).insert(at);
            if let Some(arena) = world::arena() { ship_flight::shift(&arena, ship.object, &root_pose, &at); }
        }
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
        let mut down = gear.down * lowered(ship.model, gear.ramp);
        // With the wheels tucked up the normal open ramp would pass through the ground.
        // Use the editor's foot test against the landing plane, excluding our own deck.
        if gear.legs > 0. && down > 0. {
            let foot = |angle| place.transform_point(body.ramp.foot(angle));
            let p = foot(gear.down);
            let top = place.translation.y + gear.landing(ship.model).0 + 0.5;
            if let Some((ground, _)) = world::arena().and_then(|a|
                a.floor_below_except(p.x, p.z, top, world::Body::Player, &[ship.object])) {
                if p.y < ground { down = down.min(turn(foot, |_| ground, gear.down)); }
            }
        }
        // The ramp is drawn on every frame it turns. Its collision waits for it to stop: fitting it stands the whole ship anew,
        // up to 24,000 triangles.
        let turning = gear.drawn_down != down;
        if gear.ramp == 0. {
            gear.refit |= gear.stale && !turning;
            gear.stale = turning;
        }
        gear.drawn_down = down;
        if !changed && !turning && !gear.refit { continue; }
        if old.0 != gear.ramp || turning || gear.refit {
            for (&e, at) in ship.ramp.iter().zip(body.ramp.poses(down)) {
                commands.entity(e).insert(at);
            }
        }
        if old.2 != gear.door {
            for (i, leaf) in gear.leaves.iter().enumerate() {
                if let Some(e) = leaf { commands.entity(*e).insert(leaf_pose(i, gear.door)); }
            }
        }
        if old.1 != gear.legs || gear.refit {
            for &(i, e) in &gear.parts {
                commands.entity(e).insert(pose(ship.model, i, gear.legs));
            }
        }
        let ramp_stop = old.0 != gear.ramp && (gear.ramp == 0. || gear.ramp == 1.);
        let legs_stop = old.1 != gear.legs && (gear.legs == 0. || gear.legs == 1.);
        // The doorway is shut to walkers from the leaves' first move until they are back in the wall: nobody is in it then (`in_door`).
        let doorway = (old.2 > 0.) != (gear.door > 0.);
        if ramp_stop || legs_stop || doorway || gear.refit {
            (gear.refit, gear.stale) = (false, false);
            fit_collision(ship.object, body, ship.model, place, down, gear, airborne);
            if std::env::var_os("BF_VEHICLE_LOG").is_some() {
                println!("ship gear: {:?} ramp {:.1} degrees, legs {:.2}, door {:.2}", ship.model, down.to_degrees(), gear.legs, gear.door);
            }
        }
    }
}

/// Refit the ship under its existing arena number at each stop. It lies in the arena's cells until its next move (`ship_flight::shift`).
fn fit_collision(object: u32, body: &Body, model: Model, place: Transform, down: f32, gear: &Gear, airborne: bool) {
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
    if gear.door > 0. { solid.extend(door_solid(1.)); }
    let closed = gear.ramp == 1.;
    if !closed { blocker.extend(body.ramp.walls(down)); }
    world::Arena::stand(&solid, &blocker, place.compute_matrix(), Some(object), GROUND);
    let mut parked = SHIPS.write().unwrap_or_else(|e| e.into_inner());
    if let Some(entry) = parked.iter_mut().find(|s| s.object == object) {
        entry.ramp = if closed || airborne { None } else { body.ramp.way_round(down, place) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The forward and aft supports must touch one plane without sinking any other hull point.
    #[test]
    fn folded_ship_rests_on_both_ends() {
        let hull = [Vec3::new(0.,3.,-10.),Vec3::new(0.,2.,10.),Vec3::Y * 5.];
        let rest = balance(&hull, -1.);
        assert!(rest.pitch < 0. && rest.drop > 3.);
        for p in &hull[..2] {
            assert!(((Quat::from_rotation_x(rest.pitch) * *p).y - rest.drop + 1.).abs() < 0.001);
        }
    }

    /// Someone under the hull stops the legs on their way up, never on their way down.
    #[test]
    fn legs_wait_for_people() {
        let floor = [([Vec3::new(-2., 2.5, -2.), Vec3::new(2., 2.5, -2.), Vec3::new(0., 2.5, 2.)], 2u8)];
        let under = |x: f32, drop: f32| beneath(&floor, Model::Atlas, Vec3::new(x, 0., 0.), drop);
        assert!(under(0., 3.37) && under(0., 1.) && !under(0., 0.5) && !under(3., 3.37));
        let mut g = Gear { closed: true, held_up: true, ..default() };
        g.step(Model::Atlas, 0.5);
        assert_eq!(g.legs, 0.);
        g.held_up = false;
        g.step(Model::Atlas, 0.5);
        assert!(g.legs > 0.);
        (g.held_up, g.closed) = (true, false);
        for _ in 0..200 { g.step(Model::Atlas, 0.02); }
        assert_eq!(g.legs, 0.);
    }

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

    /// The Phoenix rear switch works from the hold and drives only the leaf.
    #[test]
    fn phoenix_panel_and_stowed_gear() {
        use bf_viewer::phoenix::rooms::DECK;
        let feet = Vec3::new(-0.6, DECK, 4.6);
        assert!(phoenix_reach(feet).is_some());
        assert!(phoenix_reach(feet.with_z(3.)).is_none());
        assert!(phoenix_reach(feet.with_y(DECK - 2.)).is_none());
        let mut g = Gear { closed: true, legs: 1., ..default() };
        for closed in [true, false] {
            g.panel_closed = closed;
            for _ in 0..150 { g.step(Model::Phoenix, 0.02); }
            assert_eq!((g.ramp, g.legs, g.door), (if closed { 1. } else { 0. }, 1., 0.));
        }
    }

    /// The switch of either ship is green with the way open and red with it shut, and blinks for as long as it isn't as it was asked for last, in the
    /// colour of that, blocked or not. Each ship's goes by its own ramp.
    #[test]
    fn the_switch_shows_what_the_ramp_does() {
        let red = LinearRgba::rgb(0.9, 0.1, 0.05);
        assert_eq!([Glow::Open, Glow::Shut, Glow::Off].map(|g| g.colour(red)), [LinearRgba::rgb(0.1, 0.9, 0.05), red, LinearRgba::BLACK]);
        for model in Model::ALL {
            // (what it shows over a second from now)
            let shown = |g: &Gear| (0..8).map(|k| g.glow(model, 7. + k as f32 / 8.)).collect::<Vec<_>>();
            let blinks = |lit: Glow| [lit, lit, Glow::Off, Glow::Off].repeat(2);
            let (mut g, other) = (Gear::default(), Gear::default());
            assert_eq!(shown(&g), [Glow::Open; 8]);
            g.panel_closed = true;
            assert_eq!(shown(&g), blinks(Glow::Shut));
            let mut moved = 0;
            while g.step(model, 0.05) {
                moved += 1;
                let there = g.ramp == 1. && (model == Model::Phoenix || g.door == 1.);
                assert_eq!(shown(&g), if there { vec![Glow::Shut; 8] } else { blinks(Glow::Shut) }, "{model:?} after {moved} steps");
            }
            assert!(moved > 20 && shown(&g) == [Glow::Shut; 8] && shown(&other) == [Glow::Open; 8]);
            g.panel_closed = false;
            g.blocked = true;
            g.step(model, 1.);
            assert_eq!(shown(&g), blinks(Glow::Open), "{model:?} with someone in its way");
            g.blocked = false;
            while g.step(model, 0.05) {}
            assert_eq!(shown(&g), [Glow::Open; 8]);
        }
    }

    /// Both ramps are all the way down or shut at the ends of their time, and go no way back in between.
    #[test]
    fn a_ramp_goes_down_all_the_way() {
        for model in Model::ALL {
            assert_eq!((lowered(model, 1.), lowered(model, 0.)), (0., 1.));
            let way: Vec<f32> = (0..=100).map(|k| lowered(model, 1. - k as f32 / 100.)).collect();
            assert!(way.windows(2).all(|w| w[0] < w[1]), "{model:?}: {way:?}");
        }
    }

    /// The Atlas pilot and panel can cycle the ramp with the wheels tucked away.
    #[test]
    fn atlas_gear_and_ramp_are_independent() {
        let mut g = Gear { closed: true, ..default() };
        for _ in 0..200 { g.step(Model::Atlas, 0.02); }
        assert_eq!((g.legs, g.ramp, g.door), (1., 0., 0.));
        g.panel_closed = true;
        for _ in 0..150 { g.step(Model::Atlas, 0.02); }
        assert_eq!((g.legs, g.ramp, g.door), (1., 1., 1.));
        g.panel_closed = false;
        for _ in 0..150 { g.step(Model::Atlas, 0.02); }
        assert_eq!((g.legs, g.ramp, g.door), (1., 0., 0.));
    }

    /// A held selection reaches each stop once and a reversal retraces the same poses.
    #[test]
    fn reversible_travel() {
        for model in Model::ALL {
            for fps in [15, 30, 60] {
                let dt = 1. / fps as f32;
                let mut g = Gear { closed: true, panel_closed: true, ..default() };
                for _ in 0..fps { g.step(model, dt); }
                assert!((g.legs - 1. / 3.).abs() < 1e-5);
                let midway = (g.ramp, g.legs);
                g.closed = false;
                g.panel_closed = false;
                g.step(model, dt);
                assert!(g.ramp < midway.0 && g.legs < midway.1);
                g.closed = true;
                g.panel_closed = true;
                g.step(model, dt);
                assert!((g.ramp - midway.0).abs() < 1e-5 && (g.legs - midway.1).abs() < 1e-5);
                for _ in 0..fps * 3 { g.step(model, dt); }
                assert_eq!((g.ramp, g.legs), (1., 1.));
                assert!(!g.step(model, dt));
                g.closed = false;
                g.panel_closed = false;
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
            for i in [2, 3] {
                let pad = pose(Model::Phoenix, i + 2, t);
                assert_eq!(pad.scale, Vec3::ONE);
                let leg = pose(Model::Phoenix, i, t);
                assert!((leg.transform_point(Vec3::Y * LEG_TOP).y - LEG_TOP).abs() < 1e-5);
                let foot = Vec3::Y * LEG_FOOT;
                assert!(leg.transform_point(foot).distance(pad.transform_point(foot)) < 1e-5);
            }
        }
    }

    /// Design endpoints from #1043's rig. Each wheel turns independently and fits behind its door.
    #[test]
    fn phoenix_wheels_fold_and_covers_close() {
        for (i,side) in [(1,-1.),(6,1.)] {
            let hub = Vec3::new(side * 0.46,-6.02,-9.76);
            let pose = phoenix_pose(i, 1.);
            let up = pose.transform_point(hub);
            assert!((up.x - side * 0.88).abs() < 0.001 && up.y > -3. && up.z > -8.2);
            assert!((pose.rotation * Vec3::X).y.abs() > 0.95);
        }
        for i in 7..=10 {
            assert!(phoenix_pose(i,0.25).rotation.angle_between(Quat::IDENTITY) > 1.);
            assert!(phoenix_pose(i,1.).rotation.angle_between(Quat::IDENTITY) < 0.001);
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
