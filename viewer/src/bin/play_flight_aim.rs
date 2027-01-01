//! #1006. The aircraft uses rifle look deltas. Its pitch and bank are bounded and return to level.
//! All timing, angles and assists here are Reloaded choices. The helicopter limits come from #562.
use super::*;

/// Unpowered aircraft fall like Reloaded's shells (metres per second squared).
pub(super) const GRAVITY: f32 = 9.81;
use bevy::ecs::system::SystemParam;
use chopper::Controls;

/// Hold to move the camera independently. Right thumb is the look stick's click.
pub(super) fn free(keys: &ButtonInput<KeyCode>, pads: &Query<&Gamepad>) -> bool {
    keys.pressed(KeyCode::KeyV) || pads.iter().next().is_some_and(|p| p.pressed(GamepadButton::RightThumb))
}

/// Pushing the mouse forward dips the nose in Standard flight. Free look keeps the camera's
/// vertical axis. Apply the profile inversion after combining this with the unmodified stick.
fn aim_delta(mut mouse: Vec2, stick: Vec2, look: bool, inverted: bool) -> Vec2 {
    if !look { mouse.y = -mouse.y; }
    let mut delta = mouse + stick;
    delta.y *= pause_menu::AimInvert(inverted).sign();
    delta
}

/// The same cursor capture and sensitivity as the on-foot view.
#[derive(SystemParam)]
pub(super) struct Input<'w, 's> {
    pub(super) settings: Res<'w, Settings>,
    buttons: Res<'w, ButtonInput<MouseButton>>,
    motion: Res<'w, AccumulatedMouseMotion>,
    pub(super) items: Res<'w, itembox::ItemInput>,
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
}

/// One frame's aim in radians and the left stick's pedals.
#[derive(Clone, Copy, Default)]
pub(super) struct Push {
    delta: Vec2,
    mouse_x: f32,
    manual_pitch: bool,
    slide: f32,
    lift: f32,
    look: bool,
    hook: Controls,
}

#[cfg(test)]
impl Push {
    /// Full manual nose-down input for the ship attitude test.
    pub(super) fn dive_test(lift: f32) -> Self {
        Self { lift, manual_pitch: true, delta: Vec2::Y * 0.1, ..default() }
    }

    /// The free look pushed `by` radians to the right in this frame, for the test of a pilot's look from his seat.
    pub(super) fn look_test(by: f32) -> Self {
        Self { look: true, delta: Vec2::X * by, ..default() }
    }

    /// Exercise the pilot hook and the independent slide axis together.
    pub(super) fn test(lift: f32, forward: f32, slide: f32) -> Self {
        Self { slide, hook: Controls { climb: lift, forward, turn: 0. }, ..default() }
    }
}

impl Input<'_, '_> {
    /// The right stick and the mouse's move (pixels), and the hooks for them, as `Pad::look` has them: `read`'s, or for a look round that steers
    /// nothing, from a ship's seat (#983). Once per frame.
    pub(super) fn look(&self, pad: &mut turret_gun::Pad, keys: &ButtonInput<KeyCode>, pads: &Query<&Gamepad>, now: f32) -> (Vec2, Vec2) {
        let captured = self.windows.single().is_ok_and(|w| w.cursor_options.grab_mode != CursorGrabMode::None);
        pad.look(now, keys, &self.buttons, &self.motion, captured, pads)
    }

    /// Pad::look also supplies the existing mouse and right-stick test hooks. Read them once per frame.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn read(&self, pad: &mut turret_gun::Pad, keys: &ButtonInput<KeyCode>, pads: &Query<&Gamepad>,
                       now: f32, dt: f32, held: driving::Held, hook: Controls, ship: bool) -> Push {
        if held != driving::Held::None || score_board::is_open() {
            return Push { hook: if held == driving::Held::Player { hook } else { default() }, ..default() };
        }
        let (left, rt, lt) = pad.drive(now, pads);
        let look = free(keys, pads);
        let mut delta = Vec2::ZERO;
        let mut mouse_x = 0.;
        // The helicopter camera reads free look itself. Ships have their own chase view.
        if !look || ship {
            let (stick, mouse) = self.look(pad, keys, pads, now);
            let mouse = mouse * self.settings.mouse_turn();
            mouse_x = mouse.x;
            let stick = stick * stick * stick * (2.0 * self.settings.pad_look() * dt);
            delta = aim_delta(mouse, stick, look, self.settings.profile.aim_invert);
        }
        let key = |k| if keys.pressed(k) { 1.0 } else { 0.0 };
        Push { delta, mouse_x, look, hook, manual_pitch: !self.settings.hover_assist, slide: (left.x + key(KeyCode::KeyD) - key(KeyCode::KeyA)).clamp(-1., 1.),
            lift: (rt - lt + key(KeyCode::KeyW) - key(KeyCode::KeyS)).clamp(-1., 1.) }
    }
}

/// Rifle aim turns at 60% of the original yaw speed on all aircraft (Reloaded tuning).
pub(super) const TURN_SCALE: f32 = 0.6;

/// One unit of mouse pitch keeps the assisted response. Manual flight extends it to straight down.
const DIVE_LIMIT: f32 = std::f32::consts::FRAC_PI_2 / 0.35;

/// Bounded flight attitude. Positive pitch commands nose down.
#[derive(Default, Clone, Copy)]
pub(super) struct Aim {
    pub(super) pitch: f32,
    pub(super) roll: f32,
    pub(super) slide: f32,
    pub(super) orbit: Vec2,
    target_pitch: f32,
    /// Pitch, turn and slide rates carried through changes of direction.
    rates: Vec3,
    still: f32,
    pending: f32,
    turn: f32,
}

impl Aim {
    /// Preserve small mouse moves through a brief pause. On release ease to a hover, with a longer
    /// glide when moving on the wings. All rates are per second. No mouse movement is multiplied by dt.
    pub(super) fn step(&mut self, p: Push, dt: f32, wing: f32) -> Controls {
        let d = if p.look { Vec2::ZERO } else { p.delta };
        if p.look {
            self.orbit.x = turrets::wrap(self.orbit.x - p.delta.x);
            self.orbit.y = (self.orbit.y + p.delta.y).clamp(-1.1, 0.9);
        } else {
            self.orbit *= (-6. * dt).exp();
        }
        if d.y != 0. || p.hook.forward != 0. {
            self.still = 0.;
            let limit = if p.manual_pitch { DIVE_LIMIT } else { 1. };
            self.target_pitch = if p.hook.forward != 0. { p.hook.forward } else { self.target_pitch + d.y / 0.35 }.clamp(-1., limit);
        } else if p.manual_pitch {
            // Retain the last pitch through free look. A small neutral region lets the pilot
            // trim out a fraction of a mouse step without drifting indefinitely.
            self.still = 0.;
            if self.target_pitch.abs() < 0.025 { self.target_pitch = 0.; }
        } else {
            self.still += dt;
            let decay = (self.still - 0.20).clamp(0., dt);
            self.target_pitch *= (-decay * (2.8 - 1.8 * wing)).exp();
            if self.target_pitch.abs() < 0.005 { self.target_pitch = 0.; }
        }
        // A mouse flick can exceed the turn limit in one frame. Carry up to 0.2 s of it,
        // clearing the remainder on reversal or free look. Stick input has no backlog.
        let limit = 1.1 * dt.max(0.0001);
        let mouse = if p.look { 0. } else { p.mouse_x };
        if p.look || mouse * self.pending < 0. { self.pending = 0.; }
        let requested = self.pending + mouse;
        let applied = requested.clamp(-limit, limit);
        self.pending = (requested - applied).clamp(-0.22, 0.22);
        let turn = ((d.x - mouse + applied) / limit + p.hook.turn).clamp(-1., 1.);
        // Exact critically damped spring for a constant input over this frame. Reloaded tuning:
        // reach 90% in about half a second, taking slightly longer in forward flight.
        let target = Vec3::new(self.target_pitch, turn, p.slide);
        let offset = Vec3::new(self.pitch, self.turn, self.slide) - target;
        let omega = 8. - 1.5 * wing;
        let decay = (-omega * dt).exp();
        let travel = (self.rates + omega * offset) * dt;
        let mut next = target + (offset + travel) * decay;
        self.rates = (self.rates - omega * travel) * decay;
        for axis in 0..3 {
            if target[axis] == 0. && next[axis].abs() < 0.001 && self.rates[axis].abs() < 0.005 {
                next[axis] = 0.;
                self.rates[axis] = 0.;
            }
        }
        self.pitch = next.x.clamp(-1., DIVE_LIMIT);
        self.turn = next.y.clamp(-1., 1.);
        self.slide = next.z.clamp(-1., 1.);
        self.roll = (self.turn * 0.65 + self.slide * 0.65).clamp(-1., 1.);
        // Transfer forward thrust into descent instead of flying horizontally at full pitch.
        let forward = self.pitch.min(1.) * (self.dive() * std::f32::consts::FRAC_PI_2).cos().max(0.);
        Controls { forward, turn: self.turn, climb: (p.lift + p.hook.climb).clamp(-1., 1.) }
    }

    /// Fraction of the extra manual travel beyond the assisted pitch stop.
    pub(super) fn dive(&self) -> f32 {
        ((self.pitch - 1.) / (DIVE_LIMIT - 1.)).clamp(0., 1.)
    }

    /// Blend positive lift into thrust along the dive as manual pitch steepens.
    /// Return extra forward and remaining vertical input in units of climb speed.
    /// Reloaded tuning uses the same clearance fade as the visible nose for recovery.
    pub(super) fn dive_power(&self, lift: f32, height: f32, span: f32) -> (f32, f32) {
        let (down, ahead) = (self.deep_pitch(height, span) * std::f32::consts::FRAC_PI_2).sin_cos();
        let power = lift.max(0.) * down;
        (power * ahead.max(0.), lift - power * (1. + down))
    }

    /// Fraction of manual dive travel available above the recovery height.
    fn deep_pitch(&self, height: f32, span: f32) -> f32 {
        let t = (height / span - 1.).clamp(0., 1.);
        self.dive() * t * t * (3. - 2. * t)
    }

    /// Fade the extra travel near terrain so the nose clears the ground before touchdown.
    /// Clearance and response are Reloaded handling choices.
    pub(super) fn nose(&self, shallow: f32, height: f32, span: f32) -> f32 {
        let deep = self.deep_pitch(height, span);
        self.pitch.min(1.) * shallow + deep * (std::f32::consts::FRAC_PI_2 - shallow)
    }

    /// Lift lost to tilt, expressed as vertical speed. At rest there is no downward bias.
    pub(super) fn sink(&self) -> f32 {
        2.2 * self.pitch.clamp(0., 1.).powi(2) + 1.4 * self.roll.powi(2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A partial dive adds speed along the course. Recovery restores lift and S stays down.
    #[test]
    fn dive_power_follows_pitch_and_clearance() {
        let mut a = Aim { pitch: 1., ..default() };
        assert_eq!(a.dive_power(1., 60., 12.), (0., 1.));
        a.pitch = (1. + DIVE_LIMIT) * 0.5;
        let (forward, up) = a.dive_power(1., 60., 12.);
        assert!(forward > 0.49 && up < 0.);
        a.pitch = DIVE_LIMIT;
        assert_eq!(a.dive_power(1., 60., 12.), (0., -1.));
        assert_eq!(a.dive_power(-1., 60., 12.), (0., -1.));
        assert_eq!(a.dive_power(1., 12., 12.), (0., 1.));
    }

    /// Changing the pilot mouse direction leaves yaw, free look and the stick alone.
    #[test]
    fn standard_pushes_the_nose_down() {
        let up = Vec2::new(1., -1.);
        assert_eq!(aim_delta(up, Vec2::ZERO, false, false), Vec2::ONE);
        assert_eq!(aim_delta(up, Vec2::ZERO, false, true), up);
        assert_eq!(aim_delta(up, Vec2::ZERO, true, false), up);
        assert_eq!(aim_delta(Vec2::ZERO, up, false, false), up);
    }

    /// A sudden reversal carries momentum, then settles without oscillation at all capture rates.
    #[test]
    fn tilt_eases_into_a_reversal() {
        for fps in [15, 30, 60] {
            let dt = 1. / fps as f32;
            let mut a = Aim::default();
            let push = Push::test(0., 1., 1.);
            a.step(push, dt, 0.);
            assert!(a.pitch > 0. && a.pitch < 0.11 && a.slide < 0.11);
            for _ in 1..fps { a.step(push, dt, 0.); }
            assert!((a.pitch - 0.997).abs() < 0.001);
            let back = Push::test(0., -1., -1.);
            a.step(back, dt, 0.);
            assert!(a.pitch > 0.75 && a.slide > 0.75);
            for _ in 1..fps { a.step(back, dt, 0.); }
            assert!(a.pitch < -0.99 && a.slide < -0.99);
        }
    }

    /// A push past the assist stop points straight down at altitude without increasing ground speed.
    #[test]
    fn dive_stops_at_vertical() {
        for fps in [15, 30, 60] {
            let dt = 1. / fps as f32;
            let mut a = Aim::default();
            for _ in 0..fps * 3 {
                let c = a.step(Push { manual_pitch: true, delta: Vec2::Y * dt, ..default() }, dt, 0.);
                assert!((0. ..=1.).contains(&c.forward));
            }
            assert!(a.dive() > 0.999);
            assert!(a.nose(0.35, 50., 12.).to_degrees() > 89.99);
            assert_eq!(a.nose(0.35, 5., 12.), 0.35);
            let c = a.step(Push { manual_pitch: true, ..default() }, dt, 0.);
            assert!(c.forward.abs() < 0.001);
        }
    }

    /// Manual flight holds pitch until the pilot trims back or turns assistance on.
    #[test]
    fn manual_pitch_survives_release() {
        for wing in [0., 1.] {
            let mut a = Aim::default();
            let hold = Push { manual_pitch: true, ..default() };
            let dt = 1. / 30.;
            a.step(Push { delta: Vec2::Y * 0.175, ..hold }, dt, wing);
            for _ in 0..120 { a.step(hold, dt, wing); }
            assert!((a.pitch - 0.5).abs() < 0.001);
            let mut trim = a;
            trim.step(Push { delta: Vec2::NEG_Y * 0.17, ..hold }, dt, wing);
            for _ in 0..240 {
                trim.step(hold, dt, wing);
                a.step(default(), dt, wing);
            }
            assert_eq!((trim.pitch, a.pitch), (0., 0.));
        }
    }

    /// The same mouse travel per second reaches the same bounded pitch, loses lift and then recovers.
    #[test]
    fn hands_off_returns_to_hover_at_three_rates() {
        for fps in [15, 30, 60] {
            let mut a = Aim::default();
            let dt = 1. / fps as f32;
            for _ in 0..fps {
                a.step(Push { delta: Vec2::new(dt, dt), slide: 1., ..default() }, dt, 0.);
            }
            assert!(a.pitch > 0.95 && a.pitch <= 1.);
            assert!(a.roll > 0.95 && a.roll <= 1. && a.sink() > 2.);
            for _ in 0..fps*3 { a.step(default(), dt, 0.); }
            assert_eq!((a.pitch, a.slide, a.sink()), (0., 0., 0.));
        }
    }

    /// One quick mouse move should turn as far on a fast display as on a slow one.
    #[test]
    fn flick_travel_survives_the_turn_limit() {
        for fps in [15, 30, 60] {
            let mut a = Aim::default();
            let dt = 1. / fps as f32;
            let mut total = 0.;
            for i in 0..2 * fps {
                let x = if i == 0 { 0.18 } else { 0. };
                total += a.step(Push { delta: Vec2::X * x, mouse_x: x, ..default() }, dt, 0.).turn * dt;
            }
            assert!((total * 1.1 - 0.18).abs() < 0.001);
        }
    }

    /// Looking over the wing cannot steer the aircraft.
    #[test]
    fn free_look_is_independent() {
        let mut a = Aim::default();
        let c = a.step(Push { delta: Vec2::ONE, look: true, ..default() }, 0.05, 0.);
        assert_eq!(c, Controls::default());
        assert!(a.orbit.length() > 1.);
    }
}
