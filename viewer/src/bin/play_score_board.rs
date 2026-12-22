//! The live Current Score menus (#808, viewer/docs/play/score-board.md). The game keeps running
//! under these menus. Only the requesting player's input is locked. The rows, ranks, team lines and
//! the text line are the results screen's too (#217, play_results.rs: the same score controller's
//! columns, FUN_000fa9f0).

use super::*;
use super::fonts::{record_text, Across};
use super::mission::endmenu;
use bf_viewer::bf::menus::MenuStyle;
use std::sync::atomic::{AtomicBool, Ordering};
use bevy::ecs::system::SystemParam;

/// The deathmatch menu h_ebb7c7d6, and the squad deathmatch menu h_e3976152
/// (FUN_000fa980, the controller's open).
const DM: u32 = 0xEBB7_C7D6;
/// The squad deathmatch menu h_e3976152 (FUN_000fa980).
const SDM: u32 = 0xE397_6152;
/// The one-view corner (185, 138) on the 640 x 480 screen (0x1012e0;
/// D2a and #358 take10). The safe view is 408 high, allowing eight rows (FUN_000f9580).
const CORNER: Vec2 = Vec2::new(185.0, 138.0);
/// The title item h_1e45a760 retains its data text (0xfa9f0).
const TITLE: u32 = 0x1E45_A760;
/// The rank item h_01b695d3 (0xfa9f0, 0xf99a0).
const RANK: u32 = 0x01B6_95D3;
/// The name item h_fb19d5fe (0xfa9f0).
const NAME: u32 = 0xFB19_D5FE;
/// The score item h_f2847be5 (0xf9910, field 0).
const SCORE: u32 = 0xF284_7BE5;
/// The deaths item h_06880ef5 (0xf9910, field 2).
const DEATHS: u32 = 0x0688_0EF5;
/// The kills item h_f2891b19 (0xf9910, field 1).
const KILLS: u32 = 0xF289_1B19;
/// The blank team item h_f5458a76 (0xfa9f0).
const TEAM: u32 = 0xF545_8A76;
/// The team lines h_e5c4db4e and h_fecd8af4 (FUN_000f9e10).
const TEAMS: [u32; 2] = [0xE5C4_DB4E, 0xFECD_8AF4];
/// The controller refills at each half second of open time (0xfaf80).
const REFRESH: f32 = 0.5;
/// Normal 153 209 251, own player white, and unused red (FUN_000fa4d0).
const COLOURS: [Color; 3] = [
    Color::srgb(153.0 / 255.0, 209.0 / 255.0, 251.0 / 255.0),
    Color::WHITE,
    Color::srgb(251.0 / 255.0, 100.0 / 255.0, 100.0 / 255.0),
];
/// The empty rank and team headers h_f1dc8628 and h_0c07b477 (0xfa9f0).
const RANK_HEADER: u32 = 0xF1DC_8628;
/// The empty team header h_0c07b477 (0xfa9f0).
const TEAM_HEADER: u32 = 0x0C07_B477;
/// The player header h_1303cb30 (0xfa9f0).
const NAME_HEADER: u32 = 0x1303_CB30;
/// The score header h_02ee681e (0xfa9f0).
const SCORE_HEADER: u32 = 0x02EE_681E;
/// The deaths header h_fe174f72 (0xfa9f0).
const DEATHS_HEADER: u32 = 0xFE17_4F72;
/// The kills header h_02e308e2 (0xfa9f0).
const KILLS_HEADER: u32 = 0x02E3_08E2;
/// The full-view row limit (FUN_000f9580, safe view over 240 high).
const MAX_ROWS: usize = 8;
/// Whether the board holds the player's input, read by the game's input locks.
static OPEN: AtomicBool = AtomicBool::new(false);

/// Whether the board is up.
pub fn is_open() -> bool {
    OPEN.load(Ordering::Relaxed)
}

/// One player slot's numbers and display name.
#[derive(Clone, Debug)]
pub(super) struct Row {
    /// The slot's name (`slots::Slot::display_name`: the profile's, or a bot's character's, #887).
    pub name: String,
    /// The slot's own score.
    pub score: i32,
    /// The slot's kills.
    pub kills: i32,
    /// The slot's deaths.
    pub deaths: i32,
    /// Whether this is the local player.
    pub own: bool,
}

impl Row {
    /// A slot's row, the player's named `profile` (a bot's by its character, #887).
    pub(super) fn of(s: &slots::Slot, profile: &str) -> Row {
        Row { name: s.display_name(profile), score: s.score, kills: s.kills, deaths: s.deaths, own: s.bot.is_none() }
    }
}

/// The menu's clock, rendered root and optional test input.
#[derive(Resource, Default)]
struct Board {
    /// Seconds since opening.
    held: f32,
    /// Last rendered half-second.
    tick: u32,
    /// The current screen root.
    root: Option<Entity>,
    /// Which menu is shown.
    menu: Option<u32>,
    /// Test opening time, duration and simulated closing key.
    test: Option<(f32, f32, String)>,
    /// Whether the test has opened the board.
    tested: bool,
    /// The test's keyboard press, released on the next frame.
    test_key_held: Option<KeyCode>,
    /// Whether to log each fill.
    log: bool,
}

/// Draw after the match and slots have credited the frame, without reordering Update.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct ScoreUpdate;

/// The board's inputs, borrowed by the existing objectives controls system.
#[derive(SystemParam)]
pub(super) struct Controls<'w> {
    board: ResMut<'w, Board>,
    data: Res<'w, GameData>,
    map: Res<'w, CurrentMap>,
    mode: Option<Res<'w, Mode>>,
    rules: Option<Res<'w, match_rules::Rules>>,
    state: Option<Res<'w, match_rules::Match>>,
}

/// Install the board's own schedule after the slots' update.
pub fn plugin(app: &mut App) {
    app.init_resource::<Board>();
    app.init_schedule(ScoreUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_after(slots::SlotsUpdate, ScoreUpdate);
    app.add_systems(ScoreUpdate, draw.run_if(in_state(AppState::Playing)));
}

/// Read BF_TEST_SCORE=<s>[,<open s>[,<key>]] and BF_SCORE_LOG=1 at the map's start.
/// Keys are backspace, escape, pad-back and pad-b.
pub(super) fn begin(commands: &mut Commands) {
    OPEN.store(false, Ordering::Relaxed);
    let hook = std::env::var("BF_TEST_SCORE").unwrap_or_default();
    let parts: Vec<_> = hook.split(',').map(str::trim).collect();
    let key = parts.get(2).copied().unwrap_or("backspace");
    let key = if matches!(key, "backspace" | "escape" | "pad-back" | "pad-b") { key } else {
        eprintln!("BF_TEST_SCORE: unknown closing key {key:?}, using backspace");
        "backspace"
    };
    commands.insert_resource(Board {
        test: parts.first().and_then(|s| s.parse().ok()).map(|at| (
            at, parts.get(1).and_then(|s| s.parse().ok()).unwrap_or(2.0), key.to_string(),
        )),
        log: std::env::var("BF_SCORE_LOG").is_ok(),
        ..default()
    });
}

/// Release the lock at map exit. end_play owns the screen's despawn.
pub(super) fn end(commands: &mut Commands) {
    OPEN.store(false, Ordering::Relaxed);
    commands.insert_resource(Board::default());
}

/// Choose a board only on a multiplayer map with match rules.
fn kind(data: &GameData, map: &CurrentMap, mode: Option<&Mode>, rules: Option<&match_rules::Rules>) -> Option<u32> {
    if !damage::multiplayer_map(&data.0, &map.0) {
        return None;
    }
    let rules = rules?;
    if mode.is_some_and(|m| m.deathmatch) {
        Some(DM)
    } else if match_rules::squad_rounds(rules, mode) {
        Some(SDM)
    } else {
        None
    }
}

/// Whether the board should be open after this frame's presses.
fn next_open(open: bool, blocked: bool, back: bool, close: bool, test: bool) -> bool {
    if open { !blocked && !back && !close } else { !blocked && (back || test) }
}

/// Toggle on Back and take the frame's presses, after the other menus have read them.
pub(super) fn input(ctx: &mut Controls, keys: &mut ButtonInput<KeyCode>, mouse: &mut ButtonInput<MouseButton>,
                   pads: &mut Query<&mut Gamepad>, time: &Time, player: &Player, test_map: bool) {
    let Controls { board, data, map, mode, rules, state } = ctx;
    if let Some(key) = board.test_key_held.take() {
        keys.release(key);
    }
    let dt = if std::env::var("BF_CAPTURE").is_ok() { capture_step() } else { time.delta_secs() };
    let menu = kind(&data, &map, mode.as_deref(), rules.as_deref());
    let blocked = test_map || menu.is_none() || script::in_cutscene() || paused_by_other(0) || state.as_ref().is_some_and(|m| m.over);
    let test_open = !board.tested && board.test.as_ref().is_some_and(|(at, _, _)| player.sim_time >= *at);
    let test_key = board.test.as_ref().filter(|(_, duration, _)| is_open() && board.tested && board.held >= *duration)
        .map(|(_, _, key)| key.clone());
    let test_pad = match test_key.as_deref() {
        Some("backspace") => { keys.press(KeyCode::Backspace); board.test_key_held = Some(KeyCode::Backspace); None }
        Some("escape") => { keys.press(KeyCode::Escape); board.test_key_held = Some(KeyCode::Escape); None }
        Some("pad-back") => Some(GamepadButton::Select),
        Some("pad-b") => Some(GamepadButton::East),
        _ => None,
    };
    let pad = |button| test_pad == Some(button) || pads.iter().any(|p| p.just_pressed(button));
    let back = keys.just_pressed(KeyCode::Backspace) || pad(GamepadButton::Select);
    let close = keys.just_pressed(KeyCode::Escape) || pad(GamepadButton::East);
    if is_open() {
        board.held += dt;
        if !next_open(true, blocked, back, close, test_open) {
            if board.log {
                println!("t {:.2}: score board close", player.sim_time);
            }
            OPEN.store(false, Ordering::Relaxed);
            board.menu = None;
        }
        endmenu::clear_presses(keys, mouse, pads);
    } else if next_open(false, blocked, back, close, test_open) {
        board.tested |= test_open;
        board.held = 0.0;
        board.tick = 0;
        board.menu = menu;
        OPEN.store(true, Ordering::Relaxed);
        endmenu::clear_presses(keys, mouse, pads);
    }
}

/// The ranked rows, sorted stably by score (FUN_000f9510 and FUN_000f9580). A built-in profile keeps its own name in Reloaded,
/// as chosen by the product owner; the game would use PLAYER n for a built-in. A bot's row is its character's name,
/// numbered where it repeats (#887, the product owner's; the game has no bots: `slots::Slot::display_name`).
fn rows(slots: &slots::Slots, stats: &stats::Stats, profile: &str, squad: bool) -> Vec<(usize, Row)> {
    let list = if !squad && !slots.list.is_empty() {
        slots.list.iter().map(|s| Row::of(s, profile)).collect::<Vec<_>>()
    } else {
        let s = stats.slot.total;
        vec![Row { name: profile.to_string(), score: s.score, kills: s.kills, deaths: s.deaths, own: true }]
    };
    ranked(list, |r| r.score)
}

/// Sort by `score`, preserving slot order on ties, and assign competition ranks (0xf99a0): the
/// board's rows and the results screen's (#217, play_results.rs), which carry more.
pub(super) fn ranked<T>(mut list: Vec<T>, score: impl Fn(&T) -> i32) -> Vec<(usize, T)> {
    list.sort_by(|a, b| score(b).cmp(&score(a)));
    let mut rank = 0;
    let mut previous = None;
    list.into_iter().enumerate().map(|(i, row)| {
        if previous != Some(score(&row)) {
            rank = i + 1;
            previous = Some(score(&row));
        }
        (rank, row)
    }).collect()
}

/// A column's meaning by item hash. The results screens can add their own kinds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Column {
    /// Competition rank.
    Rank,
    /// Player name.
    Name,
    /// Personal score.
    Score,
    /// Personal deaths.
    Deaths,
    /// Personal kills.
    Kills,
    /// The board's empty team column.
    Team,
}

impl Column {
    /// Identify a menu item by its hash.
    pub(super) fn from_hash(hash: u32) -> Option<Self> {
        match hash {
            RANK => Some(Self::Rank), NAME => Some(Self::Name), SCORE => Some(Self::Score),
            DEATHS => Some(Self::Deaths), KILLS => Some(Self::Kills), TEAM => Some(Self::Team),
            _ => None,
        }
    }

    /// The column's header string id, which the controller supplies (0xfa9f0): the data gives the
    /// columns no text.
    pub(super) fn header(self) -> u32 {
        match self {
            Self::Rank => RANK_HEADER,
            Self::Team => TEAM_HEADER,
            Self::Name => NAME_HEADER,
            Self::Score => SCORE_HEADER,
            Self::Deaths => DEATHS_HEADER,
            Self::Kills => KILLS_HEADER,
        }
    }

    /// One row's value in this column. 0xf9910 caps values over 9,999,999 at ">9999999".
    pub(super) fn value(self, rank: usize, row: &Row) -> String {
        let number = |n: i32| if n > 9_999_999 { ">9999999".to_string() } else { n.to_string() };
        match self {
            Self::Rank => format!("{rank}."),
            Self::Name => row.name.clone(),
            Self::Score => number(row.score),
            Self::Deaths => number(row.deaths),
            Self::Kills => number(row.kills),
            Self::Team => String::new(),
        }
    }
}

/// Team lines in descending rounds order, with team zero first on a tie (FUN_000f9e10).
/// The tab moves the pen to the next multiple of 50 screen units.
pub(super) fn team_lines(rounds: [u32; 2], squads: [Option<usize>; 2], name: impl Fn(usize) -> String) -> [String; 2] {
    let order = if rounds[1] > rounds[0] { [1, 0] } else { [0, 1] };
    order.map(|i| {
        let Some(squad) = squads[i] else { return String::new() };
        let suffix = if squads[0] == squads[1] { format!("  ({})", i + 1) } else { String::new() };
        format!("{}\t{}{suffix}", rounds[i], name(squad))
    })
}

/// Draw one text line using the item's alignment and shadow, from the menu's `corner`, in `colours`
/// (the board's `COLOURS`; a `^cN` in the text picks one).
#[allow(clippy::too_many_arguments)]
pub(super) fn line(commands: &mut Commands, screen: Entity, corner: Vec2, colours: &[Color], item: &bf_viewer::bf::menus::MenuItem, style: &MenuStyle,
                   text: &str, dy: f32) {
    let (x, across) = match style.align.0 {
        1 => (corner.x + item.at.x + item.size.x, Across::Right),
        2 => (corner.x + item.at.x + item.size.x / 2.0, Across::Centre),
        _ => (corner.x + item.at.x, Across::Left),
    };
    let record = fonts::record_of(style);
    let y = corner.y + item.at.y + dy + if style.align.1 == 2 { ((item.size.y - record.height()) * 0.5).floor() } else { 0.0 };
    let shadow = style.edge.map(|c| Color::srgba_u8(c[0], c[1], c[2], c[3]));
    commands.spawn((record_text(text, x, y, record, colours.to_vec(), shadow, across), ChildOf(screen)));
}

/// Rebuild the menu at the open and each half second of its own clock.
#[allow(clippy::too_many_arguments)]
fn draw(mut commands: Commands, mut board: ResMut<Board>, data: Res<GameData>, slots: Res<slots::Slots>,
        stats: Res<stats::Stats>, profiles: Res<profiles::Profiles>, state: Option<Res<match_rules::Match>>,
        rules: Option<Res<match_rules::Rules>>, player: Option<Res<Player>>) {
    if is_open() && (script::in_cutscene() || state.as_ref().is_some_and(|m| m.over)) {
        OPEN.store(false, Ordering::Relaxed);
        board.menu = None;
        if board.log {
            println!("t {:.2}: score board close (match transition)", player.as_ref().map_or(0.0, |p| p.sim_time));
        }
    }
    let Some(id) = board.menu.filter(|_| is_open()) else {
        if let Some(root) = board.root.take() { commands.entity(root).despawn(); }
        return;
    };
    let tick = ((board.held + 0.00001) / REFRESH).floor() as u32;
    if board.root.is_some() && board.tick == tick { return }
    if let Some(root) = board.root.take() { commands.entity(root).despawn(); }
    board.tick = tick;
    let game = &data.0;
    let Some(menu) = game.menus.menus.get(&id) else { return };
    let (root, screen) = endmenu::root(&mut commands, "Current Score", 30);
    board.root = Some(root);
    let squad = id == SDM;
    let profile = profiles::Profiles::shown_name(profiles.current(), &game.strings);
    let rows = rows(&slots, &stats, &profile, squad);
    let teams = if squad {
        team_lines(state.as_ref().map_or([0; 2], |m| m.rounds), rules.as_ref().map_or([None; 2], |r| r.squads),
                   |i| round_banner::squad_name(game, i))
    } else { [String::new(), String::new()] };
    let mut log = Vec::new();
    for item in &menu.items {
        let Some(style) = game.menus.styles.get(&item.style) else { continue };
        if item.name == TITLE {
            if let bf_viewer::bf::menus::ItemKind::Text(id) = item.kind {
                line(&mut commands, screen, CORNER, &COLOURS, item, style, game.strings.get(&id).map_or("", String::as_str), 0.0);
            }
        } else if let Some(i) = TEAMS.iter().position(|h| *h == item.name) {
            line(&mut commands, screen, CORNER, &COLOURS, item, style, &teams[i], 0.0);
        } else if let Some(column) = Column::from_hash(item.name) {
            // The controller supplies these headers; the data only supplies the title.
            let header = game.strings.get(&column.header()).map_or("", String::as_str);
            line(&mut commands, screen, CORNER, &COLOURS, item, style, header, 0.0);
            for (i, (rank, row)) in rows.iter().take(MAX_ROWS).enumerate() {
                let value = column.value(*rank, row);
                let text = format!("^c{}{}", if row.own { 1 } else { 0 }, value);
                line(&mut commands, screen, CORNER, &COLOURS, item, style, &text, (i + 1) as f32 * fonts::record_of(style).height());
            }
        }
    }
    if board.log {
        if squad {
            log.extend(teams.iter().filter(|s| !s.is_empty()).cloned());
        }
        log.push(if squad { "Player | Kills:" } else { "Player | Score: | Deaths:" }.to_string());
        for (rank, r) in &rows {
            log.push(if squad { format!("{rank}. {} {}", r.name, r.kills) }
                     else { format!("{rank}. {} {} {}", r.name, r.score, r.deaths) });
        }
        println!("t {:.2}: score board ({}) {}: {}", player.as_ref().map_or(0.0, |p| p.sim_time),
                 if squad { "sdm" } else { "dm" }, if tick == 0 { "fill" } else { "refill" }, log.join(" | "));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #887: the rows' names are the profile's and each bot's character, numbered where two bots play
    /// it; the player's own character takes no number.
    #[test]
    fn rows_name_slots_by_their_characters() {
        let bot = |slot: usize, name: &str| play_bots::SlotBot {
            slot, kind: squad_type(0), name: name.into(), number: None, color: match_rules::NO_ALLEGIANCE, difficulty: None,
        };
        let mut bots = [bot(1, "Flint"), bot(2, "Tex"), bot(3, "Flint")];
        play_bots::number_bots(&mut bots);
        let squad = Squad(bots.iter().map(play_bots::slot_bot).collect());
        let made: Vec<_> = bots.iter().cloned().enumerate().collect();
        // (the player plays Tex, as bot 2 does)
        let slots = slots::Slots::begin(true, &Player::new(0), &squad, &made);
        let shown = rows(&slots, &stats::Stats::default(), "DEFAULT", false);
        assert_eq!(shown.iter().map(|(_, r)| (r.name.as_str(), r.own)).collect::<Vec<_>>(),
                   [("DEFAULT", true), ("Flint (1)", false), ("Tex", false), ("Flint (2)", false)]);
    }

    /// Ties keep slot order and skip ranks, including below zero.
    #[test]
    fn ranks_use_strictly_higher_scores() {
        let row = |name: &str, score| Row { name: name.into(), score, kills: 0, deaths: 0, own: false };
        let rows = ranked(vec![row("a", -1), row("b", 2), row("c", 2), row("d", 0)], |r| r.score);
        assert_eq!(rows.iter().map(|(rank, r)| (*rank, r.name.as_str())).collect::<Vec<_>>(),
                   [(1, "b"), (1, "c"), (3, "d"), (4, "a")]);
    }

    /// The columns display their own fields, with the game's positive cap.
    #[test]
    fn column_values() {
        let row = Row { name: "DEFAULT".into(), score: -1, kills: 10_000_000, deaths: 2, own: true };
        assert_eq!(Column::Rank.value(3, &row), "3.");
        assert_eq!(Column::Name.value(3, &row), "DEFAULT");
        assert_eq!(Column::Score.value(3, &row), "-1");
        assert_eq!(Column::Deaths.value(3, &row), "2");
        assert_eq!(Column::Kills.value(3, &row), ">9999999");
        assert_eq!(Column::Team.value(3, &row), "");
    }

    /// Opening is blocked under other menus, and only Back or B closes an open board.
    #[test]
    fn toggle_rules() {
        assert!(next_open(false, false, true, false, false));
        assert!(!next_open(false, true, true, false, true));
        assert!(!next_open(false, false, false, true, false));
        assert!(next_open(true, false, false, false, false));
        assert!(!next_open(true, false, true, false, false));
        assert!(!next_open(true, false, false, true, false));
        assert!(!next_open(true, true, false, false, false));
    }

    /// Team order and suffixes follow the board's rules.
    #[test]
    fn team_order() {
        assert_eq!(team_lines([1, 2], [Some(0), Some(0)], |_| "Brute Force".into()),
                   ["2\tBrute Force  (2)", "1\tBrute Force  (1)"]);
        assert_eq!(team_lines([0, 0], [Some(0), None], |_| "A".into()), ["0\tA", ""]);
    }
}
