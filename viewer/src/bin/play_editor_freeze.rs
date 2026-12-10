//! The map editor's freeze (#192, part of the map creation epic #190): the world stands still while
//! the editor works on, so a scene can be set up (a battle: two sides placed facing each other, a
//! grenade or a missile in the air) and started when it's ready. **Demo-own**: the game has no map
//! editor, so nothing here is from the game's data; the key, the button, the hook and what stands
//! are the product owner's request (the ticket).
//!
//!  - **The switch** (F7, the toolbar's "Freeze (F7)" button, `BF_EDITOR_FREEZE`): off by default, in
//!    a test session only (`--edit`, `--test`, the front end's EDITOR), in edit mode and in play. F7 is
//!    the next key after the editor's F5 (the modes) and F6 (the squad's invincibility,
//!    play_invincible.rs); every letter is another control's.
//!  - **What stands**: the game's clock, held as a menu holds it (play.rs `PAUSED`, the editor's own
//!    bit `PAUSE_EDITOR`), so `frame_dt` is 0 and the world's update runs at dt 0: the characters
//!    (their steps and clips), the shots, the missiles and the grenades in the air and their fuses,
//!    the effects (their clock is `frame_dt`'s, play.rs `AleClock`), the liquids' clock and their
//!    damage, the doors, the pickups' respawn, the squad's respawn and the test map's rack. No
//!    character's AI runs (play.rs `update_player`: no sight, no goal, no aim; a body is only posed
//!    where it stands, so one placed or moved meanwhile shows in its pose), `read_input` takes no
//!    input (in play the controlled character stands too; Escape still frees a captured mouse), and
//!    the HUD stands as under a menu. The item section stands as under a modal menu
//!    (play_itembox.rs `item_controls`: a grenade charging keeps its charge, thrown at the release
//!    after the freeze), and an instant ray's frames before it lands count only running frames
//!    (play.rs `projectiles`). The level's triggers stand as under a modal menu (play_triggers.rs
//!    `stands`: the first frozen frame, and one that brings input only they read, run at dt 0, so
//!    nothing queued is lost and no timer moves; they don't run in edit mode at all, #230). The
//!    world's sounds pause where they are (every voice but the music: not the level's music and
//!    ambience beds, `LevelMusic`, nor a voice of the music, menu or movie class), a world sound
//!    that starts meanwhile is held too, and they go on from there with the world (`apply`,
//!    `hold_new`, as the pause menu's `hold` and `quiet`); a hummer's horn takes the freeze as it
//!    takes the pause menu (play_vehicle_horn.rs `HOLDS_SINKS`).
//!  - **What doesn't resume exactly**: a moving effect's particles in the first frame after the
//!    freeze. ale_fx.rs `emit` spreads a frame's particles from the effect's last place, read a frame
//!    late; the first frozen frame takes the last move with none made (dt 0), so the first frame after
//!    makes them at one point (a grenade's trail: a few levels in a 20 x 30 px patch for 2 s). The rest
//!    goes on as if the world never stood (docs/editor.md, "The freeze").
//!  - **What runs**: the editor, on `editor_dt` (play.rs): its camera and the flights between the
//!    modes, the free camera, its screen and tools (placing, the selection's moves and drags, the
//!    ground tool's strokes), the status line's messages and the test hooks' clock. The controlled
//!    character's sim time (the stand-in's in edit mode), which the hooks ran on, stands with the
//!    world, so the test tools' hooks run on it plus the time the freeze held it (`hooks_clock`): a
//!    hook's time is still the seconds since the map began, frozen or not. That clock is the test
//!    tools' script's (play_testtools.rs `run_script`: every BF_EDITOR_* hook, BF_TEST_NPC, KEYS,
//!    PLAY, EDIT and the rest of its table), BF_TEST_FLY's, the selection's `MAKE_WAIT` and a map
//!    file's load (#188). The hooks the game's own modules read (BF_TEST_GOTO, FIRE, JUMP, THROW,
//!    DRIVE, HORN, VEHICLE_ENTER, FIRST_PERSON ...) stay on the sim time and wait out the freeze, as
//!    the world's logs and BF_TOOLS_LOG's own lines (the selection's, the placements', the ground's)
//!    print it.
//!  - **What's placed meanwhile** stands too: an NPC put down stands in its pose with its team and
//!    its behaviour (fight or dummy) set, and starts with the rest; an object put in the air hangs
//!    there until the world goes on.
//!  - **Play** (F5 while frozen): the freeze stays until F7 (the ticket's choice, "keep the freeze
//!    until the user starts it"): the squad is put down and the camera flies down behind it as
//!    always, and the world, the squad with it, waits there for F7, so a battle set up in edit mode
//!    starts when the user says so and is watched from the follow camera. F5 back to edit mode keeps
//!    it too. F7 works in both modes.
//!  - **How it shows**: a badge at the top middle of the window ("FROZEN   F7: unfreeze", under the
//!    toolbar in edit mode; `badge`), the toolbar's Freeze button lit (play_editor_screen.rs), and a
//!    message on the status line at each switch.
//!  - **How long it lasts**: a map's. Every map starts unfrozen (`start_map`, from play_editor.rs's,
//!    for a level switch too), and the front end opening ends it (`end_session`). The pause menu
//!    never opens in a test session, so the two never hold the voices together.
//!  - **Saving and loading** (#188, play_editor_maps.rs): a map file keeps the map as made, each
//!    placed thing where it was put; not the world as the freeze holds it, and not the freeze. A loaded
//!    map starts unfrozen, as every map does (its level is switched to), and a load's waits are on the
//!    hooks' clock, so a freeze during a load neither cuts them short nor stalls them.
//!
//! Test hook: BF_EDITOR_FREEZE=<s>[,on|off][;...] (on the hooks' clock): at `s` the switch is set, or
//! flipped with no second word; `0,on` freezes from the start (in play, the level's start fade with it:
//! black under the badge until the switch). BF_TEST_KEYS=<s>,f7 presses the key.
//! BF_TOOLS_LOG=1 prints each switch, with the voices it paused or resumed. The switch takes effect at
//! the next frame's start (`FreezeStart`), so each frame is frozen or not from its start to its end.

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::window::PrimaryWindow;
use super::*;
use super::fonts::Across;
use super::sound_classes::{SoundClass, Voice};
use super::testtools::{Hook, Script, Tools};
use std::sync::atomic::{AtomicU32, Ordering};

/// The switch's key: F7, after the editor's F5 and F6 (see the module notes).
pub const KEY: KeyCode = KeyCode::F7;

/// How long (s) the freeze has held the world on this map, as f32 bits (`held`): what the hooks'
/// clock adds to the stood sim time (`hooks_clock`). A static, as play.rs `PAUSED` is, so the hooks'
/// readers take no extra parameter.
static HELD: AtomicU32 = AtomicU32::new(0);

/// Whether the world is frozen (play.rs `PAUSE_EDITOR` is held).
pub fn on() -> bool {
    PAUSED.load(Ordering::Relaxed) & PAUSE_EDITOR != 0
}

/// How long (s) the freeze has held the world on this map: the frozen frames' `editor_dt`.
pub fn held() -> f32 {
    f32::from_bits(HELD.load(Ordering::Relaxed))
}

/// The test hooks' clock (s): the controlled character's sim time (the stand-in's in edit mode),
/// which stands with the world, plus the time the freeze held it (`held`); the sim time itself on a
/// map that was never frozen. Each frame adds one `editor_dt` to it, frozen or not.
pub fn hooks_clock(p: &Player) -> f32 {
    p.sim_time + held()
}

/// The switch's state beside the clock's bit: the change asked for, and the sound voices the freeze
/// holds.
#[derive(Resource, Default)]
pub(super) struct Freeze {
    /// the switch to set at the next frame's start (`apply`): Some(on), or None for no change
    pending: Option<bool>,
    /// the voices the freeze paused, or started paused (`hold_new`), to resume as the world goes on
    voices: Vec<Entity>,
}

/// The badge's root node, and the band it shows (window px), to tell when the window or the mode
/// moved it.
#[derive(Component)]
struct Badge(Rect);

/// The badge's words: what stands, and the key that starts it again.
const BADGE_TEXT: &str = "FROZEN   F7: unfreeze";
/// The room each side of the badge's words (px; the demo's).
const BADGE_PAD: f32 = 14.0;
/// The badge's band height (px): a toolbar entry's (play_editor_screen.rs `TOOLBAR_H`), its words a
/// BODY12 row in the middle of it.
const BADGE_H: f32 = super::editor_screen::TOOLBAR_H;
/// How far (px) the badge stands from the window's top in play, and under the toolbar's line in edit
/// mode (the demo's).
const BADGE_GAP: f32 = 8.0;
/// The badge's stacking order: over the editor's screen (play_editor_screen.rs `SCREEN_Z`, 32) and
/// the HUD, under the mission's console (200) and the LOADING cover (1000). The demo's.
const BADGE_Z: i32 = super::editor_screen::SCREEN_Z + 1;

/// The switch's reading, after `Update` and before `PostUpdate` (as play_invincible.rs's
/// `InvincibleUpdate` is): the world's voices new this frame held (`hold_new`, before bevy_audio makes
/// their sinks in `PostUpdate`), F7, the toolbar's button and the hook (`Script::now` and
/// `just_pressed` hold for the whole frame), the time held, and the badge. A schedule of its own: a system added to
/// `Update` re-sorts that schedule's whole graph in bevy 0.16 and moves the others' order
/// (docs/testtools/captures.md).
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct FreezeUpdate;

/// The switch's change, at the next frame's start (after `First`, before `PreUpdate`, where nothing
/// has read the clock yet), so every frame is frozen or not from its start to its end, as the pause
/// menu takes the game's pause (play_pause_menu.rs `hold`).
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct FreezeStart;

/// The plugin: the switch in its two schedules, with the hold on the world's new voices.
pub fn plugin(app: &mut App) {
    app.init_resource::<Freeze>();
    app.init_schedule(FreezeStart);
    app.init_schedule(FreezeUpdate);
    {
        let mut order = app.world_mut().resource_mut::<MainScheduleOrder>();
        order.insert_after(First, FreezeStart);
        order.insert_before(PostUpdate, FreezeUpdate);
    }
    app.add_systems(FreezeStart, apply.run_if(super::testtools::active));
    app.add_systems(FreezeUpdate, (hold_new, switch, badge).chain().run_if(super::testtools::active));
}

/// A map starts (play_editor.rs `start_map`, every map of a test session, a level switch's too): the
/// world runs, no time held, no change waiting, no voices kept (the last map's went with its
/// entities). Not a system of its own: one in `OnEnter(Playing)` would re-sort that schedule.
pub(super) fn start_map(freeze: &mut Freeze) {
    set_paused(PAUSE_EDITOR, false);
    HELD.store(0f32.to_bits(), Ordering::Relaxed);
    *freeze = Freeze::default();
}

/// The front end opens: the editor session ends, and the freeze with it (the game's clock let go, so
/// a map after it runs). Called by play_editor.rs `leave_for_menu`, as play_invincible.rs's is.
pub(super) fn end_session() {
    if on() && std::env::var("BF_TOOLS_LOG").is_ok() {
        println!("map editor: the world runs again (the editor session ended)");
    }
    set_paused(PAUSE_EDITOR, false);
    HELD.store(0f32.to_bits(), Ordering::Relaxed);
}

/// Whether a voice is the world's, which the freeze holds: any but the music's and the menus' (a
/// `LevelMusic` bed, a voice of the music, menu or movie class). One with no class is the world's.
fn worlds(voice: Option<&Voice>, music: bool) -> bool {
    !music && !voice.is_some_and(|v| matches!(v.class, SoundClass::Music | SoundClass::Menu | SoundClass::Movie))
}

/// The switch's reading at the frame's end (`FreezeUpdate`): the time held, if this frame was frozen
/// (one `editor_dt`, what the sim time would have run); then F7, the toolbar's button (its hook,
/// `Hook::Freeze(None)`) or the hook's own, to take effect at the next frame's start (`apply`).
fn switch(time: Res<Time>, keys: Res<ButtonInput<KeyCode>>, script: Res<Script>, mut freeze: ResMut<Freeze>) {
    if on() {
        HELD.store((held() + editor_dt(&time)).to_bits(), Ordering::Relaxed);
    }
    let mut want = None;
    if keys.just_pressed(KEY) {
        want = Some(!on());
    }
    for hook in &script.now {
        if let Hook::Freeze(set) = hook {
            want = Some(set.unwrap_or(!on()));
        }
    }
    if let Some(to) = want {
        freeze.pending = Some(to);
    }
}

/// The switch taken at the frame's start (`FreezeStart`): the game's clock held or let go
/// (`PAUSE_EDITOR`), and the world's voices with it, paused where they are or resumed (those the
/// freeze paused, and only those: a voice paused by its own sound-trigger stays so). A world voice
/// queued but with no sink yet (its sound not loaded when the freeze came) is set to start paused.
/// It says so on the status line (`UsePanel::message`: the editor's status bar in edit mode, the HUD's
/// line in play) and with BF_TOOLS_LOG.
#[allow(clippy::type_complexity)]
fn apply(mut freeze: ResMut<Freeze>, mut status: ResMut<UsePanel>, player: Res<Player>,
         sinks: Query<(Entity, &AudioSink, Option<&Voice>, Has<LevelMusic>)>, spatial: Query<(Entity, &SpatialAudioSink, Option<&Voice>, Has<LevelMusic>)>,
         mut queued: Query<(Entity, &mut PlaybackSettings, Option<&Voice>, Has<LevelMusic>), (With<AudioPlayer>, Without<AudioSink>, Without<SpatialAudioSink>)>) {
    let Some(to) = freeze.pending.take() else { return };
    if to == on() {
        return;
    }
    set_paused(PAUSE_EDITOR, to);
    let mut voices = 0;
    if to {
        for (e, sink, voice, music) in &sinks {
            if worlds(voice, music) && !sink.is_paused() {
                sink.pause();
                freeze.voices.push(e);
                voices += 1;
            }
        }
        for (e, sink, voice, music) in &spatial {
            if worlds(voice, music) && !sink.is_paused() {
                sink.pause();
                freeze.voices.push(e);
                voices += 1;
            }
        }
        for (e, mut s, voice, music) in &mut queued {
            if worlds(voice, music) && !s.paused {
                s.paused = true;
                freeze.voices.push(e);
                voices += 1;
            }
        }
    } else {
        for e in std::mem::take(&mut freeze.voices) {
            if let Ok((_, sink, _, _)) = sinks.get(e) {
                sink.play();
                voices += 1;
            } else if let Ok((_, sink, _, _)) = spatial.get(e) {
                sink.play();
                voices += 1;
            } else if let Ok((_, mut s, _, _)) = queued.get_mut(e) {
                // (held before its sink was up, which isn't yet: it plays as it comes)
                s.paused = false;
                voices += 1;
            }
        }
    }
    let message = if to { "World frozen   (F7: unfreeze)" } else { "World unfrozen" };
    status.message = Some((message.to_string(), super::testtools::MESSAGE_TIME));
    if std::env::var("BF_TOOLS_LOG").is_ok() {
        println!("t {:.2}: map editor: the world {} ({voices} voices {}; {:.2} s held so far)", hooks_clock(&player),
                 if to { "frozen" } else { "runs again" }, if to { "paused" } else { "resumed" }, held());
    }
}

/// A world voice that starts while the world is frozen (one a frozen frame or the tools made) is
/// held and resumed with the rest (`apply`), as the pause menu's `quiet` holds one under its pause:
/// set to start paused (`PlaybackSettings::paused`) while its sink isn't up (bevy_audio makes it in
/// `PostUpdate`, after this), paused if it is. Run at the frame's end over the voices new since the
/// last (`Added`), not as an observer of the voice's arrival: a level's music and ambience beds are
/// marked `LevelMusic` by a command after the one that makes the voice (play_sound_triggers.rs), so an
/// observer would see a bed as the world's and hold it.
#[allow(clippy::type_complexity)]
fn hold_new(mut freeze: ResMut<Freeze>,
            mut new: Query<(Entity, &mut PlaybackSettings, Option<&AudioSink>, Option<&SpatialAudioSink>, Option<&Voice>, Has<LevelMusic>), Added<AudioPlayer>>) {
    if !on() {
        return;
    }
    for (e, mut settings, sink, spatial, voice, music) in &mut new {
        if !worlds(voice, music) {
            continue;
        }
        // (one `apply` paused as the freeze came is paused already, and kept as it is)
        let playing = if let Some(s) = sink {
            !s.is_paused()
        } else if let Some(s) = spatial {
            !s.is_paused()
        } else {
            !settings.paused
        };
        if playing {
            if let Some(s) = sink {
                s.pause();
            } else if let Some(s) = spatial {
                s.pause();
            } else {
                settings.paused = true;
            }
            freeze.voices.push(e);
            if std::env::var("BF_TOOLS_LOG").is_ok() || std::env::var("BF_SOUND_LOG").is_ok() {
                println!("map editor: a world voice that starts while frozen is held");
            }
        }
    }
}

/// Where the badge's band goes in a window `width` px across: the middle, BADGE_GAP under the
/// toolbar's line in edit mode (play_editor_screen.rs `TOOLBAR_H` + `LINE_H`), BADGE_GAP from the top
/// in play (clear of the HUD's bars and weapon box, which start lower).
fn badge_rect(width: f32, edit: bool) -> Rect {
    let w = fonts::BODY12.measure(BADGE_TEXT) + 2.0 * BADGE_PAD;
    let top = if edit { super::editor_screen::TOOLBAR_H + super::editor_screen::LINE_H + BADGE_GAP } else { BADGE_GAP };
    let left = ((width - w) * 0.5).floor();
    Rect::new(left, top, left + w, top + BADGE_H)
}

/// The badge while the world is frozen (see the module notes): the screen's lit band (the open
/// tool's entry's colour, play_editor_screen.rs `BAND`) with the words in its bright colour over the
/// styles' black shadow, on a 640 x 480 px canvas as the editor's screen draws its words (the font
/// records' units are pixels). Made as the freeze starts, moved when the window or the mode moves
/// it, gone when the world runs (a map's end takes it with the map's other entities).
fn badge(mut commands: Commands, tools: Res<Tools>, windows: Query<&Window, With<PrimaryWindow>>, shown: Query<(Entity, &Badge)>) {
    let want = if on() { windows.single().ok().map(|w| badge_rect(w.width(), tools.edit)) } else { None };
    let have = shown.iter().next();
    if have.map(|(_, b)| b.0) == want {
        return;
    }
    if let Some((e, _)) = have {
        commands.entity(e).try_despawn();
    }
    let Some(r) = want else { return };
    use super::editor_screen::{rgba, BAND, BRIGHT};
    let root = commands.spawn((Badge(r), Name::new("editor freeze badge"), GlobalZIndex(BADGE_Z),
                               Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() })).id();
    commands.spawn((ChildOf(root), BackgroundColor(rgba(BAND)),
                    Node { position_type: PositionType::Absolute, left: Val::Px(r.min.x), top: Val::Px(r.min.y), width: Val::Px(r.width()),
                           height: Val::Px(r.height()), ..default() }));
    let canvas = commands.spawn((ChildOf(root), Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0),
                                                       width: Val::Px(640.0), height: Val::Px(480.0), ..default() })).id();
    let y = r.min.y + (BADGE_H - fonts::BODY12.height()) * 0.5;
    commands.spawn((fonts::record_text(BADGE_TEXT, (r.min.x + r.max.x) * 0.5, y.floor(), &fonts::BODY12, vec![rgba(BRIGHT)], Some(Color::BLACK),
                                       Across::Centre), ChildOf(canvas)));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The music and the menus play through the freeze; everything else is the world's.
    #[test]
    fn the_world_voices_are_all_but_the_music_and_the_menus() {
        assert!(worlds(None, false), "a voice with no class is the world's");
        assert!(!worlds(None, true), "a level's bed isn't");
        for class in SoundClass::ALL {
            let music = matches!(class, SoundClass::Music | SoundClass::Menu | SoundClass::Movie);
            assert_eq!(worlds(Some(&Voice::new(class, 1.0)), false), !music, "{class:?}");
            assert!(!worlds(Some(&Voice::new(class, 1.0)), true), "{class:?} as a level's bed");
        }
    }

    /// The badge is in the window's middle, under the toolbar's line in edit mode and near the top in
    /// play, its words inside it.
    #[test]
    fn the_badge_sits_in_the_middle_under_the_toolbar() {
        let edit = badge_rect(1280.0, true);
        let play = badge_rect(1280.0, false);
        assert!(((edit.min.x + edit.max.x) * 0.5 - 640.0).abs() <= 1.0, "{edit:?}");
        assert!(edit.min.y >= super::super::editor_screen::TOOLBAR_H + super::super::editor_screen::LINE_H, "{edit:?}");
        assert!(play.min.y < edit.min.y && play.min.y > 0.0, "{play:?}");
        assert!(fonts::BODY12.measure(BADGE_TEXT) < edit.width(), "the words fit");
        assert_eq!(edit.width(), play.width());
    }
}
