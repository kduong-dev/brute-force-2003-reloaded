//! The sound classes and the volume sliders (#508, Settings 3 of the settings epic #8;
//! viewer/docs/play/sounds-and-test-hooks.md "The sound classes", viewer/docs/settings.md): every
//! voice the demo plays belongs to a class, and plays at its own volume times its class's slider
//! times Master, heard to change as a slider moves.
//!
//! **What the game does** (viewer/docs/code-map/sound.md):
//!  * A sound's class comes from its library entry's `Type` (FUN_0017aa00, called by the loader at
//!    0x17bbe9): speech 3, ambient 2, music 1, anything else (`sfx`) 0. A voice made from the entry
//!    carries it (FUN_0017c170 through the sound system's +0x4c, 0x17f300, into the voice's +0x2c).
//!    No code path has a class of its own: a footstep, a line of dialog and a music track are told
//!    apart by their entries (`voice_class`).
//!  * The sound system keeps one volume per class (its +0x88 sets one, +0x8c reads it, +0x90 makes
//!    every voice take it again: 0x180870, 0x180900, 0x180950). A voice plays at its own volume (+0x30)
//!    times its class's, clamped to 0-1 and cut to whole percents (FUN_001827b0, FUN_00181630), through
//!    the table 0x41f640, which is 20 log10 v dB: an amplitude, as bevy's `Volume::Linear`. The
//!    game's class volumes are only the two AUDIO PREFERENCES sliders: Sound FX sets classes 0, 3 and 2
//!    together, Music sets class 1, each as the slider moves (FUN_00104d10, FUN_00104d80), and the
//!    session applies the saved values as it starts (FUN_0007b710). It has no master volume.
//!  * The menus' own sounds opt out of the class volumes (a voice's bit 5, +0x1c, from the play
//!    block 0x46d170, made by FUN_0017e060: the session's `<global-sounds>` player 0x81200, which
//!    plays the front end's and the pause menu's move, select, spinner and error sounds; the menu code
//!    that plays h_0bb21169 directly, at 0xfb06b, 0x10750b and 0x107852; and the menu animations'
//!    sounds, played at 0x10d151, inferred), and the front end's music player plays the default block
//!    (0x46d100: FUN_00103250), so the menu music is under Music (take02 47-57 s).
//!    Movies (FUN_001781c0 into Bink's own mixing, FUN_003590f0) read no class volume (inferred).
//!
//! **What the demo does** (the product owner's decisions of 2026-12-06, #508's leads §3):
//!  * Master is the demo's own multiplier on every voice. It is part of the product here, not bevy's
//!    `GlobalVolume`: that is read when a sink is made and `AudioSink::set_volume` wipes it.
//!  * Sound Effects covers classes 0 and 2 (the game's Sound FX without speech: the ambience beds
//!    are under it, deathmatch keeps them, and `BF_NO_MUSIC` silences the music alone); Speech covers
//!    class 3, which the game ties to Sound FX (the demo's own, #506's decision 3); Music class 1.
//!  * The menus' sounds and the movies' follow Master only (`SoundClass::Menu`, `SoundClass::Movie`);
//!    the menu music is class 1.
//!  * Defaults are 1 for all four (the game's Sound FX and Music Volumes, and the demo's own Master
//!    and Speech), so a voice plays at its own volume, as before the settings.
//!
//! **How:** a spawn site tags its voice with a `Voice` (its class and its own volume, from where
//! the demo knew them before) and leaves `PlaybackSettings::volume` alone: an observer sets the
//! volume the sink is made with (`start`), and a system in `PostUpdate` (`revolume`) sets every
//! sink's volume to `Voice::own` times the class's share whenever they differ, so a slider moved this
//! frame is in the sinks this frame, and a site that fades or moves its voice (the sound-triggers, the
//! Minigun's loop) writes `Voice::own` instead of the sink. A voice with no `Voice` is reported
//! (`untagged`) and plays at what its site set.
//!
//! Test hooks: BF_SOUND_LOG=1 prints, with each voice a site starts, its class and how its gain was
//! made (own x the class's slider x Master), and the voices a slider moved as they are re-volumed.
//! BF_SOUND_PROBE=1 starts one silent looping voice of each class and prints each one's real sink
//! volume as it changes, which is how a slider's live effect is checked without hearing it (settings
//! from BF_TEST_SETTINGS or a BF_SETTINGS file, play_settings.rs).

use std::sync::Mutex;

use bevy::audio::Volume as AudioVolume;
use bf_viewer::bf::audio::{self, SoundBank};

use super::*;

/// The `Type` of an ambience sound (h_e34c5f66, `h("ambient")`): class 2 (FUN_0017aa00; the code
/// map's row for it has the names by hashing). The ambience beds of the levels' music banks and the
/// ambient loops of their sound banks are this.
pub const AMBIENT_TYPE: u32 = 0xE34C_5F66;
/// The `Type` of a speech sound (h_012ed199, `h("speech")`): class 3 (FUN_0017aa00).
pub const SPEECH_TYPE: u32 = 0x012E_D199;

/// What a voice is, for the volume it plays at: the game's four classes (a sound's `Type`, FUN_0017aa00)
/// and the two kinds of voice that sit outside them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SoundClass {
    /// the game's class 0: a sound effect (a `Type` that is none of the others, `sfx` h_04933234)
    Sfx,
    /// class 1: music (`Type` h_f92fb2b9, `audio::MUSIC_TYPE`); the sound system keeps one voice of it
    Music,
    /// class 2: ambience (`Type` h_e34c5f66), the levels' beds and loops
    Ambient,
    /// class 3: speech (`Type` h_012ed199)
    Speech,
    /// the front end's and the pause menu's own sounds: outside the class volumes in the game (bit 5
    /// of the voice, the play block 0x46d170), so under Master alone
    Menu,
    /// a movie's sound (the opening movies, the briefing reels): Master alone, the demo's call (the
    /// game's Bink playback reads no class volume, inferred)
    Movie,
}

impl SoundClass {
    /// Every class, for the probe.
    pub const ALL: [SoundClass; 6] = [SoundClass::Sfx, SoundClass::Music, SoundClass::Ambient, SoundClass::Speech, SoundClass::Menu, SoundClass::Movie];

    /// The class's word in the logs.
    pub fn name(self) -> &'static str {
        match self {
            SoundClass::Sfx => "sfx",
            SoundClass::Music => "music",
            SoundClass::Ambient => "ambient",
            SoundClass::Speech => "speech",
            SoundClass::Menu => "menu",
            SoundClass::Movie => "movie",
        }
    }

    /// The game's class number (the sound system's +0x1a8..+0x1b4 slots: sfx 0, music 1, ambient 2,
    /// speech 3), none for the two the game has no class for.
    pub fn game_class(self) -> Option<u8> {
        match self {
            SoundClass::Sfx => Some(0),
            SoundClass::Music => Some(1),
            SoundClass::Ambient => Some(2),
            SoundClass::Speech => Some(3),
            SoundClass::Menu | SoundClass::Movie => None,
        }
    }
}

/// A sound's class from its `Type` hash, as FUN_0017aa00 maps it (the loader at 0x17bbe9): music
/// h_f92fb2b9 1, ambient h_e34c5f66 2, speech h_012ed199 3, anything else 0, which is also a sound
/// with no `Type` (one the loaded banks don't define).
pub fn class_of_type(kind: Option<u32>) -> SoundClass {
    match kind {
        Some(audio::MUSIC_TYPE) => SoundClass::Music,
        Some(AMBIENT_TYPE) => SoundClass::Ambient,
        Some(SPEECH_TYPE) => SoundClass::Speech,
        _ => SoundClass::Sfx,
    }
}

/// The class of sound `id` in the loaded banks (`class_of_type` of its entry's `Type`): what its
/// voice is made with, wherever it is played from (the game's FUN_0017c170 does the same for every
/// voice it makes).
pub fn voice_class(sounds: &SoundBank, id: u32) -> SoundClass {
    class_of_type(sounds.sound_type(id))
}

/// The four sliders a voice's volume is made from (`Settings`' `master`, `sound_effects`, `music` and
/// `speech`, each 0-1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mix {
    /// Master: every voice
    pub master: f32,
    /// Sound Effects: the sfx and ambient classes
    pub sound_effects: f32,
    /// Music: the music class
    pub music: f32,
    /// Speech: the speech class
    pub speech: f32,
}

impl Mix {
    /// Every slider at 1: the defaults (the game's own for Sound FX and Music), where a voice plays
    /// at its own volume.
    pub const FULL: Mix = Mix { master: 1.0, sound_effects: 1.0, music: 1.0, speech: 1.0 };

    /// The sliders as the settings have them now.
    pub fn from_settings(s: &Settings) -> Mix {
        Mix { master: s.master, sound_effects: s.sound_effects, music: s.music, speech: s.speech }
    }

    /// The slider a class plays under, not counting Master: the game's class volume (+0x8c) for
    /// its classes, 1 for the menus' voices and the movies' (no class volume reaches them).
    pub fn slider(self, class: SoundClass) -> f32 {
        match class {
            SoundClass::Sfx | SoundClass::Ambient => self.sound_effects,
            SoundClass::Music => self.music,
            SoundClass::Speech => self.speech,
            SoundClass::Menu | SoundClass::Movie => 1.0,
        }
    }

    /// A class's whole share of a voice's volume: its slider times Master.
    pub fn share(self, class: SoundClass) -> f32 {
        self.master * self.slider(class)
    }

    /// A voice's volume: its own times its class's share. The game clamps the product to 0-1
    /// (FUN_001827b0); here it can't pass the own volume, which no entry puts over 0.98 (all 61
    /// libraries) and the demo's own made-up ones keep as they were, so only the floor is kept.
    pub fn gain(self, class: SoundClass, own: f32) -> f32 {
        (own * self.share(class)).max(0.0)
    }
}

/// How the log says a voice's gain was made: "class ambient (2): own 0.80 x sound_effects 0.50 x
/// master 1.00 = gain 0.40", the menus' and movies' without the slider.
pub fn describe(mix: Mix, class: SoundClass, own: f32) -> String {
    let name = match class.game_class() {
        Some(n) => format!("{} ({n})", class.name()),
        None => class.name().to_string(),
    };
    let slider = match class {
        SoundClass::Sfx | SoundClass::Ambient => format!(" x sound_effects {:.2}", mix.sound_effects),
        SoundClass::Music => format!(" x music {:.2}", mix.music),
        SoundClass::Speech => format!(" x speech {:.2}", mix.speech),
        SoundClass::Menu | SoundClass::Movie => String::new(),
    };
    format!("class {name}: own {own:.2}{slider} x master {:.2} = gain {:.2}", mix.master, mix.gain(class, own))
}

/// `describe` with the sliders as they are now, for a site that has no `Res<Settings>` to read (the
/// front end's `play` is called from some eighty places, with none): see `mix`.
pub fn describe_now(class: SoundClass, own: f32) -> String {
    describe(mix(), class, own)
}

/// What a voice is: its class and its own volume, the demo's values from before the sliders (a
/// sound entry's volume, a trigger's level with its fades and distance, a chatter line's share ...).
/// The volume it plays at is `Mix::gain` of the two; a site that changes its own volume as it plays
/// writes `own`, and `revolume` carries it to the sink.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Voice {
    /// what kind of voice: which sliders it plays under
    pub class: SoundClass,
    /// its volume before the class's share
    pub own: f32,
}

impl Voice {
    /// A voice of `class` at its own volume `own`.
    pub fn new(class: SoundClass, own: f32) -> Voice {
        Voice { class, own }
    }
}

/// The sliders as the last frame's `mirror` read them, for the sites that make a log line or a volume
/// from a function that has no `Res<Settings>` (`describe_now`). The voices' real volumes never come
/// from this: `start` and `revolume` read the resource.
static MIRROR: Mutex<Mix> = Mutex::new(Mix::FULL);

/// The sliders as `MIRROR` has them.
pub fn mix() -> Mix {
    *MIRROR.lock().unwrap_or_else(|e| e.into_inner())
}

/// Keeps `MIRROR` with the settings: read at the frame's start (`PreUpdate`) and again at its end
/// (`PostUpdate`, after a screen's change in `Update`), so it is a frame behind a `BF_TEST_SETTINGS`
/// change at most, and only for the log lines that read it.
fn mirror(settings: Res<Settings>) {
    if settings.is_changed() {
        *MIRROR.lock().unwrap_or_else(|e| e.into_inner()) = Mix::from_settings(&settings);
    }
}

/// How far a sink's volume may be from the wanted one before it is set again (an f32 round trip
/// through the sink is exact; this only stops a write for noise).
const EPSILON: f32 = 1e-4;

/// Whether a sink at volume `have` has to be set to `want` (`revolume`).
fn due(have: f32, want: f32) -> bool {
    (have - want).abs() > EPSILON
}

/// A voice's first volume: as it is added (every site spawns `Voice` in the voice's bundle, so its
/// `PlaybackSettings` are there), its class's share of its own volume goes into
/// `PlaybackSettings::volume`, which the sink is made with in this frame's `PostUpdate`. The sites
/// leave that field at its default and so need no `Res<Settings>` to spawn a voice.
fn start(trigger: Trigger<OnAdd, Voice>, settings: Res<Settings>, mut voices: Query<(&Voice, &mut PlaybackSettings)>) {
    if let Ok((voice, mut playback)) = voices.get_mut(trigger.target()) {
        playback.volume = AudioVolume::Linear(Mix::from_settings(&settings).gain(voice.class, voice.own));
    }
}

/// A voice added with no `Voice` is a site that was missed (or a new one): it plays at its own
/// `PlaybackSettings` volume, outside every slider. Said once for each, so it is found.
fn untagged(trigger: Trigger<OnAdd, AudioPlayer>, voices: Query<(), With<Voice>>, names: Query<&Name>) {
    let e = trigger.target();
    if voices.get(e).is_err() {
        let name = names.get(e).map_or(String::new(), |n| format!(" ({n})"));
        warn!("sound classes: voice {e}{name} has no Voice: its volume follows no slider");
    }
}

/// Each frame after the demo's systems: every voice's sink is at its own volume times its class's
/// share. A slider moved in this frame (a screen's, `Update`, or the test hook's, `PreUpdate`) is in
/// the sinks by the frame's end; a site that sets `Voice::own` as it fades or moves a voice is too.
/// With BF_SOUND_LOG it says when the sliders change and which voices that moved.
fn revolume(settings: Res<Settings>, time: Res<Time<Real>>, mut voices: Query<(&Voice, Option<&Name>, &mut AudioSink)>, mut last: Local<Option<Mix>>) {
    let mix = Mix::from_settings(&settings);
    let moved = last.replace(mix).is_some_and(|before| before != mix);
    let log = moved && std::env::var("BF_SOUND_LOG").is_ok();
    if log {
        println!("t={:6.2} sound classes: master {:.2}, sound_effects {:.2}, music {:.2}, speech {:.2}", time.elapsed_secs(), mix.master,
                 mix.sound_effects, mix.music, mix.speech);
    }
    for (voice, name, mut sink) in &mut voices {
        let want = mix.gain(voice.class, voice.own);
        let have = sink.volume().to_linear();
        if due(have, want) {
            sink.set_volume(AudioVolume::Linear(want));
            if log {
                println!("  {}: {} {have:.4} -> {want:.4}", name.map_or("a voice", |n| n.as_str()), voice.class.name());
            }
        }
    }
}

/// A probe's voice (BF_SOUND_PROBE).
#[derive(Component)]
struct Probe;

/// The probe's sample rate and length: one second of silence, looping.
const PROBE_RATE: u32 = 22050;

/// BF_SOUND_PROBE: one silent looping voice of each class at its own volume 1, named for its class.
/// Silence at any volume is inaudible, so they can play on the real device while a settings change
/// moves their sinks, which `report` reads back.
fn spawn_probes(mut commands: Commands, mut sources: ResMut<Assets<AudioSource>>) {
    let wav = audio::wav_bytes(PROBE_RATE, &vec![0i16; PROBE_RATE as usize]);
    let silence = sources.add(AudioSource { bytes: Arc::from(wav.into_boxed_slice()) });
    for class in SoundClass::ALL {
        commands.spawn((AudioPlayer::new(silence.clone()), PlaybackSettings::LOOP, Voice::new(class, 1.0), Probe, Name::new(format!("sound probe {}", class.name()))));
    }
}

/// BF_SOUND_PROBE's report: each probe's sink volume, as the sink itself has it (rodio's), printed
/// when it is first seen and each time it changes.
fn report(time: Res<Time<Real>>, probes: Query<(Entity, &Name, &AudioSink), With<Probe>>, mut seen: Local<HashMap<Entity, f32>>) {
    for (e, name, sink) in &probes {
        let volume = sink.volume().to_linear();
        if seen.insert(e, volume).is_none_or(|before| (before - volume).abs() > EPSILON) {
            println!("t={:6.2} {name}: sink volume {volume:.3}", time.elapsed_secs());
        }
    }
}

/// The classes' systems: the tag's observers and the re-volume (see the module notes), the mirror
/// of the sliders, and the probe under BF_SOUND_PROBE.
pub fn plugin(app: &mut App) {
    if let Some(s) = app.world().get_resource::<Settings>() {
        *MIRROR.lock().unwrap_or_else(|e| e.into_inner()) = Mix::from_settings(s);
    }
    app.add_observer(start)
        .add_observer(untagged)
        .add_systems(PreUpdate, mirror)
        .add_systems(PostUpdate, (mirror, revolume));
    if std::env::var("BF_SOUND_PROBE").is_ok() {
        app.add_systems(Startup, spawn_probes).add_systems(Update, report);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::bf::bxml::{Element, Value};
    use bf_viewer::bf::hash::h;

    /// The `Type` names hash to the values FUN_0017aa00 compares (the code map's row for it has the
    /// recovered names), so the constants are the game's.
    #[test]
    fn the_type_hashes_are_the_games() {
        assert_eq!(h("ambient"), AMBIENT_TYPE);
        assert_eq!(h("speech"), SPEECH_TYPE);
        assert_eq!(h("music"), audio::MUSIC_TYPE);
        assert_eq!(h("sfx"), 0x0493_3234);
    }

    /// A sound's class is its `Type`'s (FUN_0017aa00): music 1, ambient 2, speech 3, the `sfx` Type
    /// and any other, and a sound without one, 0.
    #[test]
    fn a_type_maps_to_the_games_class() {
        let class = |kind: Option<u32>| class_of_type(kind);
        assert_eq!((class(Some(audio::MUSIC_TYPE)), class(Some(AMBIENT_TYPE)), class(Some(SPEECH_TYPE))), (SoundClass::Music, SoundClass::Ambient, SoundClass::Speech));
        assert_eq!((class(Some(h("sfx"))), class(Some(0x1234_5678)), class(None)), (SoundClass::Sfx, SoundClass::Sfx, SoundClass::Sfx));
        let numbers: Vec<Option<u8>> = [SoundClass::Sfx, SoundClass::Music, SoundClass::Ambient, SoundClass::Speech, SoundClass::Menu, SoundClass::Movie].map(SoundClass::game_class).to_vec();
        assert_eq!(numbers, [Some(0), Some(1), Some(2), Some(3), None, None]);
    }

    /// A library of one sound of each `Type`, ids 1 to 4 (music, ambient, speech, sfx), as the loader
    /// reads them: the `<Sound>`'s identity child with its iD and Type.
    fn library() -> Element {
        let el = |name: u32, attrs: Vec<(u32, Value)>, children: Vec<Element>| Element { name, attrs, children, text: None };
        let sound = |id: u32, kind: u32| el(h("Sound"), vec![(0x1D70_DB35, Value::Hash(0x1000 + id))], vec![
            el(0x1B85_35F0, vec![(h("iD"), Value::Hash(id)), (h("Type"), Value::Hash(kind))], vec![])]);
        el(h("sound-library"), vec![], vec![sound(1, audio::MUSIC_TYPE), sound(2, h("ambient")), sound(3, h("speech")), sound(4, h("sfx"))])
    }

    /// `voice_class` reads the class off the entry of the loaded banks, by id: the same sound is the
    /// same class wherever a site plays it from, and an id no bank defines is a sound effect.
    #[test]
    fn a_voice_takes_its_entrys_class() {
        let mut sounds = SoundBank::default();
        sounds.add("test", &library(), Arc::new(vec![]));
        let classes: Vec<SoundClass> = (1..=5).map(|id| voice_class(&sounds, id)).collect();
        assert_eq!(classes, [SoundClass::Music, SoundClass::Ambient, SoundClass::Speech, SoundClass::Sfx, SoundClass::Sfx]);
    }

    /// A voice's volume is its own times its class's slider times Master: sfx and ambient under Sound
    /// Effects, speech under Speech, music under Music, the menus' voices and the movies' under Master
    /// alone (their class sliders don't reach them).
    #[test]
    fn a_voice_plays_at_own_times_its_slider_times_master() {
        let mix = Mix { master: 0.5, sound_effects: 0.8, music: 0.6, speech: 0.4 };
        let near = |a: f32, b: f32| (a - b).abs() < 1e-6;
        assert!(near(mix.gain(SoundClass::Sfx, 0.5), 0.5 * 0.8 * 0.5));
        assert!(near(mix.gain(SoundClass::Ambient, 1.0), 0.8 * 0.5));
        assert!(near(mix.gain(SoundClass::Music, 0.5), 0.5 * 0.6 * 0.5));
        assert!(near(mix.gain(SoundClass::Speech, 0.75), 0.75 * 0.4 * 0.5));
        assert!(near(mix.gain(SoundClass::Menu, 0.85), 0.85 * 0.5));
        assert!(near(mix.gain(SoundClass::Movie, 1.0), 0.5));
        // Master 0 silences every class; a slider at 0 only its own
        let mute = Mix { master: 0.0, ..Mix::FULL };
        assert!(SoundClass::ALL.iter().all(|&c| mute.gain(c, 1.0) == 0.0));
        let no_music = Mix { music: 0.0, ..Mix::FULL };
        assert_eq!(no_music.gain(SoundClass::Music, 0.5), 0.0);
        assert_eq!(no_music.gain(SoundClass::Ambient, 0.5), 0.5);
        assert_eq!(no_music.gain(SoundClass::Menu, 0.5), 0.5);
    }

    /// At the defaults every voice plays at its own volume, so nothing changes until a slider is
    /// moved; and the own volume is never made louder or negative.
    #[test]
    fn the_defaults_leave_a_voice_at_its_own_volume() {
        for class in SoundClass::ALL {
            for own in [0.0, 0.25, 0.8, 1.0] {
                assert_eq!(Mix::FULL.gain(class, own), own);
            }
        }
        assert_eq!(Mix::FULL.gain(SoundClass::Sfx, -0.5), 0.0);
        let settings = Settings::default();
        assert_eq!(Mix::from_settings(&settings), Mix::FULL);
    }

    /// The log's words: the class (the game's number for its four), the slider it is under, Master and
    /// the gain.
    #[test]
    fn the_log_says_how_the_gain_was_made() {
        let mix = Mix { master: 0.5, sound_effects: 0.5, music: 1.0, speech: 1.0 };
        assert_eq!(describe(mix, SoundClass::Ambient, 0.8), "class ambient (2): own 0.80 x sound_effects 0.50 x master 0.50 = gain 0.20");
        assert_eq!(describe(mix, SoundClass::Menu, 0.75), "class menu: own 0.75 x master 0.50 = gain 0.38");
        assert_eq!(describe(Mix::FULL, SoundClass::Music, 0.5), "class music (1): own 0.50 x music 1.00 x master 1.00 = gain 0.50");
    }

    /// A sink is set again only when its volume differs from the wanted one.
    #[test]
    fn a_sink_is_set_only_when_it_differs() {
        assert!(!due(0.5, 0.5));
        assert!(!due(0.5, 0.500_05));
        assert!(due(0.5, 0.4));
        assert!(due(0.0, 0.01));
    }

    /// The observer puts the class's share of the own volume into the voice's playback settings as it
    /// is added, which is what its sink is made with, whatever the site had in that field; a voice
    /// added later takes the sliders as they are then.
    #[test]
    fn a_new_voice_starts_at_its_gain() {
        let mut app = App::new();
        app.insert_resource(Settings { master: 0.5, sound_effects: 0.5, music: 0.8, ..Settings::default() }).add_observer(start);
        let world = app.world_mut();
        let volume = |world: &World, e: Entity| world.get::<PlaybackSettings>(e).unwrap().volume.to_linear();
        let sfx = world.spawn((AudioPlayer::<AudioSource>::new(Handle::default()), PlaybackSettings::DESPAWN, Voice::new(SoundClass::Sfx, 0.8))).id();
        let music = world.spawn((AudioPlayer::<AudioSource>::new(Handle::default()), PlaybackSettings::LOOP, Voice::new(SoundClass::Music, 0.5))).id();
        let menu = world.spawn((AudioPlayer::<AudioSource>::new(Handle::default()), PlaybackSettings { volume: AudioVolume::Linear(9.0), ..PlaybackSettings::DESPAWN },
                                Voice::new(SoundClass::Menu, 0.75))).id();
        assert!((volume(world, sfx) - 0.8 * 0.5 * 0.5).abs() < 1e-6);
        assert!((volume(world, music) - 0.5 * 0.8 * 0.5).abs() < 1e-6);
        assert!((volume(world, menu) - 0.75 * 0.5).abs() < 1e-6);
        world.resource_mut::<Settings>().music = 0.0;
        let silent = world.spawn((AudioPlayer::<AudioSource>::new(Handle::default()), PlaybackSettings::LOOP, Voice::new(SoundClass::Music, 0.5))).id();
        assert_eq!(volume(world, silent), 0.0);
    }

    /// The probe's sample is a valid second of silence at its rate.
    #[test]
    fn the_probe_is_a_second_of_silence() {
        let wav = audio::wav_bytes(PROBE_RATE, &vec![0i16; PROBE_RATE as usize]);
        assert_eq!(wav.len(), 44 + 2 * PROBE_RATE as usize);
        assert!(wav[44..].iter().all(|&b| b == 0));
    }
}
