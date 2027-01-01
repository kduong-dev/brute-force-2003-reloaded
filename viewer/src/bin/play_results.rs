//! The deathmatch and squad deathmatch results screen (#217; viewer/docs/play/results.md): the game's
//! menus h_f4fe7eb7 (deathmatch) and h_f2b3b861 (squad deathmatch), drawn from their data and filled as
//! their controller fills them (vtable 0x39e4c0: FUN_000fa980 opens it, 0xfa9f0 sets each item up,
//! FUN_000fa0c0 the deathmatch's title, FUN_000f9f10 the squad deathmatch's), once a match is over: at a
//! limit (play_match.rs `end_match`: squad deathmatch after its last banner) and on the pause menu's QUIT
//! (the product owner's decision of 2026-12-22: a quit ends the match and shows the results, in both
//! modes). Footage: todo/217-dm-results (D6, D6b, take06-take10, take07).
//!
//!  - **The way in**: the end's 0.5 s fade to black (`match_rules::END_FADE`: the world's end step, which
//!    a quit goes through too), then in one frame the texts and buttons, and the level coming in from
//!    black over 1 s (`WORLD_FADE`) behind a letterbox, seen through one of its end cameras picked at
//!    random (FUN_001092e0, the campaign end screen's view; every mp and sdm map has at least one, mp1,
//!    mp2 and mp7 just one), which stays still. No HUD, no panel, no sound of its own (spec §7 Q3). The match goes on behind it with the
//!    world's cutscene bit set: nobody is hurt, no menu opens, the dead are made again.
//!  - **The title** (`title_dm`, `title_sdm`): "<COLOUR> WINS" for a colour team's best score, "<NAME>
//!    WINS" for a No Allegiance player's, "TIE GAME" when the two best are equal; squad deathmatch's
//!    "<SQUAD> WINS" (" [1]" or " [2]" where both teams play one squad) by the rounds, "TIE GAME" when
//!    they are equal. A time-limit end says the same.
//!  - **The table**: one row a player by score (ties in slot order, competition ranks); squad
//!    deathmatch's is the player's alone, under the two teams' rounds. Its columns are the score board's
//!    (play_score_board.rs) with Accuracy (shots hit / fired) and, in deathmatch, the team's colour word.
//!    Every row is the same pale blue (no white own row).
//!  - **The buttons** (D6b): A Replay, the same map, rules and players (black, then LOADING); X Change
//!    Map/Rules, SELECT MISSION on the match's map; Y Change Characters, the join page on Select
//!    Character; B Quit, "Are you sure you want to quit?" (h_fa796b36), whose A goes to the main menu on
//!    CAMPAIGN and whose B goes back. A, X, Y and the box's A cut to black on the press's frame (`cut`), as
//!    B's box opens on it. A has the menus' select sound, which goes on over the black and LOADING, the rest
//!    none. Keys as the mission end screen's: A Enter or Space, B Esc or Backspace, X R, Y Q, or a pad's
//!    A, B, X, Y.
//!  - **Counters** (spec §4, §7 Q2; the profile's dm-matches-won and sdm-matches-won): the player's, at a
//!    limit only, never at a quit: deathmatch's when his team's score (a colour's sum, else his own) is at
//!    the score limit, or at the time limit is the top score and above 0; squad deathmatch's when his team
//!    won more rounds. Its sdm-rounds-won are play_match.rs's, a round at a time.
//!
//! **Accuracy** (`fired`, `hit`): the player's from his stats record (play_stats.rs), a bot's counted
//! here by the same rules, for the match alone (the game keeps them per slot, fields 3 and 4 of its stats
//! record: FUN_0022f690 a round, FUN_00230860 / FUN_00225440 / 0x227b90 a hit), never to a profile.
//!
//! **Not done**: the split screen's and System Link's second player (#606, #609); the refusal box the
//! buttons show where FUN_00106600 or FUN_000f93c0 says no (not read; a one-human match never meets
//! them).
//!
//! Log lines: `results: ...`. Test hook: BF_RESULTS_PRESS=<a|b|x|y>@<s>[;...]: those buttons pressed that
//! long after the screen is up (under its quit box, the box's A and B). Under BF_CAPTURE without
//! BF_MENU_PRESS the capture ends `CAPTURE_HOLD` after the screen is up and the last press.

use std::sync::Mutex;

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::ecs::system::SystemParam;
use bf_viewer::bf::character::Game;
use bf_viewer::bf::level::END_CAMERA;
use bf_viewer::bf::menus::{GameMenu, ItemKind};

use super::mission::endmenu;
use super::score_board::{self, Column, Row};
use super::stats::{Field, Record, Tally};
use super::triggers::panels::ICON12_ATLAS;
use super::*;

/// The deathmatch results menu (game-options, `<data name>`).
const DM: u32 = 0xF4FE_7EB7;
/// The squad deathmatch results menu.
const SDM: u32 = 0xF2B3_B861;
/// The deathmatch's title item, which FUN_000fa0c0 writes.
const TITLE_DM: u32 = 0x1C2D_E279;
/// The squad deathmatch's title item (FUN_000f9f10).
const TITLE_SDM: u32 = 0x1335_D5D3;
/// Squad deathmatch's team lines (FUN_000f9e10, the score board's too).
const TEAM_LINES: [u32; 2] = [0xE5C4_DB4E, 0xFECD_8AF4];
/// The accuracy column's item (0xfa9f0: vtable 0x39e4b0).
const ACCURACY: u32 = 0xEFD0_4091;
/// Its header "Accuracy:".
const ACCURACY_HEADER: u32 = 0xE6B3_C784;
/// "%s WINS".
const S_WINS: u32 = 0x0217_E8DE;
/// Deathmatch's "TIE GAME" (FUN_000fa0c0 at 0xfa23b).
const S_TIE_DM: u32 = 0xECD3_0606;
/// Squad deathmatch's "TIE GAME" (FUN_000f9f10 at 0xf9f85).
const S_TIE_SDM: u32 = 0xE7D3_60FC;
/// The colour teams' words, "Blue", "Red", "Green" and "Yellow": sides 3 to 6 (FUN_000f9d00, its jump
/// table of team keys 0-3).
const S_COLOURS: [u32; 4] = [0x0685_B609, 0xF506_71E3, 0x1B69_90E7, 0x0368_8869];
/// "Are you sure you want to quit?", the quit box's question (the pause menu's in a match).
const S_ASK_QUIT: u32 = 0xFA79_6B36;
/// A's select sound, `menu_selection_made` (spec §7 Q3; play_endmenu.rs SND_SELECT).
const SND_SELECT: u32 = 0xE6B8_BF54;
/// The longest deathmatch title (FUN_000fa0c0: 0x2ea9a9 with 0x3c).
const DM_TITLE_MOST: usize = 60;
/// The longest squad deathmatch title (FUN_000f9f10: 0x2ea9a9 with 0x50).
const SDM_TITLE_MOST: usize = 80;
/// The level's fade from black as the screen opens (FUN_001092e0: 1 s; take06 8.1-9.2, D6 the same).
const WORLD_FADE: f32 = 1.0;
/// How long the black stands before SELECT MISSION (X) and the join page (Y): D6b's cut at 3.18 s of the
/// take and the page there at 3.89 (X) and 3.75 (Y); a fit, since the front end's page comes in 1 to 2
/// frames after it opens (measured on a 15 fps capture), so 0.48 puts the page about 0.65 s after the cut.
const PAGE_AFTER: f32 = 0.48;
/// The black before the main menu after the quit box's A (#40 take07: black from 31.200 to 31.400 s, the
/// main menu there on the next frame).
const QUIT_AFTER: f32 = 0.2;
/// Where the cut to black is drawn: over the screen (25) and its box (26), as the pause menu's quit cut.
const BLACK_Z: i32 = 30;
/// Under BF_CAPTURE (without BF_MENU_PRESS) the capture ends this long after the screen is up and the
/// last press: the world's fade is done at 1 s and the frames after it are what the screen is.
const CAPTURE_HOLD: f32 = 3.0;

/// A request for the screen, taken at the frame's end (`update`).
#[derive(Resource, Clone, Copy)]
pub(super) struct Requested {
    /// the player quit from the pause menu: no matches-won, and the end's fade still to come
    quit: bool,
}

/// Ask for the results screen: the match is over (`end_match`), or the player quit it from the pause menu
/// (`quit`).
pub(super) fn request(commands: &mut Commands, quit: bool) {
    commands.insert_resource(Requested { quit });
}

/// Whether QUIT ends a match with its results: a multiplayer map's deathmatch of slots or with a limit,
/// or its squad deathmatch with both teams' squads (#217, the product owner's of 2026-12-22); a start with
/// no rules or a campaign's map quits to the front end as before.
pub(super) fn in_match(game: &Game, map: &str, mode: &Mode, rules: &match_rules::Rules) -> bool {
    damage::multiplayer_map(game, map) && (match_rules::squad_rounds(rules, Some(mode)) || (mode.deathmatch && (damage::slots() || rules.any())))
}

/// A button of the screen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Button {
    /// Replay, or the box's Accept
    A,
    /// Quit, or the box's Back
    B,
    /// Change Map/Rules
    X,
    /// Change Characters
    Y,
}

/// Where a press leads once the screen has cut to black.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum To {
    /// the same match again (A)
    Replay,
    /// SELECT MISSION on its map (X)
    Maps,
    /// the join page (Y), by the pad that pressed (None: the keyboard)
    Characters(Option<Entity>),
    /// the main menu on CAMPAIGN (the quit box's A)
    Quit,
}

impl To {
    /// How long the black stands before it goes there.
    fn black(self) -> f32 {
        match self {
            To::Replay => 0.0,
            To::Maps | To::Characters(_) => PAGE_AFTER,
            To::Quit => QUIT_AFTER,
        }
    }
}

/// Where the screen stands.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Stage {
    /// none: a match in play, or no match
    #[default]
    Off,
    /// the end's fade to black is under way; `quit` as `Requested`'s
    Closing { quit: bool },
    /// the screen is up
    Up,
    /// a button was pressed and the screen cut to black (`cut`) on that frame, `since` s of the black so far
    /// (0 until `update` has seen that frame), then `to`
    Leaving { since: f32, to: To },
}

/// The screen's state, made anew for each map (`begin`).
#[derive(Resource, Default)]
struct Results {
    /// where it stands
    stage: Stage,
    /// how long the screen has been up (BF_RESULTS_PRESS's clock)
    up: f32,
    /// how long since it came up or a button was pressed (the capture's end)
    idle: f32,
    /// its root, hidden under the quit box
    root: Option<Entity>,
    /// the quit box's root
    boxed: Option<Entity>,
    /// BF_RESULTS_PRESS's presses still to come
    presses: Vec<(Button, f32)>,
    /// BF_CAPTURE without BF_MENU_PRESS: end the capture (`CAPTURE_HOLD`)
    capturing: bool,
}

/// Each bot's rounds fired and hits in this match, by its character (the player's come from the stats
/// record): see the module notes. A queue's `Mutex` as `stats::EVENTS`, so the counting sites take no
/// new system parameters.
static SHOTS: Mutex<Vec<(Who, i32, i32)>> = Mutex::new(Vec::new());

/// Add `fired` rounds and `hits` to `who`'s count.
fn tally(who: Who, fired: i32, hits: i32) {
    let mut shots = SHOTS.lock().unwrap_or_else(|p| p.into_inner());
    match shots.iter_mut().find(|s| s.0 == who) {
        Some(s) => (s.1, s.2) = (s.1 + fired, s.2 + hits),
        None => shots.push((who, fired, hits)),
    }
}

/// A round fired by `u` (play.rs `step_player`'s rounds, beside `stats::fired`): counted for a bot of a
/// deathmatch of slots.
pub(super) fn fired(u: &Player) {
    if damage::slots() && !u.controlled {
        tally(u.who(), 1, 0);
    }
}

/// A hit by `by` on a living character (beside the player's counts, the same tests of each kind of hit):
/// counted for a bot of a deathmatch of slots.
pub(super) fn hit(by: Who) {
    if damage::slots() {
        tally(by, 0, 1);
    }
}

/// `who`'s count so far, rounds fired and hits.
fn shots(who: Who) -> (i32, i32) {
    SHOTS.lock().unwrap_or_else(|p| p.into_inner()).iter().find(|s| s.0 == who).map_or((0, 0), |s| (s.1, s.2))
}

/// The accuracy column's number (0xf9c10): the hits (the column's +0x18, stat 4) over the rounds fired
/// (its +0x1c, stat 3), each read by FUN_0008e620, 0 with none fired, clamped to 0..1 and times 100,
/// printed with `%3.0f%%` - the same value as the stats record's value 9, which `Record::value` makes.
fn accuracy(fired: i32, hits: i32) -> f32 {
    Record { shots_fired: fired, shots_hit: hits, ..default() }.value(9)
}

/// One row of the table beyond the score board's numbers.
struct Line {
    /// the board's row: name, score, kills, deaths, whether it is the player
    row: Row,
    /// its rounds fired and hits (`accuracy`'s two)
    shots: (i32, i32),
    /// its team's colour word's string id (deathmatch's team column), None for No Allegiance
    team: Option<u32>,
}

/// What the screen says for one match.
struct Sheet {
    /// squad deathmatch's menu, else the deathmatch's
    sdm: bool,
    /// the title
    title: String,
    /// squad deathmatch's two team lines
    teams: [String; 2],
    /// the rows with their ranks, in order
    rows: Vec<(usize, Line)>,
}

/// The colour word's string id of side `side` (3 Blue to 6 Yellow; None for No Allegiance's 7 and any
/// other).
fn colour_word(side: u8) -> Option<u32> {
    (3..=6).contains(&side).then(|| S_COLOURS[(side - 3) as usize])
}

/// The deathmatch's winner (FUN_000fa0c0): the slots (their side and score) grouped by team key (a
/// colour's side; each No Allegiance slot one of its own, its record number + 7 in the game), each
/// group's score the sum of its slots', the best and the second best starting at -1. Equal - two groups
/// at the top, or none above -1 - is a tie (None); else a slot of the best group.
fn dm_winner(slots: &[(u8, i32)]) -> Option<usize> {
    let mut groups: Vec<(u8, i32, usize)> = vec![];
    for (i, &(side, score)) in slots.iter().enumerate() {
        let key = if colour_word(side).is_some() { side - 3 } else { 8 + i as u8 };
        match groups.iter_mut().find(|g| g.0 == key) {
            Some(g) => g.1 += score,
            None => groups.push((key, score, i)),
        }
    }
    let (mut best, mut second, mut winner) = (-1, -1, None);
    for &(_, sum, first) in &groups {
        if sum > best {
            (second, best, winner) = (best, sum, Some(first));
        } else if sum > second {
            second = sum;
        }
    }
    winner.filter(|_| best != second)
}

/// "%s WINS" with `who` in it, `most` characters at most.
fn wins(format: &str, who: &str, most: usize) -> String {
    format.replacen("%s", who, 1).chars().take(most).collect()
}

/// The deathmatch's title: the winner's colour word, or a No Allegiance slot's name, upper-cased into
/// "%s WINS", or the tie's words. `slots` are each slot's side, score and name.
fn title_dm(slots: &[(u8, i32, String)], string: impl Fn(u32) -> String) -> String {
    let scores: Vec<(u8, i32)> = slots.iter().map(|s| (s.0, s.1)).collect();
    let Some(i) = dm_winner(&scores) else { return string(S_TIE_DM) };
    let who = colour_word(slots[i].0).map_or_else(|| slots[i].2.clone(), &string);
    wins(&string(S_WINS), &round_banner::capitals(&who), DM_TITLE_MOST)
}

/// The squad deathmatch's title (FUN_000f9f10): the squad with more rounds, " [1]" or " [2]" where both
/// teams play the same squad, the whole line upper-cased; the tie's words when the rounds are equal.
/// `squads` are each team's name, `same` whether both teams play one squad.
fn title_sdm(rounds: [u32; 2], squads: [&str; 2], same: bool, string: impl Fn(u32) -> String) -> String {
    if rounds[0] == rounds[1] {
        return string(S_TIE_SDM);
    }
    let winner = usize::from(rounds[1] > rounds[0]);
    let mut name = squads[winner].to_string();
    if same {
        name += [" [1]", " [2]"][winner];
    }
    round_banner::capitals(&wins(&string(S_WINS), &name, SDM_TITLE_MOST))
}

/// BF_RESULTS_PRESS's presses (see the module notes).
fn read_presses(spec: &str) -> Vec<(Button, f32)> {
    spec.split([';', ',']).filter_map(|e| {
        let (b, at) = e.trim().split_once('@')?;
        let b = match b.trim().to_ascii_lowercase().as_str() {
            "a" => Button::A,
            "b" => Button::B,
            "x" => Button::X,
            "y" => Button::Y,
            _ => return None,
        };
        Some((b, at.trim().parse().ok()?))
    }).collect()
}

/// A map starts (play.rs `begin_play`): no screen, the bots' counts from nothing, the test hook's presses
/// read.
pub(super) fn begin(commands: &mut Commands) {
    SHOTS.lock().unwrap_or_else(|p| p.into_inner()).clear();
    commands.remove_resource::<Requested>();
    let presses = std::env::var("BF_RESULTS_PRESS").map_or_else(|_| vec![], |v| read_presses(&v));
    let capturing = std::env::var("BF_CAPTURE").is_ok() && std::env::var("BF_MENU_PRESS").is_err();
    commands.insert_resource(Results { presses, capturing, ..default() });
}

/// The buttons, before the frame's `Update`, so that what the screen takes reaches no reader of the
/// game's there (the characters' controls, play.rs `back_to_menu`). The menus that read in `PreUpdate`
/// (the pause menu, the objectives menu and the score board it holds, the Squad Command menu) open
/// nothing while the world's cutscene bit is set or the match is over.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct ResultsInput;

/// The screen's timing, after the match's, the slots' and the score board's schedules, so that a match's
/// end of this frame opens it on this frame.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct ResultsUpdate;

/// The screen's schedules and systems (of their own, so that no other schedule's order changes,
/// `BF_SCHEDULE_DUMP`); added after the score board's plugin.
pub fn plugin(app: &mut App) {
    app.init_resource::<Results>();
    app.init_schedule(ResultsInput);
    app.init_schedule(ResultsUpdate);
    let mut order = app.world_mut().resource_mut::<MainScheduleOrder>();
    order.insert_before(Update, ResultsInput);
    order.insert_after(score_board::ScoreUpdate, ResultsUpdate);
    app.add_systems(ResultsInput, input.run_if(in_state(AppState::Playing)));
    app.add_systems(ResultsUpdate, update.run_if(in_state(AppState::Playing)));
}

/// This frame's press, if any, and the pad it came from (None: the keyboard).
fn pressed(keys: &ButtonInput<KeyCode>, pads: &Query<(Entity, &Gamepad)>) -> Option<(Button, Option<Entity>)> {
    let key = if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space]) {
        Some(Button::A)
    } else if keys.any_just_pressed([KeyCode::Escape, KeyCode::Backspace]) {
        Some(Button::B)
    } else if keys.just_pressed(KeyCode::KeyR) {
        Some(Button::X)
    } else if keys.just_pressed(KeyCode::KeyQ) {
        Some(Button::Y)
    } else {
        None
    };
    key.map(|b| (b, None)).or_else(|| {
        pads.iter().find_map(|(e, pad)| {
            [(GamepadButton::South, Button::A), (GamepadButton::East, Button::B), (GamepadButton::West, Button::X), (GamepadButton::North, Button::Y)]
                .into_iter().find(|(button, _)| pad.just_pressed(*button)).map(|(_, b)| (b, Some(e)))
        })
    })
}

/// The screen's buttons (see the module notes): while it is up (or on its way in or out) the frame's
/// presses are its own. A press that leaves cuts to black here, on its own frame (`cut`).
#[allow(clippy::too_many_arguments)]
fn input(mut commands: Commands, mut results: ResMut<Results>, mut keys: ResMut<ButtonInput<KeyCode>>, mut mouse: ResMut<ButtonInput<MouseButton>>,
         mut pads: ParamSet<(Query<(Entity, &Gamepad)>, Query<&mut Gamepad>)>, mut game: ResMut<GameData>, mut images: ResMut<Assets<Image>>,
         mut vis: Query<&mut Visibility>, mut sounds: endmenu::Sounds) {
    if results.stage == Stage::Off {
        return;
    }
    let mut press = pressed(&keys, &pads.p0());
    endmenu::clear_presses(&mut keys, &mut mouse, &mut pads.p1());
    if results.stage != Stage::Up {
        return;
    }
    if press.is_none() && results.presses.first().is_some_and(|p| results.up >= p.1) {
        press = Some((results.presses.remove(0).0, None));
    }
    let Some((button, pad)) = press else { return };
    let up = results.up;
    results.idle = 0.0;
    let to = match (results.boxed, button) {
        // the box: A goes to the main menu, B back to the results, neither with a sound
        (Some(_), Button::A) => {
            // (the box stays up until the cut: take07 holds it, with the level behind, until the black, which
            // is the press's frame)
            println!("results: +{up:.2} s: the box's A: quit to the main menu");
            To::Quit
        }
        (Some(node), Button::B) => {
            commands.entity(node).despawn();
            results.boxed = None;
            if let Some(Ok(mut v)) = results.root.map(|r| vis.get_mut(r)) {
                *v = Visibility::Inherited;
            }
            println!("results: +{up:.2} s: the box's B: back to the results");
            return;
        }
        (Some(_), _) => return,
        (None, Button::A) => {
            // (the game's button sends the select after the replay it asks for has stopped every voice, 0x1096a6
            // after FUN_00084da0, so it is heard over the black and LOADING: kept past the map's end)
            if let Some(voice) = endmenu::play(&mut commands, &game.0, &mut sounds, SND_SELECT, false, "A select on a match's results", up) {
                commands.entity(voice).insert(super::OutlivesMap);
            }
            println!("results: +{up:.2} s: A: Replay");
            To::Replay
        }
        (None, Button::X) => {
            println!("results: +{up:.2} s: X: Change Map/Rules");
            To::Maps
        }
        (None, Button::Y) => {
            println!("results: +{up:.2} s: Y: Change Characters");
            To::Characters(pad)
        }
        // B: the quit box over the level, the table hidden under it
        (None, Button::B) => {
            results.boxed = endmenu::confirm_box(&mut commands, &mut game.0, &mut images, S_ASK_QUIT);
            println!("results: +{up:.2} s: B: the quit box{}", if results.boxed.is_some() { "" } else { " (game-options has no message box)" });
            if results.boxed.is_some() {
                if let Some(Ok(mut v)) = results.root.map(|r| vis.get_mut(r)) {
                    *v = Visibility::Hidden;
                }
            }
            return;
        }
    };
    cut(&mut commands, &mut results);
    results.stage = Stage::Leaving { since: 0.0, to };
}

/// The cut to black, on the frame a press that leaves is taken: the screen and the quit box gone, the black
/// over everything until the map ends. The game cuts on that frame: in the takes the black comes 0.15 to 0.2 s
/// after the pad sent the press, as long as it takes to open B's quit box or the pause menu, which is the
/// recording pad's lag and not a wait (D6b: A black 0.146 s after the send, B's box 0.145 s; #925), and the
/// buttons' handlers wait for nothing (0xfb060, 0xfb3d0, 0xfb500 and the box's 0xfb1d0).
fn cut(commands: &mut Commands, results: &mut Results) {
    for e in [results.root.take(), results.boxed.take()].into_iter().flatten() {
        commands.entity(e).despawn();
    }
    commands.spawn((Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
                    BackgroundColor(Color::BLACK), GlobalZIndex(BLACK_Z), Name::new("results cut")));
}

/// The match the screen is about, as `sheet` reads it.
#[derive(SystemParam)]
struct Match<'w> {
    state: Option<ResMut<'w, match_rules::Match>>,
    rules: Option<Res<'w, match_rules::Rules>>,
    mode: Option<Res<'w, Mode>>,
    map: Option<Res<'w, CurrentMap>>,
    slots: Res<'w, slots::Slots>,
    stats: ResMut<'w, stats::Stats>,
    profiles: Res<'w, profiles::Profiles>,
    player: Option<Res<'w, Player>>,
}

/// The match's rows, title and team lines.
fn sheet(game: &Game, m: &Match) -> Sheet {
    let string = |id: u32| mission::string(game, id);
    let profile = profiles::Profiles::shown_name(m.profiles.current(), &game.strings);
    let mode = m.mode.as_deref();
    let rounds = m.state.as_ref().map_or([0; 2], |s| s.rounds);
    let squads = m.rules.as_ref().map_or([None; 2], |r| r.squads);
    let sdm = m.rules.as_ref().is_some_and(|r| match_rules::squad_rounds(r, mode));
    let name = |i| round_banner::squad_name(game, i);
    let player_side = m.player.as_ref().map_or(0, |p| p.team);
    // (the player's row of a match with no slots, and squad deathmatch's: his own record)
    let mine = || {
        let r = m.stats.slot.total;
        let row = Row { name: profile.clone(), score: r.score, kills: r.kills, deaths: r.deaths, own: true };
        Line { row, shots: (r.shots_fired, r.shots_hit), team: colour_word(player_side) }
    };
    let lines: Vec<Line> = if !sdm && !m.slots.list.is_empty() {
        m.slots.list.iter().map(|s| {
            let record = m.stats.slot.total;
            let shots = if s.bot.is_none() { (record.shots_fired, record.shots_hit) } else { shots(s.who) };
            Line { row: Row::of(s, &profile), shots, team: colour_word(s.side) }
        }).collect()
    } else {
        vec![mine()]
    };
    let title = if sdm {
        let names = squads.map(|s| s.map_or(String::new(), name));
        title_sdm(rounds, [&names[0], &names[1]], squads[0] == squads[1], string)
    } else {
        let slots: Vec<(u8, i32, String)> = if m.slots.list.is_empty() {
            // (a deathmatch with no slots: the player's score is its kills)
            vec![(player_side, m.state.as_ref().map_or(0, |s| s.kills as i32), profile.clone())]
        } else {
            m.slots.list.iter().map(|s| (s.side, s.score, s.display_name(&profile))).collect()
        };
        title_dm(&slots, string)
    };
    let teams = if sdm { score_board::team_lines(rounds, squads, name) } else { [String::new(), String::new()] };
    Sheet { sdm, title, teams, rows: score_board::ranked(lines, |l| l.row.score) }
}

/// The player's matches-won as a match ends at a limit, into `tally`, his world record's, which the
/// profile takes at the map's end: squad deathmatch's sdm-matches-won when his team won more `rounds`
/// (FUN_00088ca0 with 8); a deathmatch's dm-matches-won, under `key` (his character's entry) too, when
/// his team's score (`slots`: a colour's sum, else his own) is at the score `limit` (FUN_00089880), else
/// when it is the top score and above 0 (FUN_00089960, at the time limit: a tie at the top counts); a
/// deathmatch with no slots has him as its one scorer, `kills` above 0.
fn count(tally: &mut Tally, sdm: bool, rounds: [u32; 2], limit: Option<u32>, slots: &slots::Slots, kills: u32, key: u32) {
    if sdm {
        if rounds[0] > rounds[1] {
            tally.add(Field::SdmMatchesWon, 0, 1.0);
            println!("results: sdm-matches-won +1 (rounds {}-{})", rounds[0], rounds[1]);
        }
        return;
    }
    let won = match slots.list.first() {
        None => kills > 0,
        Some(_) => {
            let (mine, top) = (slots.team_score(0), slots.top());
            match limit {
                Some(limit) if top >= limit as i32 => mine >= limit as i32,
                _ => top > 0 && mine == top,
            }
        }
    };
    if won {
        tally.add(Field::DmMatchesWon, key, 1.0);
        println!("results: dm-matches-won +1");
    }
}

/// An RGBA from the data as a colour.
fn rgba(c: [u8; 4]) -> Color {
    Color::srgba_u8(c[0], c[1], c[2], c[3])
}

/// The screen's texts and legends from its menu `data`, `sheet` filled in, under the root `screen`; the
/// columns' rows go a line pitch apart under their headers (the columns' controllers, 0xfa9f0).
fn draw(commands: &mut Commands, screen: Entity, game: &Game, icons: &Option<Handle<Image>>, data: &GameMenu, sheet: &Sheet) {
    let string = |id: u32| mission::string(game, id);
    for item in &data.items {
        let Some(style) = game.menus.styles.get(&item.style) else { continue };
        if let ItemKind::Legend { button, label } = item.kind {
            endmenu::legend(commands, screen, icons, game, data.at, item, style, button, &string(label));
            continue;
        }
        let colours = [style.color.map_or(Color::WHITE, rgba)];
        let text = |commands: &mut Commands, s: &str, row: usize| {
            score_board::line(commands, screen, data.at, &colours, item, style, s, row as f32 * fonts::record_of(style).height());
        };
        if item.name == TITLE_DM || item.name == TITLE_SDM {
            text(commands, &sheet.title, 0);
        } else if let Some(i) = TEAM_LINES.iter().position(|&h| h == item.name) {
            text(commands, &sheet.teams[i], 0);
        } else if item.name == ACCURACY {
            text(commands, &string(ACCURACY_HEADER), 0);
            for (i, (_, l)) in sheet.rows.iter().enumerate() {
                text(commands, &format!("{:3.0}%", accuracy(l.shots.0, l.shots.1)), i + 1);
            }
        } else if let Some(column) = Column::from_hash(item.name) {
            text(commands, &string(column.header()), 0);
            for (i, (rank, l)) in sheet.rows.iter().enumerate() {
                let value = match column {
                    Column::Team => l.team.map_or(String::new(), string),
                    _ => column.value(*rank, &l.row),
                };
                text(commands, &value, i + 1);
            }
        }
    }
}

/// The screen opens (the end's fade done): the view cut to an end camera under the letterbox, the level
/// coming in from black, the menu filled, the counters.
#[allow(clippy::too_many_arguments)]
fn open(commands: &mut Commands, results: &mut Results, quit: bool, game: &mut GameData, images: &mut Assets<Image>, m: &mut Match,
        level: Option<&MapLevel>, cutscenes: &mut script::Cutscenes, chance: &mut GameRandom) {
    // FUN_001092e0: one of the level's end cameras at random (the game's random state)
    let cameras: Vec<u32> = level.and_then(|l| l.0.as_ref())
        .map_or_else(Vec::new, |l| l.camera_objects.iter().filter(|c| c.kind == END_CAMERA).map(|c| c.name).collect());
    let camera = (!cameras.is_empty()).then(|| cameras[((chance.unit() * cameras.len() as f32) as usize).min(cameras.len() - 1)]);
    cutscenes.end_view(camera);
    if let Some(rules) = m.rules.as_deref().filter(|_| !quit) {
        let sdm = match_rules::squad_rounds(rules, m.mode.as_deref());
        let (rounds, kills) = m.state.as_ref().map_or(([0; 2], 0), |s| (s.rounds, s.kills));
        let key = m.player.as_ref().map_or(0, |p| stats::label(&game.0, p.kind));
        count(&mut m.stats.slot, sdm, rounds, rules.score_limit, &m.slots, kills, key);
    }
    let sheet = sheet(&game.0, m);
    let (root, screen) = endmenu::root(commands, "results", endmenu::MENU_Z);
    results.root = Some(root);
    (results.stage, results.up, results.idle) = (Stage::Up, 0.0, 0.0);
    let icons = game.0.texture_rgba(ICON12_ATLAS).map(|(w, hgt, px)| images.add(Image::new(
        bevy::render::render_resource::Extent3d { width: w, height: hgt, depth_or_array_layers: 1 }, bevy::render::render_resource::TextureDimension::D2, px,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::default())));
    let id = if sheet.sdm { SDM } else { DM };
    match game.0.menus.menus.get(&id) {
        Some(data) => draw(commands, screen, &game.0, &icons, data, &sheet),
        None => eprintln!("results: game-options has no menu h_{id:08x}"),
    }
    let rows: Vec<String> = sheet.rows.iter().map(|(rank, l)| {
        format!("{rank}. {} score {} kills {} deaths {} accuracy {:.0}% ({} of {}) {}", l.row.name, l.row.score, l.row.kills, l.row.deaths,
                accuracy(l.shots.0, l.shots.1), l.shots.1, l.shots.0, l.team.map_or(String::new(), |t| mission::string(&game.0, t)))
    }).collect();
    let teams: String = sheet.teams.iter().filter(|t| !t.is_empty()).map(|t| format!(" [{}]", t.replace('\t', " "))).collect();
    println!("results: up ({}{}): \"{}\"{teams}: {}; camera {} of {}", if sheet.sdm { "squad deathmatch" } else { "deathmatch" },
             if quit { ", quit" } else { "" }, sheet.title, rows.join(" | "),
             camera.map_or("none".to_string(), |c| format!("h_{c:08x}")), cameras.len());
}

/// The screen's steps at the frame's end: a request's fade to black and opening, its clocks, and where a
/// press leads once its black has stood.
#[allow(clippy::too_many_arguments)]
fn update(mut commands: Commands, time: Res<Time<Real>>, mut results: ResMut<Results>, requested: Option<Res<Requested>>,
          (mut fade, mut nodes): (ResMut<mission::Fade>, Query<&mut BackgroundColor>),
          (mut game, mut images): (ResMut<GameData>, ResMut<Assets<Image>>), mut m: Match, level: Option<Res<MapLevel>>,
          (mut cutscenes, mut chance): (ResMut<script::Cutscenes>, ResMut<GameRandom>),
          (mut pause, mut orders): (ResMut<pause_menu::PauseMenu>, ResMut<squad_menu::SquadMenu>),
          mut next: ResMut<NextState<AppState>>) {
    let dt = if std::env::var("BF_CAPTURE").is_ok() { capture_step() } else { time.delta_secs().min(0.1) };
    if let Some(r) = requested.map(|r| *r) {
        commands.remove_resource::<Requested>();
        if results.stage == Stage::Off {
            // FUN_000e0410: the match over, the cutscene bit set, the menus closed, the fade to black
            // (done already where the end ran it: the slots' and squad deathmatch's)
            if let Some(state) = m.state.as_mut() {
                state.over = true;
                // (a round's banner too: a QUIT accepted in the frame a round ends is taken after its banner opened)
                state.drop_banner(&mut commands);
            }
            script::set_cutscene(true);
            pause.shut();
            orders.shut();
            if !fade.covers() {
                fade.start_now([0, 0, 0], match_rules::END_FADE, true, &mut nodes);
                println!("results: {}a {} s fade to black first", if r.quit { "QUIT: " } else { "" }, match_rules::END_FADE);
            }
            results.stage = Stage::Closing { quit: r.quit };
        }
    }
    match results.stage {
        Stage::Off => {}
        Stage::Closing { quit } => {
            if fade.running() {
                return;
            }
            open(&mut commands, &mut results, quit, &mut game, &mut images, &mut m, level.as_deref(), &mut cutscenes, &mut chance);
            fade.start_now([0, 0, 0], WORLD_FADE, false, &mut nodes);
        }
        Stage::Up => {
            results.up += dt;
            results.idle += dt;
            if results.capturing && results.presses.is_empty() && results.idle >= CAPTURE_HOLD {
                println!("results: capture: the run ends here");
                super::CAPTURE_END.store(true, std::sync::atomic::Ordering::Relaxed);
                results.capturing = false;
            }
        }
        Stage::Leaving { since, to } => {
            let after = since + dt;
            results.stage = Stage::Leaving { since: after, to };
            // (the black went up on the press's frame, `input`, and this is that frame when `since` is 0: it is
            // shown before anything goes, and the front end comes once the black has stood `to.black()`, its
            // frames counted)
            if since == 0.0 || after < to.black() {
                return;
            }
            results.stage = Stage::Off;
            leave(&mut commands, &mut next, &m, to);
        }
    }
}

/// Go where the press led (the black up).
fn leave(commands: &mut Commands, next: &mut NextState<AppState>, m: &Match, to: To) {
    let map = m.map.as_ref().map(|c| c.0.clone());
    let deathmatch = m.mode.as_ref().is_some_and(|x| x.deathmatch);
    let back = |commands: &mut Commands, next: &mut NextState<AppState>, map: Option<String>, main: bool| {
        commands.insert_resource(menu::Return { map, deathmatch, main, editor: false });
        next.set(AppState::Menu);
    };
    match to {
        To::Replay => {
            let rules = m.rules.as_deref().copied().unwrap_or_default();
            let Some(map) = map else { return };
            commands.insert_resource(menu::Resume { join: None });
            menu::restart_match(commands, next, &map, deathmatch, rules);
        }
        To::Maps => {
            commands.insert_resource(menu::Resume { join: None });
            back(commands, next, map, false);
        }
        To::Characters(pad) => {
            commands.insert_resource(menu::Resume { join: Some(pad) });
            back(commands, next, map, false);
        }
        To::Quit => back(commands, next, None, true),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The strings the titles use, by id.
    fn string(id: u32) -> String {
        match id {
            S_WINS => "%s WINS",
            S_TIE_DM => "TIE GAME",
            S_TIE_SDM => "TIE GAME (sdm)",
            0x0685_B609 => "Blue",
            0xF506_71E3 => "Red",
            _ => "?",
        }.to_string()
    }

    /// Slots of `(side, score)`, named "p<n>".
    fn slots(list: &[(u8, i32)]) -> Vec<(u8, i32, String)> {
        list.iter().enumerate().map(|(i, &(side, score))| (side, score, format!("p{}", i + 1))).collect()
    }

    /// FUN_000fa0c0: a colour's sum against No Allegiance players one by one; equal best scores, or none
    /// above -1, a tie.
    #[test]
    fn deathmatch_titles() {
        // take D6: Blue 1, Red 0
        assert_eq!(title_dm(&slots(&[(3, 1), (4, 0)]), string), "BLUE WINS");
        // two Blue 1s against a No Allegiance 1: Blue's 2 wins
        assert_eq!(title_dm(&slots(&[(3, 1), (7, 1), (3, 1)]), string), "BLUE WINS");
        // a No Allegiance player alone, by name
        assert_eq!(title_dm(&slots(&[(3, 1), (7, 2)]), string), "P2 WINS");
        // two No Allegiance players at 2 are two groups: a tie
        assert_eq!(title_dm(&slots(&[(7, 2), (7, 2)]), string), "TIE GAME");
        // a colour at 2 against a No Allegiance player at 2
        assert_eq!(title_dm(&slots(&[(4, 2), (7, 2)]), string), "TIE GAME");
        // everyone at -1 or less: a tie; one at 0 beats them
        assert_eq!(title_dm(&slots(&[(7, -1), (7, -3)]), string), "TIE GAME");
        assert_eq!(title_dm(&slots(&[(7, -1), (7, 0)]), string), "P2 WINS");
        // the longest title
        let long = vec![(7, 5, "x".repeat(80))];
        assert_eq!(title_dm(&long, string).len(), DM_TITLE_MOST);
    }

    /// FUN_000f9f10: more rounds win, the squad numbered where both play it, the whole line upper-cased;
    /// equal rounds tie, with squad deathmatch's own string.
    #[test]
    fn squad_deathmatch_titles() {
        assert_eq!(title_sdm([2, 1], ["Brute Force", "Brute Force"], true, string), "BRUTE FORCE [1] WINS");
        assert_eq!(title_sdm([1, 2], ["Brute Force", "Seer Coven"], false, string), "SEER COVEN WINS");
        assert_eq!(title_sdm([1, 2], ["Brute Force", "Brute Force"], true, string), "BRUTE FORCE [2] WINS");
        assert_eq!(title_sdm([1, 1], ["Brute Force", "Seer Coven"], false, string), "TIE GAME (sdm)");
        assert_eq!(title_sdm([0, 0], ["A", "B"], false, string), "TIE GAME (sdm)");
    }

    /// A world the screen's `input` and `update` run in, the screen up: its root and, when `boxed`, the quit
    /// box's, each an entity with nothing else; returned with their ids.
    fn screen_up(boxed: bool) -> (World, Vec<Entity>) {
        let mut world = World::new();
        let mut nodes = vec![world.spawn_empty().id()];
        if boxed {
            nodes.push(world.spawn_empty().id());
        }
        world.insert_resource(Results { stage: Stage::Up, up: 1.0, root: Some(nodes[0]), boxed: nodes.get(1).copied(), ..default() });
        world.insert_resource(GameData(Game::empty(default())));
        world.insert_resource(CurrentMap("mp1".into()));
        world.insert_resource(profiles::Profiles::for_test(&[], None));
        world.init_resource::<Time<Real>>();
        world.init_resource::<ButtonInput<KeyCode>>();
        world.init_resource::<ButtonInput<MouseButton>>();
        world.init_resource::<Assets<Image>>();
        world.init_resource::<Assets<AudioSource>>();
        world.init_resource::<SoundCache>();
        world.init_resource::<mission::Fade>();
        world.init_resource::<slots::Slots>();
        world.init_resource::<stats::Stats>();
        world.init_resource::<script::Cutscenes>();
        world.init_resource::<GameRandom>();
        world.init_resource::<pause_menu::PauseMenu>();
        world.init_resource::<squad_menu::SquadMenu>();
        world.init_resource::<NextState<AppState>>();
        (world, nodes)
    }

    /// Whether the cut to black is up (`cut`'s node).
    fn black(world: &mut World) -> bool {
        world.query::<(&Name, &BackgroundColor)>().iter(world).any(|(n, c)| n.as_str() == "results cut" && c.0 == Color::BLACK)
    }

    /// #925: A, X, Y and the quit box's A cut to black on the press's frame, then go once the black has stood
    /// its time: A's at once (the frame after it shows), X's and Y's page after `PAGE_AFTER`, the quit box's
    /// main menu after take07's 0.2 s (black 31.200 to 31.400 s). In frames at the capture's 15 a second and
    /// at 60.
    #[test]
    fn a_press_cuts_to_black_on_its_own_frame() {
        use bevy::ecs::system::RunSystemOnce;
        use std::time::Duration;
        // (the key, whether the quit box is up, and the black's frames at 15 and at 60 a second, the press's the
        // first)
        let cases = [(KeyCode::Enter, false, [2, 2]), (KeyCode::KeyR, false, [8, 29]), (KeyCode::KeyQ, false, [8, 29]),
                     (KeyCode::Enter, true, [3, 12])];
        for (key, boxed, frames) in cases {
            for (fps, want) in [15.0_f64, 60.0].into_iter().zip(frames) {
                let (mut world, nodes) = screen_up(boxed);
                world.resource_mut::<ButtonInput<KeyCode>>().press(key);
                // one frame of the screen's two schedules; whether the front end has been asked for
                let frame = |world: &mut World| {
                    // (rounded up to a nanosecond, so that the steps' sum never falls short of a whole duration)
                    world.resource_mut::<Time<Real>>().advance_by(Duration::from_nanos((1e9 / fps).ceil() as u64));
                    world.run_system_once(input).expect("input");
                    world.run_system_once(update).expect("update");
                    matches!(world.resource::<NextState<AppState>>(), NextState::Pending(AppState::Menu))
                };
                assert!(!frame(&mut world), "{key:?} at {fps}: the black is shown before anything goes");
                assert!(black(&mut world), "{key:?} at {fps}: black on the press's frame");
                assert!(nodes.iter().all(|&e| world.get_entity(e).is_err()), "{key:?} at {fps}: the screen and box gone");
                let mut shown = 2;
                while !frame(&mut world) {
                    shown += 1;
                    assert!(shown < 100, "{key:?} at {fps}: the front end is never asked for");
                }
                assert_eq!(shown, want, "{key:?} at {fps}: frames of black up to the one that leaves");
            }
        }
    }

    /// The accuracy column: hits over rounds, at most 100, 0 with no shots; printed `%3.0f%%`.
    #[test]
    fn accuracy_is_hits_over_rounds() {
        let text = |f, h| format!("{:3.0}%", accuracy(f, h));
        assert_eq!(text(0, 0), "  0%");
        assert_eq!(text(25, 23), " 92%");
        assert_eq!(text(10, 30), "100%", "pellets: more hits than rounds");
    }

    /// The mission end screen's keys and pad buttons (`pressed`): A Enter or Space or the pad's A, B Esc
    /// or Backspace or B, X R or X, Y Q or Y, a pad's with the pad it came from; nothing else.
    #[test]
    fn buttons_from_keys_and_pads() {
        use bevy::ecs::system::SystemState;
        let mut world = World::new();
        let pad = world.spawn(Gamepad::default()).id();
        let mut state: SystemState<Query<(Entity, &Gamepad)>> = SystemState::new(&mut world);
        let mut keys = ButtonInput::<KeyCode>::default();
        for (code, want) in [(KeyCode::Enter, Some(Button::A)), (KeyCode::NumpadEnter, Some(Button::A)), (KeyCode::Space, Some(Button::A)),
                             (KeyCode::Escape, Some(Button::B)), (KeyCode::Backspace, Some(Button::B)), (KeyCode::KeyR, Some(Button::X)),
                             (KeyCode::KeyQ, Some(Button::Y)), (KeyCode::KeyW, None)] {
            keys.reset_all();
            keys.press(code);
            assert_eq!(pressed(&keys, &state.get(&world)), want.map(|b| (b, None)), "{code:?}");
        }
        keys.reset_all();
        for (button, want) in [(GamepadButton::South, Button::A), (GamepadButton::East, Button::B), (GamepadButton::West, Button::X),
                               (GamepadButton::North, Button::Y)] {
            let mut gamepad = world.get_mut::<Gamepad>(pad).unwrap();
            gamepad.digital_mut().reset_all();
            gamepad.digital_mut().press(button);
            assert_eq!(pressed(&keys, &state.get(&world)), Some((want, Some(pad))), "{button:?}");
        }
    }

    /// `count`'s rule (spec §7 Q2): at the time limit the top score above 0 counts, and a colour's
    /// team-mate at the top or at the score limit counts on the team's sum; a lost match, or one with no
    /// score, adds nothing; squad deathmatch's counts by the rounds.
    #[test]
    fn matches_won_counts() {
        // (the player on `sides[0]`, the bots on the others: Blue 3, Red 4)
        let scored = |sides: &[u8], scores: &[i32]| {
            let mut s = crate::slots::tests::slots(sides);
            for (slot, &score) in s.list.iter_mut().zip(scores) {
                slot.score = score;
            }
            s
        };
        let dm = |limit: Option<u32>, slots: &slots::Slots| {
            let mut tally = Tally::default();
            count(&mut tally, false, [0; 2], limit, slots, 0, 7);
            (tally.total.dm_matches_won, tally.characters.iter().find(|c| c.0 == 7).map_or(0, |c| c.1.dm_matches_won))
        };
        // the time limit (no score at the limit): the top score counts, under the character's key too
        assert_eq!(dm(Some(10), &scored(&[3, 4], &[4, 2])), (1, 1), "a time-limit win");
        assert_eq!(dm(None, &scored(&[3, 4], &[4, 2])), (1, 1), "no score limit");
        // a colour's team-mate wins on the team's sum, whatever the player's own score
        let team = scored(&[3, 3, 4], &[0, 5, 3]);
        assert_eq!(dm(Some(5), &team), (1, 1), "the team at the score limit");
        assert_eq!(dm(Some(10), &team), (1, 1), "the team on top at the time limit");
        // lost: the other side at the score limit, on top at the time limit, or nobody scored
        assert_eq!(dm(Some(5), &scored(&[3, 4], &[2, 5])), (0, 0), "the other side at the score limit");
        assert_eq!(dm(Some(10), &scored(&[3, 4], &[2, 5])), (0, 0), "the other side on top");
        assert_eq!(dm(Some(10), &scored(&[3, 4], &[0, 0])), (0, 0), "nobody scored");
        // squad deathmatch: more rounds than the other team, a level score none
        let none = slots::Slots::default();
        for (rounds, won) in [([2, 1], 1), ([1, 2], 0), ([1, 1], 0)] {
            let mut tally = Tally::default();
            count(&mut tally, true, rounds, Some(2), &none, 0, 7);
            assert_eq!((tally.total.sdm_matches_won, tally.characters.len()), (won, 0), "{rounds:?}");
        }
    }

    /// A bot's counts add up by its character; the presses' hook reads its list.
    #[test]
    fn bots_counts_and_presses() {
        let who = Who::Npc(5, 77);
        tally(who, 2, 0);
        tally(who, 1, 1);
        assert_eq!(shots(who), (3, 1));
        assert_eq!(shots(Who::Npc(6, 77)), (0, 0));
        assert_eq!(read_presses("a@1; b@2.5,x@3;q@4;y@y"), [(Button::A, 1.0), (Button::B, 2.5), (Button::X, 3.0)]);
    }
}
