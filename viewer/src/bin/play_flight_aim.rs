//! #1006. The aircraft uses rifle look deltas. Its pitch and bank are bounded and return to level.
//! All timing, angles and assists here are Reloaded choices. The helicopter limits come from #562.
use super::*;
use bevy::ecs::system::SystemParam;
use chopper::Controls;

/// Hold to move the camera independently. Right thumb is the look stick's click.
pub(super) fn free(keys: &ButtonInput<KeyCode>, pads: &Query<&Gamepad>) -> bool {
    keys.pressed(KeyCode::AltLeft) || pads.iter().next().is_some_and(|p| p.pressed(GamepadButton::RightThumb))
}

/// The same cursor capture, sensitivity and vertical direction as the on-foot view.
#[derive(SystemParam)]
pub(super) struct Input<'w, 's> {
    pub(super) settings: Res<'w, Settings>,
    buttons: Res<'w, ButtonInput<MouseButton>>,
    motion: Res<'w, AccumulatedMouseMotion>,
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
}

/// One frame's aim in radians and the left stick's pedals.
#[derive(Clone, Copy, Default)]
pub(super) struct Push {
    delta: Vec2,
    mouse_x: f32,
    slide: f32,
    lift: f32,
    look: bool,
    hook: Controls,
}

#[cfg(test)]
impl Push {
    /// Exercise the pilot hook and the independent slide axis together.
    pub(super) fn test(lift: f32, forward: f32, slide: f32) -> Self {
        Self { slide, hook: Controls { climb: lift, forward, turn: 0. }, ..default() }
    }
}

impl Input<'_, '_> {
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
            let captured = self.windows.single().is_ok_and(|w| w.cursor_options.grab_mode != CursorGrabMode::None);
            let (stick, mouse) = pad.look(now, keys, &self.buttons, &self.motion, captured, pads);
            mouse_x = mouse.x * self.settings.mouse_turn();
            delta = mouse * self.settings.mouse_turn() + stick * stick * stick * (2.0 * self.settings.pad_look() * dt);
            delta.y *= pause_menu::AimInvert(self.settings.profile.aim_invert).sign();
        }
        let key = |k| if keys.pressed(k) { 1.0 } else { 0.0 };
        Push { delta, mouse_x, look, hook, slide: (left.x + key(KeyCode::KeyD) - key(KeyCode::KeyA)).clamp(-1., 1.),
            lift: (rt - lt + key(KeyCode::KeyW) - key(KeyCode::KeyS)).clamp(-1., 1.) }
    }
}

/// Bounded flight attitude, in fractions of maximum lean. Positive pitch commands nose down.
#[derive(Default, Clone, Copy)]
pub(super) struct Aim {
    pub(super) pitch: f32,
    pub(super) roll: f32,
    pub(super) slide: f32,
    pub(super) orbit: Vec2,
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
            self.pitch = if p.hook.forward != 0. { p.hook.forward } else { (self.pitch + d.y / 0.35).clamp(-1., 1.) };
        } else {
            self.still += dt;
            let decay = (self.still - 0.20).clamp(0., dt);
            self.pitch *= (-decay * (2.8 - 1.8 * wing)).exp();
            if self.pitch.abs() < 0.005 { self.pitch = 0.; }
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
        self.turn += (turn - self.turn) * (1. - (-10. * dt).exp());
        self.slide += (p.slide - self.slide) * (1. - (-6. * dt).exp());
        self.roll = (self.turn * 0.86 + self.slide * 0.65).clamp(-1., 1.);
        if self.turn.abs() < 0.001 { self.turn = 0.; }
        if self.slide.abs() < 0.001 { self.slide = 0.; }
        Controls { forward: self.pitch, turn: self.turn, climb: (p.lift + p.hook.climb).clamp(-1., 1.) }
    }

    /// Lift lost to tilt, expressed as vertical speed. At rest there is no downward bias.
    pub(super) fn sink(&self) -> f32 {
        2.2 * self.pitch.max(0.).powi(2) + 1.4 * self.roll.powi(2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same mouse travel per second reaches the same bounded pitch, loses lift and then recovers.
    #[test]
    fn hands_off_returns_to_hover_at_three_rates() {
        for fps in [15, 30, 60] {
            let mut a = Aim::default();
            let dt = 1. / fps as f32;
            for _ in 0..fps {
                a.step(Push { delta: Vec2::new(dt, dt), slide: 1., ..default() }, dt, 0.);
            }
            assert_eq!(a.pitch, 1.);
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
            for i in 0..fps {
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
