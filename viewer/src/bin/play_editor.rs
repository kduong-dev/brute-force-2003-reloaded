//! The map editor (#191, the home of the map creation epic #190): the test map's own edit mode,
//! out of the gunplay, and a switch to play the map and back. Demo tooling, not the game: the
//! keys, the camera and the layout are the demo's choices (the camera's controls are the level
//! viewer's, bf_level: the right button held looks, WASD flies, E / Q up and down).
//!
//!  - **The modes** (`EditorMode`, a Bevy state): Play, the test map as it was (the squad, the
//!    follow camera, the HUD; the tools' menus too), and Edit. In Edit no character is in the
//!    world: the squad leaves it (`bench`: their bodies go, the squad's members leave `Squad`,
//!    the NPCs stay) and a stand-in without a body takes the controlled character's place
//!    (play.rs `Player::stand_in`: counted dead, so everything that acts on characters passes it
//!    over). No HUD, crosshair or controls panel; the camera is a free one (play_testtools.rs's
//!    `FreeCam`, the edit camera); `read_input` and the follow camera don't run. The world goes
//!    on meanwhile: NPCs set to fight fight each other, things fall, effects play, unless F7 froze
//!    it (play_editor_freeze.rs, #192: the world stands, the editor works on; in play too).
//!  - **The controls**: the right mouse button held looks (the cursor hidden, and put back where
//!    it was when it's let go); WASD flies along the view, E / Space up, Q / Ctrl down, Shift
//!    four times faster, the wheel (no menu open) the speed. The tools act at the mouse pointer
//!    (the ray through it, `Tools::pointer`), where their see-through copies follow it; with no
//!    pointer (the cursor off the window, BF_BACKGROUND) at the crosshair's place, marked with a
//!    small cross. Esc closes a menu and does nothing else: no key but F5 leaves edit mode, and
//!    Backspace (leaving for the front end) wants a second press (play.rs `back_to_menu`).
//!  - **The screen** (play_editor_screen.rs, #520): the toolbar, the tools' browser (each tool's
//!    list, search and options) and the status bar, mouse first; the keys stay as shortcuts. A
//!    click, the right button or the wheel over it is the screen's, never the world's, and the
//!    world's pointer holds where it was while the cursor is over it (`edit_input`), the cross
//!    marking it there. With no tool open the browser shows the help below (`help_text`; H or the
//!    toolbar's Help hides it).
//!  - **The tools** (`TOOLS`, the registry): a key and the menu it opens (P scenery, O objects,
//!    N NPCs, T squad, Y sky, U music, L the level to build on, [ the gallery of unused pictures);
//!    `open_tools` opens and closes them, in both modes, and the edit mode's help lists them. One key
//!    changes with the mode: P is the scenery tool's in edit mode only, and in play it is the
//!    first-person view's (play_first_person.rs, #268), the scenery tool's key there `\` (`SCENERY_PLAY_KEY`).
//!    V (edit mode's only) is the selection's (play_editor_select.rs, #187: click a thing to move,
//!    turn, copy or delete it, undo and redo), B (edit mode's only, the flat test map's) the ground's
//!    (play_editor_ground.rs, #194: sculpt the ground), I (edit mode's only) the lights'
//!    (play_editor_lights.rs, #189: place point lights). A later tool adds an entry and its `Panel`,
//!    or a mode of the ground's (#186's pools and #195's paint are). The invisible walls (#700,
//!    play_editor_walls.rs) are an entry of the object tool's.
//!  - **The placed things** (`Placements`, the one list that owns them): what the tools have put
//!    on the map, each with its number, what it is (enough to make it again: #188's file, #187's
//!    undo), where it was put and turned, and its root in the world (`PlacedId` on it) or, for an
//!    NPC, its number in `Squad`. Kept up to date each frame (`track`: here, dead, or gone:
//!    taken, broken, or removed in play). A map's: a level switch starts the next one empty.
//!  - **Play from here** (F5): the squad is put where the pointer meets the ground (else under
//!    the camera), facing the camera's way, the leader the character who last led, the others in
//!    formation round them (`squad_around`), out of the walls and of a placed piece's that goes all
//!    round it (#1042, play_editor_piece_walls.rs `let_out`); Shift+F5 at the map's start
//!    instead. A fresh squad each time: full health, a full clip, the start's grenades, the
//!    reserve stocked again. The camera flies down from the edit camera to the follow camera
//!    behind the leader (FLIGHT_TIME), the HUD showing once it's there. **Back to edit** (F5 in
//!    play): the squad leaves, and the camera flies back up to the edit camera where it was.
//!  - **What carries over**: the map as it is, both ways. Nothing placed is lost; what was taken,
//!    broken or killed in play stays so (the NPCs' bodies lie where they fell, `Placements` marks
//!    them). The squad isn't the map's: it leaves with its bodies (the guns dropped and the blood
//!    stay), and comes back fresh.
//!  - **Saving and loading** (play_editor_maps.rs, #188): Ctrl+S (or the level tool's Save) saves
//!    the map to its file in the maps folder, under the name typed in the level tool's search box,
//!    else its own; the level tool (L) lists the saved maps after the levels, and loading one
//!    switches to its level and makes what it holds again (the placed things under their numbers,
//!    the level's objects moved and deleted, the ground, its paint and pools, the sky, the music,
//!    the squad, the edit camera).
//!  - **The start**: a test session starts in play (`--test`, so every test hook runs as it
//!    did); `--edit` in its place starts it in edit mode, the edit camera behind and above the
//!    map's start. F5 or the hooks switch.
//!  - **From the front end** (#193): the main menu's EDITOR (play_menu.rs) loads the test map
//!    behind LOADING and opens it in edit mode as `--edit` does (`open_from_menu`: the test
//!    session's state, `FromMenu`); leaving (Backspace twice) comes back to the main menu on
//!    EDITOR, and the front end ends that session (`leave_for_menu`: nothing of it stays). The
//!    front end puts the mode back to Play for any session.
//!
//! Test hooks (play_testtools.rs `read_hooks`, on the controlled character's clock, which the
//! stand-in carries on): BF_TEST_EDIT=<s>[,<x>,<y>,<z>,<yaw>,<pitch>] (F5 in play: edit mode,
//! the camera put there), BF_TEST_PLAY=<s>[,start] (F5 in edit mode, or Shift+F5),
//! BF_TEST_POINTER=<s>,<x>,<y> (the pointer at that place of the window, 0..1 across and down from
//! the top left). BF_TOOLS_LOG=1 prints each switch (who leaves and comes, where, the camera, the
//! placements) and each placement's change.

use super::*;
use super::editor_indoor::LightUse;
use super::testmap::TestMap;
use super::testtools::{aim_word, crosshair, ground_point, FreeCam, Hook, Panel, Script, Tools};

/// The command-line flag that starts a test session in edit mode (in place of `--test`).
const FLAG: &str = "--edit";
/// The map the editor opens on (`--test`, `--edit`, the front end's EDITOR): the flat test
/// floor (play.rs `load_map`'s name for it).
pub const TEST_LEVEL: &str = "flat";
/// How long the camera's flight between the edit camera and the follow camera takes (s; the
/// demo's choice, eased in and out).
const FLIGHT_TIME: f32 = 0.75;
/// The edit camera at a map's start: the first of these places (m behind the start point, the
/// way it faces, and above it) with nothing of the map between it and the start's eyes, looking
/// at the start (the demo's choice: the start and what's round it in view; higher and closer
/// where a wall stands behind, as at sdm_e34's start in its canyon). With none clear, the one
/// with the most room, pulled in START_CLEAR short of what's in the way (as the follow camera
/// keeps in front of a wall).
const START_VIEWS: [(f32, f32); 4] = [(9.0, 5.0), (6.0, 9.0), (3.0, 13.0), (1.0, 18.0)];
const START_CLEAR: f32 = 0.3;
/// The start's eyes, from which the start views are tested (m above its feet: the AI's, AI_EYE).
const START_EYE: f32 = 1.6;
/// A notch of the wheel changes the edit camera's speed by this factor, within this range (m/s;
/// the demo's, round play_testtools.rs's FLY_SPEED).
const SPEED_STEP: f32 = 1.25;
const SPEED_RANGE: (f32, f32) = (1.5, 96.0);
/// Where F5 will put the squad's leader, drawn in edit mode with no menu open: a ring this wide
/// and an arrow this long (m) the way they'll face, in this colour (the demo's: the object menu's
/// drop mark's cyan).
const SPOT_RING: f32 = 0.5;
const SPOT_ARROW: f32 = 1.2;
const SPOT_MARK: Color = Color::srgb(0.3, 0.85, 1.0);
/// The pointer's cross where the cursor doesn't show (looking, or no cursor): half its length
/// and its thickness (px), and its colour (the demo's).
const MARK_HALF: f32 = 7.0;
const MARK_THICK: f32 = 2.0;
const MARK_COLOR: Color = Color::srgba(1.0, 1.0, 1.0, 0.9);
/// How long a switch's message shows (s): the tools' (play_testtools.rs MESSAGE_TIME).
const MESSAGE_TIME: f32 = 2.0;

/// The editor's mode: playing the map (the squad in control, as the test map always was) or
/// editing it (no character in the world, the edit camera). Play in the main game.
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EditorMode {
    #[default]
    Play,
    Edit,
}

/// Whether the command line asks to start in edit mode (`--edit`, a test session).
pub fn requested() -> bool {
    std::env::args().any(|a| a == FLAG)
}

/// The map editor was opened from the front end's EDITOR (#193; play_menu.rs): a test session of
/// its own, from that choice until the front end is back (`leave_for_menu`). Leaving it
/// (Backspace twice, play.rs `back_to_menu`) goes to the main menu on EDITOR.
#[derive(Resource)]
pub struct FromMenu;

/// EDITOR's map has loaded (play_menu.rs `finish_loading`, with AppState::Playing): a test session
/// begins as `--edit` begins one. The test map's state (`TestMap`, instant kill on, as
/// BF_TEST_INSTANT_KILL leaves it), a fresh session (`testtools::Session`: the hooks are read for
/// its first map, as on `--edit`; the editor's help shown) and edit mode, set with the map's
/// start so its `start_map` takes the squad out at once. The map was loaded with the test map's
/// data (`testmap::load_weapon_data`) and as a test session's (`LoadedMap::test`: its own squad).
pub fn open_from_menu(commands: &mut Commands, mode: &mut NextState<EditorMode>) {
    commands.insert_resource(TestMap::for_session());
    commands.insert_resource(FromMenu);
    commands.insert_resource(super::testtools::Session::default());
    commands.insert_resource(Editor::default());
    mode.set(EditorMode::Edit);
}

/// The front end is back (AppState::Menu): the editor's mode goes back to Play, so the next map
/// from the menu plays (#191's review: a mission after `--edit` or F5 started in edit mode). A
/// session opened from EDITOR (`FromMenu`) ends: its test map state goes (unless the command line
/// made this a test session, `--test` / `--edit`, which keeps its own), so CAMPAIGN and the modes
/// play as they do without it.
fn leave_for_menu(mut commands: Commands, mode: Res<State<EditorMode>>, mut next: ResMut<NextState<EditorMode>>, from_menu: Option<Res<FromMenu>>,
                  test: Option<Res<TestMap>>, mut console: ResMut<super::mission::Console>) {
    // (the editor session ends: the squad's invincibility switch with it, #618, and the world's freeze, #192)
    super::invincible::end_session();
    super::editor_freeze::end_session();
    if test.is_some() {
        // a level-over's banner (play_mission.rs `editor_flow`, #616) doesn't show over the front end
        console.clear();
    }
    if *mode.get() != EditorMode::Play {
        next.set(EditorMode::Play);
    }
    if from_menu.is_none() {
        return;
    }
    commands.remove_resource::<FromMenu>();
    if !super::testmap::requested() {
        commands.remove_resource::<TestMap>();
        commands.insert_resource(super::testtools::Session::default());
        commands.insert_resource(Editor::default());
    }
    if std::env::var("BF_TOOLS_LOG").is_ok() {
        println!("map editor: left for the front end (the session opened from EDITOR ends)");
    }
}

/// An editing tool: its key (and how the help names it), the panel it opens, its name and what
/// it's for (the edit mode's help).
pub(super) struct Tool {
    pub(super) key: KeyCode,
    pub(super) key_name: &'static str,
    pub(super) panel: Panel,
    pub(super) name: &'static str,
    pub(super) about: &'static str,
}

/// The tool registry: every editing tool's key and menu, in the help's order. The keys are the
/// test tools' (#111, #116, #185, #302, #397), none of them the game's controls. A new tool adds its
/// entry here and its `Panel`. The gallery of unused pictures (`[`, #397) isn't an editing tool, but
/// it's a menu on the same panel, so it's registered here for the keys and the edit mode's help.
/// The selection (#187, play_editor_select.rs) comes after them, so the toolbar's other entries keep
/// their places; its key V (the selection tool's in the common paint and layout programs, the demo's
/// choice) is edit mode's only: in play V is the skill's and the Squad Command menu's. The ground (#194,
/// play_editor_ground.rs) is last, its key B edit mode's only too (in play the medkit's); one entry for
/// the ground's sculpting, painting (#195) and pools (#186). The lights (#189, play_editor_lights.rs)
/// come after it, their key I edit mode's only too (in play the objectives screen's and the Squad
/// Command menu's), the toolbar having room for them at a 640 px window (play_editor_screen.rs
/// `layout` narrows the entries' padding, to 3 px a side at 640; its test
/// `the_invincible_button_gives_way_on_a_narrow_bar`; wider, 2 px less a side than before, `ENTRY_PAD`,
/// so #192's Freeze button stays on the bar at 1280 x 720). Its tip is kept to the toolbar's middle at
/// 1280 x 720 (300 px with every entry on the bar).
pub(super) const TOOLS: [Tool; 11] = [
    Tool { key: KeyCode::KeyP, key_name: "P", panel: Panel::Scenery, name: "scenery", about: "any level's buildings and static scenery" },
    Tool { key: KeyCode::KeyO, key_name: "O", panel: Panel::Objects, name: "objects", about: "pickups, weapons, grenades, breakables" },
    Tool { key: KeyCode::KeyN, key_name: "N", panel: Panel::Npcs, name: "NPCs", about: "any character type, friend or enemy" },
    Tool { key: KeyCode::KeyT, key_name: "T", panel: Panel::Squad, name: "squad", about: "any character type in each squad slot, or empty; or a predefined squad" },
    Tool { key: KeyCode::KeyY, key_name: "Y", panel: Panel::Sky, name: "sky", about: "any level's sky" },
    Tool { key: KeyCode::KeyU, key_name: "U", panel: Panel::Music, name: "music", about: "any level's music" },
    Tool { key: KeyCode::KeyL, key_name: "L", panel: Panel::Levels, name: "level", about: "the map to build on (what's placed goes)" },
    Tool { key: super::testgallery::KEY, key_name: "[", panel: Panel::Gallery, name: "gallery", about: "the game's unused pictures and faces" },
    Tool { key: super::editor_select::KEY, key_name: "V", panel: Panel::Select, name: "select",
           about: "click a thing to move, turn, copy or delete it; undo and redo" },
    Tool { key: super::editor_ground::KEY, key_name: "B", panel: Panel::Ground, name: "ground",
           about: "sculpt the test map's ground: hills, pits and slopes" },
    Tool { key: super::editor_lights::KEY, key_name: "I", panel: Panel::Lights, name: "lights",
           about: "place point lights: colour, intensity, range" },
];

/// A switch between the modes, asked for (F5, a hook) and done as the state changes (`to_edit`,
/// `to_play`): to edit mode, the edit camera put there (None: where it was last, else where the
/// camera is); to play, the leader at a place facing a way (None: the map's start).
#[derive(Clone, Copy, Debug)]
enum Switch {
    ToEdit(Option<FreeCam>),
    ToPlay(Option<(Vec3, f32)>),
}

/// The camera's flight between the modes: where it set off from, and how long it's been going
/// (s). Each frame it's eased from there to wherever the mode's own camera puts the view.
#[derive(Clone, Copy)]
struct Flight {
    from: Transform,
    t: f32,
}

/// The editor's state. The session's: whether the help shows. The map's (`start_map`): the
/// switch asked for, the edit camera kept while playing, the camera's flight, where the cursor
/// was when the right button went down, and the hook's pointer.
#[derive(Resource)]
pub(super) struct Editor {
    switch: Option<Switch>,
    camera: Option<FreeCam>,
    flight: Option<Flight>,
    help: bool,
    look_from: Option<Vec2>,
    test_pointer: Option<Vec2>,
}

impl Default for Editor {
    fn default() -> Self {
        Editor { switch: None, camera: None, flight: None, help: true, look_from: None, test_pointer: None }
    }
}

impl Editor {
    /// Whether the camera is flying between the modes (`Flight`): the first-person view (play_first_person.rs,
    /// #268) is suspended for it, the camera not being the character's.
    pub(super) fn flying(&self) -> bool {
        self.flight.is_some()
    }

    /// Whether the help shows (H switches it): the editor's screen shows it in its browser with no
    /// tool open (play_editor_screen.rs).
    pub(super) fn help_on(&self) -> bool {
        self.help
    }
}

/// The edit mode's help, shown in the editor's screen's browser with no tool open
/// (play_editor_screen.rs), a line to a row.
#[derive(Resource, Default)]
pub(super) struct EditText(pub(super) String);

/// What a placed thing is: enough to make it again.
#[derive(Clone, Debug)]
pub(super) enum Thing {
    /// an object menu entry (play_testtools.rs): its label (the menu's, with its hash where two
    /// read the same), what it places, for a turret (#538) the team it was put on (`Turret::team`:
    /// 1 hostile to the squad, 0 its own side), its light (#705, play_editor_indoor.rs `LightUse`:
    /// as its level, indoor or outdoor), and whether its own invisible wall is on (#1042,
    /// play_editor_piece_walls.rs: it is unless the selection switched it off; of the tool's objects only
    /// the missile rack has one)
    Object { label: String, kind: super::testtools::Kind, team: Option<u8>, light: LightUse, wall: bool },
    /// a level's static scenery (play_testscenery.rs): the level it's listed under, its object
    /// type, the archetype it's built from, its light (#705) and whether its own invisible wall is on
    /// (#1042: a piece whose type has none keeps it on, which says nothing)
    Scenery { zone: String, kind: u32, archetype: u32, light: LightUse, wall: bool },
    /// an NPC (play_testtools.rs): its number (`Npc::id`), character type, team and behaviour
    /// (fight, else a dummy; `frozen`: a dummy with its brain off; `follow`: it follows the
    /// controlled character, #364), the level placement it was spawned from (its weapons and
    /// personality), if one, and the gun it was given (#629: a `Game::weapons` key, from the NPC
    /// tool's gun, the selection's weapon option or BF_TEST_NPC_WEAPON; None: its own), so an NPC
    /// made again by an undo or a paste holds it
    Npc { id: u32, kind: u32, team: u8, fight: bool, follow: bool, frozen: bool, placement: Option<u32>, weapon: Option<u32> },
    /// a point light (play_editor_lights.rs, #189): its colour, intensity and range
    Light(super::editor_lights::Lamp),
    /// an invisible wall (play_editor_walls.rs, #700): its length and height
    Wall(super::editor_walls::Wall),
}

impl Thing {
    /// Its light (#705): an object's or a piece's switch; None for an NPC, a light or an invisible wall,
    /// which have none.
    pub(super) fn light(&self) -> Option<LightUse> {
        match self {
            Thing::Object { light, .. } | Thing::Scenery { light, .. } => Some(*light),
            _ => None,
        }
    }

    /// Whether its own invisible wall is on (#1042), if it has one: an object's or a piece's switch, which
    /// says nothing of whether its type has a wall (play_editor_piece_walls.rs `OwnWall`, on its root); None
    /// for an NPC, a light or an invisible wall of its own.
    pub(super) fn own_wall(&self) -> Option<bool> {
        match self {
            Thing::Object { wall, .. } | Thing::Scenery { wall, .. } => Some(*wall),
            _ => None,
        }
    }
}

/// Where a placed thing is now (`track`): on the map; dead (an NPC's body); or gone (taken,
/// broken: its root is no more; an NPC no longer in `Squad`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Now {
    Here,
    Dead,
    Gone,
}

/// One placed thing: its number (in the order placed), what it is, where it was put (an object's
/// or a piece's lowest point or origin as the tool put it, an NPC's feet; one a map file or an undo
/// made again has the place it was made for, though it stands elsewhere for now: what it stood on
/// is gone, #1045) and its turn (rad),
/// whether it was put in the air (to drop, or hang), how far under the ground it's set (`sunk`, #769),
/// its root in the world (objects and scenery; an NPC is `Squad`'s, by its number), where it is now
/// and whether its root has been seen yet (it's made by the tool's commands). The selection's edits
/// (#187) keep `at` and `yaw` where it was moved and turned to.
#[derive(Clone)]
pub(super) struct Placement {
    pub(super) id: u32,
    pub(super) thing: Thing,
    pub(super) at: Vec3,
    pub(super) yaw: f32,
    pub(super) air: bool,
    /// how far (m) under the ground its lowest point (`at`) is set: a placed piece or object the
    /// selection took under the floor it stood on with Alt held (#769, play_editor_select.rs), so its
    /// ground is still the floor it's set into, looked for from `at` this much up (`Things::base`). 0
    /// on the ground, in the air, and for an NPC, a loose object or a light, which don't go under it
    pub(super) sunk: f32,
    pub(super) entity: Option<Entity>,
    pub(super) now: Now,
    seen: bool,
}

/// The highest number a placed thing (its listing's, `Placement::id`) and an NPC (its NPC number,
/// play_testtools.rs `Npc::id`) may have: the tools number no new thing past it (`Placements::reserve`,
/// `Tools::reserve_npc` give none, and the thing isn't placed, `no_number`), and a map file's number
/// past it is skipped and kept (play_editor_maps.rs `id_at`). #188's review: a file's thing numbered
/// near u32::MAX loaded, and the next thing placed overflowed the count; then a file's thing numbered
/// MAX_ID loaded, and the things placed after it were numbered past it, saved, and skipped as over it
/// on the next load. The tools number from 1, one more a thing, so a map made in the editor is far
/// below it: only a file written by hand gets there. The demo's.
pub(super) const MAX_ID: u32 = 1_000_000;

/// What the status bar and the console say when a new thing isn't placed because no number is left
/// (`MAX_ID`: `Placements::reserve` or `Tools::reserve_npc` gave none): `verb` is the tool's ("place",
/// "spawn", "paste", "duplicate"), `what` the thing's name. Short, so the status bar's line holds it
/// whole (a longer one was cut there).
pub(super) fn no_number(verb: &str, what: &str) -> String {
    format!("Can't {verb} {what}: its number would be over {MAX_ID}")
}

/// Everything the tools have put on this map, the one list that owns it (see the module's
/// notes): the tools add to it, the NPC tool keeps an NPC's team and behaviour and strikes off
/// one it removes, `track` follows what play does to them. #187 (select, move, delete, undo) and
/// #188 (save, load) work on it.
#[derive(Resource, Default)]
pub(super) struct Placements {
    next: u32,
    pub(super) list: Vec<Placement>,
    /// the depths (m, `Placement::sunk`) the things asked of their tools under these numbers are set
    /// into the ground at (#769: an undo of a sunk thing's deletion, a paste of its copy, a map file's
    /// load): the tools make a thing at its listing's place, which is under the ground already, and
    /// `add_as` gives it its depth as it lists it
    sinking: HashMap<u32, f32>,
}

impl Placements {
    /// Lists a thing just placed under number `id`: a new thing's from `reserve` (1, 2, ...), one the
    /// selection's undo makes again keeps the number it had (#187), and a map file's thing takes its
    /// own (#188). The list stays in the numbers' order. Set into the ground as deep as `sink_next`
    /// asked for that number (#769), else on it.
    pub(super) fn add_as(&mut self, id: u32, thing: Thing, at: Vec3, yaw: f32, air: bool, entity: Option<Entity>) {
        self.next = self.next.max(id);
        let sunk = self.sinking.remove(&id).unwrap_or(0.0);
        let p = Placement { id, thing, at, yaw, air, sunk, entity, now: Now::Here, seen: entity.is_none() };
        if std::env::var("BF_TOOLS_LOG").is_ok() {
            println!("placement {}", listing(&p));
        }
        self.list.retain(|q| q.id != id);
        let at = self.list.iter().position(|q| q.id > id).unwrap_or(self.list.len());
        self.list.insert(at, p);
    }

    /// The number for a new thing (a tool's placing; #187: a paste, which its tool makes in the next
    /// frame, or once its piece is built): no other thing takes it. None once MAX_ID is given (#188's
    /// review): the tool then doesn't place it, saying so (`no_number`).
    pub(super) fn reserve(&mut self) -> Option<u32> {
        (self.next < MAX_ID).then(|| {
            self.next += 1;
            self.next
        })
    }

    /// The numbers up to `id` kept for things still to be made under them (#188: a map file's, its
    /// tools make them over the next frames, a piece once it's built), so a thing placed meanwhile
    /// takes a number after them: a medkit placed while a load's scenery was built took number 2, and
    /// the file's piece 2 then replaced it (#188's review). A file's numbers are MAX_ID at most
    /// (play_editor_maps.rs `id_at`), and `reserve` gives none past it.
    pub(super) fn reserve_up_to(&mut self, id: u32) {
        self.next = self.next.max(id);
    }

    /// Placed thing `id`, if it's listed.
    pub(super) fn get(&self, id: u32) -> Option<&Placement> {
        self.list.iter().find(|p| p.id == id)
    }

    /// A placed thing taken off the map (#187: the selection deleted it): struck off the list, and
    /// its listing given back (what the undo makes it again from).
    pub(super) fn take(&mut self, id: u32) -> Option<Placement> {
        let k = self.list.iter().position(|p| p.id == id)?;
        let p = self.list.remove(k);
        if std::env::var("BF_TOOLS_LOG").is_ok() {
            println!("placement {} taken off the map", p.id);
        }
        Some(p)
    }

    /// Placed thing `id` moved and turned by the selection (#187): its listing's place (`at`, as the
    /// tool's: an object's lowest point, a piece's origin, an NPC's feet), turn, whether it's in the air
    /// and how far under the ground it's set (#769) are now these.
    pub(super) fn moved(&mut self, id: u32, at: Vec3, yaw: f32, air: bool, sunk: f32) {
        if let Some(p) = self.list.iter_mut().find(|p| p.id == id) {
            (p.at, p.yaw, p.air, p.sunk) = (at, wrap_angle(yaw), air, sunk);
        }
    }

    /// The thing its tool is asked to make under number `id` is to be set `sunk` m into the ground
    /// (#769: the selection's remakes of a sunk thing, a map file's load), which `add_as` gives it as it
    /// lists it. A depth of 0 forgets one asked for that number before (a remake its tool never made),
    /// so it's on the ground.
    pub(super) fn sink_next(&mut self, id: u32, sunk: f32) {
        if sunk > 0.0 {
            self.sinking.insert(id, sunk);
        } else {
            self.sinking.remove(&id);
        }
    }

    /// An NPC's team, behaviour or follow changed (J, ;, ', the hooks): its listing keeps it.
    pub(super) fn set_npc(&mut self, npc: u32, to_team: u8, to_fight: bool, to_follow: bool) {
        for p in self.list.iter_mut() {
            if let Thing::Npc { id, team, fight, follow, .. } = &mut p.thing {
                if *id == npc {
                    (*team, *fight, *follow) = (to_team, to_fight, to_follow);
                }
            }
        }
    }

    /// A placed thing made again at its place (play_testpickups.rs: a taken pickup put back):
    /// `entity` is its new root, which the caller marks `PlacedId(id)`. It reads as not seen yet,
    /// so `track` takes it for `Here` until it finds the new root (the commands that make it are
    /// still to come), and it stops being `Gone`.
    pub(super) fn remake(&mut self, id: u32, entity: Entity) {
        if let Some(p) = self.list.iter_mut().find(|p| p.id == id) {
            p.entity = Some(entity);
            p.seen = false;
        }
    }

    /// An NPC given a gun, or its own again (#629: the NPC tool's, the selection's weapon option,
    /// BF_TEST_NPC_WEAPON): its listing keeps it.
    pub(super) fn set_gun(&mut self, npc: u32, gun: Option<u32>) {
        for p in self.list.iter_mut() {
            if let Thing::Npc { id, weapon, .. } = &mut p.thing {
                if *id == npc {
                    *weapon = gun;
                }
            }
        }
    }

    /// A placed piece's light switched (#705, the selection's: play_editor_indoor.rs `LightUse`): its
    /// listing keeps it, and `relight` draws it so from the next frame. Whether it's a thing with a light
    /// of its own (an object or a piece of scenery; not an NPC or a light).
    pub(super) fn set_light(&mut self, id: u32, to: LightUse) -> bool {
        match self.list.iter_mut().find(|p| p.id == id).map(|p| &mut p.thing) {
            Some(Thing::Object { light, .. } | Thing::Scenery { light, .. }) => {
                *light = to;
                true
            }
            _ => false,
        }
    }

    /// A placed piece's own invisible wall switched on or off (#1042, the selection's): its listing keeps
    /// it; the arena is the caller's to tell (play_editor_piece_walls.rs `switch`). Whether it's a thing that
    /// can have one (an object or a piece of scenery).
    pub(super) fn set_own_wall(&mut self, id: u32, on: bool) -> bool {
        match self.list.iter_mut().find(|p| p.id == id).map(|p| &mut p.thing) {
            Some(Thing::Object { wall, .. } | Thing::Scenery { wall, .. }) => {
                *wall = on;
                true
            }
            _ => false,
        }
    }

    /// A placed invisible wall made another size (#700, the selection's: play_editor_walls.rs `Resize`): its
    /// listing keeps it. Whether it's a wall.
    pub(super) fn set_wall(&mut self, id: u32, to: super::editor_walls::Wall) -> bool {
        match self.list.iter_mut().find(|p| p.id == id).map(|p| &mut p.thing) {
            Some(Thing::Wall(w)) => {
                *w = to;
                true
            }
            _ => false,
        }
    }

    /// An NPC taken off the map (Delete, the hooks): struck off the list.
    pub(super) fn remove_npc(&mut self, npc: u32) {
        self.list.retain(|p| !matches!(p.thing, Thing::Npc { id, .. } if id == npc));
    }

    /// "12 placed: 4 scenery, 3 objects, 2 NPCs, 3 lights (1 gone, 1 dead)": how many things the tools
    /// placed, the lights among them (#189), and of which kinds, a kind with none left out (#189's review:
    /// with the lights' count the line passed the toolbar's middle at 1280 x 720); "Nothing placed" with
    /// none. The logs', and the editor's screen's toolbar's (play_editor_screen.rs `placed_words`, which
    /// shows `counts` alone where it doesn't fit), always in sight in edit mode.
    pub(super) fn summary(&self) -> String {
        if self.list.is_empty() {
            return "Nothing placed".into();
        }
        format!("{} placed: {}", self.list.len(), self.counts())
    }

    /// "4 scenery, 3 objects, 2 NPCs, 3 lights (1 gone, 1 dead)": `summary` without its count, the kinds
    /// with none left out ("nothing" with none).
    pub(super) fn counts(&self) -> String {
        let n = |f: &dyn Fn(&Placement) -> bool| self.list.iter().filter(|p| f(p)).count();
        let kinds = [(n(&|p| matches!(p.thing, Thing::Scenery { .. })), "scenery", "scenery"),
                     (n(&|p| matches!(p.thing, Thing::Object { .. })), "object", "objects"),
                     (n(&|p| matches!(p.thing, Thing::Npc { .. })), "NPC", "NPCs"),
                     (n(&|p| matches!(p.thing, Thing::Light(_))), "light", "lights"),
                     (n(&|p| matches!(p.thing, Thing::Wall(_))), "wall", "walls")];
        let mut s = kinds.iter().filter(|k| k.0 > 0).map(|&(k, one, many)| format!("{k} {}", if k == 1 { one } else { many }))
            .collect::<Vec<_>>().join(", ");
        if s.is_empty() {
            s = "nothing".into();
        }
        let (gone, dead) = (n(&|p| p.now == Now::Gone), n(&|p| p.now == Now::Dead));
        if gone + dead > 0 {
            s += &format!(" ({gone} gone, {dead} dead)");
        }
        s
    }
}

/// A piece's light in a placed thing's words (#705): nothing as its level, else ", indoor" or ", outdoor".
fn light_words(light: LightUse) -> String {
    if light == LightUse::Level { String::new() } else { format!(", {}", light.words()) }
}

/// A piece's own invisible wall in a placed thing's words (#1042): nothing where it's on, as it is on every
/// piece until it's switched off, else ", its wall off".
fn wall_words(on: bool) -> &'static str {
    if on { "" } else { ", its wall off" }
}

/// A placed thing in words, for the logs (and the selection's, #187).
pub(super) fn describe(thing: &Thing) -> String {
    match thing {
        Thing::Object { label, kind, team, light, wall } => {
            format!("object {label} ({kind:?}{}{}{})", team.map_or(String::new(), |t| format!(", team {t}")), light_words(*light), wall_words(*wall))
        }
        Thing::Scenery { zone, kind, archetype, light, wall } => {
            format!("scenery {zone} h_{kind:08x} (archetype h_{archetype:08x}{}{})", light_words(*light), wall_words(*wall))
        }
        Thing::Npc { id, kind, team, fight, follow, frozen, placement, weapon } => {
            let how = if *fight { "fight" } else if *frozen { "frozen" } else { "dummy" };
            let follows = if *follow { ", follow" } else { "" };
            let from = placement.map_or(String::new(), |p| format!(", placement h_{p:08x}"));
            let gun = weapon.map_or(String::new(), |w| format!(", gun h_{w:08x}"));
            format!("NPC {id} (type h_{kind:08x}, team {team}, {how}{follows}{from}{gun})")
        }
        Thing::Light(l) => format!("light {}", l.words()),
        Thing::Wall(w) => super::editor_walls::name(w).to_ascii_lowercase(),
    }
}

/// A placement in words, for the logs: its number, what it is, where it was put and turned, and
/// where it is now.
fn listing(p: &Placement) -> String {
    // (#769: how far under the ground it's set, if it is)
    let sunk = if p.sunk > 0.0 { format!(" ({:.2} m under the ground)", p.sunk) } else { String::new() };
    format!("{} {} at {:.2}{}{sunk} turned {:.0} deg: {:?}", p.id, describe(&p.thing), p.at, if p.air { " (in the air)" } else { "" }, p.yaw.to_degrees(), p.now)
}

/// BF_TOOLS_LOG at a switch: what's placed, each thing with where it is now (nothing placed is
/// lost by a switch: the list is the same either side of it).
fn log_placements(placements: &Placements) {
    println!("  {}", placements.summary());
    for p in &placements.list {
        println!("    placement {}", listing(p));
    }
}

/// The placed thing a root in the world is (its `Placements` number).
#[derive(Component)]
pub(super) struct PlacedId(pub(super) u32);

/// A placed thing's collision in the map's arena (#622), on its root: the object number its
/// triangles carry there (`Arena::place`, `Arena::place_turret`: the arena's next, past the level's
/// objects) and the root's placement when they were put in (`rest`). The map editor's selection
/// (play_editor_select.rs) moves the collision with the root by them (`Arena::movable` at `rest`,
/// `Arena::move_object`) and takes it out of the arena when it deletes the thing (`Arena::take_out`).
/// On a scenery tool's piece (play_testscenery.rs), a placed turret's root and a stand's
/// (play_placed_turrets.rs, #623) and an invisible wall's (play_editor_walls.rs, #700). A piece's own wall
/// (#1042) is under its piece's number, so it goes wherever its piece does; a piece without collision that
/// has one, a rope rail or a missile rack, has this for its wall alone (play_editor_piece_walls.rs), and one
/// with neither has none.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct InArena {
    pub(super) object: u32,
    pub(super) rest: Mat4,
}

/// The pointer's cross, where the cursor doesn't show (pub(super): `edit_view`, which draws it, is
/// the editor's screen's to order after).
#[derive(Component)]
pub(super) struct PointerMark;

/// The editor: its state (EditorMode::Edit at the start with `--edit`), the switches, its input,
/// the registry's keys, the placements' life, its help and its view. In a test session only.
pub fn plugin(app: &mut App) {
    app.insert_state(if requested() { EditorMode::Edit } else { EditorMode::Play })
        .init_resource::<Editor>().init_resource::<EditText>().init_resource::<Placements>()
        .add_systems(OnEnter(AppState::Menu), leave_for_menu)
        .add_systems(OnEnter(AppState::Playing), start_map.after(super::testtools::reset).run_if(resource_exists::<TestMap>))
        .add_systems(OnEnter(EditorMode::Edit), to_edit.run_if(super::testtools::active))
        .add_systems(OnEnter(EditorMode::Play), to_play.run_if(super::testtools::active))
        .add_systems(Update, edit_input.after(super::testtools::run_script).before(super::testtools::before_input).run_if(super::testtools::active))
        .add_systems(Update, track.after(update_player).run_if(super::testtools::active))
        .add_systems(Update, (help_text.before(super::testtools::show_panel), edit_view.after(super::testtools::show_panel).before(update_hud))
            .run_if(super::testtools::active));
}

/// The scenery tool's key in play (#268): P is the first-person view's there (play_first_person.rs), and
/// stays the scenery tool's in edit mode, where the view doesn't act. The one tool whose key changes
/// with the mode (a key no other of the demo's reads: `\`).
pub(super) const SCENERY_PLAY_KEY: KeyCode = KeyCode::Backslash;

/// The registry's keys (`TOOLS`): each opens its tool's menu, or closes it if it's the one open
/// (before the tools read their menus' keys). The scenery tool's is `SCENERY_PLAY_KEY` in play; the
/// selection's, the ground's and the lights' act in edit mode only (#187, #194, #189: they work at the
/// mouse pointer, and V is the skill's in play, B the medkit's, I the objectives screen's). In edit mode none acts with Ctrl held: Ctrl+V and Ctrl+Y are the selection's paste and redo
/// (play_editor_select.rs `CHORD_KEYS`).
pub(super) fn open_tools(keys: Res<ButtonInput<KeyCode>>, mut tools: ResMut<Tools>, mode: Res<State<EditorMode>>) {
    let play = *mode.get() == EditorMode::Play;
    if !play && keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]) {
        return;
    }
    for t in &TOOLS {
        if matches!(t.panel, Panel::Select | Panel::Ground | Panel::Lights) && play {
            continue;
        }
        let key = if t.panel == Panel::Scenery && play { SCENERY_PLAY_KEY } else { t.key };
        if keys.just_pressed(key) {
            tools.panel = if tools.panel == t.panel { Panel::None } else { t.panel };
        }
    }
}

/// The edit camera at a map's start (see START_VIEWS): behind and above the controlled
/// character's start, clear of the map's walls, looking at the start.
fn start_camera(player: &Player) -> FreeCam {
    let feet = player.position + Vec3::Y * GROUND;
    let eye = feet + Vec3::Y * START_EYE;
    let turn = Quat::from_rotation_y(player.yaw);
    // each view: where it is, and how far along the line from the eyes it's clear
    let views = START_VIEWS.map(|(back, up)| {
        let at = feet + turn * Vec3::new(0.0, 0.0, back) + Vec3::Y * up;
        let (dir, len) = ((at - eye).normalize_or(Vec3::Y), (at - eye).length());
        let room = world::arena().and_then(|a| a.ray(eye, dir, len)).unwrap_or(f32::MAX);
        (at, dir, len, room)
    });
    let at = match views.iter().find(|v| v.3 >= v.2) {
        Some(v) => v.0,
        None => {
            let v = views.iter().max_by(|a, b| a.3.total_cmp(&b.3)).expect("START_VIEWS");
            eye + v.1 * (v.3 - START_CLEAR).max(0.0)
        }
    };
    FreeCam::from_transform(&Transform::from_translation(at).looking_at(feet + Vec3::Y, Vec3::Y))
}

/// Where F5 puts the squad's leader in edit mode, and the way they face: where the pointer's ray
/// meets the ground (`ground_point`, a character's; on a roof or a ledge if that's what it meets), else
/// the ground under the edit camera; facing the camera's way.
fn play_spot(player: &Player, tools: &Tools) -> Option<(Vec3, f32)> {
    let c = tools.freecam?;
    let (origin, dir) = crosshair(player, tools);
    let at = ground_point(origin, dir, world::Body::Character)
        .unwrap_or_else(|| Vec3::new(c.pos.x, floor_y(c.pos.x, c.pos.z, c.pos.y, world::Body::Character), c.pos.z));
    Some((at, c.yaw))
}

/// The squad slot whose character leads the squad the map editor's F5 (`to_play`) and the campaign
/// respawn (play_testsquad.rs `respawn`, #615) make anew (`fresh_squad`): the controlled
/// character's own, unless that is a joined member (`Player::joined`, play_triggers.rs `join_slot`,
/// #265: the tutorial's V-squad marines). A joined member holds a slot the map's roster has none for
/// and stays in the world as the level character it is (`leave_world`), so the leader is one of the
/// squad's own: the first member of it `squad` still holds (the character control was handed from:
/// Tex, whom the tutorial begins with), else the first of the campaign's places
/// (play_squad_menu.rs `SLOT_ORDER`) that no joined member holds. The demo's own rule (the game has
/// no editor): a leader taken from a joined member's slot led as the campaign's Hawk (the slot's
/// type) with the marine of that slot beside it, two members of one `Player::who`.
pub(super) fn leader_slot(player: &Player, squad: &Squad) -> usize {
    if !player.joined {
        return player.character;
    }
    squad.0.iter().find(|m| m.in_squad() && !m.joined).map(|m| m.character).or_else(|| {
        super::squad_menu::SLOT_ORDER.iter().copied().find(|&c| c != player.character && !squad.0.iter().any(|m| m.joined && m.character == c))
    }).unwrap_or(player.character)
}

/// A joined member the player controlled, let go of as the squad leaves the world: what a hand-over
/// does to the character it leaves (play.rs `squad_control`: its throw and its scope ended, its
/// sticks and trigger let go of, the cut's hidden body drawn again, its brain back on by
/// `orders::released`, FUN_0008a720 -> FUN_00018230), so it stands in `Squad` as the AI member it is
/// when no player has it.
fn let_go(commands: &mut Commands, m: &mut Player) {
    m.cancel_throw();
    m.leave_scope();
    (m.scope, m.zoom, m.scope_heard, m.scope_lock) = (0.0, 1.0, 0, 0.0);
    (m.controlled, m.select, m.fp_ready, m.fp_body) = (false, None, false, None);
    (m.move_input, m.aim, m.fire) = (Vec2::ZERO, false, false);
    m.fire_state.drop_pull();
    if let Some(l) = m.loaded.as_ref().filter(|_| !m.absent && !m.vaporised) {
        commands.entity(l.root).insert(Visibility::Inherited);
    }
    orders::released(m);
}

/// The squad's own leave the world, for the map editor's F5 round trip (`bench`) and the campaign
/// respawn (play_testsquad.rs `respawn`): the controlled character's body and the squad's go (and
/// their slide puffs), and its members leave `Squad`. Its NPCs stay, in their order, and so do
/// its joined members (#265): a level character that came into the squad stays where it is, as an
/// NPC does (the squad the editor or the respawn makes is the map's roster's, `fresh_squad`), and a
/// joined member the player controls is let go of first (`let_go`) and put in `Squad` with the rest.
/// What it returns: the slot that leads the fresh squad (`leader_slot`). `player` is left as a
/// placeholder of that slot's character when a joined member was controlled (its clock kept): the
/// caller puts the stand-in or the fresh leader over it.
pub(super) fn leave_world(commands: &mut Commands, player: &mut Player, squad: &mut Squad) -> usize {
    let leader = leader_slot(player, squad);
    if player.joined {
        let mut holder = Player::new(leader);
        holder.sim_time = player.sim_time;
        let mut m = std::mem::replace(player, holder);
        let_go(commands, &mut m);
        squad.0.push(m);
    }
    for u in std::iter::once(&mut *player).chain(squad.0.iter_mut().filter(|m| m.in_squad() && !m.joined)) {
        if let Some(l) = u.loaded.take() {
            commands.entity(l.root).despawn();
        }
        if let Some(e) = u.slide_fx.take() {
            commands.entity(e).despawn();
        }
    }
    squad.0.retain(|m| !m.in_squad() || m.joined);
    leader
}

/// What stays after a fresh squad: the NPCs and the joined members `leave_world` left (`stay`, in
/// their order), put after the fresh members. A joined member whose slot the fresh squad holds (the
/// roster gives the slot a type, the squad menu's change in edit mode: `change` in play replaces
/// the member there) goes instead: its body and slide puff are taken away, as `change` takes a
/// replaced member's, and two members never share a slot (a `Player::who`). Returns the entities to
/// take out of the world, and how many members that was.
pub(super) fn keep_after(leader: &Player, members: &mut Squad, stay: Vec<Player>) -> (Vec<Entity>, usize) {
    let mut gone = vec![];
    let mut replaced = 0;
    for mut m in stay {
        if m.joined && std::iter::once(leader).chain(members.0.iter()).any(|u| u.in_squad() && u.character == m.character) {
            gone.extend(m.loaded.take().map(|l| l.root));
            gone.extend(m.slide_fx.take());
            replaced += 1;
        } else {
            members.0.push(m);
        }
    }
    (gone, replaced)
}

/// The squad leaves the world for edit mode (`leave_world`): the controlled character's body and
/// the squad's go (and their slide puffs), the squad's members leave `Squad` (its NPCs and its
/// joined members stay, in their order), and the stand-in takes the place of the character who
/// leads when play starts again (`leader_slot`), at `at` (play.rs `Player::stand_in`). The hits on
/// their way go: they're counted by place in the squad.
fn bench(commands: &mut Commands, player: &mut Player, squad: &mut Squad, hits: &mut AiHits, at: Vec3) {
    let leader = leave_world(commands, player, squad);
    hits.0.clear();
    *player = Player::stand_in(leader, player.sim_time, at);
}

/// Frees the mouse (edit mode: the cursor shows) or captures it (play: the mouse looks), unless
/// it's never to be grabbed (BF_BACKGROUND, play_background.rs).
fn set_capture(windows: &mut Query<&mut Window, With<PrimaryWindow>>, capture: bool) {
    let (false, Ok(mut w)) = (super::background::on(), windows.single_mut()) else { return };
    w.cursor_options.grab_mode = if capture { CursorGrabMode::Locked } else { CursorGrabMode::None };
    w.cursor_options.visible = !capture;
}

/// A map starts: nothing placed, no switch or flight under way, the edit camera from before
/// dropped (it was another map's); nothing selected and no history, none of the level's objects
/// changed (play_editor_select.rs `start_map`: here, not a system of its own, which moved
/// `OnEnter(Playing)`'s order); no ground
/// (play_editor_ground.rs `start_map`, #194, the same way) nor paint drawn (play_editor_paint.rs
/// `start_map`, #195); the world not frozen (play_editor_freeze.rs `start_map`, #192); the map's own
/// lighting (play_editor_lighting.rs `start_map`, #704, the same way: by the map's count in the
/// session, `testtools::reset`'s, which this runs after); the pointer cross made (the tools' messages
/// show on the editor's screen's status bar, play_editor_screen.rs). Starting in edit mode (`--edit`,
/// or a level switch while editing): the squad leaves at once, the edit camera behind and above the
/// start.
#[allow(clippy::too_many_arguments)]
fn start_map(mut commands: Commands, mode: Res<State<EditorMode>>, mut editor: ResMut<Editor>, mut placements: ResMut<Placements>,
             mut tools: ResMut<Tools>, mut player: ResMut<Player>, mut squad: ResMut<Squad>, mut hits: ResMut<AiHits>,
             mut windows: Query<&mut Window, With<PrimaryWindow>>,
             (mut selection, mut asks, mut guns, mut ground, mut painter, mut pourer, mut edits): (ResMut<super::editor_select::Selection>,
                                                                                        ResMut<super::editor_select::Asks>, ResMut<super::gun_choice::Guns>,
                                                                                        ResMut<super::editor_ground::Ground>, ResMut<super::editor_paint::Painter>,
                                                                                        ResMut<super::editor_pools::Pourer>,
                                                                                        ResMut<super::editor_select::LevelEdits>),
             (mut freeze, mut lighting, session): (ResMut<super::editor_freeze::Freeze>, ResMut<super::editor_lighting::MapLight>,
                                                   Res<super::testtools::Session>)) {
    *placements = Placements::default();
    // (the guns the editor gave the squad's slots and the NPC tool's choice are a map's, as its roster is)
    *guns = default();
    *editor = Editor { help: editor.help, ..default() };
    super::editor_select::start_map(&mut selection, &mut asks, &mut edits);
    super::editor_ground::start_map(&mut ground);
    super::editor_paint::start_map(&mut painter);
    super::editor_pools::start_map(&mut pourer);
    // (#192: every map starts with the world running, play_editor_freeze.rs)
    super::editor_freeze::start_map(&mut freeze);
    // (#704: the map's own lighting, before a map file's load sets its own later in the frame; a new
    // session counts its maps from 1 again, so the count alone didn't start its first map)
    super::editor_lighting::start_map(&mut lighting, session.maps);
    let mark = commands.spawn((PointerMark, Visibility::Hidden,
                               Node { position_type: PositionType::Absolute, width: Val::Px(0.0), height: Val::Px(0.0), ..default() })).id();
    for (left, top, width, height) in [(-MARK_HALF, -MARK_THICK * 0.5, MARK_HALF * 2.0, MARK_THICK), (-MARK_THICK * 0.5, -MARK_HALF, MARK_THICK, MARK_HALF * 2.0)] {
        commands.spawn((ChildOf(mark), BackgroundColor(MARK_COLOR),
                        Node { position_type: PositionType::Absolute, left: Val::Px(left), top: Val::Px(top), width: Val::Px(width),
                               height: Val::Px(height), ..default() }));
    }
    tools.edit = *mode.get() == EditorMode::Edit;
    if !tools.edit {
        return;
    }
    let cam = start_camera(&player);
    bench(&mut commands, &mut player, &mut squad, &mut hits, cam.pos);
    tools.freecam = Some(cam);
    set_capture(&mut windows, false);
    if std::env::var("BF_TOOLS_LOG").is_ok() {
        println!("t {:.2}: edit mode from the start: the edit camera at {:.2} yaw {:.0} pitch {:.0} deg", player.sim_time, cam.pos,
                 cam.yaw.to_degrees(), cam.pitch.to_degrees());
    }
}

/// Into edit mode (F5 in play, BF_TEST_EDIT): the squad leaves the world (`bench`), the menus
/// close, the mouse is freed, and the camera flies from where it is to the edit camera: the one
/// asked for, else where it was when play began, else where the camera is.
#[allow(clippy::too_many_arguments)]
fn to_edit(mut commands: Commands, mut editor: ResMut<Editor>, mut tools: ResMut<Tools>, mut player: ResMut<Player>, mut squad: ResMut<Squad>,
           mut hits: ResMut<AiHits>, mut status: ResMut<UsePanel>, placements: Res<Placements>, cam: Query<&Transform, With<MainCamera>>,
           mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    let Some(Switch::ToEdit(pose)) = editor.switch.take() else { return };
    let from = cam.single().copied().unwrap_or_default();
    let camera = pose.or(editor.camera).unwrap_or_else(|| FreeCam::from_transform(&from));
    let (controlled, members) = (unit_name(&player), squad.0.iter().filter(|m| m.in_squad() && !m.joined).count());
    bench(&mut commands, &mut player, &mut squad, &mut hits, camera.pos);
    tools.freecam = Some(camera);
    tools.panel = Panel::None;
    tools.edit = true;
    editor.flight = Some(Flight { from, t: 0.0 });
    // (the death camera's orbit, if the leader was dead, is over)
    commands.insert_resource(super::deathcam::DeathCam::default());
    set_capture(&mut windows, false);
    status.message = Some(("Editing: F5 plays from the pointer".into(), MESSAGE_TIME));
    if std::env::var("BF_TOOLS_LOG").is_ok() {
        // (#265: the joined members, the controlled one's among them, stay in the world; the stand-in is of the slot who leads on)
        let joined: Vec<String> = squad.0.iter().filter(|m| m.joined).map(unit_name).collect();
        let npcs = squad.0.iter().filter(|m| !m.in_squad()).count();
        println!("t {:.2}: edit mode: {controlled} and the squad ({members}) out of the world, {npcs} NPCs and {} joined members stay{}; {} leads when play starts again; \
                  the edit camera at {:.2} yaw {:.0} pitch {:.0} deg",
                 player.sim_time, joined.len(), if joined.is_empty() { String::new() } else { format!(" ({})", joined.join(", ")) }, unit_name(&player),
                 camera.pos, camera.yaw.to_degrees(), camera.pitch.to_degrees());
        for m in &squad.0 {
            println!("    {} (slot {}{}{}) at {:.2}", unit_name(m), m.character, if m.joined { ", joined" } else { "" }, if m.npc.is_some() { ", NPC" } else { "" },
                     m.position + Vec3::Y * GROUND);
        }
        log_placements(&placements);
    }
}

/// A fresh squad for the map, the way F5 makes one (`to_play`) and the campaign respawn does (#615,
/// play_testsquad.rs `respawn`): its leader the character `leader`, at the place asked for
/// (`player_at`, the others round them, `squad_around`) or at the map's start (`player_at_start`,
/// `squad_at_start`), each dressed from the level's squad spawns (`SquadSpawns`: who comes, their
/// loadout and `<ai>`, the names its triggers know), its slots as the map's squad roster has them
/// (play_testsquad.rs `Roster`), each slot's gun as the editor gave it (#629, `Guns::dress`). The
/// clock and the help panel are `old`'s, the controlled character's before. The squad only: the
/// NPCs stay with the caller.
pub(super) fn fresh_squad(leader: usize, spot: Option<(Vec3, f32)>, deathmatch: bool, spawns: Option<&super::triggers::SquadSpawns>,
                          (roster, guns): (Option<&super::testsquad::Roster>, Option<&super::gun_choice::Guns>), old: &Player) -> (Player, Squad) {
    // (the level's squad spawns, play_triggers.rs: who comes and the names its triggers know)
    let none = super::triggers::SquadSpawns::default();
    let spawns = spawns.unwrap_or(&none);
    let (mut p, mut members) = match spot {
        Some((at, yaw)) => {
            // (#674) a spot past the edge of a map that ends at its ground (the edit camera flown out over the void, which F5
            // plays from) brought onto the ground inside it, the leader and the formation round it (play_editor_edge.rs);
            // not one over something that stands there, a rock or a platform put past the edge (#1022, #1045)
            let at = super::editor_edge::off_void(at, None, world::Body::Player).unwrap_or(at);
            let mut p = super::player_at(leader, at, yaw);
            if let Some(s) = spawns.of(leader) {
                s.dress(&mut p);
            }
            (p, super::squad_around(leader, Some((at, yaw)), deathmatch, spawns))
        }
        None => (super::player_at_start(leader, spawns), super::squad_at_start(leader, deathmatch, spawns)),
    };
    p.sim_time = old.sim_time;
    // (its slots as the roster has them: who's in them and their types, the leader's too)
    if let Some(r) = roster {
        super::testsquad::apply(r, &mut p, &mut members, deathmatch);
    }
    // (#1042: none of them shut in the wall a placed piece has round it, whom the roster added among them)
    super::editor_piece_walls::let_out(std::iter::once(&mut p).chain(&mut members.0));
    // (the guns the editor gave the slots, #629)
    if let Some(g) = guns {
        g.dress(&mut p, &mut members);
    }
    p.show_help = old.show_help;
    (p, members)
}

/// Into play (F5 in edit mode, BF_TEST_PLAY): a fresh squad, its leader the character who last
/// led (the stand-in's slot, `leader_slot`: never a joined member's), at the place asked for
/// (`player_at`, the others round them, `squad_around`) or at the
/// map's start (`player_at_start`, `squad_at_start`), its slots as the map's squad roster has
/// them (play_testsquad.rs `Roster`: the map's start squad, as the squad menu changed it, #302);
/// the NPCs and the joined members (#265) stay after them in `Squad` (`keep_after`). The edit camera is kept for coming back, the menus close,
/// the squad's reserve is stocked again (play_ammo.rs `stock`), the mouse is captured, and the
/// camera flies down to the follow camera.
#[allow(clippy::too_many_arguments)]
fn to_play(mut commands: Commands, mut editor: ResMut<Editor>, mut tools: ResMut<Tools>, mut player: ResMut<Player>, mut squad: ResMut<Squad>,
           mut hits: ResMut<AiHits>, mut status: ResMut<UsePanel>, mode: Res<Mode>, placements: Res<Placements>,
           cam: Query<&Transform, With<MainCamera>>, mut windows: Query<&mut Window, With<PrimaryWindow>>,
           (spawns, roster, guns): (Option<Res<super::triggers::SquadSpawns>>, Option<Res<super::testsquad::Roster>>, Res<super::gun_choice::Guns>)) {
    let Some(Switch::ToPlay(spot)) = editor.switch.take() else { return };
    let from = cam.single().copied().unwrap_or_default();
    editor.camera = tools.freecam.take();
    tools.panel = Panel::None;
    tools.edit = false;
    tools.pointer = None;
    let (p, mut members) = fresh_squad(player.character, spot, mode.deathmatch, spawns.as_deref(), (roster.as_deref(), Some(&*guns)), &player);
    // (the NPCs and the joined members, #265, who stayed in the world while the squad was out of it, after the fresh squad)
    let (fresh, npcs, joined) = (members.0.len(), squad.0.iter().filter(|m| !m.in_squad()).count(), squad.0.iter().filter(|m| m.joined).count());
    let (gone, replaced) = keep_after(&p, &mut members, std::mem::take(&mut squad.0));
    for e in gone {
        commands.entity(e).despawn();
    }
    *squad = members;
    *player = p;
    hits.0.clear();
    commands.insert_resource(super::ammo::Reserve::default());
    commands.insert_resource(super::deathcam::DeathCam::default());
    editor.flight = Some(Flight { from, t: 0.0 });
    set_capture(&mut windows, true);
    status.message = Some(("Playing: F5 goes back to editing".into(), MESSAGE_TIME));
    if std::env::var("BF_TOOLS_LOG").is_ok() {
        let place = spot.map_or("the map's start".to_string(), |(at, yaw)| format!("{at:.2} facing {:.0} deg", yaw.to_degrees()));
        println!("t {:.2}: play from {place}: {} leads at {:.2}, {fresh} more in the squad, {npcs} NPCs, {joined} joined members ({replaced} replaced by the roster's slot)",
                 player.sim_time, unit_name(&player), player.position + Vec3::Y * GROUND);
        // (who is in `Squad` now, in its order: the fresh squad's members, then what stayed in the world)
        for m in &squad.0 {
            println!("    {} (slot {}{}{}) at {:.2}", unit_name(m), m.character, if m.joined { ", joined" } else { "" }, if m.npc.is_some() { ", NPC" } else { "" },
                     m.position + Vec3::Y * GROUND);
        }
        log_placements(&placements);
    }
}

/// The editor's input, before the tools read theirs: the mode's switch (F5, Shift+F5, the
/// hooks); in edit mode the mouse (the right button held looks, the cursor hidden and put back
/// on release), the pointer (`Tools::pointer`: the cursor's place, held while looking, off the
/// window or over the editor's screen, whose `screen_input` runs before this and takes the
/// clicks, the right button and the wheel over it; the hook's), the wheel's speed with no menu
/// open, and H (the help).
#[allow(clippy::too_many_arguments)]
pub(super) fn edit_input(keys: Res<ButtonInput<KeyCode>>, mouse: Res<ButtonInput<MouseButton>>, scroll: Res<bevy::input::mouse::AccumulatedMouseScroll>,
                         mode: Res<State<EditorMode>>, mut next: ResMut<NextState<EditorMode>>, mut editor: ResMut<Editor>, mut tools: ResMut<Tools>,
                         script: Res<Script>, player: Res<Player>, mut windows: Query<&mut Window, With<PrimaryWindow>>,
                         screen: Res<super::editor_screen::EditorScreen>) {
    let edit = *mode.get() == EditorMode::Edit;
    tools.edit = edit;
    for hook in &script.now {
        if let Hook::Pointer(p) = hook {
            editor.test_pointer = Some(*p);
        }
    }
    if edit {
        if let Ok(mut w) = windows.single_mut() {
            let size = Vec2::new(w.width(), w.height()).max(Vec2::ONE);
            tools.aspect = size.x / size.y;
            let ndc = |p: Vec2| Vec2::new(p.x / size.x * 2.0 - 1.0, 1.0 - p.y / size.y * 2.0);
            // (never under BF_BACKGROUND, whose mouse events are dropped: play_background.rs)
            if !super::background::on() {
                if mouse.just_pressed(MouseButton::Right) {
                    editor.look_from = w.cursor_position();
                    w.cursor_options.grab_mode = CursorGrabMode::Locked;
                    w.cursor_options.visible = false;
                } else if !mouse.pressed(MouseButton::Right) && w.cursor_options.grab_mode != CursorGrabMode::None {
                    w.cursor_options.grab_mode = CursorGrabMode::None;
                    w.cursor_options.visible = true;
                    if let Some(p) = editor.look_from.take() {
                        w.set_cursor_position(Some(p));
                    }
                }
            }
            let looking = w.cursor_options.grab_mode != CursorGrabMode::None;
            let cursor = if super::background::on() || looking { None } else { w.cursor_position() };
            if let Some(p) = editor.test_pointer {
                tools.pointer = Some(Vec2::new(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0));
            } else if screen.over {
                // (over the editor's screen: the world's pointer stays where it last was, so the
                // copy waits there and F5 plays from there)
            } else if let Some(c) = cursor.or(editor.look_from.filter(|_| looking)) {
                tools.pointer = Some(ndc(c));
            }
        }
        if tools.panel == Panel::None && scroll.delta.y != 0.0 {
            tools.speed = (tools.speed * SPEED_STEP.powf(scroll.delta.y.signum())).clamp(SPEED_RANGE.0, SPEED_RANGE.1);
        }
        if keys.just_pressed(KeyCode::KeyH) || script.now.iter().any(|h| matches!(h, Hook::Help)) {
            editor.help = !editor.help;
        }
    } else {
        tools.pointer = None;
    }
    // the switch: F5 (Shift+F5 in edit mode: from the map's start) or the hooks
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let mut ask = None;
    if keys.just_pressed(KeyCode::F5) {
        ask = Some(if edit { Switch::ToPlay(if shift { None } else { play_spot(&player, &tools) }) } else { Switch::ToEdit(None) });
    }
    for hook in &script.now {
        match hook {
            Hook::Edit(pose) if !edit => ask = Some(Switch::ToEdit(*pose)),
            Hook::Play { start } if edit => ask = Some(Switch::ToPlay(if *start { None } else { play_spot(&player, &tools) })),
            Hook::Edit(_) | Hook::Play { .. } => println!("test tools: {hook:?} ignored: in {:?} mode already", mode.get()),
            _ => {}
        }
    }
    if let (Some(s), None) = (ask, editor.switch) {
        editor.switch = Some(s);
        next.set(if matches!(s, Switch::ToEdit(_)) { EditorMode::Edit } else { EditorMode::Play });
    }
}

/// Where each placed thing is now (see `Now`), logged as it changes (BF_TOOLS_LOG): an object
/// or a piece by its root (still there, marked with its number), an NPC by its number in `Squad`.
fn track(mut placements: ResMut<Placements>, squad: Res<Squad>, roots: Query<&PlacedId>, player: Res<Player>) {
    let log = std::env::var("BF_TOOLS_LOG").is_ok();
    for p in placements.list.iter_mut() {
        let now = match (&p.thing, p.entity) {
            (Thing::Npc { id, .. }, _) => match squad.0.iter().find(|m| m.npc.is_some_and(|n| n.id == *id)) {
                Some(m) if m.dead => Now::Dead,
                Some(_) => Now::Here,
                None => Now::Gone,
            },
            (_, Some(e)) if roots.get(e).is_ok_and(|n| n.0 == p.id) => {
                p.seen = true;
                Now::Here
            }
            // (not made yet: its tool's commands are still to come)
            (_, Some(_)) if !p.seen => Now::Here,
            _ => Now::Gone,
        };
        if now != p.now {
            p.now = now;
            if log {
                println!("t {:.2}: placement {}", player.sim_time, listing(p));
            }
            if now == Now::Gone {
                p.entity = None;
            }
        }
    }
}

/// How many of the registry's tools the help names on a line (the editor's screen's browser is
/// 300 px wide: three keys and names fit; the demo's).
const HELP_TOOLS_A_LINE: usize = 3;

/// The edit mode's help (see `EditText`), short lines for the editor's screen's browser (its rows
/// are cut to its width): the camera's keys, the registry's tools by key, the NPC keys, F5, the
/// map's save (#188) and the search. What's placed is on the screen's toolbar, with or without the
/// help. Empty with the help hidden (H) or out of edit mode.
fn help_text(tools: Res<Tools>, editor: Res<Editor>, mut text: ResMut<EditText>) {
    let mut s = String::new();
    if tools.edit && editor.help {
        s += "look: hold the right mouse button\n";
        s += "fly: WASD   up / down: E / Q\n";
        s += "   (or Space / Ctrl)\n";
        s += &format!("Shift: faster   wheel: speed ({:.1} m/s)\n", tools.speed);
        s += "tools: the bar above, or their keys:\n";
        for line in TOOLS.chunks(HELP_TOOLS_A_LINE) {
            let words: Vec<String> = line.iter().map(|t| format!("{}  {}", t.key_name, t.name)).collect();
            s += &format!("   {}\n", words.join("     "));
        }
        let at = aim_word(&tools);
        s += &format!("J ; ' Delete: the NPC under {at}\n");
        s += "   (team, fight, follow the leader, remove)\n";
        s += "Home: put back the pickups taken\n";
        s += &format!("F5: play from {at}\n");
        s += "Shift+F5: play from the map's start\n";
        s += &format!("F6: the squad takes no damage ({})\n", if super::invincible::on() { "on" } else { "off" });
        s += &format!("F7: freeze the world ({})\n", if super::editor_freeze::on() { "frozen" } else { "running" });
        // (#188, play_editor_maps.rs: the level tool lists the saved maps and loads them)
        s += "Ctrl+S: save the map (L: load one)\n";
        s += "/: search the open tool's list\n";
        s += "Esc: close a tool   H: hide this help\n";
        s += "Backspace twice: leave";
    }
    if text.0 != s {
        text.0 = s;
    }
}

/// The editor's view each frame: the camera's flight between the modes; the HUD and the controls
/// panel hidden in edit mode (and while the camera flies down to play); in edit mode the stand-in
/// at the edit camera with the hooks' clock running on, the pointer's cross where the cursor doesn't
/// show (and where the world's pointer waits while the cursor is over the editor's screen), and the
/// mark of where F5 puts the squad (no menu open). The tools' messages are the screen's status
/// bar's (play_editor_screen.rs).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn edit_view(time: Res<Time>, mut editor: ResMut<Editor>, tools: Res<Tools>, mut player: ResMut<Player>,
                        mut hidden: ResMut<super::hud::HudHidden>, screen: Res<super::editor_screen::EditorScreen>,
                        mut cam: Query<&mut Transform, With<MainCamera>>, windows: Query<&Window, With<PrimaryWindow>>,
                        mut hud: Query<&mut Visibility, (Or<(With<super::hud::HudRoot>, With<Hud>)>, Without<PointerMark>)>,
                        mut mark: Query<(&mut Node, &mut Visibility), With<PointerMark>>, mut gizmos: Gizmos) {
    let dt = frame_dt(&time);
    // the flight: from where the view set off to the mode's own camera, eased in and out (on the editor's
    // clock: it flies while the freeze holds the world, #192)
    if let Some(f) = editor.flight.as_mut() {
        f.t += editor_dt(&time);
        let k = (f.t / FLIGHT_TIME).clamp(0.0, 1.0);
        let k = k * k * (3.0 - 2.0 * k);
        if let Ok(mut t) = cam.single_mut() {
            t.translation = f.from.translation.lerp(t.translation, k);
            t.rotation = f.from.rotation.slerp(t.rotation, k);
        }
        if f.t >= FLIGHT_TIME {
            editor.flight = None;
        }
    }
    let show = !tools.edit && editor.flight.is_none();
    // (for what draws only with the HUD: play_scope_view.rs)
    if hidden.editor == show {
        hidden.editor = !show;
    }
    // (a turret the player runs keeps it hidden in play: play_turret_control.rs)
    for mut v in &mut hud {
        let want = if show && !hidden.turret { Visibility::Inherited } else { Visibility::Hidden };
        if *v != want {
            *v = want;
        }
    }
    // the cross: in edit mode where the cursor doesn't show (looking, or none), or isn't the world's
    // pointer (over the editor's screen)
    let cursor = windows.single().is_ok_and(|w| w.cursor_options.visible && w.cursor_position().is_some()) && !super::background::on()
        && !screen.over;
    if let Ok((mut node, mut v)) = mark.single_mut() {
        let want = if tools.edit && !cursor { Visibility::Inherited } else { Visibility::Hidden };
        if *v != want {
            *v = want;
        }
        let p = tools.pointer.unwrap_or(Vec2::new(0.0, CROSSHAIR_UP));
        // (the pointer's place comes from the cursor over the window's size: a number that isn't
        // finite is 0 and logged once, #349)
        let (left, top) = (super::ui_guard::percent("the editor's pointer cross", (p.x + 1.0) * 50.0), super::ui_guard::percent("the editor's pointer cross", (1.0 - p.y) * 50.0));
        if node.left != left || node.top != top {
            (node.left, node.top) = (left, top);
        }
    }
    if !tools.edit {
        return;
    }
    // the stand-in: where the edit camera is, the hooks' clock running on
    if let Some(c) = tools.freecam {
        player.position = c.pos;
        player.prev_xz = c.pos.xz();
    }
    player.sim_time += dt;
    if tools.panel == Panel::None {
        if let Some((at, yaw)) = play_spot(&player, &tools) {
            let flat = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
            let at = at + Vec3::Y * 0.03;
            gizmos.circle(Isometry3d::new(at, flat), SPOT_RING, SPOT_MARK);
            gizmos.arrow(at, at + Vec3::new(-yaw.sin(), 0.0, -yaw.cos()) * SPOT_ARROW, SPOT_MARK);
        }
    }
}

/// Placed things of each kind, for the summary's tests (here and play_editor_screen.rs's): `scenery`
/// pieces, `objects` crates, `npcs` NPCs and `lights` lights, numbered from 1.
#[cfg(test)]
pub(super) fn placed_of(scenery: u32, objects: u32, npcs: u32, lights: u32) -> Placements {
    let lamp = super::editor_lights::Lamp { colour: [1.0; 3], intensity: 1.0, range: 10.0 };
    let mut p = Placements::default();
    let mut id = 0;
    let mut add = |n: u32, thing: &dyn Fn(u32) -> Thing| {
        for k in 0..n {
            id += 1;
            p.add_as(id, thing(k), Vec3::ZERO, 0.0, false, None);
        }
    };
    add(scenery, &|_| Thing::Scenery { zone: "sdm_e34".into(), kind: 1, archetype: 2, light: LightUse::Level, wall: true });
    add(objects, &|_| Thing::Object { label: "Supply crate".into(), kind: super::testtools::Kind::Breakable(0x09a6_856d), team: None, light: LightUse::Level,
                                      wall: true });
    add(npcs, &|k| Thing::Npc { id: k + 1, kind: 3, team: 1, fight: false, follow: false, frozen: false, placement: None, weapon: None });
    add(lights, &|_| Thing::Light(lamp));
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tutorial's squad with Cogburn (slot 2) and Stout (slot 0) joined, control as given: Tex (slot 3) the squad's own member, the
    /// marines `joined` (#265).
    fn tutorial(controlled: usize) -> (Player, Squad) {
        let mut all: Vec<Player> = [3, 2, 0].into_iter().map(|c| {
            let mut u = Player::new(c);
            u.joined = c != 3;
            u
        }).collect();
        let at = all.iter().position(|u| u.character == controlled).unwrap();
        let player = all.remove(at);
        (player, Squad(all))
    }

    /// A marine who is controlled doesn't give the squad the editor or the respawn makes its leader (#265): Tex does, the squad's own, as
    /// when Tex is controlled; with no member of the squad's own left, the first campaign place no marine holds does.
    #[test]
    fn a_joined_member_never_leads_the_fresh_squad() {
        let (player, squad) = tutorial(3);
        assert_eq!(leader_slot(&player, &squad), 3, "Tex controlled leads");
        let (player, squad) = tutorial(2);
        assert_eq!(leader_slot(&player, &squad), 3, "Cogburn controlled: Tex leads, not slot 2");
        let (player, mut squad) = tutorial(0);
        assert_eq!(leader_slot(&player, &squad), 3, "Stout controlled: Tex leads, not slot 0");
        squad.0.retain(|m| m.joined);
        assert_eq!(leader_slot(&player, &squad), 3, "no member of the squad's own left: the first campaign place a marine doesn't hold");
        // (a member of the squad's own who is controlled leads, a squad deathmatch's or the test map's)
        let flint = Player::new(1);
        assert_eq!(leader_slot(&flint, &Squad(vec![Player::new(3)])), 1);
    }

    /// A joined member whose slot the fresh squad holds goes (the roster gave the slot a type), the others stay in their order after the fresh
    /// members, the NPCs among them.
    #[test]
    fn the_levels_characters_stay_after_the_fresh_squad() {
        let (tex, _) = tutorial(3);
        let mut npc = Player::new(OTHER);
        npc.npc = Some(testtools::Npc { id: 1, fight: true, face: 0.0, follow: false });
        let mut cogburn = Player::new(2);
        cogburn.joined = true;
        let mut stout = Player::new(0);
        stout.joined = true;
        // (the roster's fresh squad holds slot 2: Hawk)
        let mut members = Squad(vec![Player::new(2)]);
        let (gone, replaced) = keep_after(&tex, &mut members, vec![npc, cogburn, stout]);
        assert_eq!((gone.len(), replaced), (0, 1), "Cogburn's slot is Hawk's now");
        let slots: Vec<(usize, bool)> = members.0.iter().map(|m| (m.character, m.joined)).collect();
        assert_eq!(slots, [(2, false), (OTHER, false), (0, true)], "the fresh Hawk, the NPC, Stout");
    }
    /// What's placed in words (#189's review): the lights counted among the placed things, as a load and
    /// the map file's summary count them, a kind with none left out, "Nothing placed" with none.
    #[test]
    fn the_summary_counts_the_lights_and_leaves_out_what_isnt_there() {
        assert_eq!(placed_of(0, 0, 0, 0).summary(), "Nothing placed");
        assert_eq!(placed_of(0, 1, 0, 2).summary(), "3 placed: 1 object, 2 lights");
        assert_eq!(placed_of(1, 0, 1, 0).summary(), "2 placed: 1 scenery, 1 NPC");
        let all = placed_of(4, 3, 2, 3);
        assert_eq!(all.summary(), "12 placed: 4 scenery, 3 objects, 2 NPCs, 3 lights");
        assert_eq!(all.counts(), "4 scenery, 3 objects, 2 NPCs, 3 lights");
    }

    /// #769: a thing asked of its tool set into the ground is listed that deep as the tool lists it,
    /// once (another thing under the number later is on the ground); a depth of 0 forgets one asked
    /// before; a move sets it, and takes it off.
    #[test]
    fn a_remake_keeps_its_depth_in_the_ground() {
        let rock = || Thing::Scenery { zone: "sdm_e34".into(), kind: 1, archetype: 2, light: LightUse::Level, wall: true };
        let mut p = Placements::default();
        p.sink_next(3, 0.4);
        p.add_as(3, rock(), Vec3::new(1.0, -0.4, 2.0), 0.0, false, None);
        assert_eq!(p.get(3).map(|q| q.sunk), Some(0.4));
        p.take(3);
        p.add_as(3, rock(), Vec3::ZERO, 0.0, false, None);
        assert_eq!(p.get(3).map(|q| q.sunk), Some(0.0), "once");
        p.sink_next(4, 0.7);
        p.sink_next(4, 0.0);
        p.add_as(4, rock(), Vec3::ZERO, 0.0, false, None);
        assert_eq!(p.get(4).map(|q| q.sunk), Some(0.0), "forgotten");
        p.moved(4, Vec3::new(0.0, -0.25, 0.0), 0.0, false, 0.25);
        assert_eq!(p.get(4).map(|q| (q.at.y, q.sunk)), Some((-0.25, 0.25)));
        p.moved(4, Vec3::ZERO, 0.0, false, 0.0);
        assert_eq!(p.get(4).map(|q| q.sunk), Some(0.0));
    }

    /// #1042: a piece's own invisible wall is on until it's switched off, and its words say so only then; an
    /// NPC, a light and a hand-placed wall have no such switch.
    #[test]
    fn a_piece_has_its_own_wall_switched_on_and_off() {
        let mut p = placed_of(1, 1, 1, 1);
        assert_eq!((1..=4).map(|id| p.get(id).unwrap().thing.own_wall()).collect::<Vec<_>>(), [Some(true), Some(true), None, None]);
        assert_eq!(Thing::Wall(super::super::editor_walls::Wall { length: 4.0, height: 5.0 }).own_wall(), None);
        let words = |p: &Placements| describe(&p.get(1).unwrap().thing);
        assert!(!words(&p).contains("wall"), "{}", words(&p));
        assert!(p.set_own_wall(1, false) && p.set_own_wall(2, false) && !p.set_own_wall(3, false) && !p.set_own_wall(9, false));
        assert_eq!((1..=3).map(|id| p.get(id).unwrap().thing.own_wall()).collect::<Vec<_>>(), [Some(false), Some(false), None]);
        assert!(words(&p).ends_with(", its wall off)"), "{}", words(&p));
        assert!(p.set_own_wall(1, true) && !words(&p).contains("wall"));
    }
}
