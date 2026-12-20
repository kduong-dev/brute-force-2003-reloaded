//! The live Current Score menus (#808, viewer/docs/play/score-board.md). The game keeps running
//! under these menus. Only the requesting player's input is locked.

use super::*;
use super::fonts::{record_text, Across};
use super::mission::endmenu;
use bf_viewer::bf::menus::MenuStyle;
use std::sync::atomic::{AtomicBool, Ordering};

/// The deathmatch and squad deathmatch menu hashes from game-options.
const DM: u32 = 0xEBB7_C7D6;
/// The squad deathmatch menu hash.
const SDM: u32 = 0xE397_6152;
/// The one-view menu corner on the game's 640 by 480 screen.
const CORNER: Vec2 = Vec2::new(185.0, 138.0);
/// The title item in both menus.
const TITLE: u32 = 0x1E45_A760;
/// The rank and name items in both menus.
const RANK: u32 = 0x01B6_95D3;
/// The player name item.
const NAME: u32 = 0xFB19_D5FE;
/// The score, deaths, and kills items.
const SCORE: u32 = 0xF284_7BE5;
/// The deaths item.
const DEATHS: u32 = 0x0688_0EF5;
/// The squad deathmatch kills item.
const KILLS: u32 = 0xF289_1B19;
/// The blank team column on the deathmatch board.
const TEAM: u32 = 0xF545_8A76;
/// The two squad lines, in menu order.
const TEAMS: [u32; 2] = [0xE5C4_DB4E, 0xFECD_8AF4];
/// The board's refresh interval in seconds, from the controller.
const REFRESH: f32 = 0.5;
/// The game's normal, own-player and unused red text colours.
const COLOURS: [Color; 3] = [
    Color::srgb(153.0 / 255.0, 209.0 / 255.0, 251.0 / 255.0),
    Color::WHITE,
    Color::srgb(251.0 / 255.0, 100.0 / 255.0, 100.0 / 255.0),
];
/// Whether the board holds the player's input, read by the game's input locks.
static OPEN: AtomicBool = AtomicBool::new(false);

/// Whether the board is up.
pub fn is_open() -> bool {
    OPEN.load(Ordering::Relaxed)
}

/// The board's input runs after objectives and before the pause menu.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct ScoreControls;

/// One player slot's numbers and display name.
#[derive(Clone, Debug)]
struct Row {
    /// The profile name or PLAYER n.
    name: String,
    /// The slot's own score.
    score: i32,
    /// The slot's kills.
    kills: i32,
    /// The slot's deaths.
    deaths: i32,
    /// Whether this is the local player.
    own: bool,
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

/// Install the board without holding any of the world's pause bits.
pub fn plugin(app: &mut App) {
    app.init_resource::<Board>()
        .add_systems(OnEnter(AppState::Playing), configure)
        .add_systems(OnExit(AppState::Playing), reset)
        .add_systems(PreUpdate, input.in_set(ScoreControls).after(objectives::ObjectivesControls).run_if(in_state(AppState::Playing)))
        .add_systems(Update, draw.run_if(in_state(AppState::Playing)));
}

/// Read BF_TEST_SCORE and BF_SCORE_LOG as the map starts.
fn configure(mut board: ResMut<Board>) {
    let hook = std::env::var("BF_TEST_SCORE").unwrap_or_default();
    let parts: Vec<_> = hook.split(',').map(str::trim).collect();
    *board = Board {
        test: parts.first().and_then(|s| s.parse().ok()).map(|at| (
            at, parts.get(1).and_then(|s| s.parse().ok()).unwrap_or(2.0),
            parts.get(2).unwrap_or(&"backspace").to_string(),
        )),
        log: std::env::var("BF_SCORE_LOG").is_ok(),
        ..default()
    };
}

/// Leaving a map releases the input lock and removes the screen.
fn reset(mut commands: Commands, mut board: ResMut<Board>) {
    OPEN.store(false, Ordering::Relaxed);
    if let Some(root) = board.root.take() {
        commands.entity(root).despawn();
    }
    *board = Board::default();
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

/// Toggle on Back, close on B or Escape, and take every press while the menu is up.
#[allow(clippy::too_many_arguments)]
fn input(mut board: ResMut<Board>, mut keys: ResMut<ButtonInput<KeyCode>>, mut mouse: ResMut<ButtonInput<MouseButton>>,
         mut pads: Query<&mut Gamepad>, time: Res<Time>, player: Option<Res<Player>>, data: Res<GameData>, map: Res<CurrentMap>,
         mode: Option<Res<Mode>>, rules: Option<Res<match_rules::Rules>>, state: Option<Res<match_rules::Match>>) {
    if let Some(key) = board.test_key_held.take() {
        keys.release(key);
    }
    let dt = if std::env::var("BF_CAPTURE").is_ok() { capture_step() } else { time.delta_secs() };
    let menu = kind(&data, &map, mode.as_deref(), rules.as_deref());
    let blocked = menu.is_none() || script::in_cutscene() || paused_by_other(0) || state.as_ref().is_some_and(|m| m.over);
    let test_open = !board.tested && board.test.as_ref().is_some_and(|(at, _, _)| player.as_ref().is_some_and(|p| p.sim_time >= *at));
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
        if blocked || back || close {
            if board.log {
                println!("t {:.2}: score board close", player.as_ref().map_or(0.0, |p| p.sim_time));
            }
            OPEN.store(false, Ordering::Relaxed);
            board.menu = None;
        }
        endmenu::clear_presses(&mut keys, &mut mouse, &mut pads);
    } else if !blocked && (back || test_open) {
        board.tested |= test_open;
        board.held = 0.0;
        board.tick = 0;
        board.menu = menu;
        OPEN.store(true, Ordering::Relaxed);
        endmenu::clear_presses(&mut keys, &mut mouse, &mut pads);
    }
}

/// The ranked rows, sorted stably by score. A built-in profile keeps its own name in Reloaded,
/// as chosen by the product owner; the game would use PLAYER n for a built-in.
fn rows(slots: &slots::Slots, stats: &stats::Stats, profile: &str, squad: bool) -> Vec<(usize, Row)> {
    let mut list = if !squad && !slots.list.is_empty() {
        slots.list.iter().enumerate().map(|(i, s)| Row {
            name: if i == 0 { profile.to_string() } else { format!("PLAYER {}", i + 1) },
            score: s.score, kills: s.kills, deaths: s.deaths, own: i == 0,
        }).collect::<Vec<_>>()
    } else {
        let s = stats.slot.total;
        vec![Row { name: profile.to_string(), score: s.score, kills: s.kills, deaths: s.deaths, own: true }]
    };
    list.sort_by(|a, b| b.score.cmp(&a.score));
    let mut rank = 0;
    let mut previous = None;
    list.into_iter().enumerate().map(|(i, row)| {
        if previous != Some(row.score) {
            rank = i + 1;
            previous = Some(row.score);
        }
        (rank, row)
    }).collect()
}

/// A column's meaning by item hash. The results screens can add their own kinds.
#[derive(Clone, Copy)]
enum Column {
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
    fn from_hash(hash: u32) -> Option<Self> {
        match hash {
            RANK => Some(Self::Rank), NAME => Some(Self::Name), SCORE => Some(Self::Score),
            DEATHS => Some(Self::Deaths), KILLS => Some(Self::Kills), TEAM => Some(Self::Team),
            _ => None,
        }
    }

    /// One row's value in this column.
    fn value(self, rank: usize, row: &Row) -> String {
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

/// Team lines in descending rounds order, with team zero first on a tie.
fn team_lines(rounds: [u32; 2], squads: [Option<usize>; 2], name: impl Fn(usize) -> String) -> [String; 2] {
    let order = if rounds[1] > rounds[0] { [1, 0] } else { [0, 1] };
    order.map(|i| {
        let Some(squad) = squads[i] else { return String::new() };
        let suffix = if squads[0] == squads[1] { format!("  ({})", i + 1) } else { String::new() };
        format!("{}\t{}{suffix}", rounds[i], name(squad))
    })
}

/// Draw one text line using the item's alignment, colour and shadow.
fn line(commands: &mut Commands, screen: Entity, item: &bf_viewer::bf::menus::MenuItem, style: &MenuStyle, text: &str, dy: f32) {
    let (x, across) = match style.align.0 {
        1 => (CORNER.x + item.at.x + item.size.x, Across::Right),
        2 => (CORNER.x + item.at.x + item.size.x / 2.0, Across::Centre),
        _ => (CORNER.x + item.at.x, Across::Left),
    };
    let record = fonts::record_of(style);
    let y = CORNER.y + item.at.y + dy + if style.align.1 == 2 { ((item.size.y - record.height()) * 0.5).floor() } else { 0.0 };
    let shadow = style.edge.map(|c| Color::srgba_u8(c[0], c[1], c[2], c[3]));
    commands.spawn((record_text(text, x, y, record, COLOURS.to_vec(), shadow, across), ChildOf(screen)));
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
    let rows = rows(&slots, &stats, &profiles.current().name, squad);
    let teams = if squad {
        team_lines(state.as_ref().map_or([0; 2], |m| m.rounds), rules.as_ref().map_or([None; 2], |r| r.squads),
                   |i| round_banner::squad_name(game, i))
    } else { [String::new(), String::new()] };
    let mut log = Vec::new();
    for item in &menu.items {
        let Some(style) = game.menus.styles.get(&item.style) else { continue };
        if item.name == TITLE {
            if let bf_viewer::bf::menus::ItemKind::Text(id) = item.kind {
                line(&mut commands, screen, item, style, game.strings.get(&id).map_or("", String::as_str), 0.0);
            }
        } else if let Some(i) = TEAMS.iter().position(|h| *h == item.name) {
            line(&mut commands, screen, item, style, &teams[i], 0.0);
        } else if let Some(column) = Column::from_hash(item.name) {
            // The controller supplies these headers; the data only supplies the title.
            let header_id = match column {
                Column::Rank | Column::Team => 0,
                Column::Name => 0x1303_CB30,
                Column::Score => 0x02EE_681E,
                Column::Deaths => 0xFE17_4F72,
                Column::Kills => 0x02E3_08E2,
            };
            let header = game.strings.get(&header_id).map_or("", String::as_str);
            line(&mut commands, screen, item, style, header, 0.0);
            for (i, (rank, row)) in rows.iter().take(8).enumerate() {
                let value = column.value(*rank, row);
                let text = format!("^c{}{}", if row.own { 1 } else { 0 }, value);
                line(&mut commands, screen, item, style, &text, (i + 1) as f32 * fonts::record_of(style).height());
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

    /// Team order and suffixes follow the board's rules.
    #[test]
    fn team_order() {
        assert_eq!(team_lines([1, 2], [Some(0), Some(0)], |_| "Brute Force".into()),
                   ["2\tBrute Force  (2)", "1\tBrute Force  (1)"]);
        assert_eq!(team_lines([0, 0], [Some(0), None], |_| "A".into()), ["0\tA", ""]);
    }
}
