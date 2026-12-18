//! The OPTIONS screen over the paused game (#514, Settings 9 of the settings epic #8;
//! viewer/docs/play/pause-menu.md "SETTINGS", viewer/docs/settings.md): the pause menu's SETTINGS row
//! (Reloaded's own, play_pause_menu.rs) opens the front end's settings screen in the pause menu's
//! place, over the frozen game, and its Back brings the pause menu back with SETTINGS selected. The
//! game's pause menu has no such row: its one setting is AIMING, which stayed beside SETTINGS (the
//! product owner's decision 10 of 2026-12-06) until #760 took it off (their decision of 2026-12-13):
//! aiming is this screen's GAMEPLAY row now; todo/settings-epic/leads.md §8.3 has the plan this
//! follows.
//!
//! **One screen, two hosts.** The screen is play_settings_menu.rs's, the same code as the front end's
//! OPTIONS: its tabs and rows (`options::build`), its keys, repeat, mouse, X and the Video tab's "Keep
//! these settings?" (`options::input`), its colours and clocks (`options::Frame`), and its typed title,
//! fading tabs and echo (play_campaign_menus.rs `Animations`). This host puts it on the game:
//!  * its root over the window (play_endmenu.rs `root`: the 640 x 480 screen 4:3 at the window's
//!    height, as the pause menu's own panel), at the pause menu's place in the order (`MENU_Z`), the
//!    pause menu hidden meanwhile as under one of its boxes (FUN_000fe630 shows one menu a
//!    controller); the cursor read for that place (`options::Fit::Game`);
//!  * the keys and the pad as the front end reads them (play_menu.rs `read_keys`), with the pad's START
//!    as A and its BACK as B, as the pause menu has them, and BF_TEST_PAUSE's pad presses
//!    (`PauseMenu::hook_pads`);
//!  * its clock: the pause menu's (`PauseMenu::clock`, the real time and under BF_CAPTURE the capture's
//!    steps), which runs while the game's is held, so the title types, the pulses run and a held
//!    direction repeats over the frozen game.
//!
//! **The HUD goes under it** (the product owner's decision of 2026-12-13, at #514's test: through the
//! screen's 70% panel the bars, the weapon box, the radar, the item box and e34's title card showed): while
//! the screen is up nothing of the HUD is drawn, the title card, Flint's targeting marker, a turret's or a
//! hummer's HUD and the scope's frame and Flint's overlay included, and its Back gives each part back as it
//! was, so the pause menu shows over the HUD as before (`hide_hud`, `hud::HudHidden::settings`). The status
//! line (play_mission.rs `spawn_console`) isn't the HUD's and stays.
//!
//! **The game stays paused** the whole time: the pause menu is still open behind it, so its pause bit
//! holds the game's clock (play.rs `frame_dt`) and its sound pause the world's voices, those that
//! start meanwhile too (play_pause_menu.rs `hold`, `quiet`); the screen's own sounds are menu voices
//! (play_menu.rs `play`: `MenuVoice`), which play.
//!
//! **Changes act at once where they can** (the product owner's modern rule, decision 2: each change is
//! applied and saved at once, play_settings.rs): a volume moves every voice's sink, the paused world's
//! too, so they resume at the new level and the menu's own sounds have it at once
//! (play_sound_classes.rs `revolume`); AIMING, Look and Mouse Sensitivity are read with the next look
//! after the menu closes (play.rs `read_input`); the window rows ask "Keep these settings?" with their
//! 15 s countdown, which runs on the real clock under the pause (play_video.rs `countdown`); VSync,
//! Frame Cap and Brightness come at once (play_video.rs `present`, `limit`, play_brightness.rs);
//! First-Person View is taken at once (play_first_person.rs `toggle`) and the view switches in the
//! first frame of play after the close (the camera stands with the game's clock); HUD's description
//! says that it comes with the next level. Help Line is the test map's controls panel, and the pause
//! menu doesn't open in a test session, so a change made here shows in a later `--test` session
//! (play_testmap.rs `spawn_test_map` takes the setting as that map starts).
//!
//! **No system in the game's schedules** (#514's review; docs/testtools/captures.md, the precedents of
//! #145, #475, #187 and #618: a system added to `Update` or `PreUpdate`, or a set put on one there,
//! re-sorts that schedule's whole graph, and this screen's first build moved 83 of `Update`'s 319 systems
//! and 14 of `PreUpdate`'s 63): its input is a call from the pause menu's `input`, which reads the frame
//! after it (`PauseSettings::input`), its drawing runs in a schedule of its own before `PostUpdate`
//! (`PauseSettingsUpdate`), and the map's end is a call from the pause menu's `end` (`PauseSettings::reset`).
//!
//! Test hooks: play_pause_menu.rs's BF_TEST_PAUSE drives it (`row:settings` then `a` opens it; on it
//! `up`, `down`, `left`, `right` with holds (`right@6:1.5`), `a`, `b`, `x`, `tab_prev`, `tab_next`,
//! `start`, `back`, `esc`), and with BF_PAUSE_LOG each press it takes is printed with the page it left
//! the screen on; BF_SETTINGS_LOG (play_settings.rs) prints each change it makes, BF_VIDEO_LOG
//! (play_video.rs) what the Video tab tries.

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::super::hud::{HudHidden, HudRoot};
use super::super::mission::endmenu;
use super::super::pause_menu::{PauseMenu, MENU_Z};
use super::super::vehicle_hud::VehicleHudRoot;
use super::super::video::Video;
use super::super::{AppState, Hud, Settings};
use super::campaign::{Animations, CampaignMenus};
use super::options::{self, Clocks, Fit, Frame, OptionsParams, Page};
use super::{read_keys, Assets2, Sfx};

/// The settings screen over the game: whether the pause menu has it up, what it shows, and its clock.
#[derive(Resource, Default)]
pub(crate) struct PauseSettings {
    /// the screen, while it is up
    up: Option<Up>,
    /// Back left it this frame: the pause menu takes this to show itself again (`take_left`)
    left: bool,
    /// the pause menu's clock in the last frame, for the frame's time
    last: f32,
    /// the HUD's roots the screen has hidden, each with its visibility as the screen found it, given
    /// back when the screen goes (`hide_hud`)
    hud: Vec<(Entity, Visibility)>,
}

/// The HUD's roots the screen hides and gives back itself (`hide_hud`): every `HudRoot` (the bars, the
/// weapon box, the radar and the messages; the cash display; the hint lines; the item box; the
/// special-use ring; the Squad Command menu) and the test map's controls text (play.rs `Hud`). Nothing
/// else writes their visibility with the screen up but a turret's view, which hides them every frame of
/// its session, paused too (play_turret_control.rs `show_hud`, in `TurretUpdate`), so the screen finds
/// them hidden and gives them back hidden, as the view keeps them; the map editor's edit view, which
/// hides and shows them (play_editor.rs `edit_view`), runs in a test session only, where the pause menu
/// doesn't open. Not a hummer's HUD (play_vehicle_hud.rs `VehicleHudRoot`), a `HudRoot` too: its
/// `update` writes the root's visibility every frame, in `VehicleUpdate`, before this schedule, and
/// hides it itself (`HudHidden::off_screen`); kept here as well, it was kept hidden in the screen's first
/// frame and given back hidden in Back's, the bar and "to get out." gone for that frame (#514's re-review). What
/// writes its own visibility every frame reads `HudHidden::settings` instead: the title card
/// (play_title.rs `step`), Flint's targeting marker (play_targeting.rs `update_marker`), a turret's HUD
/// (play_turret_hud.rs `update`), a hummer's (play_vehicle_hud.rs `update`), and the scope's frame and
/// Flint's overlay (play_scope_view.rs `settle`).
type HudRoots = (Or<(With<HudRoot>, With<Hud>)>, Without<VehicleHudRoot>);

/// The screen while it is up.
struct Up {
    /// the open tab, the selected row and the first row shown (`options::open` gives it as the screen is
    /// first drawn, `draw`)
    page: Option<Page>,
    /// its root over the game and the 640 x 480 screen in it
    nodes: Option<(Entity, Entity)>,
    /// the page it was last drawn with: another one draws it again, as the front end's `build`
    drawn: Option<Page>,
    /// when it opened (the pause menu's clock): its title types from then
    opened: f32,
    /// the clock now and the frame's time (`input` takes them first in the frame, for the frame's systems)
    now: f32,
    dt: f32,
}

impl PauseSettings {
    /// A on SETTINGS (play_pause_menu.rs `open_settings`): the screen opens at `now` (the pause menu's
    /// clock), drawn in this frame's `draw` on its first tab, and the HUD goes under it from this frame
    /// (`HudHidden::settings`, set here in `PreUpdate` so the whole frame has it; `hide_hud`).
    pub(crate) fn open(&mut self, now: f32, hidden: &mut HudHidden) {
        self.up = Some(Up { page: None, nodes: None, drawn: None, opened: now, now, dt: 0.0 });
        self.left = false;
        hidden.settings = true;
    }

    /// Whether the screen is up (the pause menu takes no press then).
    pub(crate) fn is_open(&self) -> bool {
        self.up.is_some()
    }

    /// Whether Back left the screen since this was last asked (once).
    pub(crate) fn take_left(&mut self) -> bool {
        std::mem::take(&mut self.left)
    }

    /// The screen goes (Back, or the data to draw it with missing): its nodes despawned, the pause menu
    /// told (`take_left`), and the HUD back from this frame (`hide_hud` gives the roots theirs).
    fn close(&mut self, commands: &mut Commands, hidden: &mut HudHidden) {
        if let Some((root, _)) = self.up.take().and_then(|u| u.nodes) {
            commands.entity(root).despawn();
        }
        self.left = true;
        hidden.settings = false;
    }

    /// The screen closed with the pause menu under it (#800: a squad deathmatch's round banner closes
    /// every open menu, play_pause_menu.rs `input`): its nodes despawned and the HUD back as at Back
    /// (`close`), but the menu isn't told to show itself again (it closes too). Its changes are
    /// already applied and saved (the module notes).
    pub(crate) fn shut(&mut self, commands: &mut Commands, hidden: &mut HudHidden) {
        self.close(commands, hidden);
        self.left = false;
    }

    /// A map ends (play_pause_menu.rs `end`; its entities go with it, the screen's root and the HUD's too:
    /// play.rs `end_play`): nothing up, nothing of the HUD hidden for it.
    pub(crate) fn reset(&mut self, hidden: &mut HudHidden) {
        *self = PauseSettings::default();
        hidden.settings = false;
    }

    /// The screen's input this frame, every frame of play (a press or not, so a held direction repeats and a
    /// drag goes on), called by the pause menu's `input` before it reads the frame (play_pause_menu.rs): the
    /// front end's keys (`read_keys`), the pad's START as A and BACK as B and the hook's pad presses, given to
    /// `options::input` with the pause menu's clock; its Back closes it (`close`). The presses are left for the
    /// pause menu, after this, to take off the game.
    pub(crate) fn input(&mut self, p: &mut ScreenInput, pause: &PauseMenu, keys: &ButtonInput<KeyCode>, pads: &Query<&Gamepad>,
                        hidden: &mut HudHidden) {
        let now = pause.clock();
        let dt = (now - self.last).max(0.0);
        self.last = now;
        let moved = p.cursor.read().count() > 0;
        let Some(up) = self.up.as_mut() else {
            // (a turn of the wheel made before it opens doesn't scroll it)
            p.opts.skip_wheel();
            return;
        };
        (up.now, up.dt) = (now, dt);
        let (Some(mut page), Some(sfx)) = (up.page, p.sfx.as_deref()) else { return };
        let (mut asked, held) = read_keys(keys, pads, false, false);
        let (start, back) = pause.hook_pads();
        asked.select |= asked.start || start;
        asked.back |= back || pads.iter().any(|g| g.just_pressed(GamepadButton::Select));
        // (the settings sheet's input leaves by Back alone: Accept is PROFILE OPTIONS', a page this screen never opens)
        let left = options::input(&mut p.commands, &mut page, &asked, &held, sfx, &mut p.opts, Fit::Game, moved, dt, now) == options::Leave::Back;
        up.page = Some(page);
        if pause.logging() && (asked != Default::default() || left) {
            let pressed: Vec<&str> = [(asked.up, "up"), (asked.down, "down"), (asked.left, "left"), (asked.right, "right"), (asked.select, "A"), (asked.back, "B"),
                                      (asked.x, "X"), (asked.tab_prev, "tab back"), (asked.tab_next, "tab on")].into_iter().filter(|p| p.0).map(|p| p.1).collect();
            println!("t {now:.2}: settings screen: {} -> {}", pressed.join(", "), if left { "Back: the pause menu again".to_string() } else { page.describe() });
        }
        if left {
            self.close(&mut p.commands, hidden);
        }
    }
}

/// What the screen's input reads besides what the pause menu's `input` has itself (its keys, pads, menu and
/// this screen's resource): the pause menu's system takes it in a `ParamSet` beside its own, with which it
/// shares the settings, the mouse buttons and the window (play_pause_menu.rs `input`). Its commands are its
/// own, applied before the pause menu's as when the input was a system of its own before it.
#[derive(SystemParam)]
pub(crate) struct ScreenInput<'w, 's> {
    /// the screen's sounds and its Back's despawn
    commands: Commands<'w, 's>,
    /// the menu sounds (the front end's, `Sfx`): without them there is no screen to work (`draw`)
    sfx: Option<Res<'w, Sfx>>,
    /// the cursor's moves this frame (the mouse over the rows)
    cursor: EventReader<'w, 's, CursorMoved>,
    /// the screen's own: the settings, the Video tab's state, the clocks, the mouse, the wheel
    opts: OptionsParams<'w, 's>,
}

/// The screen's schedule: its drawing and animations, run each frame after the game's update schedules and
/// before `PostUpdate` (as the invincibility switch's is, play_invincible.rs `InvincibleUpdate`), so the
/// frame's layout and visibility take what it drew and hid. A schedule of its own, not `Update`: a system
/// added there re-sorts that whole schedule (the module notes).
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct PauseSettingsUpdate;

/// The plugin: the screen's resource, and its drawing and animations in its own schedule, in play only. Its
/// input and its reset at a map's end are calls from the pause menu's systems (the module notes).
pub fn plugin(app: &mut App) {
    app.init_resource::<PauseSettings>();
    app.init_schedule(PauseSettingsUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_before(PostUpdate, PauseSettingsUpdate);
    app.add_systems(PauseSettingsUpdate, (draw, titles, colours).chain().run_if(in_state(AppState::Playing)));
}

/// The screen drawn (`options::build`) as it opens and again when its page, the settings or the Video tab's
/// state change (the staged choices, the box's seconds: play_video.rs marks `Video` changed once a second), as
/// the front end's `build` does, in its root over the game, with the HUD hidden under it (`hide_hud`).
/// Without the game's menus' data (their pictures and words, and their sounds, without which `input` reads
/// no key: #514's review) there is no screen to work: it closes at once, the pause menu comes back.
#[allow(clippy::too_many_arguments)]
fn draw(mut commands: Commands, mut screen: ResMut<PauseSettings>, assets: Option<Res<Assets2>>, cm: Option<Res<CampaignMenus>>, sfx: Option<Res<Sfx>>,
        settings: Res<Settings>, video: Res<Video>, mut clocks: ResMut<Clocks>, mut hidden: ResMut<HudHidden>,
        mut roots: Query<(Entity, &mut Visibility), HudRoots>) {
    let data = match (assets, cm, sfx) {
        (Some(assets), Some(cm), Some(_)) => Some((assets, cm)),
        _ => None,
    };
    if screen.is_open() && data.is_none() {
        eprintln!("pause menu: no game-options menus or menu sounds for the settings screen: back to the menu");
        screen.close(&mut commands, &mut hidden);
    }
    hide_hud(&mut screen, &mut roots);
    let (Some(up), Some((assets, cm))) = (screen.up.as_mut(), data) else { return };
    let page = *up.page.get_or_insert_with(|| options::open(&mut clocks, up.opened, None));
    let (_, inner) = *up.nodes.get_or_insert_with(|| endmenu::root(&mut commands, "settings screen", MENU_Z));
    if up.drawn == Some(page) && !settings.is_changed() && !video.is_changed() {
        return;
    }
    up.drawn = Some(page);
    commands.entity(inner).despawn_related::<Children>();
    options::build(&mut commands, inner, &cm, &assets.strings, &page, &settings, &video, &clocks, Fit::Game);
}

/// The HUD under the screen (Reloaded's own: the game has no such screen; the product owner's decision of
/// 2026-12-13, #514): the frozen game shows through the screen's panel, the HUD doesn't, the title card
/// included; the pause menu itself has the HUD under it as before. In each frame the screen is up every root
/// of `HudRoots` is hidden, one made meanwhile too, each kept with its visibility as this first found it;
/// in the frame the screen goes (its Back, or no data to draw it with) each one still there has its own
/// back, so the HUD is as it was when the pause menu shows again. What writes its own visibility every
/// frame hides itself by `HudHidden::settings`, which `PauseSettings::open` and `close` set (`HudRoots`).
fn hide_hud(screen: &mut PauseSettings, roots: &mut Query<(Entity, &mut Visibility), HudRoots>) {
    if screen.is_open() {
        for (e, mut shown) in roots.iter_mut() {
            if !screen.hud.iter().any(|&(k, _)| k == e) {
                screen.hud.push((e, *shown));
            }
            if *shown != Visibility::Hidden {
                *shown = Visibility::Hidden;
            }
        }
        return;
    }
    for (e, was) in screen.hud.drain(..) {
        if let Ok((_, mut shown)) = roots.get_mut(e) {
            if *shown != was {
                *shown = was;
            }
        }
    }
}

/// The typed title, the tabs fading in and the open tab's echo (play_campaign_menus.rs `Animations`), on the
/// pause menu's clock from when the screen opened (a step forward: the title types, its letters clicking).
fn titles(screen: Res<PauseSettings>, mut animations: Animations) {
    if let Some(up) = screen.up.as_ref().filter(|u| u.page.is_some()) {
        animations.run(up.now, up.opened, false);
    }
}

/// The rows' colours and the screen's clocks (`options::Frame`), on the pause menu's clock.
fn colours(screen: Res<PauseSettings>, mut frame: Frame) {
    if let Some((page, up)) = screen.up.as_ref().and_then(|u| u.page.map(|p| (p, u))) {
        frame.run(&page, up.now, up.dt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pause menu's view of the screen: up from `open` until it closes, and its Back told once, so the
    /// menu comes back in that frame only; a new open forgets an old Back. The HUD's flag goes with it.
    #[test]
    fn the_pause_menu_sees_it_open_and_its_back_once() {
        let mut app = App::new();
        app.init_resource::<PauseSettings>();
        let mut screen = PauseSettings::default();
        let mut hidden = HudHidden::default();
        assert!(!screen.is_open() && !screen.take_left());
        screen.open(3.0, &mut hidden);
        assert!(screen.is_open());
        assert!(hidden.settings && hidden.off_screen() && !hidden.any(), "the HUD is off the screen, its roots' own hides aren't set");
        assert_eq!(screen.up.as_ref().map(|u| (u.opened, u.now, u.dt, u.page)), Some((3.0, 3.0, 0.0, None)));
        let mut commands = app.world_mut().commands();
        screen.close(&mut commands, &mut hidden);
        assert!(!screen.is_open());
        assert!(!hidden.settings && !hidden.off_screen());
        assert!(screen.take_left(), "the Back is told");
        assert!(!screen.take_left(), "once");
        screen.close(&mut app.world_mut().commands(), &mut hidden);
        screen.open(4.0, &mut hidden);
        assert!(!screen.take_left(), "an open forgets a Back from before");
    }

    /// The HUD under the screen (the product owner's decision of 2026-12-13): every root hidden while it is up,
    /// one made meanwhile too, and each given back as it was found when it goes, the hidden one hidden; what
    /// isn't a root of the HUD isn't touched, and a root gone meanwhile is skipped. A hummer's HUD is left to
    /// its own `update`, which hides it by the flag before this runs and shows it again in Back's frame:
    /// neither kept hidden nor given back hidden (#514's re-review).
    #[test]
    fn the_hud_goes_under_the_screen_and_comes_back_as_it_was() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.insert_resource(PauseSettings::default());
        world.insert_resource(HudHidden::default());
        let shown = world.spawn((HudRoot, Visibility::Inherited)).id();
        let away = world.spawn((HudRoot, Visibility::Hidden)).id();
        let text = world.spawn((Hud, Visibility::Visible)).id();
        let gone = world.spawn((HudRoot, Visibility::Inherited)).id();
        let other = world.spawn(Visibility::Inherited).id();
        let hummer = world.spawn((HudRoot, VehicleHudRoot, Visibility::Inherited)).id();
        // (what play_vehicle_hud.rs `update` writes, in `VehicleUpdate`, before the screen's schedule)
        let ride = |world: &mut World, want: Visibility| *world.get_mut::<Visibility>(hummer).expect("the hummer's root") = want;
        let step = |world: &mut World| {
            world.run_system_once(|mut screen: ResMut<PauseSettings>, mut roots: Query<(Entity, &mut Visibility), HudRoots>| hide_hud(&mut screen, &mut roots))
                .expect("hide_hud");
        };
        let seen = |world: &World, e: Entity| *world.get::<Visibility>(e).expect("a visibility");
        // (not up: nothing changes)
        step(&mut world);
        assert_eq!([shown, away, text, other].map(|e| seen(&world, e)), [Visibility::Inherited, Visibility::Hidden, Visibility::Visible, Visibility::Inherited]);
        world.resource_scope(|_, mut screen: Mut<PauseSettings>| screen.open(1.0, &mut HudHidden::default()));
        ride(&mut world, Visibility::Hidden);
        step(&mut world);
        assert_eq!([shown, away, text, gone].map(|e| seen(&world, e)), [Visibility::Hidden; 4]);
        assert_eq!(seen(&world, other), Visibility::Inherited, "not a root of the HUD");
        assert!(!world.resource::<PauseSettings>().hud.iter().any(|&(e, _)| e == hummer), "the hummer's HUD isn't kept");
        // (a root made while it is up: hidden from the next frame, and given back as it was made)
        let late = world.spawn((HudRoot, Visibility::Inherited)).id();
        world.despawn(gone);
        step(&mut world);
        assert_eq!(seen(&world, late), Visibility::Hidden);
        world.resource_scope(|world, mut screen: Mut<PauseSettings>| screen.close(&mut world.commands(), &mut HudHidden::default()));
        world.flush();
        ride(&mut world, Visibility::Inherited);
        step(&mut world);
        assert_eq!([shown, away, text, late, other].map(|e| seen(&world, e)),
                   [Visibility::Inherited, Visibility::Hidden, Visibility::Visible, Visibility::Inherited, Visibility::Inherited]);
        assert_eq!(seen(&world, hummer), Visibility::Inherited, "the hummer's HUD shown in Back's frame, as its update has it");
        assert!(world.resource::<PauseSettings>().hud.is_empty(), "nothing kept once it is given back");
    }
}
