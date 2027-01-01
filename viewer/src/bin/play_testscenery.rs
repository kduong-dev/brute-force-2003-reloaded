//! The test tools' scenery menu (#185, the first part of the map creation epic #190): any level's
//! buildings and static scenery, put on the test map or on whatever level a test session is on.
//! Demo tooling, not the game: the key (P), the layout and the limits are the demo's choices.
//!
//!  - The list: the levels of the game's list (play_testworld.rs `level_list`), each with its
//!    static scenery by bf/pieces.rs's rule (the game-objects whose type is OT_STATIC_GEOMETRY and
//!    doesn't break), by its type's name (a hash: the data names none), the largest first, with its
//!    size, its parts and how many its level places; one that can stand open says "opens". Read from the
//!    archives on threads (`pieces::scan_all`) the first time the menu opens, once a session.
//!  - The menu: Up / Down picks, Page Up / Down jumps a level, the wheel turns the copy 15
//!    degrees a notch, a click or Enter puts one there (the menu stays open for more), P (`\` in play,
//!    #268: P is the first-person view's there) or Esc closes it. As the object menu's (O): a see-through copy stands at the crosshair; in the free
//!    camera it hangs in the air on the crosshair's ray (Shift + the wheel: how far), a yellow
//!    ring at its foot, and it's put where it hangs (scenery never moves).
//!  - A piece's origin goes where it's put, as its level places it: a building's floor on the
//!    ground (what its level sinks into its terrain goes under the floor).
//!  - Doors and gates (#1001) stay shut or stay open: shut as their level places them, open at the
//!    end of the clip that opens them (bf/pieces.rs `Piece::open`), drawn and collided so. Or they work
//!    (#725, play_placed_doors.rs): they open when someone walks up, or with a switch beside them, by
//!    both halves of their leaves or by one alone, and shut again or stay open (`DoorSet`). In edit mode
//!    `DOOR_KEY` (or the screen's button) sets the copy's, with Shift (or the next button) its half, with Alt
//!    (or the last button) whether it stays open, and the selection has its own
//!    (play_editor_select.rs) for one already placed; a new one stays shut until asked otherwise
//!    (Reloaded's own choice: the game's doors and gates start shut); only a piece that can open goes in
//!    so (`new_pending`). The tool makes a piece for its listing's setting and makes it anew as that
//!    changes (`DoorSet::shape`): its leaves where they stand, its collision, and for one that works
//!    what moves it (`PlacedDoor`). The ones that work go into the map's collision together, all that are
//!    ready in a frame (`add_doors`): each time something is added the whole of it is copied, and a map
//!    file can have dozens of them. The editor's browser lists them together, first, under
//!    `DOORS_CATEGORY` instead of their levels' categories, but for three things with a door, and with
//!    the doors and hatches that only stand one way (bf/pieces.rs `Piece::is_door`); each row there
//!    names its level.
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
use bf_viewer::arena::{DoorTris, PartTris};
use bf_viewer::bf::pieces::Piece;
use bf_viewer::level_scene::{indoor_lit, indoor_material, Lamps, LevelMaterial, ObjectPart};
use super::editor_indoor::LightUse;
use super::placed_doors::{half_word, DoorSet, PlacedDoor, Shape};

/// How many pieces built but not placed are kept (their meshes, materials and collision), the
/// least recently picked dropped first: what browsing holds beyond the one archive (the demo's).
const KEEP_UNPLACED: usize = 6;
/// The hooks' placements at x, z look for the floor under this height above the controlled
/// character (m): the object menu's 50 (play_testtools.rs `object_tool`).
const FLOOR_FROM: f32 = 50.0;
/// The key that sets how the door being put down opens (#1001, #725: the next of `Opens::ALL`), and the
/// selected one's (play_editor_select.rs): C, free in edit mode (in play it's the dodge, so the menu
/// reads it in edit mode only). With Shift, which half of its leaves opens (`DoorSet::next_half`); with Alt,
/// whether it stays open once it has opened (`DoorSet::set_once`). Reloaded's own.
pub(super) const DOOR_KEY: KeyCode = KeyCode::KeyC;

/// One of the settings of the door about to go in (`Menu::door`), which `DOOR_KEY` and the menu's buttons after
/// `copy_buttons`' step on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DoorSetting {
    /// The placed blade hazard (#999).
    Blades,
    /// how it opens (#1001, #725)
    How,
    /// which half of its leaves does (#725)
    Half,
    /// whether it stays open once it has opened (#725)
    Stays,
}

impl DoorSetting {
    /// The ones `piece` has, in their buttons' order: none for one that can't stand open (#1001), and the half only for
    /// a door that has halves.
    fn of(piece: &Piece) -> Vec<DoorSetting> {
        if piece.blade.is_some() { return vec![DoorSetting::Blades]; }
        let halves = piece.rig.as_ref().is_some_and(|r| r.halves());
        match piece.open {
            None => vec![],
            Some(_) if halves => vec![DoorSetting::How, DoorSetting::Half, DoorSetting::Stays],
            Some(_) => vec![DoorSetting::How, DoorSetting::Stays],
        }
    }

    /// Its button on the menu, for a door set as `door` says.
    fn button(self, door: DoorSet) -> super::editor_screen::ToolButton {
        match self {
            DoorSetting::Blades => blade_button(door),
            DoorSetting::How => door_button(Some(door)),
            DoorSetting::Half => leaf_button(Some(door)),
            DoorSetting::Stays => stays_button(Some(door)),
        }
    }

    /// Steps it on in the menu's `door`, about to go in as `piece`: what the status bar says of that.
    fn step(self, door: &mut DoorSet, piece: &Piece) -> String {
        if piece.blade.is_some() && matches!(self, DoorSetting::How | DoorSetting::Blades) {
            let (to, says) = door.toggle_blade();
            *door = to;
            return format!("Shrike {says}");
        }
        if piece.open.is_none() {
            return "That piece can't open".into();
        }
        let says = match self {
            DoorSetting::Blades => return "That door has no blades".into(),
            DoorSetting::How => {
                *door = door.opened(door.how.next());
                door.says()
            }
            DoorSetting::Half if !DoorSetting::of(piece).contains(&self) => return "That door has no halves".into(),
            DoorSetting::Half => {
                *door = door.next_half();
                door.half_says().into()
            }
            DoorSetting::Stays => match door.set_once(None) {
                Ok(to) => {
                    *door = to;
                    to.once_says().into()
                }
                Err(why) => why,
            },
        };
        format!("The door {says}")
    }
}

/// The category of the editor's browser that the doors and gates are listed under, in place of their
/// levels' (#1001, the product owner's request): the pieces `Piece::is_door` takes. The browser puts
/// it first (play_editor_screen.rs `categories`). Reloaded's own.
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

/// The session's list (kept across level switches): the levels with static scenery and the
/// menu's entries (a level and its piece, by index) in order; the scan while it runs. The map
/// editor's selection reads it for its rows' pictures (`piece_thumb`, #187).
#[derive(Resource, Default)]
pub(super) struct Lists {
    levels: Vec<LevelPieces>,
    entries: Vec<(usize, usize)>,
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

    /// Level `zone`'s piece of type (or archetype) `kind`, if it's a door that can open (#1001,
    /// `Piece::open`): what the selection sets and hangs its switches by (#725). None before the list is
    /// in.
    pub(super) fn door(&self, zone: &str, kind: u32) -> Option<&Piece> {
        find_piece(self, &format!("{zone}:h_{kind:08x}")).map(|i| source(self, i).1).filter(|p| p.open.is_some() || p.blade.is_some())
    }

    /// The lift of level `zone`'s piece of type (or archetype) `kind` (#1001, `Piece::lift`, 0 for a
    /// piece that has none): None before the list is in, when it isn't known.
    pub(super) fn lift(&self, zone: &str, kind: u32) -> Option<f32> {
        self.scanned.then(|| find_piece(self, &format!("{zone}:h_{kind:08x}")).map_or(0.0, |i| source(self, i).1.lift.unwrap_or(0.0)))
    }
}

/// The door's button (#1001, #725), the menu's copy's and the selection's, naming `DOOR_KEY` and how the
/// door opens ("Door: auto (C)"), lit for one that doesn't stay shut; None for what isn't a door that
/// opens (plain "Door", in the selection's panel, whose buttons stay put).
pub(super) fn door_button(door: Option<DoorSet>) -> super::editor_screen::ToolButton {
    let text = door.map_or_else(|| "Door (C)".to_string(), |d| format!("Door: {} (C)", d.how.word()));
    super::editor_screen::ToolButton { text, on: door.is_some_and(|d| d.shows()) }
}

/// C toggles the motor and its damage together, both before placement and in the selection.
pub(super) fn blade_button(door: DoorSet) -> super::editor_screen::ToolButton {
    let state = if door.blade_off { "off" } else { "on" };
    super::editor_screen::ToolButton { text: format!("Blades: {state} (C)"), on: !door.blade_off }
}

/// The leaf's button beside it (#725): which half of the door's leaves opens, lit for one alone; None for a
/// door that has no halves, and for everything else.
pub(super) fn leaf_button(door: Option<DoorSet>) -> super::editor_screen::ToolButton {
    let text = door.map_or_else(|| "Leaf (Shift+C)".to_string(), |d| format!("Leaf: {} (Shift+C)", half_word(d.half)));
    super::editor_screen::ToolButton { text, on: door.is_some_and(|d| d.half.is_some()) }
}

/// The button after those (#725): whether a door that opens in play shuts again, or stays open once it has, lit
/// if it does; plain for one that only stands shut or open (`DoorSet::once`), and for everything else.
pub(super) fn stays_button(door: Option<DoorSet>) -> super::editor_screen::ToolButton {
    let once = door.and_then(|d| d.once());
    let word = once.map_or("Once open", |stays| if stays { "Stays open" } else { "Shuts again" });
    super::editor_screen::ToolButton { text: format!("{word} (Alt+C)"), on: once == Some(true) }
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
/// their materials), a door's collision part by part (#725: what it stands open and works by; none for
/// every other piece) with what it has been made into so far, by its shape, how many are placed and when
/// it was last wanted (`Menu::clock`).
struct Built {
    entry: usize,
    parts: Vec<ObjectPart>,
    collision: Arc<Vec<([Vec3; 3], u8)>>,
    door: Vec<PartTris>,
    solids: Vec<(Shape, Solid)>,
    placed: u32,
    used: u64,
}

/// A piece's collision as it goes into the arena: a still one's triangles (`Arena::place`) or a working
/// door's (`Arena::place_doors`).
#[derive(Clone)]
enum Solid {
    Still(Arc<Vec<([Vec3; 3], u8)>>),
    Works(Arc<DoorTris>),
}

impl Solid {
    /// How many triangles it has (a working door's leaves counted once).
    fn count(&self) -> usize {
        match self {
            Solid::Still(t) => t.len(),
            Solid::Works(t) => t.count(),
        }
    }

    /// A still piece's put into the map's arena at `place`: the arena and its object number there. None for
    /// one without collision, which leaves the arena as it is, and for a door's that works, which waits for
    /// the frame's others (`WaitingDoor`).
    fn place(&self, place: Mat4) -> Option<(Arc<world::Arena>, u32)> {
        match self {
            Solid::Still(t) if !t.is_empty() => Some(world::Arena::place(t, place, GROUND)),
            _ => None,
        }
    }
}

/// A door that works (#725), just put down or just set to, whose collision waits to go into the map's with
/// those of the frame's others (`add_doors`): its listing's number, its piece, the half that works, the root it
/// hangs under and where that stands, its collision (its own frame) and its drawn parts by name.
struct WaitingDoor<'a> {
    id: u32,
    piece: &'a Piece,
    half: Option<bf_viewer::door_rig::Side>,
    root: Entity,
    at: Mat4,
    collision: Arc<DoorTris>,
    parts: Vec<(Entity, u32)>,
}

/// Where the leaves of `piece` that stand open for `shape` are (#1001, `Piece::open`; by one half alone
/// #725, `DoorRig::open`): none for a door that's shut, or works, which starts shut.
fn pose_of(piece: &Piece, shape: Shape) -> Vec<(u32, Transform)> {
    match (shape, &piece.rig) {
        (Shape::Open(Some(half)), Some(rig)) => rig.open(Some(half)),
        (Shape::Open(_), _) => piece.open.as_ref().map(|p| p.to_vec()).unwrap_or_default(),
        _ => vec![],
    }
}

impl Built {
    /// Its parts as `shape` has them, `piece` being its own.
    fn posed(&self, piece: &Piece, shape: Shape) -> Vec<ObjectPart> {
        let pose = pose_of(piece, shape);
        self.parts.iter().map(|p| ObjectPart { at: pose.iter().find(|x| x.0 == p.name).map_or(p.at, |x| x.1), ..p.clone() }).collect()
    }

    /// Its collision as `shape` has it, kept for the next one placed so.
    fn solid(&mut self, piece: &Piece, shape: Shape) -> Solid {
        if shape == Shape::Shut {
            return Solid::Still(self.collision.clone());
        }
        if let Some((_, s)) = self.solids.iter().find(|s| s.0 == shape) {
            return s.clone();
        }
        let solid = match (shape, &piece.rig) {
            (Shape::Works(half), Some(rig)) => Solid::Works(Arc::new(DoorTris::of(&self.door, &rig.open(half)))),
            _ => Solid::Still(Arc::new(bf_viewer::arena::stood(&self.door, &pose_of(piece, shape)))),
        };
        self.solids.push((shape, solid.clone()));
        solid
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
/// its level for a new one) and how its listing has it open (#1001, #725).
struct Pending {
    entry: usize,
    at: Where,
    yaw: f32,
    id: Option<u32>,
    light: LightUse,
    door: DoorSet,
}

/// A new piece's placement from the menu (a click, Enter or a hook): entry `entry` at `at`, turned
/// `yaw`, under the next number and lit as its level lights it. The menu's `door` (#1001) stays set
/// while other pieces are picked, so a piece takes of it only what it can do (`DoorSet::fit`): a wall
/// put down after an open gate is listed, and saved, shut.
fn new_pending(lists: &Lists, entry: usize, at: Where, yaw: f32, door: DoorSet) -> Pending {
    Pending { entry, at, yaw, id: None, light: LightUse::Level, door: door.fit(source(lists, entry).1) }
}

/// The menu on this map (`start_map` makes it anew): the entry picked, its turn and how a door
/// put down opens (#1001, #725, `DOOR_KEY`), the see-through copy (its entity, entry and the shape it
/// is drawn in), the hooks waiting for the list, the selection's pieces to make waiting for it
/// (#187), the placements waiting for their piece, the archive loading and the one held, the archives
/// that couldn't be loaded (not asked for again on this map: #185's review), the pieces built, the
/// map's lamps (a level's lights, or the flat test map's floor lights and indoor light, #705:
/// play_editor_indoor.rs `Indoor::flat_lamps`) and the indoor copies of the materials made from them
/// (#705: a part its level lights by its indoor pair, `level_scene::indoor_material`), a clock for the
/// pieces' use, and how many pieces have been placed (the log's).
#[derive(Resource, Default)]
struct Menu {
    pick: usize,
    yaw: f32,
    door: DoorSet,
    ghost: Option<(Entity, usize, Shape)>,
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

/// A piece of scenery put down: the level it's from, its type, the shape it's drawn and collided in
/// (#1001, #725: its listing's as it was last followed), its menu entry and its drawn parts (in
/// `Built::parts`' order), which a door's pose moves.
#[derive(Component)]
pub(super) struct PlacedScenery {
    pub(super) zone: String,
    pub(super) kind: u32,
    shape: Shape,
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

/// The editor's screen's row for `piece` of level `zone` (titled `title`), built from `archive`: its
/// type, its size ("opens" before it for one with an open pose, so the search finds those, #1001), and
/// to search by its archetype, how many its level places and whether it has collision. A door or gate
/// (`Piece::is_door`) goes under `DOORS_CATEGORY` instead of its level's category, its level named in
/// its detail (and searched by with the level's title).
fn row(zone: &str, title: &str, archive: &str, piece: &Piece) -> super::editor_screen::ListRow {
    let solid = if piece.solid { "" } else { " no collision" };
    let keys = format!("h_{:08x} x{}{solid}", piece.archetype, piece.placed);
    let size = format!("{}{}", if piece.open.is_some() { "opens  " } else { "" }, size_word(piece));
    let (category, detail, keys) = if piece.is_door() {
        (DOORS_CATEGORY.to_string(), format!("{zone}  {size}"), format!("{keys} {title}"))
    } else {
        (format!("{zone}  {title}"), size, keys)
    };
    super::editor_screen::ListRow {
        label: format!("h_{:08x}", piece.kind),
        category,
        detail,
        keys,
        thumb: super::thumbs::Thumb::Scenery { archive: archive.to_string(), archetype: piece.archetype },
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

/// A piece's size for the editor's screen's row: a tenth of a metre under 10 m, whole metres above
/// (as `label`).
fn size_word(p: &Piece) -> String {
    if p.size < 10.0 { format!("{:.1} m", p.size) } else { format!("{:.0} m", p.size) }
}

/// The scenery menu (P, the tool registry's key) and its hooks: the list, picking, the
/// see-through copy, loading and building the pieces wanted, placing them (each listed in the
/// editor's `Placements`). In edit mode its list, pick and the copy's options are the editor's
/// screen's too (play_editor_screen.rs `ToolLists`): the pieces under their levels, a row clicked
/// there the pick, whose copy follows the pointer, and a click in the world places it.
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
        let mb = super::testworld::process_mb().map_or(String::new(), |(ws, _)| format!("; process {ws:.0} MB"));
        println!("test tools: scenery of {} levels, {} pieces ({placements} placements of {} types), listed in {secs:.1} s{mb}",
                 lists.levels.len(), lists.entries.len(), kinds.len());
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
    // the editor's screen's requests: a row is the pick, a button turns or moves the copy, or (a
    // door's, #1001, #725) sets how it opens, as `DOOR_KEY` does in edit mode
    let (want, press) = seam.of(Panel::Scenery).take();
    if let Some(i) = want.map(|a| a.row()).filter(|&i| i < n) {
        menu.pick = i;
    }
    let held = |either: [KeyCode; 2]| keys.any_pressed(either);
    let key = tools.edit && tools.panel == Panel::Scenery && !held([KeyCode::ControlLeft, KeyCode::ControlRight]) && keys.just_pressed(DOOR_KEY);
    let mut setting = key.then(|| {
        if held([KeyCode::AltLeft, KeyCode::AltRight]) {
            DoorSetting::Stays
        } else if held([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
            DoorSetting::Half
        } else {
            DoorSetting::How
        }
    });
    let copy = super::testtools::copy_buttons().len();
    match press {
        Some(k) if k < copy => super::testtools::copy_button(k, &mut menu.yaw, &mut tools.air),
        Some(k) if n > 0 => setting = DoorSetting::of(source(&lists, menu.pick).1).get(k - copy).copied(),
        _ => {}
    }
    if let Some(setting) = setting.filter(|_| n > 0) {
        let message = setting.step(&mut menu.door, source(&lists, menu.pick).1);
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
                (Some((xz, yaw, up)), _) => menu.pending.push(new_pending(&lists, entry, Where::At(xz, up), yaw, menu.door)),
                (None, Some(s)) => {
                    if p.is_some() {
                        menu.pick = entry;
                    }
                    menu.pending.push(new_pending(&lists, entry, Where::Spot(s), menu.yaw, menu.door));
                }
                (None, None) => status.message = Some(("Nothing under the crosshair".into(), super::testtools::MESSAGE_TIME)),
            }
        }
        // (the selection's: each piece by its level and type, put where its listing has it)
        for r in std::mem::take(&mut menu.remakes) {
            let super::editor::Thing::Scenery { zone, kind, light, door, lift, .. } = &r.thing else { continue };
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
            menu.pending.push(Pending { entry, at: Where::Listed { spot, origin, lift }, yaw: r.yaw, id: Some(r.id), light: *light, door: *door });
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
                Some(s) => menu.pending.push(new_pending(&lists, menu.pick, Where::Spot(s), menu.yaw, menu.door)),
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
            // (a door's part by part, #1001, #725: what it stands open by and works by, `Built::solid`)
            let door = if piece.open.is_some() { bf_viewer::arena::part_tris(&held.game, piece.archetype) } else { vec![] };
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
            menu.built.push(Built { entry: e, parts, collision: Arc::new(collision), door, solids: vec![], placed: 0, used: menu.clock });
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
    // (the doors that work, whose collision goes in together: `add_doors`)
    let mut doors: Vec<WaitingDoor> = vec![];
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
                // (the floor there, with the doors put down before it: theirs go in first)
                add_doors(&mut commands, &mut doors, log, player.sim_time);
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
        let thing = super::editor::Thing::Scenery { zone: zone.clone(), kind: piece.kind, archetype: piece.archetype, light: p.light, door: p.door,
                                                    lift: Some(lift) };
        placements.add_as(id, thing, origin, p.yaw, matches!(at, Spot::Air { .. }), Some(root));
        commands.entity(root).insert(super::editor::PlacedId(id));
        let built = &mut menu.built[b];
        // (as its level lights it, #705: each part by the pair its level's light-usage for the type picks, `indoor_lit`; the
        // selection's Indoor and Outdoor are play_editor_indoor.rs `relight`'s)
        let cache = &mut menu.indoor;
        // (a door as its listing says, #1001, #725, if it can)
        let (shape, stands) = (p.door.shape(piece), place.compute_matrix());
        let (parts, solid) = (built.posed(piece, shape), built.solid(piece, shape));
        let triangles = solid.count();
        let drawn = bf_viewer::level_scene::spawn_object_parts(&mut commands, &parts, root, |part| {
            if indoor_lit(piece.light_usage, part.indoor) { indoor_material(&mut assets.materials, cache, &part.material) } else { part.material.clone() }
        });
        // its collision into the map's (a piece with none leaves the arena as it is), under an object
        // number of its own that the map editor's selection moves and deletes it by (#622, `InArena`); a
        // door's that works with the frame's others, once they are all put down (`add_doors`)
        let t = Instant::now();
        if let (Shape::Works(half), Solid::Works(collision)) = (shape, &solid) {
            doors.push(WaitingDoor { id, piece, half, root, at: stands, collision: collision.clone(), parts: named(&drawn, &parts) });
        } else if let Some((arena, object)) = solid.place(stands) {
            commands.entity(root).insert(super::editor::InArena { object, rest: stands });
            if log {
                println!("t {:.2}: scenery: the collision of 1 piece added in {:.0} ms; arena {} triangles", player.sim_time,
                         t.elapsed().as_secs_f32() * 1000.0, arena.stats().0);
            }
        }
        if let Some(rig) = &piece.blade {
            let moving: Vec<_> = drawn.iter().zip(&parts).filter_map(|(&e, part)| (part.name == rig.axe.name).then_some(e)).collect();
            if !moving.is_empty() {
                commands.entity(root).insert(super::placed_doors::Blade { rig: rig.clone(), parts: moving, phase: 0.0 });
            }
        }
        commands.entity(root).insert(PlacedScenery { zone: zone.clone(), kind: piece.kind, shape, entry: p.entry, parts: drawn });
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
            println!("t {:.2}: placed scenery {zone} h_{:08x} (arch h_{:08x}, {:.1} m) at {:.2} {how} turned {:.0} deg{}: {} collision triangles; {} placed on this map",
                     player.sim_time, piece.kind, piece.archetype, piece.size, origin, p.yaw.to_degrees(), p.door.words(), triangles,
                     menu.placed);
        }
    }
    // the placed doors the selection has set (#1001, #725, or its undo or redo): their listing's word,
    // their parts moved, their collision made anew and what moves one that works put on or taken off
    for p in &placements.list {
        let (Some(root), super::editor::Thing::Scenery { door, .. }) = (p.entity, &p.thing) else { continue };
        let Ok((mut piece, at, collision)) = placed.get_mut(root) else { continue };
        let own = source(&lists, piece.entry).1;
        // (nothing to follow: said before the lookups, as this runs every frame)
        let shape = door.shape(own);
        if piece.shape == shape {
            continue;
        }
        let Some(b) = menu.built.iter_mut().find(|b| b.entry == piece.entry) else { continue };
        piece.shape = shape;
        let (parts, solid) = (b.posed(own, shape), b.solid(own, shape));
        for (&e, part) in piece.parts.iter().zip(&parts) {
            commands.entity(e).try_insert(part.at);
        }
        // (the arena holds a piece's collision under a number of its own: the old one out, the new one
        // in; a piece with none leaves the arena as it is)
        if let Some((c, a)) = collision.zip(world::arena()) {
            a.take_out(c.object);
        }
        commands.entity(root).remove::<PlacedDoor>();
        let at = at.compute_matrix();
        if let (Shape::Works(half), Solid::Works(collision)) = (shape, &solid) {
            doors.push(WaitingDoor { id: p.id, piece: own, half, root, at, collision: collision.clone(), parts: named(&piece.parts, &parts) });
        } else if let Some((_, object)) = solid.place(at) {
            commands.entity(root).insert(super::editor::InArena { object, rest: at });
        }
        if log {
            println!("t {:.2}: scenery {} h_{:08x} now {shape:?}: {} collision triangles", player.sim_time, piece.zone, piece.kind, solid.count());
        }
    }
    add_doors(&mut commands, &mut doors, log, player.sim_time);
    // the see-through copy: the picked piece, once built, at the crosshair, a door open or shut as it
    // will go in
    let want = (open && n > 0).then(|| menu.built.iter().find(|b| b.entry == menu.pick)).flatten().map(|b| (b.entry, menu.door.shape(source(&lists, b.entry).1)));
    if menu.ghost.map(|g| (g.1, g.2)) != want {
        if let Some((e, ..)) = menu.ghost.take() {
            commands.entity(e).despawn();
        }
        if let Some((i, shown)) = want {
            let root = commands.spawn((Transform::default(), Visibility::Hidden, SceneryGhost, Name::new("scenery ghost"))).id();
            let parts = menu.built.iter().find(|b| b.entry == i).expect("built").posed(source(&lists, i).1, shown);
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
    // the editor's screen: the pieces under their levels, the doors and gates under their own
    // category (`row`; its thumbnail by the archive it's built from, as `source` names it, #521),
    // the pick, the copy's options and what's under way
    if tools.edit && open {
        let tool = seam.of(Panel::Scenery);
        tool.rows_of("scenery", n, || (0..lists.entries.len()).map(|e| {
            let level = &lists.levels[lists.entries[e].0];
            let (archive, piece) = source(&lists, e);
            row(&level.zone, &level.title, archive, piece)
        }).collect());
        tool.pick = (n > 0).then_some(menu.pick);
        let at = super::testtools::aim_word(&tools);
        // (the pieces on the map now: the selection deletes some, #622)
        let first = format!("turned {:.0} deg   {} placed on this map", menu.yaw.to_degrees(), placed.iter().count());
        let second = if !lists.scanned {
            "listing every level's scenery...".to_string()
        } else if n > 0 && menu.failed.contains(source(&lists, menu.pick).0) {
            format!("no scenery from {} (it couldn't be loaded)", source(&lists, menu.pick).0)
        } else if let Some((a, _)) = &menu.loading {
            format!("loading {a}...")
        } else if n > 0 && !menu.built.iter().any(|b| b.entry == menu.pick) {
            format!("building ({})...", source(&lists, menu.pick).0)
        } else {
            format!("a click: placed {:.1} m along {at}, where it hangs", tools.air)
        };
        let mut buttons = super::testtools::copy_buttons();
        if n > 0 {
            buttons.extend(DoorSetting::of(source(&lists, menu.pick).1).into_iter().map(|s| s.button(menu.door)));
        }
        tool.show(buttons, format!("{first}\n{second}"));
    }
}

/// The waiting doors' collision into the map's (`Arena::place_doors`: the shared arena copied once for them
/// all), and on each one's root the object number it's under and where it stands (`editor::InArena`), and what
/// moves it (`PlacedDoor`), with its leaves' flags there. With BF_TOOLS_LOG (`log`), how long it took, at the
/// player's time `now`.
fn add_doors(commands: &mut Commands, doors: &mut Vec<WaitingDoor>, log: bool, now: f32) {
    if doors.is_empty() {
        return;
    }
    let t = Instant::now();
    let put = world::Arena::place_doors(doors.iter().map(|d| (&*d.collision, d.at)), GROUND);
    if log {
        let ms = t.elapsed().as_secs_f32() * 1000.0;
        println!("t {now:.2}: scenery: the collision of {} working door(s) added in {ms:.0} ms; arena {} triangles", doors.len(),
                 world::arena().map_or(0, |a| a.stats().0));
    }
    for (d, (object, flags)) in doors.drain(..).zip(put) {
        let mut root = commands.entity(d.root);
        root.insert(super::editor::InArena { object, rest: d.at });
        if let Some(works) = PlacedDoor::new(d.id, d.piece, d.half, d.parts.into_iter(), flags) {
            root.insert(works);
        }
    }
}

/// Drawn parts by name, as a door is moved by them (`PlacedDoor::new`): `drawn`, each `parts`' in order.
fn named(drawn: &[Entity], parts: &[ObjectPart]) -> Vec<(Entity, u32)> {
    drawn.iter().copied().zip(parts.iter().map(|p| p.name)).collect()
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
    let door = menu.door.fit(piece);
    if piece.blade.is_some() {
        s += &format!("{}\n", blade_button(door).text);
    } else if door.how != super::placed_doors::Opens::Shut {
        s += &format!("the door {}\n", door.says());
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
    fn piece(kind: u32, opens: bool) -> Piece {
        Piece { kind, archetype: kind, placed: 2, parts: 4, size: 15.9, solid: true, common: false,
                open: opens.then(|| std::sync::Arc::new(vec![])), rig: None, blade: None, light_usage: 2, lift: None }
    }

    /// #1001: a door or gate's row is under "Doors and gates", not its level's category, and names its
    /// level; one with an open pose says "opens", as its line does. The others are as they were, and so
    /// is a thing with a door (`NOT_DOORS`) but for the word.
    #[test]
    fn a_door_s_row_is_under_the_doors_and_gates() {
        let says = |r: super::super::editor_screen::ListRow| (r.label, r.category, r.detail, r.keys);
        let gate = piece(0x0792_D16A, true);
        assert_eq!(says(row("e16", "Devil's Highway", "e16", &gate)),
                   ("h_0792d16a".into(), "Doors and gates".into(), "e16  opens  16 m".into(), "h_0792d16a x2 Devil's Highway".to_string()));
        assert_eq!(label(&gate), "h_0792d16a  16 m, 4 parts, opens  (x2 in its level)");
        // a still one (a blade door) goes there too, without "opens"
        let blade = piece(bf_viewer::bf::pieces::STILL_DOORS[0], false);
        let (_, category, detail, _) = says(row("m09_b", "The Hive", "m09_b", &blade));
        assert_eq!((category.as_str(), detail.as_str()), (DOORS_CATEGORY, "m09_b  16 m"));
        // a thing with a door (the dropship) stays under its level
        let ship = piece(bf_viewer::bf::pieces::NOT_DOORS[0], true);
        let (_, category, detail, _) = says(row("e10", "Level", "e10", &ship));
        assert_eq!((category.as_str(), detail.as_str()), ("e10  Level", "opens  16 m"));
        let wall = piece(0x0BAF_091A, false);
        assert_eq!(says(row("e16", "Devil's Highway", "e16", &wall)),
                   ("h_0baf091a".into(), "e16  Devil's Highway".into(), "16 m".into(), "h_0baf091a x2".to_string()));
    }

    /// #1001's review: the menu's setting stays set for later picks, so a piece takes it only if it can
    /// open: a gate put down open and then a wall make a map file with one `pose`.
    #[test]
    fn only_a_piece_that_opens_goes_in_open() {
        use super::super::editor_maps::{FilePlacement, FileThing, MapFile};
        use super::super::placed_doors::Opens;
        let level = LevelPieces { zone: "e16".into(), title: "Devil's Highway".into(), pieces: vec![piece(0x0792_D16A, true), piece(0x0BAF_091A, false)] };
        let lists = Lists { levels: vec![level], entries: vec![(0, 0), (0, 1)], ..default() };
        let placed: Vec<FilePlacement> = [0, 1].map(|entry| {
            let p = new_pending(&lists, entry, Where::At(Vec2::ZERO, 0.0), 0.0, DoorSet::default().opened(Opens::Open));
            let piece = source(&lists, p.entry).1;
            let thing = FileThing::Scenery { zone: "e16".into(), kind: piece.kind, archetype: piece.archetype, light: p.light, door: p.door, lift: 0.0 };
            FilePlacement { id: entry as u32 + 1, thing, at: Vec3::ZERO, yaw: p.yaw, air: false, sunk: 0.0 }
        }).into();
        let text = MapFile { level: "flat".into(), placed, ..default() }.to_json();
        assert_eq!((text.matches("\"pose\"").count(), text.matches("\"h_0baf091a\"").count() > 0), (1, true), "{text}");
    }

    /// #725: the menu's buttons are the settings the pick has, in order: three for a door with halves, two for one without, none for
    /// a wall. Each steps its own setting on, which stays set for the next pick; the rest say why they can't, and change
    /// nothing. A piece takes of them only what it can do.
    #[test]
    fn a_door_s_buttons_step_its_settings() {
        use super::super::placed_doors::Opens;
        use bf_viewer::door_rig::{DoorRig, RigLeaf, Side};
        use bf_viewer::level_scene::LeafMotion;
        let leaf = |with| RigLeaf { name: 1, closed: Transform::IDENTITY, motion: LeafMotion::Slide { axis: Vec3::X, travel: 1.0, curve: vec![], interval: 0.0 },
                                    clip: 1, duration: 1.0, shut: (Vec3::ZERO, Vec3::ONE), own: (Vec3::ZERO, Vec3::ONE), with };
        let door = |with: [[bool; 2]; 2]| {
            let rig = DoorRig { leaves: with.map(leaf).into(), front: Vec3::Z, right: Vec3::X, flat: false };
            Piece { rig: Some(Arc::new(rig)), ..piece(1, true) }
        };
        let (gate, whole, wall) = (door([[true, false], [false, true]]), door([[true; 2]; 2]), piece(2, false));
        let buttons = |p: &Piece, set: DoorSet| DoorSetting::of(p).into_iter().map(|s| s.button(set).text).collect::<Vec<_>>();
        let mut set = DoorSet::default();
        assert_eq!(buttons(&gate, set), ["Door: shut (C)", "Leaf: both (Shift+C)", "Once open (Alt+C)"]);
        assert_eq!(DoorSetting::Stays.step(&mut set, &gate), "The door stays shut: set how it opens first (C)");
        assert_eq!(set, DoorSet::default());
        for want in ["The door stays open", "The door opens when someone walks up"] {
            assert_eq!(DoorSetting::How.step(&mut set, &gate), want);
        }
        assert_eq!(DoorSetting::Half.step(&mut set, &gate), "The door opens only its left half");
        assert_eq!(DoorSetting::Stays.step(&mut set, &whole), "The door stays open once it has opened");
        assert_eq!(set, DoorSet { how: Opens::Automatic, half: Some(Side::Left), stays_open: true, ..default() });
        assert_eq!((buttons(&whole, set), buttons(&wall, set)), (vec!["Door: auto (C)".into(), "Stays open (Alt+C)".into()], vec![]));
        assert_eq!(DoorSetting::Half.step(&mut set, &whole), "That door has no halves");
        for setting in [DoorSetting::How, DoorSetting::Half, DoorSetting::Stays] {
            assert_eq!(setting.step(&mut set, &wall), "That piece can't open");
        }
        assert_eq!((set.fit(&gate), set.fit(&whole), set.fit(&wall)), (set, DoorSet { half: None, ..set }, DoorSet::default()));
        assert_eq!(DoorSetting::Stays.step(&mut set, &gate), "The door shuts again by itself");
        assert!(!set.stays_open);
    }
}
