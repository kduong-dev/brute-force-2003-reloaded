//! The OPTIONS screen over the paused game (#514, Settings 9 of the settings epic #8;
//! viewer/docs/play/pause-menu.md "SETTINGS", viewer/docs/settings.md): the pause menu's SETTINGS row
//! (Reloaded's own, play_pause_menu.rs) opens the front end's settings screen in the pause menu's
//! place, over the frozen game, and its Back brings the pause menu back with SETTINGS selected. The
//! game's pause menu has no such row: its one setting is AIMING, which stays (the product owner's
//! decision 10 of 2026-12-06); todo/settings-epic/leads.md §8.3 has the plan this follows.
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
//! First-Person View sets the view at once (play_first_person.rs `toggle`) and Help Line the panel
//! (play.rs `read_input`); HUD's description says that it comes with the next level.
//!
//! Test hooks: play_pause_menu.rs's BF_TEST_PAUSE drives it (`row:settings` then `a` opens it; on it
//! `up`, `down`, `left`, `right` with holds (`right@6:1.5`), `a`, `b`, `x`, `tab_prev`, `tab_next`,
//! `start`, `back`, `esc`), and with BF_PAUSE_LOG each press it takes is printed with the page it left
//! the screen on; BF_SETTINGS_LOG (play_settings.rs) prints each change it makes, BF_VIDEO_LOG
//! (play_video.rs) what the Video tab tries.

use bevy::input::InputSystem;
use bevy::prelude::*;

use super::super::mission::endmenu;
use super::super::objectives::ObjectivesControls;
use super::super::pause_menu::{PauseInput, PauseMenu, MENU_Z};
use super::super::video::Video;
use super::super::{AppState, Settings};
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
}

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
    /// clock), drawn in this frame's `draw` on its first tab.
    pub(crate) fn open(&mut self, now: f32) {
        self.up = Some(Up { page: None, nodes: None, drawn: None, opened: now, now, dt: 0.0 });
        self.left = false;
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
    /// told (`take_left`).
    fn close(&mut self, commands: &mut Commands) {
        if let Some((root, _)) = self.up.take().and_then(|u| u.nodes) {
            commands.entity(root).despawn();
        }
        self.left = true;
    }
}

/// The plugin: the screen's input before the pause menu's (`PauseInput`), its drawing and animations in
/// `Update`, all in play only; and nothing of it left when a map ends.
pub fn plugin(app: &mut App) {
    app.init_resource::<PauseSettings>()
        .add_systems(PreUpdate, input.after(InputSystem).after(ObjectivesControls).before(PauseInput).run_if(in_state(AppState::Playing)))
        .add_systems(Update, (draw, titles, colours).chain().run_if(in_state(AppState::Playing)))
        .add_systems(OnExit(AppState::Playing), reset);
}

/// A map ends (its entities go with it, the screen's root too: play.rs `end_play`): nothing up.
fn reset(mut screen: ResMut<PauseSettings>) {
    *screen = PauseSettings::default();
}

/// The screen's input this frame, every frame it is up (a press or not, so a held direction repeats and
/// a drag goes on): the front end's keys (`read_keys`), the pad's START as A and BACK as B and the hook's
/// pad presses, given to `options::input` with the pause menu's clock; its Back closes it (`close`). The
/// presses are left for the pause menu's `input`, after this, to take off the game.
#[allow(clippy::too_many_arguments)]
fn input(mut commands: Commands, mut screen: ResMut<PauseSettings>, pause: Res<PauseMenu>, keys: Res<ButtonInput<KeyCode>>, pads: Query<&Gamepad>,
         sfx: Option<Res<Sfx>>, mut cursor: EventReader<CursorMoved>, mut opts: OptionsParams) {
    let now = pause.clock();
    let dt = (now - screen.last).max(0.0);
    screen.last = now;
    let moved = cursor.read().count() > 0;
    let Some(up) = screen.up.as_mut() else {
        // (a turn of the wheel made before it opens doesn't scroll it)
        opts.skip_wheel();
        return;
    };
    (up.now, up.dt) = (now, dt);
    let (Some(mut page), Some(sfx)) = (up.page, sfx) else { return };
    let (mut asked, held) = read_keys(&keys, &pads, false, false);
    let (start, back) = pause.hook_pads();
    asked.select |= asked.start || start;
    asked.back |= back || pads.iter().any(|g| g.just_pressed(GamepadButton::Select));
    let left = options::input(&mut commands, &mut page, &asked, &held, &sfx, &mut opts, Fit::Game, moved, dt, now);
    up.page = Some(page);
    if pause.logging() && (asked != Default::default() || left) {
        let pressed: Vec<&str> = [(asked.up, "up"), (asked.down, "down"), (asked.left, "left"), (asked.right, "right"), (asked.select, "A"), (asked.back, "B"),
                                  (asked.x, "X"), (asked.tab_prev, "tab back"), (asked.tab_next, "tab on")].into_iter().filter(|p| p.0).map(|p| p.1).collect();
        println!("t {now:.2}: settings screen: {} -> {}", pressed.join(", "), if left { "Back: the pause menu again".to_string() } else { page.describe() });
    }
    if left {
        screen.close(&mut commands);
    }
}

/// The screen drawn (`options::build`) as it opens and again when its page, the settings or the Video tab's
/// state change (the staged choices, the box's seconds: play_video.rs marks `Video` changed once a second), as
/// the front end's `build` does, in its root over the game. Without the game's menus' data there is no
/// screen to draw: it closes at once, the pause menu comes back.
#[allow(clippy::too_many_arguments)]
fn draw(mut commands: Commands, mut screen: ResMut<PauseSettings>, assets: Option<Res<Assets2>>, cm: Option<Res<CampaignMenus>>, settings: Res<Settings>,
        video: Res<Video>, mut clocks: ResMut<Clocks>) {
    let Some(up) = screen.up.as_mut() else { return };
    let (Some(assets), Some(cm)) = (assets, cm) else {
        eprintln!("pause menu: no game-options menus for the settings screen: back to the menu");
        screen.close(&mut commands);
        return;
    };
    let page = *up.page.get_or_insert_with(|| options::open(&mut clocks, up.opened, None));
    let (_, inner) = *up.nodes.get_or_insert_with(|| endmenu::root(&mut commands, "settings screen", MENU_Z));
    if up.drawn == Some(page) && !settings.is_changed() && !video.is_changed() {
        return;
    }
    up.drawn = Some(page);
    commands.entity(inner).despawn_related::<Children>();
    options::build(&mut commands, inner, &cm, &assets.strings, &page, &settings, &video, &clocks);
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
    /// menu comes back in that frame only; a new open forgets an old Back.
    #[test]
    fn the_pause_menu_sees_it_open_and_its_back_once() {
        let mut app = App::new();
        app.init_resource::<PauseSettings>();
        let mut screen = PauseSettings::default();
        assert!(!screen.is_open() && !screen.take_left());
        screen.open(3.0);
        assert!(screen.is_open());
        assert_eq!(screen.up.as_ref().map(|u| (u.opened, u.now, u.dt, u.page)), Some((3.0, 3.0, 0.0, None)));
        let mut commands = app.world_mut().commands();
        screen.close(&mut commands);
        assert!(!screen.is_open());
        assert!(screen.take_left(), "the Back is told");
        assert!(!screen.take_left(), "once");
        screen.close(&mut app.world_mut().commands());
        screen.open(4.0);
        assert!(!screen.take_left(), "an open forgets a Back from before");
    }
}
