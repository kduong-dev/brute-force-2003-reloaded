//! Ship engine voices. Each family prepares its effects once, when its first station appears.
use super::*;
use sound_classes::{SoundClass, Voice};
#[path = "play_ship_tones.rs"]
mod tones;

/// Register after flight so takeoff and touchdown see the newly applied Airborne marker.
pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Banks>()
        .add_systems(
            ships::ShipsUpdate,
            engines.after(fly).in_set(ship_jets::Power).run_if(in_state(AppState::Playing).and(any_with_component::<Station>)),
        )
        .add_systems(OnExit(AppState::Playing), clear);
}

/// Release the samples between maps. Playback entities are children of their own ship.
fn clear(mut banks: ResMut<Banks>) {
    *banks = default()
}

/// Loaded handles shared by all ships of the family on this map.
#[derive(Resource, Default)]
struct Banks([Bank; 2]);

/// Background worker and its result. A missing bank is attempted only once.
#[derive(Default)]
struct Bank {
    started: bool,
    reading: Option<Mutex<std::sync::mpsc::Receiver<Vec<AudioSource>>>>,
    handles: Vec<Handle<AudioSource>>,
}

impl Bank {
    /// Borrow e40's trigger_sound_dropship_engines for both Shrike types. The other two share #983's mix.
    fn prepare(&mut self, shrike: bool, game: &Game, sources: &mut Assets<AudioSource>) {
        if !self.started {
            self.started = true;
            let (tx, rx) = std::sync::mpsc::channel();
            self.reading = Some(Mutex::new(rx));
            let schemas = game.schemas.clone();
            std::thread::spawn(move || {
                let now = std::time::Instant::now();
                let family = if shrike { "e40 Shrike" } else { "m09_c Atlas/Phoenix" };
                let send = |waves: Vec<Vec<u8>>| {
                    if std::env::var_os("BF_SOUND_LOG").is_some() {
                        println!(
                            "ship sound: {family} {} waves, {} bytes in {:?}",
                            waves.len(),
                            waves.iter().map(Vec::len).sum::<usize>(),
                            now.elapsed()
                        );
                    }
                    let _ = tx.send(
                        waves
                            .into_iter()
                            .map(|w| AudioSource {
                                bytes: Arc::from(w.into_boxed_slice()),
                            })
                            .collect(),
                    );
                };
                let result = if shrike {
                    let mut g = Game::empty(schemas);
                    let id = vehicle_sound::ENGINE;
                    g.load_sounds_from(&data_dir(), &["e40", "e34", "e16"], vehicle_sound::LANG, &[id]);
                    g.sounds.wav(id).map(|w| send(vec![w]))
                } else {
                    tones::build(send)
                };
                if result.is_none() {
                    warn!("ship sound: missing {family} recordings")
                }
            });
        }
        let Some(rx) = &mut self.reading else { return };
        match rx.get_mut().unwrap().try_recv() {
            Ok(waves) => self.handles.extend(waves.into_iter().map(|w| sources.add(w))),
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(std::sync::mpsc::TryRecvError::Disconnected) => self.reading = None,
        }
    }
}

/// One ship's running voices, indexed by the order of the recordings in tones::build.
#[derive(Component, Default)]
struct Motor {
    voices: [Option<Entity>; 9],
    running: bool,
    /// Seconds since boarding. The start uses the front of the takeoff sound until flight takes over.
    start: f32,
    starting: bool,
    airborne: bool,
    inside: f32,
    last: f32,
    fade: f32,
    transition: Option<usize>,
    /// Seconds remaining in the loop release after the pilot leaves.
    tail: f32,
}

/// Reloaded tuning, matching the duration of the boarding surge. One-shots play to their own end.
const RELEASE: f32 = 2.;

impl Motor {
    /// Relative gain for this frame of the loop release. Start from the live mix, even mid-surge.
    fn release(&mut self, dt: f32) -> f32 {
        let before = self.tail;
        self.tail = (before - dt).max(0.);
        if before > 0. { self.tail / before } else { 0. }
    }

    /// Boarding powers the engine even before the Shrike pilot's second hold. A hovering hull
    /// keeps its flight state on exit, so taking its seat again must not replay takeoff.
    fn update(&mut self, running: bool, up: bool, shrike: bool) {
        if !running {
            if self.running { self.tail = RELEASE; }
            self.starting = false;
            self.transition = None;
            self.fade = 0.;
            self.inside = 0.;
        } else if !self.running {
            if self.tail > 0. { self.fade = self.tail / RELEASE; }
            self.tail = 0.;
            self.start = 0.;
            self.starting = !shrike && !up;
            self.last = 0.;
            self.inside = if !shrike && !up { 1. } else { 0. };
        } else if !shrike && self.airborne != up {
            self.starting = false;
            self.transition = Some(if up { 0 } else { 1 });
        }
        self.airborne = up;
        self.running = running;
    }
}

/// Reloaded's start surge. Peak at half a second, then settle smoothly over another 1.5 seconds.
fn surge(age: f32) -> f32 {
    let t = (age / 0.5).min((2.0 - age) / 1.5).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Main exhaust and lift fan limit. Ground idle keeps the fans turning without lifting the ship.
/// The levels are Reloaded tuning, with the existing 0.1 hover and 0.5 cruise settings.
fn power(running: bool, flying: bool, jets: JetLoad, surge: f32) -> (f32, f32) {
    if !running { return (0., 0.); }
    if flying {
        (0.1 + 0.4 * jets.main + 0.16 * surge, jets.lift.max(0.75 * surge))
    } else {
        (0.07 + 0.21 * surge, 0.30 + 0.45 * surge)
    }
}

/// Reference crossfades from #983 fly3.py. Speed is a fraction of the craft's top speed.
fn mix(craft: Craft, v: f32, inside: f32) -> [(f32, f32); 9] {
    use std::f32::consts::FRAC_PI_2;
    let pit = if craft == Craft::Phoenix { 1.25 } else { 1. };
    let rate = pit * (0.93 + 0.12 * v);
    let a = (v / 0.6).min(1.) * FRAC_PI_2;
    let b = ((v - 0.65) / 0.4).clamp(0., 1.) * FRAC_PI_2;
    let gain = (0.8 + 0.5 * v) * (1. - inside);
    [
        (pit, 1.),
        (pit, 1.),
        (rate, gain * a.cos().max(0.)),
        (rate, gain * a.sin() * (0.8 * b).cos()),
        (rate, gain * b.sin() * 0.9),
        (rate, gain * (0.35 + 1.3 * v)),
        (pit.powf(0.6) * (0.95 + 0.12 * v), gain * (0.75 + 0.45 * v)),
        (rate, inside * 0.8),
        (1., inside),
    ]
}

/// How far off (m) the engines of a ship that hangs in the air under a pilot who isn't the player's are heard in full, and from where on no more
/// (`triggers::sounds::distance_gain`): as far as the chopper's engine is, which has them from e16's sound for its dropship
/// (play_chopper.rs `ENGINE_MIN`, `ENGINE_MAX`). Measured from the ship's middle, so that they are in full all over its decks. Under the player they
/// always are.
const HEARD: (f32, f32) = (30., 50.);

/// Only the occupied pilot station starts voices, and a ship left in the air under its pilot keeps them (`Hovering`). On exit the playing sounds wind down.
/// On the ground the crew ships idle on the damped engine and rumble.
#[allow(clippy::too_many_arguments)]
fn engines(
    mut commands: Commands,
    mut banks: ResMut<Banks>,
    game: Res<GameData>,
    mut sources: ResMut<Assets<AudioSource>>,
    time: Res<Time>,
    player: Res<Player>,
    pilot: Res<Pilot>,
    mode: Res<State<editor::EditorMode>>,
    mut stations: Query<(Entity, &Station, Has<Airborne>, Option<&mut Motor>, Option<&Hovering>, &Transform)>,
    ears: Query<&Transform, With<MainCamera>>,
    mut jets: Query<(&mut ship_jets::Engines, &mut Flight)>,
    mut voices: Query<(&mut Voice, Option<&AudioSink>)>,
) {
    let Some(arena) = world::arena() else { return };
    let dt = frame_dt(&time);
    let quiet = script::in_cutscene() || *mode.get() == editor::EditorMode::Edit;
    let log = std::env::var_os("BF_SOUND_LOG").is_some();
    let mute = std::env::var_os("BF_MUTE").is_some();
    for (root, s, up, motor, hovering, at) in &mut stations {
        let shrike = s.craft.shrike();
        let bank = &mut banks.0[shrike as usize];
        bank.prepare(shrike, &game.0, &mut sources);
        let Some(mut m) = motor else {
            commands.entity(root).insert(Motor::default());
            continue;
        };
        let ride = pilot.ride.as_ref().filter(|r| r.root == root).or(hovering.map(|h| &h.0));
        let heard = match (hovering, ears.single()) {
            (Some(_), Ok(ears)) => triggers::sounds::distance_gain(ears.translation.distance(at.translation), HEARD.0, HEARD.1),
            _ => 1.,
        };
        let cut = quiet || s.lost(&arena);
        let running = ride.is_some() && !cut;
        let boarding = running && !m.running;
        if log && running != m.running {
            println!("ship sound: {:?} engine {}", s.craft, if running { "started" } else if cut { "stopped" } else { "winding down" });
        }
        let changed = m.airborne != up;
        // The start is the front of a nine-second takeoff: leaving the seat within its two seconds stops it too.
        let starting = m.starting;
        m.update(running, up, shrike);
        let speed = ride.map_or(0., |r| r.velocity.length());
        let v = (speed / s.craft.top_speed()).min(1.);
        let boost = if running { surge(m.start) } else { 0. };
        let load = ride.map_or_else(JetLoad::default, |r| r.jets);
        let (thrust, fans) = power(running, up || (shrike && speed > 0.1), load, boost);
        if let Ok((mut engine, mut flight)) = jets.get_mut(s.frame) {
            engine.fan_demand = Some(fans);
            flight.speed = speed;
            flight.thrust = thrust;
        }
        if !running {
            if let Some(e) = m.voices[0].take_if(|_| starting) { commands.entity(e).try_despawn(); }
            // Crew voices 0 and 1 use DESPAWN and finish naturally. The Shrike's only
            // voice is a loop at index 0. Never start another sound during the release.
            let fading = m.tail > 0.;
            if cut { m.tail = 0.; }
            let gain = m.release(dt);
            for (i, id) in m.voices.iter_mut().enumerate() {
                let Some(e) = *id else { continue };
                if !cut && !shrike && i < 2 { continue; }
                if gain > 0. {
                    if let Ok((mut voice, _)) = voices.get_mut(e) {
                        voice.own *= gain;
                        continue;
                    }
                }
                commands.entity(e).try_despawn();
                *id = None;
            }
            if log && fading && m.tail == 0. && !cut {
                println!("ship sound: {:?} loops faded out", s.craft);
            }
            continue;
        }
        if !shrike && (boarding || changed) {
            // A new flight or transition supersedes any previous takeoff or landing.
            for id in &mut m.voices[..2] {
                if let Some(e) = id.take() { commands.entity(e).try_despawn(); }
            }
        }
        m.start += dt;
        if m.starting && m.start >= 2.0 {
            m.starting = false;
            if let Some(e) = m.voices[0].take() { commands.entity(e).try_despawn(); }
        }
        // Reloaded fades between idle and flight over a quarter second and starts the loops over a third.
        m.inside = (m.inside + if !shrike && !up { dt * 4. } else { -dt * 4. }).clamp(0., 1.);
        if shrike || bank.handles.len() > 2 {
            m.fade = (m.fade + dt * 3.).min(1.);
        }
        let handles = &bank.handles;
        if handles.is_empty() {
            continue;
        }
        let layers = mix(s.craft, v, m.inside * (1.0 - 0.55 * boost));
        if log && (m.transition.is_some() || player.sim_time >= m.last) {
            println!(
                "ship sound: {:?} up={up} transition={:?} speed={v:.2} pitch={:.3} idle={:.2} surge={boost:.2} thrust={thrust:.2} fans={fans:.2}",
                s.craft,
                m.transition,
                if shrike { 1. + 0.08 * boost } else { layers[2].0 * (1. + 0.05 * boost) },
                m.inside
            );
            m.last = player.sim_time + 0.5;
        }
        for (i, h) in handles.iter().enumerate() {
            let once = !shrike && i < 2;
            let startup = i == 0 && m.starting;
            let (pitch, level) = if shrike {
                // Leave the campaign loop at its normal level in flight. Rev it once on boarding.
                (1. + 0.08 * boost, 0.9 * (0.75 + 0.25 * v + 0.4 * boost))
            } else if startup {
                (layers[0].0 * (0.84 + 0.16 * boost), 0.85 * boost)
            } else if once {
                layers[i]
            } else {
                (layers[i].0 * (1. + 0.05 * boost), layers[i].1 * (1. + 0.45 * boost))
            };
            // Leave headroom beneath the long take-off and landing recordings.
            let own = heard * level
                * if once {
                    1.
                } else if shrike {
                    m.fade
                } else {
                    0.7 * m.fade
                };
            let stop = !once && (m.fade <= 0. || (i >= 7 && m.inside == 0.));
            if let Some(e) = m.voices[i] {
                if let Ok((mut voice, sink)) = voices.get_mut(e) {
                    if stop {
                        commands.entity(e).try_despawn();
                        m.voices[i] = None;
                    } else {
                        voice.own = own;
                        if let Some(sink) = sink {
                            sink.set_speed(pitch)
                        }
                    }
                    continue;
                }
                m.voices[i] = None;
            }
            if mute || stop || (once && !startup && m.transition != Some(i)) {
                continue;
            }
            let mut settings = if once { PlaybackSettings::DESPAWN } else { PlaybackSettings::LOOP };
            settings.speed = pitch;
            m.voices[i] = Some(
                commands
                    .spawn((
                        AudioPlayer::new(h.clone()),
                        settings,
                        Voice::new(SoundClass::Sfx, own),
                        ChildOf(root),
                        Name::new("ship engine"),
                    ))
                    .id(),
            );
        }
        m.transition = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The start settles to steady positive fan wash and a smaller tail flame. Exit removes both.
    #[test]
    fn startup_settles_to_idle() {
        let idle = power(true, false, default(), surge(3.));
        let peak = power(true, false, default(), surge(0.5));
        assert!(idle.0 > 0.01 && idle.0 < peak.0 && idle.1 > 0. && idle.1 < peak.1);
        assert!(peak.1 < power(true, true, JetLoad { main: 0., lift: 1. }, 0.).1);
        assert_eq!(power(false, true, JetLoad { main: 1., lift: 1. }, 1.), (0., 0.));
        assert_eq!(surge(0.), 0.);
    }

    /// An exit fades the current mix over two seconds. Reboarding cancels the tail.
    #[test]
    fn loop_release_follows_the_last_gain() {
        for shrike in [false, true] {
            let mut m = Motor::default();
            m.update(true, true, shrike);
            m.update(false, true, shrike);
            let mut gain = 0.8;
            for _ in 0..4 {
                m.update(false, true, shrike);
                gain *= m.release(0.25);
            }
            assert!((gain - 0.4).abs() < 0.001);
            m.update(true, true, shrike);
            assert_eq!((m.tail, m.fade), (0., 0.5));
            m.update(false, true, shrike);
            assert_eq!(m.release(RELEASE), 0.);
            assert_eq!(m.release(0.1), 0.);
        }
    }

    /// An exit cancels queued takeoff and landing audio even if the bank is still loading.
    #[test]
    fn engine_follows_boarding() {
        let mut motor = Motor::default();
        motor.update(false, true, true);
        assert!(!motor.running);
        motor.update(true, true, true);
        assert!(motor.running && motor.transition.is_none());
        motor.update(false, true, true);
        assert!(!motor.running);
        motor.update(true, false, false);
        assert!(motor.running && motor.inside == 1.);
        motor.update(true, true, false);
        assert_eq!(motor.transition, Some(0));
        motor.update(false, true, false);
        assert!(!motor.running && motor.transition.is_none());
        motor.update(true, true, false);
        assert_eq!(motor.transition, None);
        motor.update(true, false, false);
        assert!(motor.running && motor.transition == Some(1));
        motor.update(false, false, false);
        assert!(!motor.running && motor.transition.is_none());
    }

    /// #983's hover and cruise are distinct, with the same balance 25% higher on the Phoenix.
    #[test]
    fn flight_mix() {
        let hover = mix(Craft::Atlas, 0., 0.);
        let cruise = mix(Craft::Atlas, 0.6, 0.);
        assert!(hover[2].1 > 0. && hover[3].1 == 0. && cruise[3].1 > 1. && cruise[2].1 < 0.001);
        assert_eq!(mix(Craft::Phoenix, 0.6, 0.)[3].0, 1.25 * cruise[3].0);
        let cabin = mix(Craft::Atlas, 0., 1.);
        assert!(cabin[2..7].iter().all(|v| v.1 == 0.) && cabin[8].1 > 0.);
    }
}
