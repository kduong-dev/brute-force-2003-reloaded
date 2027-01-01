//! The test tools' scenery menu (#185, the first part of the map creation epic #190): any level's
//! buildings and static scenery, put on the test map or on whatever level a test session is on.
//! Demo tooling, not the game: the key (P), the layout and the limits are the demo's choices.
//!
//!  - The list: the levels of the game's list (play_testworld.rs `level_list`), each with its
//!    static scenery by bf/pieces.rs's rule (the game-objects whose type is OT_STATIC_GEOMETRY and
//!    doesn't break), by its type's name (a hash: the data names almost none), the largest first, with its
//!    size, its parts and how many its level places; one that can stand open says "opens". Read from the
//!    archives on threads (`pieces::scan_all`) the first time the menu opens, once a session.
//!  - The editor's browser shows the pieces by kind first (#1024): a category for each group of our
//!    table (`bf_viewer::bf::groups::SCENERY`: "Doors and gates", "Buildings", "Walls and fences" ...),
//!    each different piece one row under our name for it, then every level's own list, the same pieces
//!    under the same names (`browser_rows`). A group's row picks the piece of its line's `row_level` (or
//!    the first level that has it), so what's put down is written with a level and type that exist, as
//!    any other; a piece the table lacks is under its hash, in its levels.
//!  - The menu: Up / Down picks, Page Up / Down jumps a level, the wheel turns the copy 15
//!    degrees a notch, a click or Enter puts one there (the menu stays open for more), P (`\` in play,
//!    #268: P is the first-person view's there) or Esc closes it. As the object menu's (O): a see-through copy stands at the crosshair; in the free
//!    camera it hangs in the air on the crosshair's ray (Shift + the wheel: how far), a yellow
//!    ring at its foot, and it's put where it hangs (scenery never moves).
//!  - A piece's origin goes where it's put, as its level places it: a building's floor on the
//!    ground (what its level sinks into its terrain goes under the floor).
//!  - Doors and gates (#1001) stand still, shut or open: shut as their level places them, open at the
//!    end of the clip that opens them (bf/pieces.rs `Piece::open`), drawn and collided so. In edit
//!    mode `DOOR_KEY` (or the screen's button) sets the copy's, and the selection has its own
//!    (play_editor_select.rs) for one already placed; a new one is shut until asked otherwise
//!    (Reloaded's own choice: the game's doors and gates start shut); only a piece that can stand open
//!    goes in open (`new_pending`). The editor's browser lists them together, first, under
//!    `DOORS_CATEGORY`, the first group of its table (#1024), and under their levels too.
//!  - Loading: a picked piece is built from its own archive, read on a thread
//!    (`Game::load_scenery`: its objects, materials and textures), and drawn as its level draws
//!    its objects (level_scene.rs `object_parts`: its materials, cut-outs, glows, grass), lit by
//!    the map's lights and lamps, casting no shadow; each part by the pair its level lights it by
//!    (#705: the light-usage its level gives the type most, `Piece::light_usage`, and its geosets'
//!    flags, `indoor_lit`), the map's indoor pair or its outdoor pair; the map editor's selection can
//!    have the whole piece lit indoors or outdoors (play_editor_indoor.rs).
//!  - Collision: its parts' collision surfaces (arena.rs `physics_tris`) join the map's
//!    (`Arena::place`; the first solid one gives the flat test floor an arena of its ground): the
//!    squad walks on and around it, shots, grenades, missiles and the crosshair meet it. A piece
//!    with none is walked and shot through, as in its level. Its triangles carry an object number of
//!    their own (#622), kept on its root with where it was put (`editor::InArena`): the map editor's
//!    selection (play_editor_select.rs) moves, turns and deletes a piece with its collision by it.
//!  - Memory: one archive's data is held at a time (the last one a piece was built from), and
//!    the pieces built (their meshes, materials and collision): every placed one, and at most
//!    KEEP_UNPLACED others, the least recently picked dropped first.
//!
//! The map editor's selection (#187, #622) moves, turns, copies and deletes a placed piece, and its
//! undo takes a placing off or makes a deleted piece again (`Asks`: this tool makes it from its
//! listing, by its level and type, under the number it had). A level's own static scenery copied
//! there is made by this tool too. A map file (#188, play_editor_maps.rs) saves the pieces placed
//! and has this tool make them again as it loads, the same way (`Lists::has` says which it can).

use std::collections::HashSet;
use std::sync::{mpsc::Receiver, Mutex};
use std::time::Instant;

use super::*;
use super::testtools::{crosshair, spot_at, Hook, Panel, Script, Spot, Tools};
use bf_viewer::bf::pieces::Piece;
use bf_viewer::bf::groups;
use bf_viewer::level_scene::{indoor_lit, indoor_material, Lamps, LevelMaterial, ObjectPart};
use super::editor_indoor::LightUse;

/// How many pieces built but not placed are kept (their meshes, materials and collision), the
/// least recently picked dropped first: what browsing holds beyond the one archive (the demo's).
const KEEP_UNPLACED: usize = 6;
/// The hooks' placements at x, z look for the floor under this height above the controlled
/// character (m): the object menu's 50 (play_testtools.rs `object_tool`).
const FLOOR_FROM: f32 = 50.0;
/// The key that opens or shuts the door being put down (#1001), and the selected one's
/// (play_editor_select.rs): C, free in edit mode (in play it's the dodge, so the menu reads it in edit
/// mode only). Reloaded's own.
pub(super) const DOOR_KEY: KeyCode = KeyCode::KeyC;
/// The door's button's place among the menu's buttons, after `copy_buttons`' four.
const DOOR_BUTTON: usize = 4;
/// The category of the editor's browser that the doors and gates are listed under, in place of their
/// levels' (#1001, the product owner's request) until #1024, which lists them there too: the first group
/// of our table (`groups::SCENERY`; a test holds the two to each other). The browser puts it first
/// (play_editor_screen.rs `categories`). Reloaded's own.
pub(super) const DOORS_CATEGORY: &str = "Doors and gates";

/// A level of the list and its static scenery, from the scan.
struct LevelPieces {
    zone: String,
    title: String,
    pieces: Vec<Piece>,
}

/// The scan's result: per level of the list (its zone and title) its pieces or why its archive
/// couldn't be read, and how long it took (s).
struct Scan(Vec<(String, String, Result<Vec<Piece>, String>)>, f32);

/// The session's list (kept across level switches): the levels with static scenery, the menu's
/// entries (a level and its piece, by index) in order and the editor's browser's rows (#1024,
/// `browser_rows`); the scan while it runs. The map editor's selection reads it for its rows' pictures
/// (`piece_thumb`, #187).
#[derive(Resource, Default)]
pub(super) struct Lists {
    levels: Vec<LevelPieces>,
    entries: Vec<(usize, usize)>,
    rows: Vec<Row>,
    scan: Option<Mutex<Receiver<Scan>>>,
    scanned: bool,
}

impl Lists {
    /// Whether the list is in (the scan has come back).
    pub(super) fn scanned(&self) -> bool {
        self.scanned
    }

    /// Whether the list has level `zone`'s piece of type (or archetype) `kind`: one a map file names
    /// that this tool can make again (#188, play_editor_maps.rs; as `find_piece` finds it for the
    /// selection's remakes).
    pub(super) fn has(&self, zone: &str, kind: u32) -> bool {
        find_piece(self, &format!("{zone}:h_{kind:08x}")).is_some()
    }

    /// Whether level `zone`'s piece of type (or archetype) `kind` is a door that can stand open
    /// (#1001, `Piece::open`): false before the list is in.
    pub(super) fn opens(&self, zone: &str, kind: u32) -> bool {
        find_piece(self, &format!("{zone}:h_{kind:08x}")).is_some_and(|i| source(self, i).1.open.is_some())
    }

    /// The lift of level `zone`'s piece of type (or archetype) `kind` (#1001, `Piece::lift`, 0 for a
    /// piece that has none): None before the list is in, when it isn't known.
    pub(super) fn lift(&self, zone: &str, kind: u32) -> Option<f32> {
        self.scanned.then(|| find_piece(self, &format!("{zone}:h_{kind:08x}")).map_or(0.0, |i| source(self, i).1.lift.unwrap_or(0.0)))
    }
}

/// The door's button (#1001), the menu's copy's and the selection's, naming `DOOR_KEY`: `open`
/// Some(true) lit, "Door: open", Some(false) "Door: shut"; None for what can't stand open (plain
/// "Door", in the selection's panel, whose buttons stay put).
pub(super) fn door_button(open: Option<bool>) -> super::editor_screen::ToolButton {
    let text = open.map_or_else(|| "Door (C)".to_string(), |o| format!("Door: {} (C)", if o { "open" } else { "shut" }));
    super::editor_screen::ToolButton { text, on: open == Some(true) }
}

/// A row of the editor's browser (#1024). A piece has a row in its group and one under each level that
/// has it.
struct Row {
    /// the menu entry a click on it picks
    entry: usize,
    /// a group's row: its line of the table and every entry of its piece (its type's, then those of its
    /// doubles); None under a level
    group: Option<(&'static groups::Line, Vec<usize>)>,
}

/// An archive read on a thread to build pieces from: a Game holding its data, how many bytes of
/// vertex, collision and texture data that is, and how long it took (s).
type ArchiveLoad = Result<(Game, usize, f32), String>;

/// The archive held to build from: its name, its data and its size (bytes, `ArchiveLoad`), and
/// the materials made from it so far (shared by its pieces).
struct Held {
    archive: String,
    game: Game,
    bytes: usize,
    cache: HashMap<u32, Handle<LevelMaterial>>,
}

/// A piece built: its menu entry, its drawn parts, its collision triangles (its own frame, with
/// their materials), a door's parts and collision standing open (#1001), how many are placed and
/// when it was last wanted (`Menu::clock`).
struct Built {
    entry: usize,
    parts: Vec<ObjectPart>,
    collision: Arc<Vec<([Vec3; 3], u8)>>,
    open: Option<Open>,
    placed: u32,
    used: u64,
}

/// A door's piece standing open (#1001, `Piece::open`): where each of its drawn parts is then
/// (`Built::parts`' order) and its collision, moved with them (`arena::posed_physics_tris`).
struct Open {
    places: Vec<Transform>,
    collision: Arc<Vec<([Vec3; 3], u8)>>,
}

impl Built {
    /// Its parts and collision, standing open if `open` and it can.
    fn posed(&self, open: bool) -> (Vec<ObjectPart>, Arc<Vec<([Vec3; 3], u8)>>) {
        match self.open.as_ref().filter(|_| open) {
            Some(o) => (self.parts.iter().zip(&o.places).map(|(p, &at)| ObjectPart { at, ..p.clone() }).collect(), o.collision.clone()),
            None => (self.parts.clone(), self.collision.clone()),
        }
    }
}

/// Where a placement goes: the crosshair's spot when it was asked for (a click), the hooks'
/// x, z and height above the floor there, or a listing's place (the selection's or a map file's, made
/// again): the spot of its lowest point, for the listing's "in the air", its origin exactly and its
/// lift between the two (a door's, #1001, `Thing::lift`). A new one stands its piece's lift over its
/// spot (`Piece::lift`), so a door stands as in its level.
#[derive(Clone, Copy)]
enum Where {
    Spot(Spot),
    At(Vec2, f32),
    Listed { spot: Spot, origin: Vec3, lift: f32 },
}

/// A placement waiting for its piece to be built: the entry, where, its turn (rad), the number the map
/// editor's selection gave it (#187: one it makes again keeps its own, a paste takes the one it
/// reserved; None: the next), its light (#705, play_editor_indoor.rs: what it was made with, as
/// its level for a new one) and whether its listing has it standing open (#1001).
struct Pending {
    entry: usize,
    at: Where,
    yaw: f32,
    id: Option<u32>,
    light: LightUse,
    open: bool,
}

/// A new piece's placement from the menu (a click, Enter or a hook): entry `entry` at `at`, turned
/// `yaw`, under the next number and lit as its level lights it. The menu's `open` (#1001) stays set
/// while other pieces are picked, so a piece takes it only if it can stand open: a wall put down
/// after an open gate is listed, and saved, shut.
fn new_pending(lists: &Lists, entry: usize, at: Where, yaw: f32, open: bool) -> Pending {
    Pending { entry, at, yaw, id: None, light: LightUse::Level, open: open && source(lists, entry).1.open.is_some() }
}

/// The menu on this map (`start_map` makes it anew): the entry picked, its turn and whether a door
/// put down stands open (#1001, `DOOR_KEY`), the see-through copy (its entity, entry and whether it
/// is drawn open), the hooks waiting for the list, the selection's pieces to make waiting for it
/// (#187), the placements waiting for their piece, the archive loading and the one held, the archives
/// that couldn't be loaded (not asked for again on this map: #185's review), the pieces built, the
/// map's lamps (a level's lights, or the flat test map's floor lights and indoor light, #705:
/// play_editor_indoor.rs `Indoor::flat_lamps`) and the indoor copies of the materials made from them
/// (#705: a part its level lights by its indoor pair, `level_scene::indoor_material`), a clock for the
/// pieces' use, and how many pieces have been placed (the log's).
#[derive(Resource, Default)]
struct Menu {
    pick: usize,
    /// the browser's row the pick was last made on (#1024, `picked_row`)
    row: usize,
    yaw: f32,
    open: bool,
    ghost: Option<(Entity, usize, bool)>,
    want_pick: Option<(String, f32)>,
    want_place: Vec<(Option<String>, Option<(Vec2, f32, f32)>)>,
    remakes: Vec<super::editor_select::Remake>,
    pending: Vec<Pending>,
    failed: HashSet<String>,
    loading: Option<(String, Mutex<Receiver<ArchiveLoad>>)>,
    held: Option<Held>,
    built: Vec<Built>,
    lamps: Option<Lamps>,
    indoor: HashMap<AssetId<LevelMaterial>, Handle<LevelMaterial>>,
    clock: u64,
    placed: u32,
}

/// The menu's text, shown by play_testtools.rs's panel.
#[derive(Resource, Default)]
pub(super) struct SceneryText(pub(super) String);

/// A piece of scenery put down: the level it's from, its type, its listing's `open` as it was last
/// followed (#1001: drawn and collided open if so and it can stand open), its menu entry and its
/// drawn parts (in `Built::parts`' order), which a door's pose moves.
#[derive(Component)]
pub(super) struct PlacedScenery {
    pub(super) zone: String,
    pub(super) kind: u32,
    open: bool,
    entry: usize,
    parts: Vec<Entity>,
}

/// The see-through copy at the crosshair.
#[derive(Component)]
struct SceneryGhost;

/// What building a piece makes: meshes, the level materials (and their textures), the lamps'
/// buffer.
#[derive(bevy::ecs::system::SystemParam)]
struct SceneAssets<'w> {
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<LevelMaterial>>,
    images: ResMut<'w, Assets<Image>>,
    buffers: ResMut<'w, Assets<bevy::render::storage::ShaderStorageBuffer>>,
}

/// The scenery menu: its list (the session's), its state on each map, and the menu's system
/// (after the tool registry's keys, `editor::open_tools`: P is its key in edit mode and `\` in play, where P is the
/// first-person view's, #268).
pub fn plugin(app: &mut App) {
    app.init_resource::<Lists>().init_resource::<Menu>().init_resource::<SceneryText>()
        .add_systems(OnEnter(AppState::Playing), start_map.after(setup).run_if(resource_exists::<super::testmap::TestMap>))
        .add_systems(Update, scenery_tool.after(read_input).after(super::editor::open_tools).before(squad_control)
            .run_if(super::testtools::active));
}

/// A map starts: nothing built, held or waiting (what the last map built went with it).
fn start_map(mut menu: ResMut<Menu>, mut text: ResMut<SceneryText>) {
    *menu = Menu::default();
    text.0.clear();
}

/// A thread's result, if it's in: its own, or `stopped` if the thread ended without one (it
/// panicked), so nothing waits on it for ever.
fn poll<T>(rx: &Mutex<Receiver<T>>, stopped: impl FnOnce() -> T) -> Option<T> {
    match rx.lock().ok()?.try_recv() {
        Ok(x) => Some(x),
        Err(std::sync::mpsc::TryRecvError::Empty) => None,
        Err(std::sync::mpsc::TryRecvError::Disconnected) => Some(stopped()),
    }
}

/// An entry by name: `<level>:<piece>`, the piece its type's or its archetype's `h_xxxxxxxx` or
/// its place in the level's list (0 the largest); without a level, the first level's that has
/// that type.
fn find_piece(lists: &Lists, s: &str) -> Option<usize> {
    let (zone, piece) = s.split_once(':').map_or((None, s), |(z, p)| (Some(z.trim()), p.trim()));
    let key = piece.strip_prefix("h_").and_then(|x| u32::from_str_radix(x, 16).ok());
    let nth = piece.parse::<usize>().ok();
    lists.entries.iter().position(|&(l, p)| {
        let level = &lists.levels[l];
        zone.is_none_or(|z| level.zone.eq_ignore_ascii_case(z)) && match (key, nth) {
            (Some(k), _) => level.pieces[p].kind == k || level.pieces[p].archetype == k,
            (None, Some(n)) => p == n,
            _ => false,
        }
    })
}

/// A piece's line in the menu: its type, size, parts, how many its level places, whether it can stand
/// open (#1001, "opens": the row's word too) and whether it has no collision.
fn label(p: &Piece) -> String {
    let size = if p.size < 10.0 { format!("{:.1} m", p.size) } else { format!("{:.0} m", p.size) };
    let parts = if p.parts > 1 { format!(", {} parts", p.parts) } else { String::new() };
    let opens = if p.open.is_some() { ", opens" } else { "" };
    let solid = if p.solid { "" } else { ", no collision" };
    format!("h_{:08x}  {size}{parts}{opens}{solid}  (x{} in its level)", p.kind, p.placed)
}

/// A piece's name in the browser (#1024): our table's for its type (`groups::SCENERY`), else its hash.
fn name_of(piece: &Piece) -> String {
    groups::SCENERY.line(piece.kind).map_or_else(|| format!("h_{:08x}", piece.kind), |l| l.name.to_string())
}

/// The words a row is also searched by (#1001): "no collision" for a piece with none (it's walked and shot
/// through, as in its level) and "opens" for one with an open pose.
fn traits(piece: &Piece) -> String {
    let solid = if piece.solid { "" } else { " no collision" };
    let opens = if piece.open.is_some() { " opens" } else { "" };
    format!("{solid}{opens}")
}

/// The editor's screen's row for `piece` of level `zone` (titled `title`), built from `archive`, under its
/// level's category: its name (#1024, `name_of`), its size, and to search by its type and archetype, how many
/// its level places, "no collision" and "opens".
fn row(zone: &str, title: &str, archive: &str, piece: &Piece) -> super::editor_screen::ListRow {
    super::editor_screen::ListRow {
        label: name_of(piece),
        category: format!("{zone}  {title}"),
        detail: size_word(piece),
        keys: format!("h_{:08x} h_{:08x} x{}{}", piece.kind, piece.archetype, piece.placed, traits(piece)),
        thumb: super::thumbs::Thumb::Scenery { archive: archive.to_string(), archetype: piece.archetype },
    }
}

/// A group's row of the browser (#1024): line `line`'s name under its group, picking `piece`, built from
/// `archive`. To search it by what stands for it (`of`, the entries of its type and of its doubles): their
/// types and archetypes, the levels that have them (zone and title), the line's planets, and "no collision"
/// and "opens" as a level's row has them.
fn group_row(lists: &Lists, line: &groups::Line, archive: &str, piece: &Piece, of: &[usize]) -> super::editor_screen::ListRow {
    let (mut hashes, mut levels) = (vec![line.key], vec![]);
    for &e in of {
        let level = lists.entries[e].0;
        let other = source(lists, e).1;
        for h in [other.kind, other.archetype] {
            if !hashes.contains(&h) {
                hashes.push(h);
            }
        }
        if !levels.contains(&level) {
            levels.push(level);
        }
    }
    let mut keys: Vec<String> = hashes.iter().map(|h| format!("h_{h:08x}")).collect();
    keys.extend(levels.iter().map(|&l| format!("{} {}", lists.levels[l].zone, lists.levels[l].title)));
    keys.push(format!("{}{}", line.column("planet"), traits(piece)));
    super::editor_screen::ListRow {
        label: line.name.to_string(),
        category: line.group.to_string(),
        detail: size_word(piece),
        keys: keys.join(" "),
        thumb: super::thumbs::Thumb::Scenery { archive: archive.to_string(), archetype: piece.archetype },
    }
}

/// The browser's rows for the list (#1024): first the groups', one for each different piece the list has, in
/// the table's order (`groups::SCENERY`), each picking the piece of its line's `row_level`, or the first that
/// has it where that level's isn't listed (its archive couldn't be read), or a double's where no level has
/// the type itself; then every entry, under its level, in each the largest first by the size its row shows
/// (`shown_size`: the entries go by `Piece::size`, another measure). A piece the table lacks has its levels'
/// rows alone.
fn browser_rows(lists: &Lists) -> Vec<Row> {
    let mut of: HashMap<u32, Vec<usize>> = HashMap::new();
    for e in 0..lists.entries.len() {
        of.entry(source(lists, e).1.kind).or_default().push(e);
    }
    let zone = |e: usize| lists.levels[lists.entries[e].0].zone.as_str();
    let mut rows: Vec<Row> = groups::SCENERY.rows(&of).into_iter().map(|(line, of)| {
        let level = line.column("row_level");
        let named = of.iter().copied().find(|&e| source(lists, e).1.kind == line.key && zone(e).eq_ignore_ascii_case(level));
        Row { entry: named.unwrap_or(of[0]), group: Some((line, of)) }
    }).collect();
    let mut under: Vec<usize> = (0..lists.entries.len()).collect();
    let size = |e: usize| shown_size(source(lists, e).1);
    under.sort_by(|&a, &b| lists.entries[a].0.cmp(&lists.entries[b].0).then_with(|| size(b).total_cmp(&size(a))));
    rows.extend(under.into_iter().map(|entry| Row { entry, group: None }));
    rows
}

/// The browser's row `r` (#1024).
fn browser_row(lists: &Lists, r: &Row) -> super::editor_screen::ListRow {
    let (archive, piece) = source(lists, r.entry);
    match &r.group {
        Some((line, of)) => group_row(lists, line, archive, piece, of),
        None => {
            let level = &lists.levels[lists.entries[r.entry].0];
            row(&level.zone, &level.title, archive, piece)
        }
    }
}

/// The row the browser shows picked (#1024): `row` where it picks `pick`, else `pick`'s row under its level
/// (0 before the list is in). A piece has a row in its group and one under each level that has it, so the
/// row the user picked is kept beside the entry.
fn picked_row(lists: &Lists, row: usize, pick: usize) -> usize {
    match lists.rows.get(row) {
        Some(r) if r.entry == pick => row,
        _ => lists.rows.iter().position(|r| r.group.is_none() && r.entry == pick).unwrap_or(0),
    }
}

/// The archive a piece is built from: its level's, or common's for the two types it shares
/// (`Piece::common`).
fn source(lists: &Lists, entry: usize) -> (&str, &Piece) {
    let (l, p) = lists.entries[entry];
    let piece = &lists.levels[l].pieces[p];
    (if piece.common { "common" } else { lists.levels[l].zone.as_str() }, piece)
}

/// The picture of a placed piece's row in the map editor's selection (#187, play_editor_select.rs):
/// the tool's row's for the piece of level `zone` built from `archetype` (its thumbnail by the archive
/// it's built from, `source`); none before the list is in.
pub(super) fn piece_thumb(lists: &Lists, zone: &str, archetype: u32) -> super::thumbs::Thumb {
    let entry = lists.entries.iter().position(|&(l, p)| lists.levels[l].zone == zone && lists.levels[l].pieces[p].archetype == archetype);
    entry.map_or_else(Default::default, |e| super::thumbs::Thumb::Scenery { archive: source(lists, e).0.to_string(), archetype })
}

/// Whether a level object of type `kind` (its element `tag`) on map `zone` is a piece this tool
/// makes (#622: the map editor's selection copies a level's own static scenery as one, which this
/// tool then makes from its listing, `find_piece`): once the list is in, whether it lists the type
/// under `zone`; before, bf/pieces.rs's rule on the loaded types, as the scan reads the archives'
/// (a `<game-object>` whose type is OT_STATIC_GEOMETRY, with a model, that doesn't break). The
/// level's own doors are the caller's to leave out: the list has their types (#1001), but a level's
/// door isn't copied.
pub(super) fn is_piece(lists: &Lists, game: &Game, zone: &str, tag: u32, kind: u32) -> bool {
    if lists.scanned {
        return lists.levels.iter().any(|l| l.zone.eq_ignore_ascii_case(zone) && l.pieces.iter().any(|p| p.kind == kind));
    }
    tag == bf_viewer::bf::hash::h("game-object") && game.object_types.get(&kind).is_some_and(|t| t.object_type == bf_viewer::bf::pieces::OT_STATIC_GEOMETRY)
        && game.breakable(kind).is_none() && game.object_meshes.contains_key(&kind)
}

/// A see-through copy of a level material (the object menu's look: GHOST_ALPHA, a faint glow);
/// an additive one (a glow shell) is see-through already.
fn see_through(materials: &mut Assets<LevelMaterial>, m: &Handle<LevelMaterial>) -> Handle<LevelMaterial> {
    let Some(mut x) = materials.get(m).cloned() else { return m.clone() };
    if x.base.alpha_mode == AlphaMode::Add {
        return m.clone();
    }
    x.base.base_color = x.base.base_color.with_alpha(super::testtools::GHOST_ALPHA);
    x.base.alpha_mode = AlphaMode::Blend;
    x.base.emissive = super::testtools::GHOST_GLOW;
    materials.add(x)
}

/// A piece's size as the editor's browser has it (#1024): our table's where it has the type, the longest side
/// of what is drawn, which `Piece::size` (twice the reach of its parts from its origin) overstates for a piece
/// that stands off it; else its own.
fn shown_size(p: &Piece) -> f32 {
    groups::SCENERY.line(p.kind).and_then(|l| l.column("size").parse().ok()).unwrap_or(p.size)
}

/// A piece's size for the editor's screen's rows (`shown_size`): a tenth of a metre under 10 m, whole metres
/// above (as `label`).
fn size_word(p: &Piece) -> String {
    let size = shown_size(p);
    if size < 10.0 { format!("{size:.1} m") } else { format!("{size:.0} m") }
}

/// The scenery menu (P, the tool registry's key) and its hooks: the list, picking, the
/// see-through copy, loading and building the pieces wanted, placing them (each listed in the
/// editor's `Placements`). In edit mode its list, pick and the copy's options are the editor's
/// screen's too (play_editor_screen.rs `ToolLists`): the pieces by our groups and then under their
/// levels (#1024, `browser_rows`), a row clicked there the pick, whose copy follows the pointer, and a
/// click in the world places it.
#[allow(clippy::too_many_arguments)]
fn scenery_tool(mut commands: Commands, keys: Res<ButtonInput<KeyCode>>, mut placements: ResMut<super::editor::Placements>,
                scroll: Res<AccumulatedMouseScroll>, mut tools: ResMut<Tools>, player: Res<Player>, game: Res<GameData>, map: Res<MapLevel>,
                script: Res<Script>, mut status: ResMut<UsePanel>,
                (mut lists, mut menu, mut text, mut seam, mut indoor): (ResMut<Lists>, ResMut<Menu>, ResMut<SceneryText>, ResMut<super::editor_screen::ToolLists>,
                                                                         ResMut<super::editor_indoor::Indoor>),
                (mut ghosts, mut gizmos): (Query<(&mut Transform, &mut Visibility), With<SceneryGhost>>, Gizmos),
                mut placed: Query<(&mut PlacedScenery, &Transform, Option<&super::editor::InArena>), Without<SceneryGhost>>,
                mut assets: SceneAssets, mut asks: ResMut<super::editor_select::Asks>) {
    let log = std::env::var("BF_TOOLS_LOG").is_ok();
    let menu = &mut *menu;
    // the selection's pieces to make (#187: an undo, a redo, a paste), once the list is in
    menu.remakes.extend(asks.take(|t| matches!(t, super::editor::Thing::Scenery { .. })));
    // the list, once the scan is in
    let got = lists.scan.as_ref().and_then(|r| poll(r, || Scan(vec![], 0.0)));
    if let Some(Scan(found, secs)) = got {
        lists.scan = None;
        lists.scanned = true;
        let (mut placements, mut kinds) = (0, HashSet::new());
        for (zone, title, r) in found {
            match r {
                Ok(pieces) if !pieces.is_empty() => {
                    placements += pieces.iter().map(|p| p.placed).sum::<u32>();
                    kinds.extend(pieces.iter().map(|p| p.kind));
                    // (BF_TOOLS_LOG: each level's count, and each piece as the menu lists it)
                    if log {
                        println!("scenery: {zone}: {} pieces, {} placed in its level", pieces.len(), pieces.iter().map(|p| p.placed).sum::<u32>());
                        for (i, p) in pieces.iter().enumerate() {
                            println!("  {zone}:{i} {} arch h_{:08x}{}", label(p), p.archetype, if p.common { " (common's)" } else { "" });
                        }
                    }
                    lists.levels.push(LevelPieces { zone, title, pieces });
                }
                Ok(_) => {}
                Err(e) => eprintln!("scenery: no list from {zone}: {e}"),
            }
        }
        lists.entries = lists.levels.iter().enumerate().flat_map(|(l, v)| (0..v.pieces.len()).map(move |p| (l, p))).collect();
        lists.rows = browser_rows(&lists);
        let mb = super::testworld::process_mb().map_or(String::new(), |(ws, _)| format!("; process {ws:.0} MB"));
        println!("test tools: scenery of {} levels, {} pieces ({placements} placements of {} types), listed in {secs:.1} s{mb}",
                 lists.levels.len(), lists.entries.len(), kinds.len());
        // (BF_TOOLS_LOG: the groups' rows, each with the level and type it puts down, #1024)
        if log {
            println!("scenery: {} rows in the groups, then {} under their levels", lists.rows.len() - lists.entries.len(), lists.entries.len());
            for r in &lists.rows {
                let Some((line, of)) = &r.group else { continue };
                let (l, piece) = (lists.entries[r.entry].0, source(&lists, r.entry).1);
                println!("  {}: {} = {}:h_{:08x} ({} listed)", line.group, line.name, lists.levels[l].zone, piece.kind, of.len());
            }
        }
    }
    // the hooks (P is the tool registry's)
    for hook in &script.now {
        match hook {
            Hook::SceneryMenu => tools.panel = Panel::Scenery,
            Hook::Scenery { piece, yaw } => {
                tools.panel = Panel::Scenery;
                menu.want_pick = Some((piece.clone(), *yaw));
            }
            Hook::SceneryPlace { piece, at } => menu.want_place.push((piece.clone(), *at)),
            _ => {}
        }
    }
    let open = tools.panel == Panel::Scenery;
    // the scan, the first time the list is wanted
    if (open || menu.want_pick.is_some() || !menu.want_place.is_empty() || !menu.remakes.is_empty()) && !lists.scanned && lists.scan.is_none() {
        let (tx, rx) = std::sync::mpsc::channel();
        let schemas = game.0.schemas.clone();
        let zones: Vec<(String, String)> = super::testworld::level_list(&game.0).into_iter().filter(|e| e.zone != "flat")
            .map(|e| (e.zone, e.title)).collect();
        std::thread::spawn(move || {
            let t = Instant::now();
            let names: Vec<String> = zones.iter().map(|z| z.0.clone()).collect();
            let found = bf_viewer::bf::pieces::scan_all(&schemas, &data_dir(), &names);
            let out = zones.into_iter().zip(found).map(|((zone, title), (_, r))| (zone, title, r)).collect();
            let _ = tx.send(Scan(out, t.elapsed().as_secs_f32()));
        });
        lists.scan = Some(Mutex::new(rx));
    }
    let n = lists.entries.len();
    // the editor's screen's requests: a row is the pick, a button turns or moves the copy, or (the
    // door's, #1001) opens or shuts it, as `DOOR_KEY` does in edit mode
    let (want, press) = seam.of(Panel::Scenery).take();
    if let Some(i) = want.map(|a| a.row()).filter(|&i| i < lists.rows.len()) {
        // (a row's own entry: a group's row and its levels' rows share theirs, #1024)
        (menu.row, menu.pick) = (i, lists.rows[i].entry);
    }
    let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    let mut door = tools.edit && tools.panel == Panel::Scenery && !ctrl && keys.just_pressed(DOOR_KEY);
    match press {
        Some(DOOR_BUTTON) => door = true,
        Some(k) => super::testtools::copy_button(k, &mut menu.yaw, &mut tools.air),
        None => {}
    }
    if door && n > 0 {
        let message = if source(&lists, menu.pick).1.open.is_some() {
            menu.open = !menu.open;
            format!("The door goes in {}", if menu.open { "open" } else { "shut" })
        } else {
            "That piece can't stand open".into()
        };
        status.message = Some((message, super::testtools::MESSAGE_TIME));
    }
    let (origin, dir) = crosshair(&player, &tools);
    let spot = spot_at(origin, dir, tools.freecam.is_some(), tools.air);
    // the hooks' picks and placements, once the list is in
    if lists.scanned {
        if let Some((p, yaw)) = menu.want_pick.take() {
            match find_piece(&lists, &p) {
                Some(i) => {
                    menu.pick = i;
                    menu.yaw = yaw;
                }
                None => println!("test tools: no scenery {p}"),
            }
        }
        for (p, at) in std::mem::take(&mut menu.want_place) {
            let entry = match &p {
                Some(p) => match find_piece(&lists, p) {
                    Some(i) => i,
                    None => {
                        println!("test tools: no scenery {p}");
                        continue;
                    }
                },
                None if n > 0 => menu.pick,
                None => continue,
            };
            match (at, spot) {
                (Some((xz, yaw, up)), _) => menu.pending.push(new_pending(&lists, entry, Where::At(xz, up), yaw, menu.open)),
                (None, Some(s)) => {
                    if p.is_some() {
                        menu.pick = entry;
                    }
                    menu.pending.push(new_pending(&lists, entry, Where::Spot(s), menu.yaw, menu.open));
                }
                (None, None) => status.message = Some(("Nothing under the crosshair".into(), super::testtools::MESSAGE_TIME)),
            }
        }
        // (the selection's: each piece by its level and type, put where its listing has it)
        for r in std::mem::take(&mut menu.remakes) {
            let super::editor::Thing::Scenery { zone, kind, light, open, lift, .. } = &r.thing else { continue };
            // (one given up on is told back, `Asks::unmade`: a map file's load counts it done, #188's
            // review)
            let Some(entry) = find_piece(&lists, &format!("{zone}:h_{kind:08x}")) else {
                println!("test tools: no scenery {zone}:h_{kind:08x} to make again");
                asks.unmade.push((r.id, format!("no piece {zone}:h_{kind:08x} in the scenery list")));
                continue;
            };
            // (not from an archive that couldn't be loaded, `Menu::failed`: it would wait for good)
            let archive = source(&lists, entry).0;
            if menu.failed.contains(archive) {
                println!("test tools: scenery {zone}:h_{kind:08x} not made again: its archive couldn't be loaded");
                asks.unmade.push((r.id, format!("its archive {archive} couldn't be loaded")));
                continue;
            }
            // (its listing's place is its origin, but for a copy of a level's door made before the list
            // was in, which has no lift yet (#1001): its place is its lowest point, and the lift is the
            // type's)
            let (lift, origin) = match lift {
                Some(lift) => (*lift, r.at),
                None => {
                    let lift = source(&lists, entry).1.lift.unwrap_or(0.0);
                    (lift, r.at + Vec3::Y * lift)
                }
            };
            let low = origin - Vec3::Y * lift;
            let below = Vec3::new(low.x, floor_y(low.x, low.z, low.y + super::testtools::AIR_MIN_HEIGHT, world::Body::Character), low.z);
            let spot = if r.air && low.y - below.y >= super::testtools::AIR_MIN_HEIGHT { Spot::Air { at: low, below } } else { Spot::Ground(low) };
            menu.pending.push(Pending { entry, at: Where::Listed { spot, origin, lift }, yaw: r.yaw, id: Some(r.id), light: *light, open: *open });
        }
    }
    // the open menu's keys
    if open && n > 0 {
        let step = |k: KeyCode| keys.just_pressed(k) as i32;
        let d = step(KeyCode::ArrowDown) - step(KeyCode::ArrowUp);
        menu.pick = (menu.pick as i32 + d).rem_euclid(n as i32) as usize;
        // Page Up / Down: the first piece of the previous / next level
        let level = lists.entries[menu.pick].0;
        if keys.just_pressed(KeyCode::PageDown) {
            menu.pick = (menu.pick..n).find(|&i| lists.entries[i].0 != level).unwrap_or(0);
        }
        if keys.just_pressed(KeyCode::PageUp) {
            let before = if level == 0 { lists.levels.len() - 1 } else { level - 1 };
            menu.pick = lists.entries.iter().position(|e| e.0 == before).unwrap_or(0);
        }
        // the wheel turns it; with Shift, in the free camera, it moves it along the crosshair
        let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
        let wheel = if scroll.delta.y != 0.0 { scroll.delta.y } else { scroll.delta.x };
        let (air_step, air_range) = (super::testtools::AIR_STEP, super::testtools::AIR_RANGE);
        if wheel != 0.0 && shift && tools.freecam.is_some() {
            tools.air = (tools.air + air_step * wheel.signum()).clamp(air_range.0, air_range.1);
        } else if scroll.delta.y != 0.0 {
            menu.yaw = wrap_angle(menu.yaw + super::testtools::TURN_STEP * scroll.delta.y.signum());
        }
        if keys.just_pressed(KeyCode::Enter) || tools.click {
            match spot {
                Some(s) => menu.pending.push(new_pending(&lists, menu.pick, Where::Spot(s), menu.yaw, menu.open)),
                None => status.message = Some(("Nothing under the crosshair".into(), super::testtools::MESSAGE_TIME)),
            }
        }
    }
    // the archive loading, once in: held in place of the last
    let got = menu.loading.as_ref().and_then(|(a, r)| poll(r, || Err("the loading thread stopped".into())).map(|x| (a.clone(), x)));
    if let Some((archive, load)) = got {
        menu.loading = None;
        match load {
            Ok((g, bytes, secs)) => {
                if log {
                    let mb = super::testworld::process_mb().map_or(String::new(), |(ws, _)| format!("; process {ws:.0} MB"));
                    println!("scenery: {archive} loaded in {secs:.2} s ({:.1} MB of vertex, collision and texture data){mb}", bytes as f32 / 1048576.0);
                }
                menu.held = Some(Held { archive, game: g, bytes, cache: HashMap::new() });
            }
            Err(e) => {
                eprintln!("scenery: couldn't load {archive}: {e}");
                status.message = Some((format!("No scenery from {archive}"), super::testtools::MESSAGE_TIME));
                // (what waits on it is dropped, and it isn't asked for again on this map: the pick
                // would load it again every frame, #185's review; a numbered one is told back,
                // `Asks::unmade`, #188's review)
                for p in menu.pending.iter().filter(|p| source(&lists, p.entry).0 == archive) {
                    asks.unmade.extend(p.id.map(|id| (id, format!("its archive {archive} couldn't be loaded"))));
                }
                menu.pending.retain(|p| source(&lists, p.entry).0 != archive);
                menu.failed.insert(archive);
            }
        }
    }
    // build what's wanted: the placements waiting first, then the pick; one a frame, from the
    // archive held (else that archive is loaded first, one at a time)
    menu.clock += 1;
    let wanted: Vec<usize> = menu.pending.iter().map(|p| p.entry).chain((open && n > 0).then_some(menu.pick)).collect();
    for &e in &wanted {
        if let Some(b) = menu.built.iter_mut().find(|b| b.entry == e) {
            b.used = menu.clock;
            continue;
        }
        let (archive, piece) = source(&lists, e);
        // (an archive that couldn't be loaded isn't tried again: `Menu::failed`)
        if menu.failed.contains(archive) {
            continue;
        }
        if menu.held.as_ref().is_some_and(|h| h.archive == archive) {
            let t = Instant::now();
            // (#705: on the flat test map, the buffer that keeps its floor lights and indoor light)
            let lamps = menu.lamps.get_or_insert_with(|| match map.0.as_ref() {
                Some(l) => bf_viewer::level_scene::lamps_of(Some(l), &mut assets.buffers),
                None => indoor.flat_lamps(&mut assets.buffers),
            }).clone();
            let held = menu.held.as_mut().expect("held");
            let parts = bf_viewer::level_scene::object_parts(&mut held.game, piece.archetype, &mut assets.meshes, &mut assets.materials,
                                                             &mut assets.images, &lamps, &mut held.cache);
            let collision: Vec<([Vec3; 3], u8)> = bf_viewer::arena::physics_tris(&held.game, piece.archetype).into_iter().map(|(t, _, m)| (t, m)).collect();
            // (a door's, standing open, #1001: its parts and their surfaces moved as its level's clip leaves them)
            let open = piece.open.as_ref().map(|pose| Open {
                places: parts.iter().map(|p| pose.iter().find(|x| x.0 == p.name).map_or(p.at, |x| x.1)).collect(),
                collision: Arc::new(bf_viewer::arena::posed_physics_tris(&held.game, piece.archetype, pose).into_iter().map(|(t, _, m)| (t, m)).collect()),
            });
            if log {
                let image_mb = assets.images.iter().map(|(_, i)| i.data.as_ref().map_or(0, |d| d.len())).sum::<usize>() as f32 / 1048576.0;
                let mb = super::testworld::process_mb().map_or(String::new(), |(ws, _)| format!("; process {ws:.0} MB"));
                let (lo, hi) = collision.iter().flat_map(|(t, _)| t).fold((Vec3::MAX, Vec3::MIN), |(l, u), v| (l.min(*v), u.max(*v)));
                println!("scenery: built {archive} h_{:08x} in {:.0} ms: {} meshes, {} collision triangles (its frame {lo:.1} .. {hi:.1}); held {archive} ({:.1} MB), {} built ({} placed); meshes {}, images {} ({image_mb:.0} MB), level materials {}{mb}",
                         piece.kind, t.elapsed().as_secs_f32() * 1000.0, parts.len(), collision.len(), held.bytes as f32 / 1048576.0,
                         menu.built.len() + 1, menu.built.iter().filter(|b| b.placed > 0).count(), assets.meshes.len(), assets.images.len(),
                         assets.materials.len());
            }
            if parts.is_empty() {
                println!("test tools: {archive} h_{:08x} has nothing to draw", piece.archetype);
            }
            menu.built.push(Built { entry: e, parts, collision: Arc::new(collision), open, placed: 0, used: menu.clock });
            break;
        }
        if menu.loading.is_none() {
            let (tx, rx) = std::sync::mpsc::channel();
            let t = Instant::now();
            let base = game.0.scenery_base();
            let base_ms = t.elapsed().as_secs_f32() * 1000.0;
            let name = archive.to_string();
            // (test hook, #1045: BF_TEST_SCENERY_FAIL=<level>[,<level>...] has those archives fail to load, as a
            // broken one does, for what a map file's load does about a piece that can't be made)
            let broken = std::env::var("BF_TEST_SCENERY_FAIL").is_ok_and(|v| v.split(',').any(|z| z.trim() == name));
            // (and BF_TEST_SCENERY_HANG=<level>[,<level>...] has them never finish, as on a disk that hangs, for a
            // load's give-up on a piece that neither comes nor fails)
            let hangs = std::env::var("BF_TEST_SCENERY_HANG").is_ok_and(|v| v.split(',').any(|z| z.trim() == name));
            std::thread::spawn(move || {
                if hangs {
                    loop {
                        std::thread::park();
                    }
                }
                let t = Instant::now();
                let mut g = base;
                let load = if broken { Err("BF_TEST_SCENERY_FAIL".to_string()) } else { g.load_scenery(&data_dir(), &name) };
                let _ = tx.send(load.map(|bytes| (g, bytes, t.elapsed().as_secs_f32())));
            });
            if log {
                println!("scenery: loading {archive} (its Game started in {base_ms:.1} ms)");
            }
            status.message = Some((format!("Loading the scenery of {archive}"), super::testtools::MESSAGE_TIME));
            menu.loading = Some((archive.to_string(), Mutex::new(rx)));
        }
        break;
    }
    // the pieces built but not placed nor wanted: at most KEEP_UNPLACED, the least recently
    // wanted dropped first (their meshes and materials go with their handles)
    loop {
        let spare: Vec<usize> = (0..menu.built.len()).filter(|&i| menu.built[i].placed == 0 && !wanted.contains(&menu.built[i].entry)).collect();
        if spare.len() <= KEEP_UNPLACED {
            break;
        }
        let Some(&oldest) = spare.iter().min_by_key(|&&i| menu.built[i].used) else { break };
        let b = menu.built.remove(oldest);
        if log {
            let (archive, piece) = source(&lists, b.entry);
            println!("scenery: dropped {archive} h_{:08x} (not placed)", piece.kind);
        }
    }
    // the placements whose piece is built
    let mut k = 0;
    while k < menu.pending.len() {
        let Some(b) = menu.built.iter().position(|b| b.entry == menu.pending[k].entry) else {
            k += 1;
            continue;
        };
        let p = menu.pending.remove(k);
        let (zone, piece) = (lists.levels[lists.entries[p.entry].0].zone.clone(), source(&lists, p.entry).1);
        // (the spot of its lowest point, its origin and the lift between them, #1001: see `Where`)
        let lifted = |spot: Spot| (spot, spot.at() + Vec3::Y * piece.lift.unwrap_or(0.0), piece.lift.unwrap_or(0.0));
        let (at, origin, lift) = match p.at {
            Where::Listed { spot, origin, lift } => (spot, origin, lift),
            Where::Spot(s) => lifted(s),
            Where::At(xz, up) => {
                let below = Vec3::new(xz.x, floor_y(xz.x, xz.y, player.position.y + GROUND + FLOOR_FROM, world::Body::Character), xz.y);
                lifted(if up > super::testtools::AIR_MIN_HEIGHT { Spot::Air { at: below + Vec3::Y * up, below } } else { Spot::Ground(below) })
            }
        };
        // (a new one takes the next number, where the selection's and a map file's have theirs; with
        // none left, MAX_ID given, it isn't placed, saying so: #188's review)
        let Some(id) = p.id.or_else(|| placements.reserve()) else {
            let why = super::editor::no_number("place", &format!("{zone} h_{:08x}", piece.kind));
            println!("test tools: {why}");
            status.message = Some((why, super::testtools::MESSAGE_TIME));
            continue;
        };
        let place = Transform::from_translation(origin).with_rotation(Quat::from_rotation_y(p.yaw));
        let root = commands.spawn((place, Visibility::default(), Name::new(format!("scenery {zone} h_{:08x}", piece.kind)))).id();
        let thing = super::editor::Thing::Scenery { zone: zone.clone(), kind: piece.kind, archetype: piece.archetype, light: p.light, open: p.open,
                                                    lift: Some(lift) };
        placements.add_as(id, thing, origin, p.yaw, matches!(at, Spot::Air { .. }), Some(root));
        commands.entity(root).insert(super::editor::PlacedId(id));
        let built = &mut menu.built[b];
        // (as its level lights it, #705: each part by the pair its level's light-usage for the type picks, `indoor_lit`; the
        // selection's Indoor and Outdoor are play_editor_indoor.rs `relight`'s)
        let cache = &mut menu.indoor;
        // (a door stands open as its listing says, #1001, if it can)
        let open = p.open && built.open.is_some();
        let (parts, collision) = built.posed(open);
        let drawn = bf_viewer::level_scene::spawn_object_parts(&mut commands, &parts, root, |part| {
            if indoor_lit(piece.light_usage, part.indoor) { indoor_material(&mut assets.materials, cache, &part.material) } else { part.material.clone() }
        });
        commands.entity(root).insert(PlacedScenery { zone: zone.clone(), kind: piece.kind, open: p.open, entry: p.entry, parts: drawn });
        // its collision into the map's (a piece with none leaves the arena as it is), under an object
        // number of its own that the map editor's selection moves and deletes it by (#622, `InArena`)
        let t = Instant::now();
        let arena = if collision.is_empty() {
            world::arena()
        } else {
            let (a, object) = world::Arena::place(&collision, place.compute_matrix(), GROUND);
            commands.entity(root).insert(super::editor::InArena { object, rest: place.compute_matrix() });
            Some(a)
        };
        let arena_ms = t.elapsed().as_secs_f32() * 1000.0;
        built.placed += 1;
        built.used = menu.clock;
        menu.placed += 1;
        // (the selection says what its undo or paste did: play_editor_select.rs)
        if p.id.is_none() {
            status.message = Some((format!("Placed {zone} h_{:08x}", piece.kind), super::testtools::MESSAGE_TIME));
        }
        if log {
            let mut how = match at {
                Spot::Ground(_) => "on the ground".to_string(),
                Spot::Air { at, below } => format!("{:.2} m up (hangs)", at.y - below.y),
            };
            // (a door's origin is its lift over its lowest point, #1001)
            if lift != 0.0 {
                how += &format!(", its origin {lift:.2} m over its floor");
            }
            println!("t {:.2}: placed scenery {zone} h_{:08x} (arch h_{:08x}, {:.1} m) at {:.2} {how} turned {:.0} deg{}: {} collision triangles; arena {} triangles (made in {arena_ms:.0} ms); {} placed on this map",
                     player.sim_time, piece.kind, piece.archetype, piece.size, origin, p.yaw.to_degrees(), if open { ", open" } else { "" }, collision.len(),
                     arena.map_or(0, |a| a.stats().0), menu.placed);
        }
    }
    // the placed doors the selection has opened or shut (#1001, or its undo or redo): their listing's
    // word, their parts moved and their collision made anew
    for p in &placements.list {
        let (Some(root), &super::editor::Thing::Scenery { open, .. }) = (p.entity, &p.thing) else { continue };
        let Ok((mut piece, at, collision)) = placed.get_mut(root) else { continue };
        // (nothing to follow: said before the lookups, as this runs every frame)
        if piece.open == open {
            continue;
        }
        let Some(b) = menu.built.iter().find(|b| b.entry == piece.entry) else { continue };
        piece.open = open;
        // (one that can't stand open stays as it is, whatever its listing says: a map file's `pose`)
        if b.open.is_none() {
            continue;
        }
        let (parts, tris) = b.posed(open);
        for (&e, part) in piece.parts.iter().zip(&parts) {
            commands.entity(e).try_insert(part.at);
        }
        // (the arena holds a piece's collision under a number of its own: the old one out, the new one
        // in; a piece with none leaves the arena as it is)
        if !tris.is_empty() {
            if let Some((c, a)) = collision.zip(world::arena()) {
                a.take_out(c.object);
            }
            let (_, object) = world::Arena::place(&tris, at.compute_matrix(), GROUND);
            commands.entity(root).insert(super::editor::InArena { object, rest: at.compute_matrix() });
        }
        if log {
            println!("t {:.2}: scenery {} h_{:08x} now {}: {} collision triangles", player.sim_time, piece.zone, piece.kind,
                     if open { "open" } else { "shut" }, tris.len());
        }
    }
    // the see-through copy: the picked piece, once built, at the crosshair, a door open or shut as it
    // will go in
    let want = (open && n > 0).then(|| menu.built.iter().find(|b| b.entry == menu.pick)).flatten().map(|b| (b.entry, menu.open && b.open.is_some()));
    if menu.ghost.map(|g| (g.1, g.2)) != want {
        if let Some((e, ..)) = menu.ghost.take() {
            commands.entity(e).despawn();
        }
        if let Some((i, shown)) = want {
            let root = commands.spawn((Transform::default(), Visibility::Hidden, SceneryGhost, Name::new("scenery ghost"))).id();
            let (parts, _) = menu.built.iter().find(|b| b.entry == i).expect("built").posed(shown);
            let mut copies: HashMap<AssetId<LevelMaterial>, Handle<LevelMaterial>> = HashMap::new();
            let materials = &mut assets.materials;
            let copy = |p: &ObjectPart| copies.entry(p.material.id()).or_insert_with(|| see_through(materials, &p.material)).clone();
            bf_viewer::level_scene::spawn_object_parts(&mut commands, &parts, root, copy);
            menu.ghost = Some((root, i, shown));
        }
    }
    if let Some((e, i, _)) = menu.ghost {
        if let Ok((mut t, mut v)) = ghosts.get_mut(e) {
            match spot {
                // (a door its lift over the spot, as it will go in, #1001)
                Some(s) => {
                    let lift = source(&lists, i).1.lift.unwrap_or(0.0);
                    *t = Transform::from_translation(s.at() + Vec3::Y * lift).with_rotation(Quat::from_rotation_y(menu.yaw));
                    *v = Visibility::Inherited;
                }
                None => *v = Visibility::Hidden,
            }
        }
        // in the air: a ring at its foot, where it will hang
        if let Some(Spot::Air { at, .. }) = spot {
            let flat = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
            gizmos.circle(Isometry3d::new(at, flat), super::testtools::MARK_RING, super::testtools::HANG_MARK);
        }
    }
    // the panel's text
    let s = if open { panel_text(&lists, menu, &tools, placed.iter().map(|p| p.0)) } else { String::new() };
    if text.0 != s {
        text.0 = s;
    }
    // the editor's screen: the browser's rows, the groups' and then the levels' (`browser_row`; each row's
    // thumbnail by the archive it's built from, as `source` names it, #521), the pick, the copy's options
    // and what's under way
    if tools.edit && open {
        menu.row = picked_row(&lists, menu.row, menu.pick);
        let tool = seam.of(Panel::Scenery);
        tool.rows_of("scenery", lists.rows.len(), || lists.rows.iter().map(|r| browser_row(&lists, r)).collect());
        tool.pick = (n > 0).then_some(menu.row);
        let at = super::testtools::aim_word(&tools);
        // (the pick's type, and the level a placement of it names: two pieces of a level can share a name, #1024)
        let picked = (n > 0).then(|| {
            let (level, piece) = (lists.entries[menu.pick].0, source(&lists, menu.pick).1);
            format!("\nh_{:08x} from {}", piece.kind, lists.levels[level].zone)
        });
        // (the pieces on the map now: the selection deletes some, #622)
        let first = format!("turned {:.0} deg   {} placed on this map{}", menu.yaw.to_degrees(), placed.iter().count(), picked.unwrap_or_default());
        let second = if !lists.scanned {
            "listing every level's scenery...".to_string()
        } else if n > 0 && menu.failed.contains(source(&lists, menu.pick).0) {
            format!("no scenery from {} (it couldn't be loaded)", source(&lists, menu.pick).0)
        } else if let Some((a, _)) = &menu.loading {
            format!("loading {a}...")
        } else if n > 0 && !menu.built.iter().any(|b| b.entry == menu.pick) {
            format!("building ({})...", source(&lists, menu.pick).0)
        } else {
            format!("a click: it hangs {:.1} m along {at}", tools.air)
        };
        let mut buttons = super::testtools::copy_buttons();
        // (a door's open or shut is offered only for a pick that can stand open, #1001)
        if n > 0 && source(&lists, menu.pick).1.open.is_some() {
            buttons.push(door_button(Some(menu.open)));
        }
        tool.show(buttons, format!("{first}\n{second}"));
    }
}

/// The menu's text (see `SceneryText`): a window of the list round the pick, by level, and what's
/// loading.
fn panel_text<'a>(lists: &Lists, menu: &Menu, tools: &Tools, placed: impl Iterator<Item = &'a PlacedScenery>) -> String {
    // (its key is P in edit mode and `\` in play, where P is the first-person view's: #268)
    let key = if tools.edit { "P" } else { "\\" };
    let mut s = format!("PLACE SCENERY   ({key} / Esc: close)\n");
    if !lists.scanned {
        s += "  (listing every level's scenery...)\n";
        return s;
    }
    let n = lists.entries.len();
    if n == 0 {
        s += "  (no scenery found)\n";
        return s;
    }
    let lines = super::testtools::LIST_LINES;
    let first = menu.pick.saturating_sub(lines / 2).min(n.saturating_sub(lines));
    let mut level = usize::MAX;
    for i in first..(first + lines).min(n) {
        let (l, p) = lists.entries[i];
        if l != level {
            level = l;
            s += &format!("  [{}  {}]\n", lists.levels[l].zone, lists.levels[l].title);
        }
        s += &format!("{} {}\n", if i == menu.pick { ">" } else { " " }, label(&lists.levels[l].pieces[p]));
    }
    s += &format!("  ({} of {n} pieces, level {} of {})\n", menu.pick + 1, lists.entries[menu.pick].0 + 1, lists.levels.len());
    s += &format!("Up / Down pick   Page Up / Down level   wheel turn ({:.0} deg)\n", menu.yaw.to_degrees());
    let at = super::testtools::aim_word(tools);
    s += &if tools.freecam.is_some() {
        format!("click / Enter: place IN THE AIR, {:.1} m along {at} (Shift + wheel); it hangs there\n", tools.air)
    } else {
        format!("click / Enter: place on the ground at {at}\n")
    };
    let (archive, piece) = source(lists, menu.pick);
    if let Some((a, _)) = &menu.loading {
        s += &format!("loading {a}...\n");
    } else if !menu.built.iter().any(|b| b.entry == menu.pick) {
        s += &format!("building ({archive})...\n");
    }
    // (set in edit mode: `DOOR_KEY`)
    if menu.open && piece.open.is_some() {
        s += "the door goes in open\n";
    }
    // what's placed on this map, by piece
    let mut counts: Vec<(&str, u32, usize)> = vec![];
    for p in placed {
        match counts.iter_mut().find(|c| c.0 == p.zone && c.1 == p.kind) {
            Some(c) => c.2 += 1,
            None => counts.push((&p.zone, p.kind, 1)),
        }
    }
    if !counts.is_empty() {
        let list: Vec<String> = counts.iter().take(4).map(|(z, k, c)| format!("{z} h_{k:08x} x{c}")).collect();
        s += &format!("placed on this map: {}{}", list.join(", "), if counts.len() > 4 { ", ..." } else { "" });
    }
    s
}

#[cfg(test)]
mod door_category_tests {
    use super::*;

    /// A piece of 4 parts, 15.9 m across, placed twice, standing open if `opens` (its pose empty).
    pub(super) fn piece(kind: u32, opens: bool) -> Piece {
        Piece { kind, archetype: kind, placed: 2, parts: 4, size: 15.9, solid: true, common: false,
                open: opens.then(|| std::sync::Arc::new(vec![])), light_usage: 2, lift: None }
    }

    /// #1001, #1024: under its level a piece's row is its level's, a door's too: our name for it
    /// (`groups::SCENERY`) and the table's size, and to search by, its type, archetype, how many its level
    /// places and "opens" for one with an open pose (the word is no longer in the detail, where it left the
    /// longer names too little room). One the table lacks is under its hash, with its own size.
    #[test]
    fn a_level_s_row_names_its_piece() {
        let says = |r: super::super::editor_screen::ListRow| (r.label, r.category, r.detail, r.keys);
        let gate = piece(0x0792_D16A, true);
        assert_eq!(says(row("e16", "Devil's Highway", "e16", &gate)),
                   ("Base gate, two passages".into(), "e16  Devil's Highway".into(), "16 m".into(), "h_0792d16a h_0792d16a x2 opens".to_string()));
        assert_eq!(label(&gate), "h_0792d16a  16 m, 4 parts, opens  (x2 in its level)");
        // (a blade door, which stands one way: nothing of "opens")
        let blade = piece(bf_viewer::bf::pieces::STILL_DOORS[0], false);
        let (name, category, detail, keys) = says(row("m09_b", "The Hive", "m09_b", &blade));
        assert_eq!((name.as_str(), category.as_str(), detail.as_str()), ("Shrike blade door, copper veins", "m09_b  The Hive", "12 m"));
        assert!(!keys.contains("opens"), "{keys}");
        let unnamed = piece(0xE53F_7CB9, false);
        assert_eq!(says(row("m04_a", "Level", "m04_a", &unnamed)),
                   ("h_e53f7cb9".into(), "m04_a  Level".into(), "16 m".into(), "h_e53f7cb9 h_e53f7cb9 x2".to_string()));
    }

    /// #1001's review: the menu's open stays set for later picks, so a piece takes it only if it can
    /// stand open: a gate put down open and then a wall make a map file with one `pose`.
    #[test]
    fn only_a_piece_that_opens_goes_in_open() {
        use super::super::editor_maps::{FilePlacement, FileThing, MapFile};
        let level = LevelPieces { zone: "e16".into(), title: "Devil's Highway".into(), pieces: vec![piece(0x0792_D16A, true), piece(0x0BAF_091A, false)] };
        let lists = Lists { levels: vec![level], entries: vec![(0, 0), (0, 1)], ..default() };
        let placed: Vec<FilePlacement> = [0, 1].map(|entry| {
            let p = new_pending(&lists, entry, Where::At(Vec2::ZERO, 0.0), 0.0, true);
            let piece = source(&lists, p.entry).1;
            let thing = FileThing::Scenery { zone: "e16".into(), kind: piece.kind, archetype: piece.archetype, light: p.light, open: p.open, lift: 0.0 };
            FilePlacement { id: entry as u32 + 1, thing, at: Vec3::ZERO, yaw: p.yaw, air: false, sunk: 0.0 }
        }).into();
        let text = MapFile { level: "flat".into(), placed, ..default() }.to_json();
        assert_eq!((text.matches("\"pose\"").count(), text.matches("\"h_0baf091a\"").count() > 0), (1, true), "{text}");
    }
}

/// #1024: the browser's rows, the groups' and then the levels', on made-up lists and on the levels' own.
/// The latter are skipped without the game's data (BF_DATA_DIR, else ../Brute Force/data).
#[cfg(test)]
mod browser_tests {
    use super::super::editor_screen::{haystack, matches, words, ListRow};
    use super::*;
    use bf_viewer::bf::archive::Archive;
    use bf_viewer::bf::bxml::SchemaSet;
    use std::path::PathBuf;
    use std::sync::OnceLock;

    /// A piece of type `kind`, its own archetype, placed once, 3 m across, lit by its parts, with collision
    /// if `solid`, standing open if `opens` (the doors' tests' piece but for those).
    fn piece(kind: u32, solid: bool, opens: bool) -> Piece {
        Piece { placed: 1, parts: 1, size: 3.0, solid, light_usage: 3, ..super::door_category_tests::piece(kind, opens) }
    }

    /// Three levels: a gate (h_0792d16a, which opens) and a large hall (h_0baf091a) in e16 and sdm_e34, the
    /// tutorial's tall grass (h_f5a90dbe, the same piece as h_e636d807, which is mp1's) and a piece the table
    /// lacks (h_e53f7cb9) in e16, and the grass in mp1.
    fn made_up() -> Lists {
        let level = |zone: &str, title: &str, pieces| LevelPieces { zone: zone.into(), title: title.into(), pieces };
        let levels = vec![
            level("e16", "Devil's Highway", vec![piece(0x0792_D16A, true, true), piece(0x0BAF_091A, true, false),
                                                  piece(0xF5A9_0DBE, false, false), piece(0xE53F_7CB9, true, false)]),
            level("sdm_e34", "The Pit", vec![piece(0x0792_D16A, true, true), piece(0x0BAF_091A, true, false)]),
            level("mp1", "Arena", vec![piece(0xE636_D807, false, false)]),
        ];
        let entries = levels.iter().enumerate().flat_map(|(l, v)| (0..v.pieces.len()).map(move |p| (l, p))).collect();
        let mut lists = Lists { levels, entries, scanned: true, ..default() };
        lists.rows = browser_rows(&lists);
        lists
    }

    /// What a row of `lists` says: its name, category, detail and keys.
    fn says(lists: &Lists, row: usize) -> (String, String, String, String) {
        let ListRow { label, category, detail, keys, .. } = browser_row(lists, &lists.rows[row]);
        (label, category, detail, keys)
    }

    /// The groups' rows come first, in the table's order, a piece once whatever lists it, its doubles in it:
    /// each picks its line's level (sdm_e34's gate, mp1's grass) or the first that has it (the hall, whose
    /// line names m08_a). Then every entry under its level, the hall (47 m) over the gate (16 m).
    #[test]
    fn a_group_s_row_stands_for_its_piece_s_entries() {
        let lists = made_up();
        let groups: Vec<(usize, usize)> = lists.rows.iter().filter_map(|r| r.group.as_ref().map(|g| (r.entry, g.1.len()))).collect();
        assert_eq!(groups, [(4, 2), (1, 2), (6, 2)]);
        assert_eq!(lists.rows.len(), 3 + lists.entries.len());
        assert!(lists.rows[3..].iter().all(|r| r.group.is_none()));
        assert_eq!(lists.rows[3..].iter().map(|r| r.entry).collect::<Vec<_>>(), [1, 0, 2, 3, 5, 4, 6]);
        assert_eq!(says(&lists, 0), ("Base gate, two passages".into(), DOORS_CATEGORY.into(), "16 m".into(),
                                     "h_0792d16a e16 Devil's Highway sdm_e34 The Pit Caspian Estuary opens".into()));
        assert_eq!(says(&lists, 2), ("Green grass, tall".into(), "Plants and grass".into(), "9.0 m".into(),
                                     "h_e636d807 h_f5a90dbe mp1 Arena e16 Devil's Highway Estuary no collision".into()));
        // under their levels: the double by its own name, the piece the table lacks by its hash
        assert_eq!((says(&lists, 5).0.as_str(), says(&lists, 5).1.as_str()), ("Green grass, tall, tutorial's", "e16  Devil's Highway"));
        assert_eq!(says(&lists, 6).0, "h_e53f7cb9");
        assert_eq!(DOORS_CATEGORY, groups::SCENERY.lines[0].group);
    }

    /// The search finds a piece's rows by its name, its group (its group's row), a level that has it, its
    /// types' hashes, "opens" and "no collision".
    #[test]
    fn the_search_finds_a_piece_every_way() {
        let lists = made_up();
        let hay: Vec<String> = lists.rows.iter().map(|r| haystack(&browser_row(&lists, r))).collect();
        let found = |q: &str| (0..lists.rows.len()).filter(|&i| matches(&hay[i], &words(q))).collect::<Vec<_>>();
        assert_eq!(found("green grass tall"), [2, 5, 9]);
        assert_eq!(found("plants"), [2]);
        assert_eq!(found("e16 grass"), [2, 5]);
        assert_eq!(found("the pit hall"), [1, 7]);
        assert_eq!(found("h_f5a90dbe"), [2, 5]);
        assert_eq!(found("h_e53f7cb9"), [6]);
        assert_eq!(found("opens"), [0, 4, 8]);
        assert_eq!(found("no collision"), [2, 5, 9]);
    }

    /// The pick's row: the row it was made on while that row picks it, else its row under its level.
    #[test]
    fn the_pick_s_row_is_the_one_made_on_or_its_level_s() {
        let lists = made_up();
        assert_eq!(picked_row(&lists, 0, 4), 0, "the gate's group row");
        assert_eq!(picked_row(&lists, 8, 4), 8, "its level's row");
        assert_eq!(picked_row(&lists, 0, 0), 4, "the pick moved off it: its level's");
        assert_eq!(picked_row(&lists, 8, 0), 4);
        assert_eq!(picked_row(&Lists::default(), 0, 0), 0, "before the list is in");
    }

    /// Every level's list as the menu has it (`pieces::scan_all` over the data, each level's title its zone),
    /// scanned once; None without the data.
    fn listed() -> Option<&'static Lists> {
        static LISTS: OnceLock<Option<Lists>> = OnceLock::new();
        LISTS.get_or_init(|| {
            let dir = std::env::var_os("BF_DATA_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("../Brute Force/data"));
            let common = Archive::open(&dir.join("common.tgz"), |n| n.ends_with(".xsb")).ok()?;
            let mut schemas = SchemaSet::default();
            for n in common.find("", ".xsb") {
                schemas.add(common.get(&n)?).ok()?;
            }
            let mut zones: Vec<String> = std::fs::read_dir(&dir).ok()?.filter_map(|e| e.ok())
                .filter_map(|e| e.file_name().to_str().and_then(|n| n.strip_suffix(".tgz")).map(String::from))
                .filter(|n| !["common", "mp_common", "splash_screen"].contains(&n.as_str())).collect();
            zones.sort();
            let levels: Vec<LevelPieces> = bf_viewer::bf::pieces::scan_all(&schemas, &dir, &zones).into_iter().filter_map(|(zone, r)| {
                let pieces = r.expect("every level is read");
                (!pieces.is_empty()).then(|| LevelPieces { title: zone.clone(), zone, pieces })
            }).collect();
            let entries = levels.iter().enumerate().flat_map(|(l, v)| (0..v.pieces.len()).map(move |p| (l, p))).collect();
            let mut lists = Lists { levels, entries, scanned: true, ..default() };
            lists.rows = browser_rows(&lists);
            Some(lists)
        }).as_ref()
    }

    /// A group's row picks its line's type in the level its line names, and a map file that names them makes
    /// that very piece again (`find_piece`, the load's).
    #[test]
    fn every_group_row_is_a_piece_a_map_file_makes_again() {
        let Some(lists) = listed() else { return };
        for r in &lists.rows {
            let Some((line, _)) = &r.group else { continue };
            let (zone, piece) = (lists.levels[lists.entries[r.entry].0].zone.as_str(), source(lists, r.entry).1);
            assert_eq!((piece.kind, zone), (line.key, line.column("row_level")), "{}", line.name);
            assert_eq!(find_piece(lists, &format!("{zone}:h_{:08x}", piece.kind)), Some(r.entry), "{}: {zone}:h_{:08x}", line.name, piece.kind);
        }
    }

    /// Every type the levels list is in one group's row, under its own type or the one it's the same as,
    /// but for the one with no name (h_e53f7cb9), which is under its hash in its levels. The rows go by the
    /// table's 14 groups in its order, their names all different.
    #[test]
    fn each_listed_type_has_one_group_row() {
        let Some(lists) = listed() else { return };
        let mut rows: HashMap<u32, usize> = HashMap::new();
        let (mut names, mut categories) = (HashSet::new(), vec![]);
        for r in &lists.rows {
            let Some((line, of)) = &r.group else { continue };
            assert!(names.insert(line.name), "two rows called {:?}", line.name);
            categories.push(line.group);
            for kind in of.iter().map(|&e| source(lists, e).1.kind).collect::<HashSet<u32>>() {
                *rows.entry(kind).or_default() += 1;
            }
        }
        assert!(rows.values().all(|&n| n == 1), "{rows:?}");
        let listed: std::collections::BTreeSet<u32> = (0..lists.entries.len()).map(|e| source(lists, e).1.kind).collect();
        let without: Vec<u32> = listed.iter().copied().filter(|k| !rows.contains_key(k)).collect();
        assert_eq!(without, [0xE53F_7CB9]);
        let unnamed: Vec<ListRow> = lists.rows.iter().filter(|r| source(lists, r.entry).1.kind == 0xE53F_7CB9).map(|r| browser_row(lists, r)).collect();
        assert!(!unnamed.is_empty() && unnamed.iter().all(|r| r.label == "h_e53f7cb9" && r.category.contains("  ")), "{unnamed:?}");
        categories.dedup();
        assert_eq!((categories.len(), categories[0]), (14, DOORS_CATEGORY));
    }

    /// Every row is found by what it says: a group's by its name, its group and each level that has its piece
    /// with that level's type; a level's by its piece's name, its level and its type.
    #[test]
    fn the_search_finds_every_listed_piece() {
        let Some(lists) = listed() else { return };
        for r in &lists.rows {
            let row = browser_row(lists, r);
            let hay = haystack(&row);
            let found = |q: &str| matches(&hay, &words(q));
            let level = lists.levels[lists.entries[r.entry].0].zone.as_str();
            match &r.group {
                Some((line, of)) => {
                    assert!(found(line.name) && found(line.group), "{}", line.name);
                    for &e in of {
                        let (zone, kind) = (&lists.levels[lists.entries[e].0].zone, source(lists, e).1.kind);
                        assert!(found(&format!("{zone} h_{kind:08x}")), "{}: {zone} h_{kind:08x}", line.name);
                    }
                }
                None => {
                    let kind = source(lists, r.entry).1.kind;
                    assert!(found(&format!("{} {level} h_{kind:08x}", row.label)), "{level} h_{kind:08x}");
                }
            }
        }
    }
}
