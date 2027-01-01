//! The test tools' scenery menu (#185, the first part of the map creation epic #190): any level's
//! buildings and static scenery, put on the test map or on whatever level a test session is on.
//! Demo tooling, not the game: the key (P), the layout and the limits are the demo's choices.
//!
//!  - The list: the levels of the game's list (play_testworld.rs `level_list`), each with its
//!    static scenery by bf/pieces.rs's rule (the game-objects whose type is OT_STATIC_GEOMETRY and
//!    doesn't open, nor breaks unless the hook `BF_SCENERY_BREAKS` has those offered too, as pieces that
//!    never break), by its type's name (a hash: the data names none), the largest first, with its size,
//!    its parts and how many its level places, then its sloped liquids (#998, below). Read from the
//!    archives on threads (`pieces::scan_all`) the first time the menu opens, once a session.
//!  - The menu: Up / Down picks, Page Up / Down jumps a level, the wheel turns the copy 15
//!    degrees a notch, a click or Enter puts one there (the menu stays open for more), P (`\` in play,
//!    #268: P is the first-person view's there) or Esc closes it. As the object menu's (O): a see-through copy stands at the crosshair; in the free
//!    camera it hangs in the air on the crosshair's ray (Shift + the wheel: how far), a yellow
//!    ring at its foot, and it's put where it hangs (scenery never moves).
//!  - A piece's origin goes where it's put, as its level places it: a building's floor on the
//!    ground (what its level sinks into its terrain goes under the floor).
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
//!  - **Sloped liquids** (#998): after a level's static scenery its liquids that no pool can be are
//!    listed, those whose surface isn't level (bf/pieces.rs `sloped_liquid`: e40's lavafall down its
//!    volcano; m04_a's and m02_a's lava), marked with what they are ("lava"). One is picked, turned,
//!    placed, moved, copied, deleted and saved as any piece is, and differs in two things. Its surface
//!    is drawn with its liquid's own flowing materials (level_scene.rs `liquid_materials`, each pass,
//!    `spawn_liquid_part`), the lava's key colour the map's key light's as a pool's is
//!    (play_editor_pools.rs: FLOOR_KEY on the flat test map, else the level's, `Level::objects_key`).
//!    And its collision isn't solid: it's the volume of a liquid of its type (`Arena::place_liquid`),
//!    which burns, splashes and rings as in its level (play_liquids.rs). What e40 puts round its fall
//!    (its smoke and its sounds: objects of their own) isn't part of it, and it has no light to switch.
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
use bf_viewer::bf::liquids::kind_word;
use bf_viewer::bf::pieces::Piece;
use bf_viewer::level_scene::{indoor_lit, indoor_material, Lamps, LevelMaterial, LiquidMaterial, ObjectPart};
use super::editor_indoor::LightUse;

/// How many pieces built but not placed are kept (their meshes, materials and collision), the
/// least recently picked dropped first: what browsing holds beyond the one archive (the demo's).
const KEEP_UNPLACED: usize = 6;
/// The hooks' placements at x, z look for the floor under this height above the controlled
/// character (m): the object menu's 50 (play_testtools.rs `object_tool`).
const FLOOR_FROM: f32 = 50.0;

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
}

/// An archive read on a thread to build pieces from: a Game holding its data, how many bytes of
/// vertex, collision and texture data that is, and how long it took (s).
type ArchiveLoad = Result<(Game, usize, f32), String>;

/// The archive held to build from: its name, its data and its size (bytes, `ArchiveLoad`), and
/// the materials made from it so far (shared by its pieces), its liquids' passes among them (#998,
/// `liquid_materials`'s cache).
struct Held {
    archive: String,
    game: Game,
    bytes: usize,
    cache: HashMap<u32, Handle<LevelMaterial>>,
    liquids: HashMap<(u32, bool), Vec<Handle<LiquidMaterial>>>,
}

/// A piece built: its menu entry, its drawn parts, of a sloped liquid each part's passes (#998, in the
/// parts' order; none for static scenery), its collision triangles (its own frame, with
/// their materials), how many are placed and when it was last wanted (`Menu::clock`).
struct Built {
    entry: usize,
    parts: Vec<ObjectPart>,
    passes: Vec<Vec<Handle<LiquidMaterial>>>,
    collision: Arc<Vec<([Vec3; 3], u8)>>,
    placed: u32,
    used: u64,
}

/// Where a placement goes: the crosshair's spot when it was asked for (a click), or the hooks'
/// x, z and height above the floor there.
#[derive(Clone, Copy)]
enum Where {
    Spot(Spot),
    At(Vec2, f32),
}

/// A placement waiting for its piece to be built: the entry, where, its turn (rad), the number the map
/// editor's selection gave it (#187: one it makes again keeps its own, a paste takes the one it
/// reserved; None: the next), and its light (#705, play_editor_indoor.rs: what it was made with, as
/// its level for a new one).
struct Pending {
    entry: usize,
    at: Where,
    yaw: f32,
    id: Option<u32>,
    light: LightUse,
}

/// The menu on this map (`start_map` makes it anew): the entry picked and its turn, the
/// see-through copy, the hooks waiting for the list, the selection's pieces to make waiting for it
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
    ghost: Option<(Entity, usize)>,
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

/// A piece of scenery put down: the level it's from and its type.
#[derive(Component)]
pub(super) struct PlacedScenery {
    pub(super) zone: String,
    pub(super) kind: u32,
}

/// On a placed piece's root, beside its `PlacedScenery`: it's a sloped liquid (#998), and which in words
/// ("lava": bf/liquids.rs `kind_word`), for the map editor's selection (play_editor_select.rs), which
/// names it by it and gives it no light to switch.
#[derive(Component)]
pub(super) struct PlacedLiquid(pub(super) &'static str);

/// The see-through copy at the crosshair.
#[derive(Component)]
struct SceneryGhost;

/// What building a piece makes: meshes, the level materials and the liquids' (and their textures), the
/// lamps' buffer.
#[derive(bevy::ecs::system::SystemParam)]
struct SceneAssets<'w> {
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<LevelMaterial>>,
    liquids: ResMut<'w, Assets<LiquidMaterial>>,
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

/// A piece's line in the menu: its type, size, parts, how many its level places, and whether it
/// has no collision, or which liquid it is (`liquid_word`).
fn label(p: &Piece) -> String {
    let size = if p.size < 10.0 { format!("{:.1} m", p.size) } else { format!("{:.0} m", p.size) };
    let parts = if p.parts > 1 { format!(", {} parts", p.parts) } else { String::new() };
    let solid = match liquid_word(p) {
        Some(w) => format!(", liquid: {w}"),
        None if p.solid => String::new(),
        None => ", no collision".into(),
    };
    format!("h_{:08x}  {size}{parts}{solid}  (x{} in its level)", p.kind, p.placed)
}

/// Which liquid a sloped liquid piece is, in words ("lava": the LT_ names, bf/liquids.rs `kind_word`);
/// None for static scenery.
fn liquid_word(p: &Piece) -> Option<&'static str> {
    p.liquid.map(|l| kind_word(l.kind))
}

/// The editor's screen's row for `piece` of level `zone` (titled `title`), built from `archive`: its type
/// (a sloped liquid's, #998, with which it is: "h_110dd626  lava"), its size, and to search by its
/// archetype, how many its level places and whether it has collision ("liquid lava" for one).
fn row(zone: &str, title: &str, archive: &str, piece: &Piece) -> super::editor_screen::ListRow {
    let (mark, more) = match liquid_word(piece) {
        Some(w) => (format!("  {w}"), format!(" liquid {w}")),
        None => (String::new(), if piece.solid { "" } else { " no collision" }.into()),
    };
    super::editor_screen::ListRow {
        label: format!("h_{:08x}{mark}", piece.kind),
        category: format!("{zone}  {title}"),
        detail: size_word(piece),
        keys: format!("h_{:08x} x{}{more}", piece.archetype, piece.placed),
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
/// under `zone`; before, bf/pieces.rs's rules on the loaded types, as the scan reads the archives'
/// (a `<game-object>` whose type is OT_STATIC_GEOMETRY, with a model, that doesn't break, or does with
/// the scan offering those too, `keeps_breaking`; a liquid whose surface isn't level, `sloped_liquid`,
/// #998). The doors, whose sliding leaves the scan leaves out, are the caller's to leave out.
pub(super) fn is_piece(lists: &Lists, game: &Game, zone: &str, tag: u32, kind: u32) -> bool {
    if lists.scanned {
        return lists.levels.iter().any(|l| l.zone.eq_ignore_ascii_case(zone) && l.pieces.iter().any(|p| p.kind == kind));
    }
    if tag == bf_viewer::bf::character::H_LIQUID_OBJECT {
        return bf_viewer::bf::pieces::sloped_liquid(game, kind).is_some();
    }
    tag == bf_viewer::bf::hash::h("game-object") && game.object_types.get(&kind).is_some_and(|t| t.object_type == bf_viewer::bf::pieces::OT_STATIC_GEOMETRY)
        && (game.breakable(kind).is_none() || bf_viewer::bf::pieces::keeps_breaking()) && game.object_meshes.contains_key(&kind)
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
                placed: Query<&PlacedScenery>, mut assets: SceneAssets, mut asks: ResMut<super::editor_select::Asks>) {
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
    // the editor's screen's requests: a row is the pick, a button turns or moves the copy
    let (want, press) = seam.of(Panel::Scenery).take();
    if let Some(i) = want.map(|a| a.row()).filter(|&i| i < n) {
        menu.pick = i;
    }
    if let Some(k) = press {
        super::testtools::copy_button(k, &mut menu.yaw, &mut tools.air);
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
                (Some((xz, yaw, up)), _) => menu.pending.push(Pending { entry, at: Where::At(xz, up), yaw, id: None, light: LightUse::Level }),
                (None, Some(s)) => {
                    if p.is_some() {
                        menu.pick = entry;
                    }
                    menu.pending.push(Pending { entry, at: Where::Spot(s), yaw: menu.yaw, id: None, light: LightUse::Level });
                }
                (None, None) => status.message = Some(("Nothing under the crosshair".into(), super::testtools::MESSAGE_TIME)),
            }
        }
        // (the selection's: each piece by its level and type, put where its listing has it)
        for r in std::mem::take(&mut menu.remakes) {
            let super::editor::Thing::Scenery { zone, kind, light, .. } = &r.thing else { continue };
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
            let below = Vec3::new(r.at.x, floor_y(r.at.x, r.at.z, r.at.y + super::testtools::AIR_MIN_HEIGHT, world::Body::Character), r.at.z);
            let at = if r.air && r.at.y - below.y >= super::testtools::AIR_MIN_HEIGHT { Spot::Air { at: r.at, below } } else { Spot::Ground(r.at) };
            menu.pending.push(Pending { entry, at: Where::Spot(at), yaw: r.yaw, id: Some(r.id), light: *light });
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
                Some(s) => menu.pending.push(Pending { entry: menu.pick, at: Where::Spot(s), yaw: menu.yaw, id: None, light: LightUse::Level }),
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
                menu.held = Some(Held { archive, game: g, bytes, cache: HashMap::new(), liquids: HashMap::new() });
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
            // (a sloped liquid's surface flows: its own materials, each pass, #998. The lava's v0 is the
            // map's key light's colour, as a pool's on the flat floor and a level's own liquids')
            let passes: Vec<Vec<Handle<LiquidMaterial>>> = if piece.liquid.is_some() {
                let key = map.0.as_ref().map_or(FLOOR_KEY, |l| l.objects_key().map_or([0.0; 3], |k| k.color));
                parts.iter().map(|p| bf_viewer::level_scene::liquid_materials(&mut held.game, &mut assets.images, &mut assets.liquids, &mut held.liquids,
                                                                              p.material_id, false, key).unwrap_or_default()).collect()
            } else {
                vec![]
            };
            let collision: Vec<([Vec3; 3], u8)> = bf_viewer::arena::physics_tris(&held.game, piece.archetype).into_iter().map(|(t, _, m)| (t, m)).collect();
            if log {
                let image_mb = assets.images.iter().map(|(_, i)| i.data.as_ref().map_or(0, |d| d.len())).sum::<usize>() as f32 / 1048576.0;
                let mb = super::testworld::process_mb().map_or(String::new(), |(ws, _)| format!("; process {ws:.0} MB"));
                let (lo, hi) = collision.iter().flat_map(|(t, _)| t).fold((Vec3::MAX, Vec3::MIN), |(l, u), v| (l.min(*v), u.max(*v)));
                println!("scenery: built {archive} h_{:08x} in {:.0} ms: {} meshes, {} collision triangles (its frame {lo:.1} .. {hi:.1}); held {archive} ({:.1} MB), {} built ({} placed); meshes {}, images {} ({image_mb:.0} MB), level materials {}{mb}",
                         piece.kind, t.elapsed().as_secs_f32() * 1000.0, parts.len(), collision.len(), held.bytes as f32 / 1048576.0,
                         menu.built.len() + 1, menu.built.iter().filter(|b| b.placed > 0).count(), assets.meshes.len(), assets.images.len(),
                         assets.materials.len());
                if let Some(l) = &piece.liquid {
                    println!("scenery: h_{:08x} is a liquid, {}: damage {:?} (hit, unused, a second), {} passes, its volume the {} triangles",
                             piece.kind, kind_word(l.kind), l.damage, passes.iter().map(|p| p.len()).sum::<usize>(), collision.len());
                }
            }
            if parts.is_empty() {
                println!("test tools: {archive} h_{:08x} has nothing to draw", piece.archetype);
            }
            menu.built.push(Built { entry: e, parts, passes, collision: Arc::new(collision), placed: 0, used: menu.clock });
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
        let at = match p.at {
            Where::Spot(s) => s,
            Where::At(xz, up) => {
                let below = Vec3::new(xz.x, floor_y(xz.x, xz.y, player.position.y + GROUND + FLOOR_FROM, world::Body::Character), xz.y);
                if up > super::testtools::AIR_MIN_HEIGHT { Spot::Air { at: below + Vec3::Y * up, below } } else { Spot::Ground(below) }
            }
        };
        let (zone, piece) = (lists.levels[lists.entries[p.entry].0].zone.clone(), source(&lists, p.entry).1);
        // (a new one takes the next number, where the selection's and a map file's have theirs; with
        // none left, MAX_ID given, it isn't placed, saying so: #188's review)
        let Some(id) = p.id.or_else(|| placements.reserve()) else {
            let why = super::editor::no_number("place", &format!("{zone} h_{:08x}", piece.kind));
            println!("test tools: {why}");
            status.message = Some((why, super::testtools::MESSAGE_TIME));
            continue;
        };
        let place = Transform::from_translation(at.at()).with_rotation(Quat::from_rotation_y(p.yaw));
        let root = commands.spawn((place, Visibility::default(), PlacedScenery { zone: zone.clone(), kind: piece.kind },
                                   Name::new(format!("scenery {zone} h_{:08x}", piece.kind)))).id();
        let thing = super::editor::Thing::Scenery { zone: zone.clone(), kind: piece.kind, archetype: piece.archetype, light: p.light };
        placements.add_as(id, thing, at.at(), p.yaw, matches!(at, Spot::Air { .. }), Some(root));
        commands.entity(root).insert(super::editor::PlacedId(id));
        if let Some(w) = liquid_word(piece) {
            commands.entity(root).insert(PlacedLiquid(w));
        }
        let built = &mut menu.built[b];
        // (as its level lights it, #705: each part by the pair its level's light-usage for the type picks, `indoor_lit`; the
        // selection's Indoor and Outdoor are play_editor_indoor.rs `relight`'s)
        let cache = &mut menu.indoor;
        let mut scenery = |commands: &mut Commands, parts: &[ObjectPart]| bf_viewer::level_scene::spawn_object_parts(commands, parts, root, |part| {
            if indoor_lit(piece.light_usage, part.indoor) { indoor_material(&mut assets.materials, cache, &part.material) } else { part.material.clone() }
        });
        if built.passes.is_empty() {
            scenery(&mut commands, &built.parts);
        } else {
            // (a sloped liquid's surface, flowing, #998; a part of it of no liquid material, which none
            // of the data's has, as scenery)
            for (part, passes) in built.parts.iter().zip(&built.passes) {
                if passes.is_empty() {
                    scenery(&mut commands, std::slice::from_ref(part));
                } else {
                    bf_viewer::level_scene::spawn_liquid_part(&mut commands, part, passes, root);
                }
            }
        }
        // its collision into the map's (a piece with none leaves the arena as it is), a sloped liquid's as
        // its volume (#998), under an object number of its own that the map editor's selection moves and
        // deletes it by (#622, `InArena`)
        let t = Instant::now();
        let arena = if built.collision.is_empty() {
            world::arena()
        } else {
            let (a, object) = match piece.liquid {
                Some(l) => world::Arena::place_liquid(&built.collision, place.compute_matrix(), GROUND, l),
                None => world::Arena::place(&built.collision, place.compute_matrix(), GROUND),
            };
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
            let how = match at {
                Spot::Ground(_) => "on the ground".to_string(),
                Spot::Air { at, below } => format!("{:.2} m up (hangs)", at.y - below.y),
            };
            println!("t {:.2}: placed scenery {zone} h_{:08x} (arch h_{:08x}, {:.1} m) at {:.2} {how} turned {:.0} deg: {} collision triangles; arena {} triangles (made in {arena_ms:.0} ms); {} placed on this map",
                     player.sim_time, piece.kind, piece.archetype, piece.size, at.at(), p.yaw.to_degrees(), built.collision.len(),
                     arena.map_or(0, |a| a.stats().0), menu.placed);
        }
    }
    // the see-through copy: the picked piece, once built, at the crosshair
    let want = (open && n > 0 && menu.built.iter().any(|b| b.entry == menu.pick)).then_some(menu.pick);
    if menu.ghost.map(|g| g.1) != want {
        if let Some((e, _)) = menu.ghost.take() {
            commands.entity(e).despawn();
        }
        if let Some(i) = want {
            let root = commands.spawn((Transform::default(), Visibility::Hidden, SceneryGhost, Name::new("scenery ghost"))).id();
            let parts = &menu.built.iter().find(|b| b.entry == i).expect("built").parts;
            let mut copies: HashMap<AssetId<LevelMaterial>, Handle<LevelMaterial>> = HashMap::new();
            let materials = &mut assets.materials;
            let copy = |p: &ObjectPart| copies.entry(p.material.id()).or_insert_with(|| see_through(materials, &p.material)).clone();
            bf_viewer::level_scene::spawn_object_parts(&mut commands, parts, root, copy);
            menu.ghost = Some((root, i));
        }
    }
    if let Some((e, _)) = menu.ghost {
        if let Ok((mut t, mut v)) = ghosts.get_mut(e) {
            match spot {
                Some(s) => {
                    *t = Transform::from_translation(s.at()).with_rotation(Quat::from_rotation_y(menu.yaw));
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
    let s = if open { panel_text(&lists, menu, &tools, &placed) } else { String::new() };
    if text.0 != s {
        text.0 = s;
    }
    // the editor's screen: the pieces under their levels (the type, its size; its archetype and
    // whether it has collision to search by; its thumbnail by the archive it's built from, as
    // `source` names it, #521), the pick, the copy's options and what's under way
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
        tool.show(super::testtools::copy_buttons(), format!("{first}\n{second}"));
    }
}

/// The menu's text (see `SceneryText`): a window of the list round the pick, by level, and what's
/// loading.
fn panel_text(lists: &Lists, menu: &Menu, tools: &Tools, placed: &Query<&PlacedScenery>) -> String {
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
    let (archive, _) = source(lists, menu.pick);
    if let Some((a, _)) = &menu.loading {
        s += &format!("loading {a}...\n");
    } else if !menu.built.iter().any(|b| b.entry == menu.pick) {
        s += &format!("building ({archive})...\n");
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
mod tests {
    use super::*;

    /// #998: a sloped liquid's row and line say which liquid it is and are found by "liquid" and its
    /// kind; static scenery's are as they were, "no collision" for a piece without.
    #[test]
    fn a_sloped_liquid_is_marked_in_the_list() {
        let piece = |solid, liquid| Piece { kind: 0x110D_D626, archetype: 0x110D_D626, placed: 1, parts: 1, size: 153.4, solid, common: false, light_usage: 2, liquid };
        let lava = piece(false, Some(bf_viewer::bf::character::LiquidType { kind: 2, ..Default::default() }));
        let r = row("e40", "Shrike Rogues", "e40", &lava);
        assert_eq!((r.label.as_str(), r.category.as_str(), r.detail.as_str(), r.keys.as_str()),
                   ("h_110dd626  lava", "e40  Shrike Rogues", "153 m", "h_110dd626 x1 liquid lava"));
        assert_eq!(label(&lava), "h_110dd626  153 m, liquid: lava  (x1 in its level)");
        let (wall, grass) = (piece(true, None), piece(false, None));
        assert_eq!((row("e40", "", "e40", &wall).label, row("e40", "", "e40", &wall).keys), ("h_110dd626".into(), "h_110dd626 x1".to_string()));
        assert_eq!(row("e40", "", "e40", &grass).keys, "h_110dd626 x1 no collision");
        assert_eq!((label(&wall), label(&grass)),
                   ("h_110dd626  153 m  (x1 in its level)".into(), "h_110dd626  153 m, no collision  (x1 in its level)".to_string()));
    }
}
