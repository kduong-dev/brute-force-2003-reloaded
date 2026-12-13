//! The map editor's ground (#194, of the map creation epic #190): sculpt the flat test map's ground
//! into hills, pits and slopes, with its collision, and paint it with the levels' ground textures
//! (#195, play_editor_paint.rs). Demo tooling, not the game (which has no editor and no ground that
//! changes): the brush, the sizes, the keys and the look are the demo's.
//!
//!  - **The tool** (`KEY`, B; play_editor.rs `TOOLS`, last on the toolbar; edit mode's only, and the
//!    flat test map's: a level's terrain isn't the editor's). Its list's rows say what the left button
//!    does (`Mode`): the brushes (`Brush`, under "Sculpt" and "Caves"), Erase (under "Paint") and every level's
//!    ground textures (under their levels, #195). Its buttons: the undo and the redo, the brush's
//!    radius, strength and falloff, Set height's height (sculpting), the next ground's size and
//!    spacing, a new ground and none. The left button held in the world sculpts or paints where the
//!    pointer meets the ground (the ring shows the brush there, its inner ring where its falloff
//!    starts); the wheel there sets the radius, Shift + the wheel the strength (sculpting's or
//!    painting's). Ctrl+Z and Ctrl+Y undo and redo with it open, as with the selection's.
//!  - **The ground** (`Shape`: bf_viewer's arena.rs `GroundGrid` and its heights): a square grid of
//!    heights centred on the map's middle, one of SIZES a side, its vertices one of SPACINGS apart, at
//!    most MAX_CELLS cells a side. The first stroke makes it, flat at the floor's height (or New
//!    ground does, in place of the last). It takes the flat floor's place where it is: its collision
//!    is terrain in the floor's arena (`Arena::set_ground`, one body, two triangles a cell, the
//!    floor's plane not under it), the floor's plane is drawn with a hole there and the pillars it
//!    covers are hidden and stop nothing (play.rs `FloorParts`, `pillars`). Its edge stays at the
//!    floor's height, so the two meet. It stays when play starts (F5) and goes with the map.
//!  - **The brushes** (`brush`): each frame the left button is held, every vertex within the radius
//!    of where the pointer meets the ground (but the edge's) moves by the brush's rule at its weight:
//!    the whole strength (m/s) out to the falloff's share of the radius from the rim, then easing to
//!    nothing at the rim (a half cosine). Raise and Lower move it up and down at the strength; Smooth
//!    moves it toward the mean of its four neighbours, Flatten toward the height under the brush's
//!    middle where the stroke began, Set height toward the set height over the floor, each at most the
//!    strength. The ground stays within DEPTH_RANGE of the floor. They leave a hole's vertices alone
//!    (#692: those on no cell left, `Shape::on_ground`); Smooth evens a vertex by its neighbours on the
//!    ground. They leave the corners of the volume ground's cells alone too (#714, `Shape::frozen`: its
//!    rock is reshaped by Carve and Fill rock there).
//!  - **Caves** (#714, play_editor_volume.rs, under "Caves" in the list): Carve and Fill rock dig the
//!    ground's rock as a volume, a ball of the brush's radius where the pointer meets the ground or the
//!    rock (its strength how fast, m/s; its falloff how round the blend), so a hill can have a tunnel
//!    and a chamber in it with rock over them. The volume takes over the cells round what they change
//!    (`Shape::taken`): drawn and met as its own faces there, the heights' triangles not, the two
//!    meeting on the cells' sides. A ball marks the brush in place of the rings.
//!  - **Cut and Fill** (#692, `cut_brush`): each frame the left button is held, every cell under the
//!    brush, whole cells in or out, is taken out of the ground (Cut) or put back (Fill): a cell is under
//!    it where the brush's weight at its middle is half or more (`weight`: inside the inner ring these
//!    two draw, at the radius less half the falloff's share of it), and so is the cell under its middle,
//!    so the smallest brush takes one. The strength isn't theirs. A cut cell keeps its heights and is
//!    nothing: not drawn (from above or below), no collision (`Arena::cut_ground`: nothing stands on,
//!    comes down on or meets it), not painted. What goes into a hole falls through it as past the
//!    edge of a map that ends at its ground (play_editor_edge.rs: the fall, the death DEATH_DEPTH down,
//!    what's taken out; the AI stops at its rim, one standing where it's cut falls). Its rim is a plain
//!    edge: the cells left round it are drawn and met as they were, on the same vertices, so it has no
//!    crack and no stretched triangle, and no lip or side face (the ground is a sheet with no
//!    thickness, and from below it's nothing: the floor's material culls its back faces). Fill puts a
//!    cell back at its heights; a vertex it puts back on the ground that was on none (its height a
//!    cut's leftover) is given the ground's round it (`fill_heights`: along x and z the lines between
//!    the ground's vertices either side of it, blended, then evened), so a hole filled in a slope comes
//!    back as the slope across it. Cut leaves a cell under a pool alone (a pool needs a bottom:
//!    `Pool::over_cell`) and says how many it kept, and a cell of the volume ground's (#714: its rock
//!    has no hole). **What's placed over a hole stays where it is**
//!    (the product owner's rule): a cut, a fill, their undo and redo move, drop or reseat no placed
//!    thing, whatever it is (`Ground::lifts` gives none a lift over a cell whose hole changed, nor over
//!    a hole), so a piece of scenery, a breakable, a turret or a light over a hole, an arch across one,
//!    stays in the air; what moves by itself once the world runs (an NPC, a loose object, a gun, a
//!    grenade) falls in then, as anywhere with nothing under it.
//!  - **Cut's and Fill's measure** (#716, `brush_distance`): how far a cell's middle, at its corners'
//!    mean height, is from the brush's middle, the point where the pointer meets the ground, at its
//!    height. On flat ground and on slopes no steeper than 45 degrees (PLAN_GRADE) it's the distance seen
//!    from above, as before: the brush a plan circle. Aimed at a face 65 degrees or steeper (SPHERE_ANGLE,
//!    the steepest a body walks up) it's the straight-line distance: the brush a sphere, so on a wall Cut
//!    takes the cells round the aim, not the stripe a plan circle covers from the wall's foot to its top.
//!    Between, a squashed sphere, by the ground's slope under the middle (`sphere_share`) or the line's
//!    to the point, the steeper: aimed at the flat at a wall's foot or top the plan circle over the flat
//!    and the sphere up or down the wall. Over a hole (`reach_of`, #716's review: a hole keeps the heights
//!    the ground had when it was cut, which sculpting round it leaves behind) Cut uses the line's slope
//!    always (from a held Cut's second frame its middle is over its own hole), Fill never, and Fill is the
//!    plan circle if its stroke began aimed on the ground (decided once, on its first frame); begun over
//!    a hole, it takes what it reaches on the ground as its stroke began too, so dragged it doesn't ride
//!    up a face on the heights it gave the cells it put back (`cut_brush`'s `began`). Their rings
//!    are where the measure reaches the radius (`rim`), so they outline what's taken (not past a ridge,
//!    where the line's slope eases again: the brush reaches there and the ring stops at the ridge); off a
//!    steep face they're lifted along its normal. Where the pointer meets the rock of a cave (#714) they
//!    measure from the heights' top over or under it (`measured_from`). Cut still takes whole cells, top
//!    to bottom, of the heights alone, and leaves the rock's cells whole (#714, `Shape::taken`): on a wall
//!    a cell is a facet as tall as the wall is over its width, so the hole is the facets whose middles are
//!    in the sphere. The sculpting brushes, paint and Shade measure in plan, as before #716 (the product
//!    owner's choice after #716's fifth round: measured in 3D on a steep face their ring popped as the
//!    pointer moved, a drag left a serrated top edge and a fin a cell wide on a wall's top, a small brush's
//!    paint spilled a facet past its ring, and the frame took about 3 ms more).
//!  - **Paint** (#195, `stroke_paint`): a texture row picked, each frame the left button is held every vertex
//!    within the radius, the edge's too, takes more of that texture at the brush's weight (the paint's
//!    strength a second at the full weight, up to all of it) and as much less of each texture painted
//!    after it, so what's painted shows over what was; Erase takes as much off every texture, back to
//!    the floor's checker. The ground keeps each texture painted as a layer (`Layer`: how much of it
//!    each vertex has), in the order they were first painted, blended over the floor's checker and
//!    the layers before it as a level's terrain layers are over its ground by their masks
//!    (play_editor_paint.rs draws them); a layer a stroke leaves with no paint is taken off. At most
//!    MAX_LAYERS. Painting doesn't touch the heights: sculpting under paint keeps it. A hole's vertices
//!    aren't painted (#692), and a hole shows no paint.
//!  - **Shade** (#705, play_editor_shade.rs): the row after Erase paints darkness, the editor's baked
//!    light, as a layer of its own kept after the textures' (`is_shade`): its brush adds shade as a
//!    texture's adds paint, but at a vertex only up to the most weight the stroke's brush has had there
//!    (`stroke_paint`), so its falloff is the shade's soft edge (#705's review), and leaves the textures
//!    alone; a texture's brush leaves the shade alone, and Erase takes it off with them (Erase is back
//!    to the floor: no brush takes off the shade alone). It isn't one of the MAX_LAYERS textures.
//!  - **Collision**: the game's own limits, as on a level's terrain (arena.rs): a body steps up
//!    STEP_UP (0.5 m) at most, walks up a slope less steep than 65 degrees (FLOOR_NORMAL, 0x30c440)
//!    and is held by a steeper one as by a wall, and comes down off it; the ground has the floor's
//!    world material (0, no slide flag: the 50-degree slide of the levels' slide-flagged terrain
//!    doesn't start on it). Shots, bolts, grenades, missiles, decals, the camera's wedge and the
//!    ragdolls meet it as the terrain (the arena's rays and faces), a grenade its slopes' sides too
//!    (play_grenade.rs `into_terrain`: they rise over its flight within a step). Each frame of a
//!    stroke the triangles of the cells it changed are made again in place (`Arena::shape_ground`);
//!    a Cut or Fill frame takes its cells' triangles out of what's met or puts them back
//!    (`Arena::cut_ground`, #692).
//!  - **Undo** (the selection's history, play_editor_select.rs `Step::Ground`, #187): a stroke is a
//!    step when it ends (`Change::Heights`: the heights it changed, before and after; `Change::Paint`:
//!    the layers over the vertices it painted, before and after; `Change::Holes`, #692: the cells it
//!    cut or filled, before and after, with the heights Fill gave), and so is the ground made, made
//!    anew or taken away with its paint (`Change::Remade`); Ctrl+Z / Ctrl+Y, the buttons or the
//!    hooks undo and redo them with the selection's steps, in one history. An undo waits for a stroke
//!    under way to end.
//!  - **What stands on it** (play_editor_select.rs `reseat`): as the ground under it moves, an NPC on
//!    it moves with it, a loose object (a placed one, the test map's pickup grid; by its lowest point,
//!    at rest) is put down on it again, a placed breakable, piece of scenery or turret (its stand
//!    with it) on it moves with it, the last two with their collision (#622, #623); what hangs in
//!    the air (put more than AIR_MIN_HEIGHT, 5 cm, over the ground) stays, and so does what's over a
//!    hole (#692: Cut and Fill above).
//!  - **The look** (`draw_ground`): the ground is drawn in the flat floor's checkered material, its
//!    texture laid on as the floor's (from above, 2 m squares), lit by the floor's lights through its
//!    normals (from the heights either side of each vertex), in pieces CHUNK cells a side: a stroke
//!    makes again only the pieces it changed. Its paint is drawn over it (play_editor_paint.rs).
//!  - **Its data** (#188's map file saves it, play_editor_maps.rs): `Shape` (the grid, its heights, its
//!    layers of paint, each naming its texture by its level and material, `PaintKey`, and its holes,
//!    #692) is plain data;
//!    the brush, what the list's pick does and the next ground's size are the session's, the ground the
//!    map's. A map file's ground is held to what the editor makes (`check`) and put in place of the one
//!    there (`Ground::load`), its pools with it.
//!  - **The limit**: MAX_CELLS (256) cells a side, so 64 m at 0.25 m, 128 m at 0.5 m, 256 m at 1 m,
//!    512 m at 2 m or 1024 m at 4 m, the biggest (#693; viewer/docs/editor.md has the frame times
//!    measured at it). A ground past the flat floor's 200 m plane (256 m and up) has the plane drawn on
//!    round it (`holed_plane`) and, on the flat test map, a fog that ends past its far corners
//!    (play_editor_fog.rs `ground_fog`).
//!
//! Test hooks (play_testtools.rs `read_hooks`, timed on the controlled character's clock, which the
//! edit mode's stand-in carries on; edit mode only): BF_EDITOR_GROUND=<s>,<word>[,<values>][;...]
//! (`Op::read`): `new[,<size m>[,<spacing m>]]`, `remove`, `brush,<raise|lower|smooth|flatten|set|cut|fill|carve|rock>`,
//! `radius,<m|+|->`, `strength,<m/s|+|->`, `falloff,<0..1|next>`, `height,<m over the floor|+|->`,
//! `size,<m|next>`, `spacing,<m|next>`, `stroke,<x0>,<z0>,<x1>,<z1>[,<secs>]` (the brush taken from
//! (x0, z0) to (x1, z1) over `secs` s, 1 by default, as a held button takes it), `hold[,<x>,<z>][,<secs>]`
//! (the brush held there, or at the pointer, BF_TEST_POINTER's), the rock's (#714)
//! `carve,<x>,<y>,<z>,<radius>,<strength>[,<secs>]` (Carve picked at that radius and strength and held
//! at that point in the world) or `carve,<x0>,<y0>,<z0>,<x1>,<y1>,<z1>,<radius>,<strength>[,<secs>]`
//! (taken along the line), and `rock,...` the same for Fill rock, `undo[,<n>]`, `redo[,<n>]`; and the
//! paint's (#195): `paint,<texture>` (a texture row picked, once the list is in: `<level>:<n>`, the
//! level's n-th layer from 0, its ground; `<level>:h_<texture or material>`; `h_<...>` alone, the first
//! level's with it), `erase` (Erase picked), `shade` (Shade picked, #705). `strength` sets the strength
//! of what's picked (sculpting's m/s or painting's share a second); `stroke` and `hold` sculpt or paint
//! as it says. The pools'
//! words (#186) are in play_editor_pools.rs's notes. BF_EDITOR_DRAG=<s>,<x0>,<y0>,<x1>,<y1>[,<secs>]
//! (the selection's, play_editor_select.rs `HookDrag`) is, with the tool open, the left button and
//! the pointer (#186): pressed at its start, held as the pointer goes to its end, let go there, so a
//! stroke, a pool's drag or (no move, 0 s) a click as the mouse makes them.
//! BF_TOOLS_LOG prints each edit and step; BF_GROUND_LOG each frame of a stroke (the vertices it moved
//! or painted) and what its arena and drawing took (ms).

use std::collections::VecDeque;
use std::time::Instant;

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::ecs::system::SystemParam;
use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::render::mesh::{Indices, MeshAabb, PrimitiveTopology};
use bevy::render::primitives::Aabb;
use bf_viewer::arena::GroundGrid;

use super::*;
use super::editor::EditorMode;
use super::editor_pools::{LiquidKey, Pool, Pourer};
use super::editor_screen::{ListRow, ToolButton, ToolLists};
use super::editor_select::{HookDrag, Selection};
use super::editor_shade::{is_shade, shade_key};
use super::testmap::TestMap;
use super::testtools::{crosshair, Hook, Panel, Script, Tools, MESSAGE_TIME, PICK_RANGE};

/// The ground tool's key (the tool registry's, play_editor.rs `TOOLS`): B. Edit mode's only: in play
/// it's the medkit's (play_squad_menu.rs) and the item box's Black button (play_itembox.rs, which
/// reads nothing while the edit camera is on). The demo's choice.
pub(super) const KEY: KeyCode = KeyCode::KeyB;
/// The ground's sizes (m a side), the Size button's in turn and CREATE LEVEL's Map size row's
/// (play_editor_menu.rs). Up to 192 m before #693; to 1024 m since (the product owner's decision on
/// #693, 2026-12-11), past the flat floor's 200 m plane (play.rs FLOOR_SIZE) from 256 m on, where the
/// plane is drawn on round the ground (`holed_plane`) and the test map's fog ends farther
/// (play_editor_fog.rs `ground_fog`). For scale, the game's levels' terrains (levels-*.xml `<Terrain
/// width length h_e023cdc9>`: blocks of 16 cells, the cell in m) run from 128 m a side (mp1, mp6,
/// mp7) to 842 m (m09_b, m09_c); 512 m is e13's, e16's, e40's, m01's and m08's. The demo's.
pub(super) const SIZES: [f32; 10] = [16.0, 32.0, 64.0, 128.0, 192.0, 256.0, 384.0, 512.0, 768.0, 1024.0];
/// How far apart its vertices are (m), the Spacing button's in turn: from a quarter metre (a step's
/// worth of detail, STEP_UP being 0.5 m) to the arena's 2 m cell (arena.rs CELL), and 4 m for the
/// biggest sizes (#693, the product owner's: 768 and 1024 m within MAX_CELLS; e13's, sdm_e13's, m07_c's
/// and sdm_m07's terrain cells are 4 m, levels-*.xml h_e023cdc9). A 4 m cell rising a step (0.5 m) is 7
/// degrees: walked, but no step-high ledge can be shaped on it. The demo's.
pub(super) const SPACINGS: [f32; 5] = [0.25, 0.5, 1.0, 2.0, 4.0];
/// The most cells a side (its size over its spacing): 256, so 131,072 collision triangles and 66,049
/// vertices drawn. A finer or bigger ground is refused. The demo's, held to by the frame time with
/// the biggest brush over all of it (viewer/docs/editor.md, BF_FRAME_TIME_LOG). Kept at 256 by #693:
/// every size has a spacing within it (1024 m at 4 m), a stroke's cost goes by the vertices under the
/// brush, which a coarser spacing has fewer of, and what goes by the cells (the drawn pieces, the
/// triangles, the map file, the undo history) stays where it was. What a bigger reach adds is the arena's:
/// a cell wider than its 2 m index cell (arena.rs CELL) is indexed in more of them, so a ground made whole
/// takes 136 to 149 ms at 512 and 1024 m (95 to 118 ms at 64 to 256 m), and the copy of the arena a
/// change of the pools makes 7 to 10 ms at 512 m and 22 to 39 ms at 1024 m (3 to 5 ms at 64 m; a thing
/// placed copies it too, not timed): measured, editor.md "The ground", its cost table.
pub(super) const MAX_CELLS: u32 = 256;
/// The first ground's size and spacing (places in SIZES and SPACINGS): 64 m at 0.5 m, 128 cells a
/// side. The demo's.
pub(super) const START_SIZE: usize = 2;
pub(super) const START_SPACING: usize = 1;
/// The brush's radius (m): at the start, the factor a notch of the wheel or a button changes it by,
/// and its range. The demo's.
const START_RADIUS: f32 = 4.0;
const RADIUS_STEP: f32 = 1.25;
const RADIUS_RANGE: (f32, f32) = (0.5, 24.0);
/// Carve's and Fill rock's largest radius (m, #714): the PO's choice, for the frame time. A 24 m ball held
/// (RADIUS_RANGE's top) took 33 to 61 ms a frame at the 95th percentile and up to 40 to 95 ms, its rock
/// settled with every step of the hold (#714's runs, BF_FRAME_TIME_LOG: the arena's part of the settling
/// grows with the ball's surface); a 12 m one 15 to 22 ms and up to 20 to 36 (viewer/docs/editor.md "Caves:
/// the volume ground", its cost). The heights brushes, Cut, Fill and the paint keep RADIUS_RANGE. A larger
/// radius carried over from them shows and acts as this (`radius_of`).
const ROCK_RADIUS: f32 = 12.0;
/// The brush's strength (m/s at its full weight: how fast Raise and Lower move the ground, and the
/// most Smooth, Flatten and Set height move it): at the start, a step's factor, and its range. The
/// demo's.
const START_STRENGTH: f32 = 2.0;
const STRENGTH_STEP: f32 = 1.5;
const STRENGTH_RANGE: (f32, f32) = (0.25, 8.0);
/// The brush's falloffs, the Falloff button's in turn: the share of its radius, from the rim in, over
/// which its weight eases to nothing (0: full to the rim; 1: from its middle out). The demo's.
const FALLOFFS: [f32; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];
const START_FALLOFF: usize = 2;
/// Set height's height over the floor (m): at the start, and a button's step. The demo's.
const START_HEIGHT: f32 = 2.0;
const HEIGHT_STEP: f32 = 0.5;
/// How far below and above the floor the ground goes (m): a pit and a hill the edit camera sees
/// whole. The demo's.
pub(super) const DEPTH_RANGE: (f32, f32) = (-25.0, 50.0);
/// A drawn piece of the ground (cells a side): a stroke makes again only the pieces it changed. 32:
/// 1,089 vertices a piece, 64 pieces at MAX_CELLS. The demo's. The paint's layers are drawn in the
/// same pieces (play_editor_paint.rs).
pub(super) const CHUNK: usize = 32;
/// The brush's ring (the edit mode's drop mark's cyan, play_editor.rs SPOT_MARK) and its inner ring
/// (where the falloff starts), how many segments round, and how high over the ground (m). The demo's.
const RING: Color = Color::srgb(0.3, 0.85, 1.0);
const INNER_RING: Color = Color::srgba(0.3, 0.85, 1.0, 0.45);
const RING_SEGMENTS: usize = 64;
const RING_LIFT: f32 = 0.05;
/// How long a hook's stroke or hold takes when it doesn't say (s).
const HOOK_SECS: f32 = 1.0;
/// The most textures one ground carries (#195): the game's levels have 1 to 5 terrain layers each
/// (e34 has 5; bf/grounds.rs's scan of the 50 with terrain), so 8 leaves room. A ninth is refused
/// until one's paint is all erased. The demo's: each is a pass over the ground it covers.
const MAX_LAYERS: usize = 8;
/// The paint's strength (#195: how much of its texture a vertex under the brush's full weight takes a
/// second; Erase takes off as much): at the start (a second's stroke paints the middle whole), a
/// step's factor, and its range. The demo's.
const START_PAINT: f32 = 1.0;
const PAINT_STEP: f32 = 1.5;
const PAINT_RANGE: (f32, f32) = (0.1, 8.0);
/// The list's first liquid row (#186): after the brushes. Then come Erase and the textures
/// (`rows`).
const FIRST_LIQUID_ROW: usize = BRUSHES.len();

/// A brush (the tool's list's rows, in `BRUSHES`' order): the five that move the heights (`brush`), then
/// Cut and Fill (#692), which take cells out of the ground and put them back (`cut_brush`), then Carve
/// and Fill rock (#714), which dig the volume ground's rock and put it back (play_editor_volume.rs).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) enum Brush {
    #[default]
    Raise,
    Lower,
    Smooth,
    Flatten,
    Set,
    Cut,
    Fill,
    Carve,
    Rock,
}

impl Brush {
    /// Whether it takes cells out of the ground or puts them back (#692) rather than moving heights.
    fn holes(self) -> bool {
        matches!(self, Brush::Cut | Brush::Fill)
    }

    /// Whether it carves the volume ground's rock or fills it (#714) rather than moving heights.
    fn rock(self) -> bool {
        matches!(self, Brush::Carve | Brush::Rock)
    }
}

/// The radius range of what's picked: RADIUS_RANGE, its top ROCK_RADIUS for Carve and Fill rock (#714,
/// the PO's cap). The buttons, the wheel and the hooks' `radius` step or set the radius within it.
fn radius_range(g: &Ground) -> (f32, f32) {
    match g.mode == Mode::Sculpt && g.brush.rock() {
        true => (RADIUS_RANGE.0, ROCK_RADIUS),
        false => RADIUS_RANGE,
    }
}

/// The radius of what's picked, shown (the panel's note, the ball) and used: the tool's, held to its
/// range (`radius_range`): a radius over 12 m kept from a heights brush is 12 m for Carve and Fill rock
/// (#714), and the heights brush picked again has it back if it wasn't changed meanwhile.
fn radius_of(g: &Ground) -> f32 {
    g.radius.min(radius_range(g).1)
}

/// The brushes as the list has them: each with its row's name, its detail and the hook's word. Cut and
/// Fill after the five (#692), then Carve and Fill rock (#714, under "Caves": `rows`), so the rows before
/// them keep their places.
const BRUSHES: [(Brush, &str, &str, &str); 9] = [
    (Brush::Raise, "Raise", "up", "raise"),
    (Brush::Lower, "Lower", "down", "lower"),
    (Brush::Smooth, "Smooth", "evens it", "smooth"),
    (Brush::Flatten, "Flatten", "to where it began", "flatten"),
    (Brush::Set, "Set height", "to the set height", "set"),
    (Brush::Cut, "Cut", "a hole through it", "cut"),
    (Brush::Fill, "Fill", "the hole put back", "fill"),
    (Brush::Carve, "Carve", "a cave into the rock", "carve"),
    (Brush::Rock, "Fill rock", "the rock put back, or more", "rock"),
];

/// What the left button does, the list's pick: sculpt with `Ground::brush`, paint a ground texture or
/// take the paint off (#195), or pour a pool of a liquid (#186: a drag marks it out, a click picks one;
/// play_editor_pools.rs).
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) enum Mode {
    #[default]
    Sculpt,
    Paint(PaintKey),
    Erase,
    Pool(LiquidKey),
}

/// A ground texture (#195): the archive of the level whose terrain has it and its terrain layer's
/// material there (bf/grounds.rs `GroundTexture`). What a painted layer names.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct PaintKey {
    pub(super) zone: String,
    pub(super) material: u32,
}

/// A texture painted on the ground (#195): which, and how much of it each vertex has (0 to 1, the
/// heights' order), by which it's blended over the floor's checker and the layers before it, as a
/// level's terrain layers are over its ground by their masks. Plain data, for #188's file.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Layer {
    pub(super) key: PaintKey,
    pub(super) weights: Vec<f32>,
}

/// A ground: its grid (`GroundGrid`: where it is, how many cells a side and how far apart), its
/// heights (m, the world's, row by row along x, `(cells + 1)^2`), its paint (#195: its layers, in
/// the order they're drawn) and its holes (#692: a flag a cell, cell (i, j) at `j cells + i`, `cells^2`,
/// set where the Cut brush took it out; a cut cell keeps its corners' heights, which the cells round it
/// share). Plain data, for #188's file. What #188's loader has to hold to, as the editor makes them
/// (`check`): 1 to MAX_CELLS cells a side (the arena's `height_at` and `reshape_ground` pass a grid of
/// none by, the brush and the drawing don't), `(cells + 1)^2` heights and as many weights in each
/// layer, at most MAX_LAYERS layers, a flag a cell. A layer whose texture the list hasn't (a stale key)
/// is kept and not drawn, the level's others still are (play_editor_paint.rs `Painter::unknown`). Its
/// volume ground's rock (#714, play_editor_volume.rs `Volume`: none until Carve or Fill rock changes it)
/// isn't in the file yet (#653's part 6): a map file's ground has none.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Shape {
    pub(super) grid: GroundGrid,
    pub(super) heights: Vec<f32>,
    pub(super) paint: Vec<Layer>,
    pub(super) holes: Vec<bool>,
    pub(super) volume: super::editor_volume::Volume,
}

impl Shape {
    /// A flat ground at the floor's height (GROUND), `size` m a side at `spacing`, centred on the
    /// map's middle, with no holes and no rock of its own.
    pub(super) fn flat(size: f32, spacing: f32) -> Shape {
        let cells = (size / spacing).round() as u32;
        let grid = GroundGrid { origin: Vec2::splat(-size * 0.5), spacing, cells };
        Shape { grid, heights: vec![GROUND; grid.side() * grid.side()], paint: vec![], holes: vec![false; (cells as usize).pow(2)], volume: default() }
    }

    /// Whether cell (i, j) is the volume ground's (#714, play_editor_volume.rs's seam): a sample on its
    /// square changed by Carve or Fill rock, and not a hole (#692). Its rock's faces are drawn and met
    /// there, its heights' two triangles aren't (`shown`). Not one off the grid.
    pub(super) fn taken(&self, i: usize, j: usize) -> bool {
        let n = self.grid.cells as usize;
        i < n && j < n && self.volume.edited(j * n + i) && !self.holes[j * n + i]
    }

    /// Whether cell (i, j)'s two triangles of the heights are drawn and met: neither a hole (#692) nor the
    /// volume ground's (#714, `taken`).
    pub(super) fn shown(&self, i: usize, j: usize) -> bool {
        !self.hole(i, j) && !self.taken(i, j)
    }

    /// Whether vertex (i, j) is a corner of a cell the volume ground has taken (#714, `taken`): the
    /// heights brushes leave it alone (`brush`), so the rock and the heights round it meet where they
    /// did (play_editor_volume.rs's seam).
    pub(super) fn frozen(&self, i: usize, j: usize) -> bool {
        !self.volume.is_empty()
            && [(i.wrapping_sub(1), j.wrapping_sub(1)), (i, j.wrapping_sub(1)), (i.wrapping_sub(1), j), (i, j)].into_iter().any(|(a, b)| self.taken(a, b))
    }

    /// The cells the volume ground has taken (#714, `taken`), a flag a cell (`j cells + i`), as the
    /// arena takes them (arena.rs `take_ground`).
    pub(super) fn taken_flags(&self) -> Vec<bool> {
        let n = self.grid.cells as usize;
        (0..n * n).map(|k| self.taken(k % n, k / n)).collect()
    }

    /// Whether cell (i, j) is cut out (#692); not one off the grid.
    pub(super) fn hole(&self, i: usize, j: usize) -> bool {
        let n = self.grid.cells as usize;
        i < n && j < n && self.holes[j * n + i]
    }

    /// Whether vertex (i, j) is on the ground (#692): a corner of a cell that isn't cut out. One that's
    /// a corner of holes alone is off it: the brushes and the paint leave it alone, and nothing is drawn
    /// or met to it.
    pub(super) fn on_ground(&self, i: usize, j: usize) -> bool {
        let n = self.grid.cells as usize;
        [(i.wrapping_sub(1), j.wrapping_sub(1)), (i, j.wrapping_sub(1)), (i.wrapping_sub(1), j), (i, j)].into_iter()
            .any(|(a, b)| a < n && b < n && !self.holes[b * n + a])
    }

    /// Whether (x, z) is over a cell cut out (#692), where none of the ground is.
    pub(super) fn over_hole(&self, x: f32, z: f32) -> bool {
        self.grid.cell_at(x, z).is_some_and(|(i, j)| self.hole(i, j))
    }
}

/// How far the biggest ground reaches from the map's middle (m, each way along x and z): half of SIZES'
/// last, where `check` holds a map file's ground (#693; before it, the flat floor's 200 m plane, play.rs
/// FLOOR_SIZE, which the sizes stayed on).
const MAX_HALF: f32 = SIZES[SIZES.len() - 1] * 0.5;

/// Why `shape` isn't a ground the editor could have made, if it isn't (#188: a map file's, before it's
/// put in place, `Ground::load`): its grid 1 to MAX_CELLS cells a side, its spacing one of SPACINGS (the
/// Spacing button's: #188's review), and within MAX_HALF of the map's middle each way (the biggest
/// ground's, centred on the map's middle; #693: the flat floor's plane before, which a ground bigger than
/// it now reaches past, the plane drawn on round it, `holed_plane`); `(cells + 1)^2` heights, each
/// within DEPTH_RANGE of the floor; at most MAX_LAYERS layers of paint, no texture twice, each with a
/// weight a vertex from 0 to 1, and the shade's layer (#705, `is_shade`) after them if there's one; a
/// hole's flag a cell (#692). A stale texture is no reason: it's kept and not drawn (`Painter::unknown`).
pub(super) fn check(shape: &Shape) -> Result<(), String> {
    let g = shape.grid;
    if g.cells == 0 || g.cells > MAX_CELLS {
        return Err(format!("its grid has {} cells a side (1 to {MAX_CELLS})", g.cells));
    }
    if !SPACINGS.contains(&g.spacing) {
        return Err(format!("its spacing of {} m isn't the ground tool's ({SPACINGS:?} m)", g.spacing));
    }
    if !g.origin.is_finite() {
        return Err("its grid's place isn't a number".into());
    }
    let (lo, hi) = g.bounds();
    if lo.min_element() < -MAX_HALF || hi.max_element() > MAX_HALF {
        return Err(format!("it reaches too far ({:.1} to {:.1} m; the biggest ground reaches {MAX_HALF:.0} m each way)", lo, hi));
    }
    let n = g.side() * g.side();
    if shape.heights.len() != n {
        return Err(format!("{} heights for a grid of {} cells a side ({n})", shape.heights.len(), g.cells));
    }
    let (low, high) = (GROUND + DEPTH_RANGE.0, GROUND + DEPTH_RANGE.1);
    if let Some(h) = shape.heights.iter().find(|h| !(low..=high).contains(*h)) {
        return Err(format!("a height of {h} m (the ground is {low} to {high} m)"));
    }
    let cells = (g.cells as usize).pow(2);
    if shape.holes.len() != cells {
        return Err(format!("{} cells' holes for a grid of {} cells a side ({cells})", shape.holes.len(), g.cells));
    }
    let textures = shape.paint.iter().filter(|l| !is_shade(&l.key)).count();
    if textures > MAX_LAYERS {
        return Err(format!("{textures} textures painted ({MAX_LAYERS} at most)"));
    }
    if shape.paint.iter().position(|l| is_shade(&l.key)).is_some_and(|k| k + 1 != shape.paint.len()) {
        return Err("its shade isn't after its textures".into());
    }
    for (k, layer) in shape.paint.iter().enumerate() {
        let key = if is_shade(&layer.key) { "the shade".to_string() } else { format!("{} h_{:08x}", layer.key.zone, layer.key.material) };
        if shape.paint[..k].iter().any(|l| l.key == layer.key) {
            return Err(format!("{key} painted as two layers"));
        }
        if layer.weights.len() != n {
            return Err(format!("{key}'s paint has {} weights for {n} vertices", layer.weights.len()));
        }
        if layer.weights.iter().any(|w| !(0.0..=1.0).contains(w)) {
            return Err(format!("{key}'s paint has a weight outside 0 to 1"));
        }
    }
    Ok(())
}

/// The ground's height at (x, z): `shape`'s there (its triangles', `GroundGrid::height_at`), else the
/// floor's. Over a hole (#692) the height its cell was cut out at, which it keeps: where the brush is
/// there, Flatten's height, the rings and the pools' outlines over it.
pub(super) fn height_of(shape: Option<&Shape>, x: f32, z: f32) -> f32 {
    shape.and_then(|s| s.grid.height_at(&s.heights, &[], x, z)).unwrap_or(GROUND)
}

/// A box of a ground's vertices, (i, j) from and to (both in); or of its cells (#692's holes).
pub(super) type Span = ((usize, usize), (usize, usize));

/// The heights (or a layer's weights, or the holes' flags of a box of cells, #692) of the vertices in
/// `span` of a grid `side` vertices (or cells) a side, row by row along x.
fn cut<T: Copy>(heights: &[T], side: usize, (lo, hi): Span) -> Vec<T> {
    (lo.1..=hi.1).flat_map(|j| heights[j * side + lo.0..=j * side + hi.0].iter().copied()).collect()
}

/// `values` (as `cut` gives them) put back into the vertices (or cells) in `span`.
fn paste<T: Copy>(heights: &mut [T], side: usize, (lo, hi): Span, values: &[T]) {
    let w = hi.0 - lo.0 + 1;
    for (r, j) in (lo.1..=hi.1).enumerate() {
        heights[j * side + lo.0..=j * side + hi.0].copy_from_slice(&values[r * w..(r + 1) * w]);
    }
}

/// The box holding both.
pub(super) fn join(a: Option<Span>, b: Span) -> Span {
    match a {
        Some((lo, hi)) => ((lo.0.min(b.0 .0), lo.1.min(b.0 .1)), (hi.0.max(b.1 .0), hi.1.max(b.1 .1))),
        None => b,
    }
}

/// A change of the ground, a step of the selection's history (play_editor_select.rs `Step::Ground`):
/// a stroke's heights over the vertices of `span` (`cut`'s order) before and after; a paint stroke's
/// layers before and after (#195: each the ground's layers then, in their order, with their weights
/// over `span`; a layer the stroke began is in `after` alone, one it left with no paint in `before`
/// alone); the ground made, made anew or taken away; the pools before and after (#186: one poured,
/// changed or taken away, `what` in words), with the heights its basin's dig moved (a `Heights`); or a
/// Cut or Fill stroke's holes (#692: the flags of the box of cells `cells`, `cut`'s order, before and
/// after; whether it filled; the heights Fill gave the vertices it put back on the ground, a `Heights`,
/// if it gave any); or a Carve or Fill rock stroke's rock (#714: the volume ground's chunks it changed,
/// before and after, play_editor_volume.rs `Chunks`; whether it filled).
#[derive(Clone, Debug)]
pub(super) enum Change {
    Heights { grid: GroundGrid, span: Span, before: Vec<f32>, after: Vec<f32> },
    Paint { grid: GroundGrid, span: Span, before: Vec<(PaintKey, Vec<f32>)>, after: Vec<(PaintKey, Vec<f32>)> },
    Remade { before: Option<Shape>, after: Option<Shape> },
    Pools { what: &'static str, before: Vec<Pool>, after: Vec<Pool>, dug: Option<Box<Change>> },
    Holes { grid: GroundGrid, cells: Span, before: Vec<bool>, after: Vec<bool>, fill: bool, heights: Option<Box<Change>> },
    Rock { grid: GroundGrid, before: super::editor_volume::Chunks, after: super::editor_volume::Chunks, fill: bool },
}

impl Change {
    /// The step in words, for the messages.
    pub(super) fn word(&self) -> &'static str {
        match self {
            Change::Heights { .. } => "sculpting",
            Change::Paint { .. } => "painting",
            Change::Remade { after: None, .. } => "ground's removal",
            Change::Remade { .. } => "new ground",
            Change::Pools { what, .. } => what,
            Change::Holes { fill: false, .. } => "cut",
            Change::Holes { fill: true, .. } => "filling",
            Change::Rock { fill: false, .. } => "carving",
            Change::Rock { fill: true, .. } => "rock filling",
        }
    }
}

/// What drives a stroke: the left button held (the brush where the pointer meets the ground), or a
/// hook (`Op::Stroke`): from `from` to `to` (x, z) over `secs` s, `t` s of it gone; held at `from`
/// with no `to`, and at the pointer with neither; or a rock hook's (#714, `Op::Rock`): from `from` to
/// `to` (points in the world, the same for one held still) over `secs` s, `t` s of it gone.
#[derive(Clone, Copy, Debug)]
enum Driver {
    Mouse,
    Path { from: Option<Vec2>, to: Option<Vec2>, secs: f32, t: f32 },
    Line { from: Vec3, to: Vec3, secs: f32, t: f32 },
}

/// What a stroke changes as it was when it began (its step's before): the heights (sculpting), the
/// layers (painting and erasing, #195), the holes and the heights (Cut and Fill, #692: whether it
/// fills, as the brush was when it began), or the volume ground's rock (Carve and Fill rock, #714: its
/// chunks, shared until changed, and whether it fills).
enum Was {
    Heights(Vec<f32>),
    Layers(Vec<Layer>),
    Holes { holes: Vec<bool>, heights: Vec<f32>, fill: bool },
    Rock { chunks: std::collections::HashMap<super::editor_volume::Key, super::editor_volume::Samples>, fill: bool },
}

/// A stroke under way: what it changes as it was when it began, what it does (the pick as it began:
/// sculpting, a texture painted, the paint erased), the vertices it has changed, Flatten's height (the
/// ground's under the brush's middle as it began), what drives it, and how many frames it has had; a
/// Cut or Fill stroke's (#692) cells it has changed, the cells under a pool Cut left alone, and whether
/// its first frame was aimed over a hole (#716's third review: set for both, Fill's footprint by it,
/// `reach_of`; Cut's measure doesn't read it); a Fill stroke's begun over a hole, the ground as it began
/// (#716's seventh round, `cut_brush`'s `began`: its heights and holes); a Shade stroke's (#705's review) most weight its brush has had at each vertex (`stroke_paint`;
/// none until it shades).
struct Stroke {
    was: Was,
    mode: Mode,
    span: Option<Span>,
    level: Option<f32>,
    by: Driver,
    frames: u32,
    cells: Option<Span>,
    kept: std::collections::HashSet<usize>,
    fill_from_hole: Option<bool>,
    began: Option<Shape>,
    shade_most: Vec<f32>,
}

/// A change of the tool's settings by a step (a button, the wheel) or to a value (a hook).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Amount {
    Less,
    More,
    To(f32),
}

/// An edit, from a button, the wheel, a row or BF_EDITOR_GROUND.
#[derive(Clone, Debug, PartialEq)]
enum Op {
    /// a new ground in place of the one there (at this size and spacing, if given)
    New(Option<f32>, Option<f32>),
    Remove,
    Brush(Brush),
    Radius(Amount),
    Strength(Amount),
    /// the next falloff, or this one
    Falloff(Option<f32>),
    Height(Amount),
    /// the next ground's size and spacing: the next, or this one
    Size(Option<f32>),
    Spacing(Option<f32>),
    /// a hook's stroke (`Driver::Path`)
    Stroke { from: Option<Vec2>, to: Option<Vec2>, secs: f32 },
    /// a rock hook's stroke (#714, `Driver::Line`): Carve or Fill rock picked at this radius and
    /// strength, held at `from` or taken to `to` over `secs` s
    Rock { fill: bool, from: Vec3, to: Vec3, radius: f32, strength: f32, secs: f32 },
    Undo(usize),
    Redo(usize),
    /// a texture picked (#195): by a hook's words (`Painter::find`, once the list is in), or a row's
    Paint(String),
    Texture(PaintKey),
    /// Erase picked
    Erase,
    /// Shade picked (#705, play_editor_shade.rs)
    Shade,
    /// a liquid picked (#186): by a hook's words (`Pourer::find`, once the list is in), or a row's
    Liquid(String),
    Pour(LiquidKey),
    /// a pool poured over the box from one corner (x, z) to the other (a drag's, a hook's)
    Fill(Vec2, Vec2),
    /// the pool at (x, z) picked (a hook's; a click picks by its ray)
    PickPool(Vec2),
    /// the picked pool's surface, depth (or the next one's), width (x) and length (z), and whether it's
    /// round (or the next one), a step or to a value; its basin dug; it taken away
    Surface(Amount),
    Depth(Amount),
    Width(Amount),
    Length(Amount),
    Round(Option<bool>),
    Dig,
    Drain,
}

impl Op {
    /// The edits BF_EDITOR_GROUND's entry names (see the module's notes); none, and a line saying so,
    /// for one it doesn't read.
    fn read(word: &str, args: &[String]) -> Vec<Op> {
        let num = |i: usize| args.get(i).and_then(|x| x.trim().parse::<f32>().ok());
        let amount = || match args.first().map(|a| a.trim()) {
            Some("+") => Some(Amount::More),
            Some("-") => Some(Amount::Less),
            _ => num(0).map(Amount::To),
        };
        let next = || num(0);
        let count = || args.first().and_then(|x| x.trim().parse::<usize>().ok()).unwrap_or(1);
        let ops = match word {
            "new" => vec![Op::New(num(0), num(1))],
            "remove" => vec![Op::Remove],
            "brush" => args.first().and_then(|a| BRUSHES.iter().find(|b| b.3.eq_ignore_ascii_case(a.trim()))).map(|b| Op::Brush(b.0)).into_iter().collect(),
            "radius" => amount().map(Op::Radius).into_iter().collect(),
            "strength" => amount().map(Op::Strength).into_iter().collect(),
            "height" => amount().map(Op::Height).into_iter().collect(),
            "falloff" => vec![Op::Falloff(next())],
            "size" => vec![Op::Size(next())],
            "spacing" => vec![Op::Spacing(next())],
            "stroke" => match (num(0), num(1), num(2), num(3)) {
                (Some(x0), Some(z0), Some(x1), Some(z1)) => vec![Op::Stroke { from: Some(Vec2::new(x0, z0)), to: Some(Vec2::new(x1, z1)), secs: num(4).unwrap_or(HOOK_SECS).max(0.0) }],
                _ => vec![],
            },
            "hold" => match (num(0), num(1)) {
                (Some(x), Some(z)) => vec![Op::Stroke { from: Some(Vec2::new(x, z)), to: None, secs: num(2).unwrap_or(HOOK_SECS).max(0.0) }],
                _ => vec![Op::Stroke { from: None, to: None, secs: num(0).unwrap_or(HOOK_SECS).max(0.0) }],
            },
            // (#714: `<x>,<y>,<z>,<radius>,<strength>[,<secs>]` held there, or `<x0>,<y0>,<z0>,<x1>,<y1>,<z1>,<radius>,<strength>[,<secs>]`
            // taken along the line)
            "carve" | "rock" => {
                let fill = word == "rock";
                let all: Option<Vec<f32>> = args.iter().map(|x| x.trim().parse::<f32>().ok()).collect();
                match all.as_deref() {
                    Some(&[x, y, z, radius, strength]) | Some(&[x, y, z, radius, strength, _]) => {
                        let from = Vec3::new(x, y, z);
                        vec![Op::Rock { fill, from, to: from, radius, strength, secs: num(5).unwrap_or(HOOK_SECS).max(0.0) }]
                    }
                    Some(&[x0, y0, z0, x1, y1, z1, radius, strength]) | Some(&[x0, y0, z0, x1, y1, z1, radius, strength, _]) => {
                        vec![Op::Rock { fill, from: Vec3::new(x0, y0, z0), to: Vec3::new(x1, y1, z1), radius, strength, secs: num(8).unwrap_or(HOOK_SECS).max(0.0) }]
                    }
                    _ => vec![],
                }
            }
            "undo" => vec![Op::Undo(count())],
            "redo" => vec![Op::Redo(count())],
            "paint" => args.first().map(|a| Op::Paint(a.trim().to_string())).into_iter().collect(),
            "erase" => vec![Op::Erase],
            "shade" => vec![Op::Shade],
            "liquid" => (!args.is_empty()).then(|| Op::Liquid(args.join(",").trim().to_string())).into_iter().collect(),
            "pour" => match (num(0), num(1), num(2), num(3)) {
                (Some(x0), Some(z0), Some(x1), Some(z1)) => vec![Op::Fill(Vec2::new(x0, z0), Vec2::new(x1, z1))],
                _ => vec![],
            },
            "pick" => match (num(0), num(1)) {
                (Some(x), Some(z)) => vec![Op::PickPool(Vec2::new(x, z))],
                _ => vec![],
            },
            "surface" => amount().map(Op::Surface).into_iter().collect(),
            "depth" => amount().map(Op::Depth).into_iter().collect(),
            "width" => amount().map(Op::Width).into_iter().collect(),
            "length" => amount().map(Op::Length).into_iter().collect(),
            "round" => vec![Op::Round(args.first().and_then(|a| a.trim().parse::<u8>().ok()).map(|v| v != 0))],
            "dig" => vec![Op::Dig],
            "drain" => vec![Op::Drain],
            _ => vec![],
        };
        if ops.is_empty() {
            println!("test tools: BF_EDITOR_GROUND: {word} {args:?}? (new, remove, brush, radius, strength, falloff, height, size, spacing, stroke, hold, carve, \
                      rock, undo, redo, paint, erase, shade, liquid, pour, pick, surface, depth, width, length, round, dig, drain)");
        }
        ops
    }
}

/// The ground tool's state: the ground (the map's), the brush, what the list's pick does and the next
/// ground's size (the session's), and what's under way.
#[derive(Resource)]
pub(super) struct Ground {
    /// the ground as edited (None: none made)
    shape: Option<Shape>,
    /// the ground as the arena, the drawing and what stands on it last had it (`draw_ground` settles
    /// it): what `reseat` measures a change from
    settled: Option<Shape>,
    /// the vertices changed since (`settled` has the rest), or the whole ground made anew, and whether
    /// that's a map file's (`load`: #692, the squad over its holes is brought off them, `draw_ground`)
    dirty: Option<Span>,
    remade: bool,
    loaded: bool,
    /// the cells whose holes changed since (#692: a box of cells; `settled` has the rest)
    holed: Option<Span>,
    /// the vertices whose paint changed since the drawing last had it and in which layers (`Painted`),
    /// and whether its layers did (one added or taken off: every painted piece is drawn again), #195
    painted: Option<Painted>,
    relayered: bool,
    /// what the left button does (the list's pick), and the paint's strength (a share a second, #195)
    mode: Mode,
    paint: f32,
    /// the brush: which, its radius (m), strength (m/s), falloff (a place in FALLOFFS) and Set height's
    /// height over the floor (m)
    brush: Brush,
    radius: f32,
    strength: f32,
    falloff: usize,
    height: f32,
    /// the next ground's size and spacing (places in SIZES and SPACINGS)
    size: usize,
    spacing: usize,
    stroke: Option<Stroke>,
    /// the edits to do, in turn (a new ground, a removal, a hook's stroke and the undo wait for a
    /// stroke under way to end)
    queue: VecDeque<Op>,
    /// where the brush is this frame (the pointer's, or a hook's stroke's, place on the ground)
    at: Option<Vec3>,
    /// the drawn pieces: each one's entity, mesh and place (in pieces, from the grid's least corner)
    chunks: Vec<(Entity, Handle<Mesh>, (usize, usize))>,
    /// the floor's plane's own mesh, while the plane is drawn with a hole where the ground is
    plane_mesh: Option<Handle<Mesh>>,
    /// the map's pools (#186, play_editor_pools.rs), the one picked (its place among them), and where
    /// the left button went down on the ground to mark out a new one
    pools: Vec<Pool>,
    pool: Option<usize>,
    drag: Option<Vec2>,
    /// whether the next pool is round, and a dug pool's depth (m): the session's
    round: bool,
    depth: f32,
    /// BF_EDITOR_DRAG's drag with the tool open (#186): the pointer it takes from its start to its end,
    /// the left button held down over it (a stroke, a pool's drag; 0 s and no move, a click)
    hook_drag: Option<HookDrag>,
    /// the volume ground's samples changed since its drawing and arena last had them (#714, a box of
    /// them: play_editor_volume.rs `Region`; the cells it took or gave back are in `holed`), and its
    /// drawing
    carved: Option<super::editor_volume::Region>,
    rock: super::editor_volume::Drawn,
}

impl Default for Ground {
    fn default() -> Self {
        Ground { shape: None, settled: None, dirty: None, remade: false, loaded: false, holed: None, painted: None, relayered: false, mode: Mode::Sculpt,
                 paint: START_PAINT,
                 brush: Brush::Raise, radius: START_RADIUS, strength: START_STRENGTH, falloff: START_FALLOFF, height: START_HEIGHT, size: START_SIZE,
                 spacing: START_SPACING, stroke: None, queue: VecDeque::new(), at: None, chunks: vec![], plane_mesh: None, pools: vec![], pool: None,
                 drag: None, round: false, depth: super::editor_pools::START_DEPTH, hook_drag: None, carved: None, rock: default() }
    }
}

impl Ground {
    /// Whether a stroke is under way: the selection's edits wait for its end (play_editor_select.rs
    /// `select`), so an undo never comes in the middle of one.
    pub(super) fn stroking(&self) -> bool {
        self.stroke.is_some()
    }

    /// Whether the ground has changed since the arena and the drawing last had it: made anew, its
    /// heights or its holes (#692).
    pub(super) fn changed(&self) -> bool {
        self.remade || self.dirty.is_some() || self.holed.is_some()
    }

    /// The vertices of `span` changed.
    fn touch(&mut self, span: Span) {
        self.dirty = Some(join(self.dirty, span));
    }

    /// The holes of the cells of `cells` changed (#692).
    fn touch_cells(&mut self, cells: Span) {
        self.holed = Some(join(self.holed, cells));
    }

    /// The vertices round the cells whose holes changed (#692: their corners), if any did.
    fn holed_corners(&self) -> Option<Span> {
        self.holed.map(|(lo, hi)| (lo, (hi.0 + 1, hi.1 + 1)))
    }

    /// The ground as edited (None: none made), for the paint's drawing (play_editor_paint.rs, #195).
    pub(super) fn shape(&self) -> Option<&Shape> {
        self.shape.as_ref()
    }

    /// A map file's ground and pools (#188, play_editor_maps.rs; `check`ed) in place of the map's, as an
    /// undo puts a ground back (`Change::Remade`): made anew in the arena and the drawing by
    /// `draw_ground` and `draw_pools` in the frame after. Not a step: the map as loaded is where its undo
    /// starts. No pool picked, nothing under way.
    pub(super) fn load(&mut self, shape: Option<Shape>, pools: Vec<Pool>) {
        self.shape = shape;
        (self.remade, self.loaded) = (true, true);
        self.pools = pools;
        (self.pool, self.stroke, self.drag) = (None, None, None);
    }

    /// The pools `keep` says no to taken off (#188: a map file's whose liquid the list hasn't, which
    /// would keep every pool out of the arena, `draw_pools`), and given back.
    pub(super) fn drop_pools(&mut self, keep: impl Fn(&Pool) -> bool) -> Vec<Pool> {
        let (kept, gone): (Vec<Pool>, Vec<Pool>) = std::mem::take(&mut self.pools).into_iter().partition(|p| keep(p));
        self.pools = kept;
        self.pool = None;
        gone
    }

    /// The map's pools (#186), for their arena and drawing (play_editor_pools.rs `draw_pools`).
    pub(super) fn pools(&self) -> &[Pool] {
        &self.pools
    }

    /// The liquids wanted (#186): the one picked and the pools' (play_editor_pools.rs makes each one's
    /// look, from its archive that play_editor_paint.rs reads).
    pub(super) fn wanted_liquids(&self) -> Vec<&LiquidKey> {
        let mut keys: Vec<&LiquidKey> = vec![];
        if let Mode::Pool(k) = &self.mode {
            keys.push(k);
        }
        for p in &self.pools {
            if !keys.contains(&&p.key) {
                keys.push(&p.key);
            }
        }
        keys
    }

    /// Whether a hook's liquid waits for the liquids' list (#186).
    pub(super) fn waits_for_liquids(&self) -> bool {
        self.queue.iter().any(|op| matches!(op, Op::Liquid(_)))
    }

    /// What of the paint's drawing has to be made again since it last had the ground (#195,
    /// play_editor_paint.rs `draw_paint`; `draw_ground` settles it after): all of it (the ground made
    /// anew, a layer added or taken off), every layer's pieces round the vertices whose heights changed
    /// (and whose paint did, the same frame; and round the cells whose holes did, #692, whose triangles
    /// go or come back), the changed layers' pieces round the vertices whose paint alone changed, or
    /// nothing.
    pub(super) fn redraw(&self) -> Redraw {
        if self.remade || self.relayered {
            return Redraw::All;
        }
        let dirty = match self.holed_corners() {
            Some(corners) => Some(join(self.dirty, corners)),
            None => self.dirty,
        };
        match (dirty, self.painted) {
            (None, None) => Redraw::Nothing,
            (Some(a), b) => Redraw::Heights(b.map_or(a, |b| join(Some(a), b.span))),
            (None, Some(b)) => Redraw::Paint(b),
        }
    }

    /// The paint of `layers` (a bit each) changed over `span`.
    fn repaint(&mut self, span: Span, layers: u64) {
        self.painted = Some(Painted::join(self.painted, span, layers));
    }

    /// The ground textures wanted (#195): the one picked and the layers' (play_editor_paint.rs loads
    /// what each is drawn from), and whether the textures' list is (a hook's pick waiting for it).
    pub(super) fn wanted(&self) -> (Vec<&PaintKey>, bool) {
        let mut keys: Vec<&PaintKey> = self.shape.iter().flat_map(|s| s.paint.iter().map(|l| &l.key)).collect();
        if let Mode::Paint(k) = &self.mode {
            if !keys.contains(&k) {
                keys.insert(0, k);
            }
        }
        (keys, self.queue.iter().any(|op| matches!(op, Op::Paint(_))))
    }

    /// An undo (`forward` false) or a redo of `change` (play_editor_select.rs `undo`, `redo`): the
    /// heights it changed put back as they were before or after it, or the ground it made, made
    /// anew or took away put back as it was. Why not, if the ground it sculpted isn't there.
    pub(super) fn apply(&mut self, change: &Change, forward: bool) -> Result<(), String> {
        match change {
            Change::Heights { grid, span, before, after } => {
                let shape = self.shape.as_mut().filter(|s| s.grid == *grid).ok_or("the ground it sculpted isn't there")?;
                paste(&mut shape.heights, grid.side(), *span, if forward { after } else { before });
                self.touch(*span);
            }
            Change::Paint { grid, span, before, after } => {
                let shape = self.shape.as_mut().filter(|s| s.grid == *grid).ok_or("the ground it painted isn't there")?;
                let side = grid.side();
                // (the layers as they were before or after it, in that order: each one there kept, its
                // weights over the span put back; one it began or ended made again with no paint
                // elsewhere, which it had none of; one not in the list taken off, as it had no paint)
                let mut old = std::mem::take(&mut shape.paint);
                let keys: Vec<PaintKey> = old.iter().map(|l| l.key.clone()).collect();
                for (key, values) in if forward { after } else { before } {
                    let mut layer = match old.iter().position(|l| l.key == *key) {
                        Some(i) => old.remove(i),
                        None => Layer { key: key.clone(), weights: vec![0.0; side * side] },
                    };
                    paste(&mut layer.weights, side, *span, values);
                    shape.paint.push(layer);
                }
                self.relayered |= !shape.paint.iter().map(|l| &l.key).eq(keys.iter());
                self.repaint(*span, u64::MAX);
            }
            Change::Remade { before, after } => {
                self.shape = if forward { after.clone() } else { before.clone() };
                self.remade = true;
            }
            // (the dig and the pools together or neither: the ground the basin was dug in is checked
            // before anything changes, so one that can't be done changes nothing (the selection's
            // history passes it over, as any step that can't be). Going forward the basin is dug and
            // the pools put as they were after; going back the pools put back and the basin filled:
            // each the other's reverse)
            Change::Pools { before, after, dug, .. } => {
                if let Some(Change::Heights { grid, .. }) = dug.as_deref() {
                    self.shape.as_ref().filter(|s| s.grid == *grid).ok_or("the ground its basin was dug in isn't there")?;
                }
                if let (true, Some(d)) = (forward, dug) {
                    self.apply(d, true)?;
                }
                self.pools = if forward { after.clone() } else { before.clone() };
                self.pool = self.pool.filter(|&i| i < self.pools.len());
                if let (false, Some(d)) = (forward, dug) {
                    self.apply(d, false)?;
                }
            }
            // (#692: the cells' flags and the heights Fill gave together, on the ground it cut or filled)
            Change::Holes { grid, cells, before, after, heights, .. } => {
                let shape = self.shape.as_mut().filter(|s| s.grid == *grid).ok_or("the ground it cut isn't there")?;
                paste(&mut shape.holes, grid.cells as usize, *cells, if forward { after } else { before });
                self.touch_cells(*cells);
                if let Some(h) = heights {
                    self.apply(h, forward)?;
                }
            }
            // (#714: the rock's chunks as they were or are, and the cells that takes or gives back)
            Change::Rock { grid, before, after, .. } => {
                let shape = self.shape.as_mut().filter(|s| s.grid == *grid).ok_or("the ground it carved isn't there")?;
                let done = super::editor_volume::put_back(shape, if forward { after } else { before });
                if let Some(r) = done.samples {
                    self.carved = Some(super::editor_volume::join_region(self.carved, r));
                }
                if let Some(cells) = done.cells {
                    self.touch_cells(cells);
                }
            }
        }
        Ok(())
    }

    /// How far the ground under each of `points` has moved since the arena last had it (`settled`):
    /// x and z, and the height of what's there (its feet, its lowest point). None where it hasn't, or
    /// where what's there doesn't stand on it (more than STEP_UP from where the ground was: on
    /// something else, or hanging): play_editor_select.rs `reseat` moves the rest with it.
    ///
    /// **None over a hole** (#692), cut out before or after: the product owner's rule, what's placed
    /// over a cut stays exactly where it is, even left in the air over the hole (a piece of scenery, an
    /// arch across one, a breakable, a turret, a light, an NPC, a loose object). So a cut, a fill and
    /// their undo and redo move nothing (they change no height but a hole's: Fill's are its cells'
    /// corners' that were on no cell left, `fill_heights`), and nor does a sculpting of the cells round
    /// a hole move what's over it. Only reseating is held: what moves by itself (an NPC, a loose object)
    /// falls through once the world runs.
    pub(super) fn lifts(&self, points: &[Vec3]) -> Vec<Option<f32>> {
        if !self.changed() {
            return vec![None; points.len()];
        }
        // (a stroke's or an undo's vertices, and the corners of the cells whose holes changed: only
        // what's on the cells round them)
        let changed = match self.holed_corners() {
            Some(corners) => Some(join(self.dirty, corners)),
            None => self.dirty,
        };
        let area = match (self.remade, changed, self.shape.as_ref()) {
            (false, Some((lo, hi)), Some(s)) => Some((s.grid.point(lo.0.saturating_sub(1), lo.1.saturating_sub(1), 0.0), s.grid.point(hi.0 + 1, hi.1 + 1, 0.0))),
            _ => None,
        };
        let over_hole = |s: Option<&Shape>, p: &Vec3| s.is_some_and(|s| s.over_hole(p.x, p.z));
        points.iter().map(|p| {
            if area.is_some_and(|(a, b)| p.x < a.x || p.x > b.x || p.z < a.z || p.z > b.z) {
                return None;
            }
            if over_hole(self.settled.as_ref(), p) || over_hole(self.shape.as_ref(), p) {
                return None;
            }
            let (old, new) = (height_of(self.settled.as_ref(), p.x, p.z), height_of(self.shape.as_ref(), p.x, p.z));
            ((new - old).abs() > 1e-5 && (p.y - old).abs() <= STEP_UP).then_some(new - old)
        }).collect()
    }

    /// The arena, the drawing and what stands on it have the ground as it is (`draw_ground`), its
    /// paint's drawing too (#195).
    fn settle(&mut self) {
        match (self.remade, self.dirty, self.holed, self.shape.as_ref(), self.settled.as_mut()) {
            // (the paint alone changed: `settled` is for the heights and the holes)
            (false, None, None, ..) => {}
            (false, dirty, holed, Some(s), Some(old)) if old.grid == s.grid => {
                if let Some(span) = dirty {
                    paste(&mut old.heights, s.grid.side(), span, &cut(&s.heights, s.grid.side(), span));
                }
                // (#692)
                if let Some(cells) = holed {
                    let n = s.grid.cells as usize;
                    paste(&mut old.holes, n, cells, &cut(&s.holes, n, cells));
                }
            }
            _ => self.settled = self.shape.clone(),
        }
        (self.dirty, self.remade, self.loaded, self.holed, self.painted, self.relayered) = (None, false, false, None, None, false);
        // (#714: the rock's drawing and arena have it, play_editor_volume.rs `settle`)
        self.carved = None;
    }
}

/// What of the paint's drawing has to be made again (`Ground::redraw`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Redraw {
    Nothing,
    All,
    /// every layer's pieces round these vertices, whose heights changed
    Heights(Span),
    /// these layers' pieces round these vertices, whose paint alone changed
    Paint(Painted),
}

/// What paint changed (a frame of the paint brush, `stroke_paint`; an undo or a redo): the box of vertices,
/// and in which layers, a bit each (layer k's `1 << k`; MAX_LAYERS of them fit).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Painted {
    pub(super) span: Span,
    pub(super) layers: u64,
}

impl Painted {
    /// What `to` changed and the paint of `layers` over `span` too.
    fn join(to: Option<Painted>, span: Span, layers: u64) -> Painted {
        match to {
            Some(p) => Painted { span: join(Some(p.span), span), layers: p.layers | layers },
            None => Painted { span, layers },
        }
    }
}

/// A map starts: no ground and no pools (the last map's went with it, their drawing and the paint's
/// too), nothing under way; the brush, what the pick does, the next ground's size and the next pool's
/// shape and depth stay (the session's). Called by play_editor.rs `start_map`.
pub(super) fn start_map(ground: &mut Ground) {
    let g = std::mem::take(ground);
    *ground = Ground { brush: g.brush, radius: g.radius, strength: g.strength, falloff: g.falloff, height: g.height, size: g.size, spacing: g.spacing,
                       mode: g.mode, paint: g.paint, round: g.round, depth: g.depth, ..default() };
}

/// The ground's schedule: after the selection's (`SelectUpdate`, whose undo and redo change the ground
/// too) and before `PostUpdate`, outside `Update` for the same reason as the selection's (a system
/// added there moves the order of unrelated ones: play_editor_select.rs `SelectUpdate`). The paint's
/// textures (play_editor_paint.rs, #195) and the pools' liquids (play_editor_pools.rs, #186), its tool,
/// then what stands on the ground kept on it (`reseat`), then the paint's drawing, the arena and the
/// ground's drawing (which settles them), and the pools' arena and drawing.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct GroundUpdate;

/// The ground's systems, in `GroundUpdate`, each frame of a test session (they do nothing until the
/// tool is used), the paint's and the pools' among them (play_editor_paint.rs and play_editor_pools.rs
/// `plugin`, their state).
pub fn plugin(app: &mut App) {
    app.init_schedule(GroundUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_after(super::editor_select::SelectUpdate, GroundUpdate);
    super::editor_paint::plugin(app);
    super::editor_pools::plugin(app);
    app.init_resource::<Ground>()
        .add_systems(GroundUpdate, (super::editor_paint::textures.run_if(super::testtools::active), super::editor_pools::liquids.run_if(super::testtools::active),
                                    ground_tool.run_if(super::testtools::active), super::editor_select::reseat_system().run_if(super::testtools::active),
                                    super::editor_paint::draw_paint.run_if(super::testtools::active), draw_ground.run_if(super::testtools::active),
                                    super::editor_pools::draw_pools.run_if(super::testtools::active)).chain());
}

/// The input the tool reads.
#[derive(SystemParam)]
struct ToolInput<'w> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    scroll: Res<'w, AccumulatedMouseScroll>,
    script: Res<'w, Script>,
    mode: Res<'w, State<EditorMode>>,
}

/// What the edits report through: the clock, the status bar and whether BF_TOOLS_LOG logs.
struct Say<'a> {
    player: &'a Player,
    status: &'a mut UsePanel,
    log: bool,
}

impl Say<'_> {
    /// A message on the status bar (and the log's line).
    fn say(&mut self, s: String) {
        if self.log {
            println!("t {:.2}: ground: {s}", self.player.sim_time);
        }
        self.status.message = Some((s, MESSAGE_TIME));
    }
}

/// The lists the tool's rows come from: the ground textures (#195) and the liquids (#186).
#[derive(Clone, Copy)]
struct Lists<'a> {
    painter: &'a super::editor_paint::Painter,
    pourer: &'a Pourer,
}

/// The ground tool each frame (see the module's notes). Out of edit mode a stroke ends and the hooks
/// are passed over. Else: the hooks, the panel's row and buttons and the wheel made into edits, done in
/// turn (a hook's texture or liquid waiting for its list, #195, #186); where the brush is; a click in
/// the world starts a stroke, a frame of the brush each frame the button is held (or a hook's stroke
/// goes on), its end a step; pouring (#186), the button held marks out a pool, let go it's poured (or
/// a click picks one); the panel's list, note and buttons; and the brush's rings, or the pools'
/// outlines. BF_EDITOR_DRAG's drag (#186) is the button's and the pointer's while the tool is open.
#[allow(clippy::too_many_arguments)]
fn ground_tool(mut ground: ResMut<Ground>, mut sel: ResMut<Selection>, mut tools: ResMut<Tools>, mut seam: ResMut<ToolLists>, mut status: ResMut<UsePanel>,
               player: Res<Player>, time: Res<Time>, input: ToolInput,
               (test, current, painter, pourer): (Option<Res<TestMap>>, Res<CurrentMap>, Res<super::editor_paint::Painter>, Res<Pourer>),
               mut gizmos: Gizmos) {
    let g = &mut *ground;
    let lists = Lists { painter: &painter, pourer: &pourer };
    let mut say = Say { player: &player, status: &mut status, log: std::env::var("BF_TOOLS_LOG").is_ok() };
    let hooks: Vec<Hook> = input.script.now.iter().filter(|h| matches!(h, Hook::EditorGround(..))).cloned().collect();
    if *input.mode.get() != EditorMode::Edit {
        for h in &hooks {
            println!("test tools: {h:?} ignored: the ground tool is edit mode's");
        }
        end_stroke(g, &mut sel, &mut say);
        (g.at, g.drag, g.hook_drag) = (None, None, None);
        return;
    }
    // (the flat test map's, with its arena the floor's)
    let floor = super::testmap::on_test_floor(test.as_deref(), &current) && world::arena().is_none_or(|a| a.is_flat());
    for h in hooks {
        if let Hook::EditorGround(word, args) = h {
            g.queue.extend(Op::read(&word, &args));
        }
    }
    let open = tools.panel == Panel::Ground;
    // the panel's requests: a row picks what the button does (a brush, Erase, a texture), a button does
    // its edit (the buttons as they were shown, `options`)
    let (want, press) = seam.of(Panel::Ground).take();
    if let Some(r) = want.map(|a| a.row()) {
        g.queue.extend(row_op(r, lists));
    }
    g.queue.extend(press.and_then(|b| options(g, &sel).into_iter().nth(b)).map(|o| o.1));
    // the wheel over the world (the screen takes it over a panel): the radius, with Shift the strength
    // (pouring has neither)
    let shift = input.keys.pressed(KeyCode::ShiftLeft) || input.keys.pressed(KeyCode::ShiftRight);
    let wheel = input.scroll.delta.y;
    let pouring = matches!(g.mode, Mode::Pool(_));
    if open && wheel != 0.0 && !pouring {
        let a = if wheel > 0.0 { Amount::More } else { Amount::Less };
        g.queue.push_back(if shift { Op::Strength(a) } else { Op::Radius(a) });
    }
    while let Some(op) = g.queue.front().cloned() {
        if g.stroke.is_some() && matches!(op, Op::New(..) | Op::Remove | Op::Stroke { .. } | Op::Rock { .. } | Op::Undo(_) | Op::Redo(_) | Op::Fill(..) | Op::Dig) {
            break;
        }
        // (a hook's texture or liquid by its words waits for its list, and what's after it with it)
        if (matches!(op, Op::Paint(_)) && !painter.scanned()) || (matches!(op, Op::Liquid(_)) && !pourer.scanned()) {
            break;
        }
        g.queue.pop_front();
        if say.log {
            println!("t {:.2}: ground: edit {op:?}", player.sim_time);
        }
        apply(op, g, &mut sel, floor, lists, &mut say);
    }
    // BF_EDITOR_DRAG with the tool open (#186): the pointer taken from its start to its end, the button
    // pressed as it starts and let go at its end, as the selection takes it with its own tool open
    // (play_editor_select.rs `select`, which lets it go with this one open)
    let pressed = input.script.now.iter().filter(|_| open).fold(None, |d, h| match h {
        Hook::EditorDrag { from, to, secs, shift, .. } => Some(HookDrag::from_hook(*from, *to, *secs, *shift, false)),
        _ => d,
    });
    match (pressed, g.hook_drag.as_mut()) {
        (Some(d), _) => g.hook_drag = Some(d),
        // (on the editor's clock: a drag goes on under the world's freeze, #192)
        (None, Some(d)) if open => d.t += editor_dt(&time),
        _ => g.hook_drag = None,
    }
    if let Some(d) = g.hook_drag {
        tools.pointer = Some(d.pointer());
    }
    // where the brush is: a hook's stroke's place, else where the pointer (with none, the crosshair)
    // meets the ground
    let (origin, dir) = crosshair(&player, &tools);
    let pointed = || ground_hit(origin, dir, g.shape.as_ref());
    g.at = match g.stroke.as_ref().map(|s| s.by) {
        Some(Driver::Path { from: Some(f), to, secs, t }) => {
            let k = if secs > 0.0 { (t / secs).clamp(0.0, 1.0) } else { 1.0 };
            let xz = to.map_or(f, |to| f.lerp(to, k));
            Some(Vec3::new(xz.x, height_of(g.shape.as_ref(), xz.x, xz.y), xz.y))
        }
        // (#714: a rock hook's point, in the world)
        Some(Driver::Line { from, to, secs, t }) => Some(from.lerp(to, if secs > 0.0 { (t / secs).clamp(0.0, 1.0) } else { 1.0 })),
        Some(_) => pointed(),
        None if open => pointed(),
        None => None,
    };
    // a click in the world starts a stroke; pouring, it marks a pool's first corner (#186)
    let pouring = matches!(g.mode, Mode::Pool(_));
    if open && (tools.click || pressed.is_some()) && g.stroke.is_none() {
        if pouring {
            g.drag = g.at.map(|a| Vec2::new(a.x, a.z));
        } else {
            start_stroke(g, &mut sel, Driver::Mouse, floor, &mut say);
        }
    }
    // a frame of the stroke; its end (the button let go, a hook's time up) a step (on the editor's clock,
    // which the world's freeze doesn't stop, #192)
    let dt = editor_dt(&time);
    let held = g.hook_drag.is_some_and(|d| d.t < d.secs) || (!super::background::on() && input.mouse.pressed(MouseButton::Left));
    // the button let go after marking a pool's first corner: a pool poured to where it is now, or (moved
    // less than MIN_SIDE either way) the pool under the pointer picked
    if let Some(from) = g.drag.filter(|_| !held || !pouring || !open) {
        g.drag = None;
        let to = g.at.map(|a| Vec2::new(a.x, a.z));
        match to.filter(|to| pouring && open && (*to - from).abs().min_element() >= super::editor_pools::MIN_SIDE) {
            Some(to) => apply(Op::Fill(from, to), g, &mut sel, floor, lists, &mut say),
            None if pouring && open => {
                g.pool = super::editor_pools::pool_at_ray(&g.pools, origin, dir);
                match g.pool {
                    Some(i) => say.say(format!("Pool {} of {}: {}", i + 1, g.pools.len(), g.pools[i].describe(&pourer))),
                    None => say.say("No pool there: drag on the ground to pour one".into()),
                }
            }
            None => {}
        }
    }
    // (no ground: nothing to stroke, an undo having taken it away)
    if g.shape.is_none() {
        g.stroke = None;
    }
    let mut done = false;
    if let (Some(s), Some(shape)) = (g.stroke.as_mut(), g.shape.as_mut()) {
        s.frames += 1;
        if let Some(at) = g.at.filter(|_| dt > 0.0) {
            let falloff = FALLOFFS[g.falloff];
            let (span, what) = match &s.mode {
                // (#714: Carve or Fill rock, as the stroke began, against the rock as it began; the samples it changed, and the
                // cells it took or gave back)
                Mode::Sculpt if matches!(s.was, Was::Rock { .. }) => {
                    let Was::Rock { chunks: was, fill } = &s.was else { unreachable!() };
                    let fill = *fill;
                    let began = std::time::Instant::now();
                    // (its radius held to ROCK_RADIUS whatever's picked now)
                    let radius = g.radius.min(ROCK_RADIUS);
                    let done = super::editor_volume::brush(shape, was, at, &super::editor_volume::Rule { fill, radius, amount: g.strength * dt, falloff });
                    if let Some(r) = done.samples {
                        g.carved = Some(super::editor_volume::join_region(g.carved, r));
                    }
                    if let Some(cells) = done.cells {
                        g.holed = Some(join(g.holed, cells));
                    }
                    if std::env::var("BF_GROUND_LOG").is_ok() {
                        println!("t {:.2}: ground: {} at {:.2}: {} samples from {:?} to {:?}, cells {:?}: {:.2} ms", player.sim_time,
                                 if fill { "Fill rock" } else { "Carve" }, at, done.count, done.samples.map(|r| r.0), done.samples.map(|r| r.1), done.cells,
                                 began.elapsed().as_secs_f64() * 1000.0);
                    }
                    (None, String::new())
                }
                // (#692: Cut or Fill, as the stroke began; the cells it changed, and the heights Fill gave)
                Mode::Sculpt if matches!(s.was, Was::Holes { .. }) => {
                    let fill = matches!(s.was, Was::Holes { fill: true, .. });
                    // (#716: from the heights' top where the pointer is on the rock, `measured_from`; Fill's
                    // footprint as its first frame was aimed, `reach_of`; begun over a hole, the ground as it
                    // began kept for its measure, the seventh round's `began`)
                    let at = measured_from(shape, at);
                    let from_hole = *s.fill_from_hole.get_or_insert_with(|| shape.over_hole(at.x, at.z));
                    if fill && from_hole && s.began.is_none() {
                        s.began = Some(Shape { grid: shape.grid, heights: shape.heights.clone(), paint: vec![], holes: shape.holes.clone(), volume: default() });
                    }
                    let done = cut_brush(shape, at, &CutRule { radius: g.radius, falloff, fill }, from_hole, s.began.as_ref(), &g.pools, &mut s.kept);
                    if let Some(cells) = done.cells {
                        g.holed = Some(join(g.holed, cells));
                        s.cells = Some(join(s.cells, cells));
                        if std::env::var("BF_GROUND_LOG").is_ok() {
                            println!("t {:.2}: ground: {} at {:.2}: {} cells from {:?} to {:?}", player.sim_time, if fill { "Fill" } else { "Cut" }, at, done.count,
                                     cells.0, cells.1);
                        }
                    }
                    if let Some(span) = done.heights {
                        g.dirty = Some(join(g.dirty, span));
                    }
                    (done.heights, "Fill's heights".to_string())
                }
                // (a brush picked under way of another kind than the stroke's: nothing until the next)
                Mode::Sculpt if g.brush.holes() || g.brush.rock() => (None, String::new()),
                Mode::Sculpt => {
                    let goal = match g.brush {
                        Brush::Flatten => *s.level.get_or_insert(height_of(Some(shape), at.x, at.z)),
                        _ => GROUND + g.height,
                    };
                    let rule = Rule { brush: g.brush, radius: g.radius, strength: g.strength * dt, falloff, goal };
                    let span = brush(shape, at.xz(), &rule);
                    if let Some(span) = span {
                        g.dirty = Some(join(g.dirty, span));
                    }
                    (span, format!("{:?}", g.brush))
                }
                // (the layer of the texture the stroke paints: there since it began)
                mode => {
                    let layer = match mode {
                        Mode::Paint(key) => shape.paint.iter().position(|l| l.key == *key),
                        _ => None,
                    };
                    let rule = PaintRule { layer, radius: g.radius, amount: g.paint * dt, falloff };
                    // (#705's review: the shade's stroke keeps the most weight its brush has had at each vertex)
                    let shading = layer.is_some_and(|l| is_shade(&shape.paint[l].key));
                    if shading && s.shade_most.len() != shape.heights.len() {
                        s.shade_most = vec![0.0; shape.heights.len()];
                    }
                    let had = shading.then_some(&mut s.shade_most[..]);
                    let done = if matches!(mode, Mode::Paint(_)) && layer.is_none() { None } else { stroke_paint(shape, at.xz(), &rule, had) };
                    let span = done.map(|d| d.span);
                    if let Some(d) = done {
                        g.painted = Some(Painted::join(g.painted, d.span, d.layers));
                    }
                    (span, layer.map_or("Erase".to_string(), |l| format!("paint layer {l}")))
                }
            };
            if let Some(span) = span {
                s.span = Some(join(s.span, span));
                if std::env::var("BF_GROUND_LOG").is_ok() {
                    let n = (span.1 .0 - span.0 .0 + 1) * (span.1 .1 - span.0 .1 + 1);
                    println!("t {:.2}: ground: {what} at {:.2}: {n} vertices from {:?} to {:?}", player.sim_time, at, span.0, span.1);
                }
            }
        }
        done = match &mut s.by {
            Driver::Mouse => !held,
            Driver::Path { secs, t, .. } | Driver::Line { secs, t, .. } => {
                *t += dt;
                *t >= *secs
            }
        };
    }
    if done {
        end_stroke(g, &mut sel, &mut say);
    }
    // (the hook's drag over, its button let go above: done with; the pointer stays at its end)
    if g.hook_drag.is_some_and(|d| d.t >= d.secs) {
        g.hook_drag = None;
    }
    publish(g, &sel, &mut seam, floor, lists);
    // pouring: the pool marked out (from its first corner to the pointer) and the picked one's outline
    if pouring {
        if let (Some(from), Some(at), true) = (g.drag, g.at, floor) {
            let to = Vec2::new(at.x, at.z);
            let marked = Pool { key: LiquidKey { zone: String::new(), name: 0 }, lo: from.min(to), hi: from.max(to), round: g.round, surface: 0.0, depth: 0.0 };
            super::editor_pools::outline_on_ground(&mut gizmos, &marked.outline(), g.shape.as_ref());
        }
        if let Some(p) = g.pool.and_then(|i| g.pools.get(i)).filter(|_| open) {
            super::editor_pools::outline_picked(&mut gizmos, p);
        }
        return;
    }
    // (#714) Carve's and Fill rock's ball, in place of the rings
    if let Some(at) = g.at.filter(|_| floor && (open || g.stroke.is_some()) && g.mode == Mode::Sculpt && g.brush.rock()) {
        super::editor_volume::mark(&mut gizmos, at, radius_of(g), RING);
        return;
    }
    // the rings: the brush's and its falloff's inner one, on the ground (the sculpting brushes', paint's
    // and Shade's the plan circle; Cut's and Fill's where their measure reaches them, #716, `rim`: on a
    // steep face where the sphere meets it); Cut's and Fill's inner one where the brush's weight is half,
    // inside which they take whole cells (#692, `cut_brush`)
    // (#716: Fill's by its stroke's first frame while one is under way; Cut's and Fill's from the heights'
    // top where the pointer is on the rock, `measured_from`; a Fill's under way begun over a hole from the
    // ground as it began too, the seventh round's `began`)
    if let Some(at) = g.at.filter(|_| floor && (open || g.stroke.is_some())) {
        let shape = g.shape.as_ref();
        let kind = match (&g.mode, g.brush) {
            (Mode::Sculpt, Brush::Cut) => Some(Footprint::Cut),
            (Mode::Sculpt, Brush::Fill) => Some(Footprint::Fill {
                from_hole: g.stroke.as_ref().and_then(|s| s.fill_from_hole).unwrap_or_else(|| shape.is_some_and(|s| s.over_hole(at.x, at.z))),
            }),
            _ => None,
        };
        let at = match shape.filter(|_| kind.is_some()) {
            Some(s) => measured_from(s, at),
            None => at,
        };
        let began = g.stroke.as_ref().and_then(|s| s.began.as_ref()).filter(|_| matches!(kind, Some(Footprint::Fill { .. })));
        ring(&mut gizmos, at, g.radius, shape, kind, began, RING);
        let share = if g.mode == Mode::Sculpt && g.brush.holes() { FALLOFFS[g.falloff] * 0.5 } else { FALLOFFS[g.falloff] };
        let inner = g.radius * (1.0 - share);
        if inner > 0.05 && inner < g.radius - 0.05 {
            ring(&mut gizmos, at, inner, g.shape.as_ref(), kind, began, INNER_RING);
        }
    }
}

/// Where the ray from `origin` along unit `dir` meets the ground within PICK_RANGE: the arena's
/// terrain (the editor's ground, and the floor's plane round it), else the floor's plane at GROUND;
/// or a hole of `shape` before them (#692, `hole_hit`: the arena's rays go through one), so the brush
/// is where the pointer is over a hole too, and Fill puts it back there. Looked for only while the
/// arena has a hole (its count, `Arena::holes`, not the grid's cells each pointer frame): the arena's
/// ray goes through none until it has.
fn ground_hit(origin: Vec3, dir: Vec3, shape: Option<&Shape>) -> Option<Vec3> {
    let (t, holes) = match world::arena() {
        Some(a) => (a.ray_terrain(origin, dir, PICK_RANGE), a.holes() > 0),
        None if dir.y < -1e-4 => (Some((GROUND - origin.y) / dir.y).filter(|t| *t > 0.0 && *t <= PICK_RANGE), false),
        None => (None, false),
    };
    let t = shape.filter(|_| holes).and_then(|s| hole_hit(s, origin, dir, t.unwrap_or(PICK_RANGE))).or(t)?;
    Some(origin + dir * t)
}

/// How far along the ray from `origin` along unit `dir` it meets a hole of `shape` within `max` m
/// (#692): the triangles its cell had (`GroundGrid::cell_tris`: a hole keeps its heights), from
/// either side (play_damage.rs `ray_triangles`). The cells under the ray are walked in its order seen
/// from above from where it comes over the grid, a step along x or z to the next cell's side at a
/// time, so the first met is the nearest. None with no holes on its way.
fn hole_hit(shape: &Shape, origin: Vec3, dir: Vec3, max: f32) -> Option<f32> {
    let grid = shape.grid;
    let (n, s) = (grid.cells as i64, grid.spacing);
    // (the stretch of the ray over the grid's square, seen from above)
    let (lo, hi) = grid.bounds();
    let (mut t0, mut t1) = (0.0f32, max);
    for (o, d, l, h) in [(origin.x, dir.x, lo.x, hi.x), (origin.z, dir.z, lo.y, hi.y)] {
        if d.abs() < 1e-9 {
            if o < l || o > h {
                return None;
            }
        } else {
            let (a, b) = ((l - o) / d, (h - o) / d);
            (t0, t1) = (t0.max(a.min(b)), t1.min(a.max(b)));
        }
    }
    if t0 > t1 {
        return None;
    }
    let start = origin + dir * t0;
    let cell = |v: f32, o: f32| (((v - o) / s).floor() as i64).clamp(0, n - 1);
    let (mut i, mut j) = (cell(start.x, grid.origin.x), cell(start.z, grid.origin.y));
    // (along each axis: which way it steps, where along the ray it comes to the next cell's side, and
    // how far along it a cell is)
    let way = |d: f32| if d.abs() < 1e-9 { 0 } else if d > 0.0 { 1 } else { -1 };
    let (si, sj) = (way(dir.x), way(dir.z));
    let side = |k: i64, sk: i64, o: f32, d: f32, g: f32| if sk == 0 { f32::INFINITY } else { (g + (k + (sk > 0) as i64) as f32 * s - o) / d };
    let (mut tx, mut tz) = (side(i, si, origin.x, dir.x, grid.origin.x), side(j, sj, origin.z, dir.z, grid.origin.y));
    let across = |sk: i64, d: f32| if sk == 0 { f32::INFINITY } else { s / d.abs() };
    let (dx, dz) = (across(si, dir.x), across(sj, dir.z));
    loop {
        if shape.hole(i as usize, j as usize) {
            if let Some(t) = super::damage::ray_triangles(&grid.cell_tris(&shape.heights, i as usize, j as usize), origin, dir, max) {
                return Some(t);
            }
        }
        if tx.min(tz) > t1 {
            return None;
        }
        if tx < tz {
            (i, tx) = (i + si, tx + dx);
        } else {
            (j, tz) = (j + sj, tz + dz);
        }
        if i < 0 || j < 0 || i >= n || j >= n {
            return None;
        }
    }
}

/// The edit of the list's row `r` (`rows`' order): a brush, a liquid (once its list is in), Erase,
/// Shade (#705), or a texture (once its list is in).
fn row_op(r: usize, lists: Lists) -> Option<Op> {
    let erase = FIRST_LIQUID_ROW + lists.pourer.count();
    match r {
        r if r < FIRST_LIQUID_ROW => Some(Op::Brush(BRUSHES[r].0)),
        r if r < erase => lists.pourer.key(r - FIRST_LIQUID_ROW).map(Op::Pour),
        r if r == erase => Some(Op::Erase),
        r if r == erase + 1 => Some(Op::Shade),
        r => lists.painter.key(r - erase - 2).map(Op::Texture),
    }
}

/// The falloff's button's words: long enough to take a row of its own (play_editor_screen.rs `wide`),
/// so the buttons after it pair as their steps do.
fn falloff_words(f: f32) -> String {
    if f <= 0.0 { "Falloff: none, a hard rim".into() } else { format!("Falloff: the outer {:.0}% of the radius", f * 100.0) }
}

/// The option buttons (play_editor_screen.rs `ToolButton`) and the edit each does, two to a row but the
/// falloff's: undo and redo (lit while there's a step to take, the selection's history's), the radius
/// and the strength (sculpting's or painting's) a step down and up, the falloff (the next), sculpting's
/// Set height's height a step down and up (lit with Set height the brush), the next ground's size and
/// spacing (the next of each), a new ground and none. Pouring (#186), the picked pool's instead (lit
/// with one picked): its surface, depth, width and length a step down and up, round or square (lit
/// round), its basin dug, it taken away.
fn options(g: &Ground, sel: &Selection) -> Vec<(ToolButton, Op)> {
    let b = |text: String, on: bool, op: Op| (ToolButton { text, on }, op);
    let set = g.brush == Brush::Set;
    let history = [b("Undo (Ctrl+Z)".into(), sel.can_undo(), Op::Undo(1)), b("Redo (Ctrl+Y)".into(), sel.can_redo(), Op::Redo(1))];
    if matches!(g.mode, Mode::Pool(_)) {
        let picked = g.pool.is_some();
        let round = g.pool.and_then(|i| g.pools.get(i)).map_or(g.round, |p| p.round);
        let mut out = history.to_vec();
        out.extend([b("Surface -".into(), picked, Op::Surface(Amount::Less)), b("Surface +".into(), picked, Op::Surface(Amount::More)),
                    b("Depth -".into(), picked, Op::Depth(Amount::Less)), b("Depth +".into(), picked, Op::Depth(Amount::More)),
                    b("Width -".into(), picked, Op::Width(Amount::Less)), b("Width +".into(), picked, Op::Width(Amount::More)),
                    b("Length -".into(), picked, Op::Length(Amount::Less)), b("Length +".into(), picked, Op::Length(Amount::More)),
                    b("Round".into(), round, Op::Round(None)), b("Dig its basin".into(), picked, Op::Dig),
                    b("Remove pool".into(), picked, Op::Drain)]);
        return out;
    }
    let mut out = history.to_vec();
    out.extend([b("Radius -".into(), false, Op::Radius(Amount::Less)), b("Radius +".into(), false, Op::Radius(Amount::More)),
                b("Strength -".into(), false, Op::Strength(Amount::Less)), b("Strength +".into(), false, Op::Strength(Amount::More)),
                b(falloff_words(FALLOFFS[g.falloff]), false, Op::Falloff(None))]);
    if g.mode == Mode::Sculpt {
        out.extend([b("Set height -".into(), set, Op::Height(Amount::Less)), b("Set height +".into(), set, Op::Height(Amount::More))]);
    }
    out.extend([b(format!("Size {} m", SIZES[g.size]), false, Op::Size(None)), b(format!("Spacing {} m", SPACINGS[g.spacing]), false, Op::Spacing(None)),
                b("New ground".into(), false, Op::New(None, None)), b("Remove ground".into(), false, Op::Remove)]);
    out
}

/// The list's rows: the brushes (under "Sculpt"; Carve and Fill rock under "Caves", #714), once their
/// list is in every level's liquids (under "Liquids": play_editor_pools.rs `Pourer::rows`, #186), Erase
/// and Shade (under "Paint", #705) and, once their list is in, every level's ground textures under their
/// levels (play_editor_paint.rs `Painter::rows`, #195).
fn rows(lists: Lists) -> Vec<ListRow> {
    let brushes = BRUSHES.iter().map(|b| ListRow { label: b.1.into(), category: if b.0.rock() { "Caves" } else { "Sculpt" }.into(), detail: b.2.into(),
                                                   keys: b.3.into(), ..default() });
    let erase = ListRow { label: "Erase".into(), category: "Paint".into(), detail: "back to the floor".into(), keys: "erase paint".into(), ..default() };
    let shade = ListRow { label: "Shade".into(), category: "Paint".into(), detail: "darker, the baked light".into(), keys: "shade dark shadow light".into(),
                          ..default() };
    brushes.chain(lists.pourer.rows()).chain([erase, shade]).chain(lists.painter.rows()).collect()
}

/// The tool's panel: its list (`rows`), its pick (the brush, the liquid, Erase or the texture), its
/// buttons and its note (the brush's settings, sculpting's or painting's, or the pour's; the ground's
/// size and spacing, or the next one's; how many textures it has; the picked pool; and what's loading).
fn publish(g: &Ground, sel: &Selection, seam: &mut ToolLists, floor: bool, lists: Lists) {
    let (painter, pourer) = (lists.painter, lists.pourer);
    let list = seam.of(Panel::Ground);
    let erase = FIRST_LIQUID_ROW + pourer.count();
    let n = erase + 2 + painter.count();
    list.rows_of("ground", n, || rows(lists));
    // (a hook's row waits for the textures' and the liquids' lists while they come in)
    list.partial = !painter.scanned() || !pourer.scanned();
    list.pick = match &g.mode {
        Mode::Sculpt => BRUSHES.iter().position(|b| b.0 == g.brush),
        Mode::Pool(key) => pourer.entry_of(key).map(|e| FIRST_LIQUID_ROW + e),
        Mode::Erase => Some(erase),
        Mode::Paint(key) if is_shade(key) => Some(erase + 1),
        Mode::Paint(key) => painter.entry_of(key).map(|e| erase + 2 + e),
    };
    let next = format!("{} m at {} m", SIZES[g.size], SPACINGS[g.spacing]);
    let how = format!("radius {:.1} m, falloff {:.0}%", radius_of(g), FALLOFFS[g.falloff] * 100.0);
    let mut note = match &g.mode {
        // (Cut and Fill have no strength, #692)
        Mode::Sculpt if g.brush.holes() => format!("{}: {how}", BRUSHES.iter().find(|b| b.0 == g.brush).map_or("", |b| b.1)),
        Mode::Sculpt => {
            let mut n = format!("{}: {how}, {:.2} m/s", BRUSHES.iter().find(|b| b.0 == g.brush).map_or("", |b| b.1), g.strength);
            if g.brush == Brush::Set {
                n += &format!(", to {:+.1} m", g.height);
            }
            n
        }
        Mode::Erase => format!("Erase: {how}, {:.2} a second", g.paint),
        Mode::Paint(key) if is_shade(key) => format!("Shade: {how}, {:.2} a second", g.paint),
        Mode::Paint(key) => format!("Paint {} h_{:08x}: {how}, {:.2} a second", key.zone, painter.texture_of(key).unwrap_or(key.material), g.paint),
        // (each line short enough not to wrap, so the three lines hold the status too)
        Mode::Pool(key) => match g.pool.and_then(|i| g.pools.get(i).map(|p| (i, p))) {
            Some((i, p)) => format!("Pool {} of {}: {}", i + 1, g.pools.len(), pourer.kind_word(&p.key)),
            None => format!("{}: drag pours, click picks", pourer.kind_word(key)),
        },
    };
    note += "\n";
    note += &match (&g.shape, floor) {
        (_, false) => "The ground tool works on the flat test map only".into(),
        (_, true) if matches!(g.mode, Mode::Pool(_)) => match g.pool.and_then(|i| g.pools.get(i)) {
            Some(p) => p.shape_words(),
            None => format!("{} pool{}; the next {}dug {:.2} m deep", g.pools.len(), if g.pools.len() == 1 { "" } else { "s" },
                            if g.round { "round, " } else { "" }, g.depth),
        },
        (None, true) => format!("No ground yet: a stroke makes one {next}"),
        (Some(s), true) => {
            let now = format!("{} m at {} m", s.grid.spacing * s.grid.cells as f32, s.grid.spacing);
            // (#705: the shade's layer is no texture)
            let painted = match s.paint.iter().filter(|l| !is_shade(&l.key)).count() {
                0 => String::new(),
                1 => ", 1 texture".into(),
                k => format!(", {k} textures"),
            };
            let painted = if s.paint.iter().any(|l| is_shade(&l.key)) { format!("{painted}, shade") } else { painted };
            // (#692: the arena's count, which `Arena::cut_ground` keeps as the holes change, not one of the grid's cells each
            // frame; the ground's own on the flat floor, the only map the tool works on, from the frame its holes reach it)
            let painted = match world::arena().map_or(0, |a| a.holes()) {
                0 => painted,
                k => format!("{painted}, {k} cut out"),
            };
            // (#714: the arena's count of the cells the volume ground has taken, as the holes')
            let painted = match world::arena().map_or(0, |a| a.taken()) {
                0 => painted,
                k => format!("{painted}, {k} of rock"),
            };
            if now == next { format!("Ground {now} ({} cells a side{painted})", s.grid.cells) } else { format!("Ground {now}{painted}; New ground: {next}") }
        }
    };
    let pick = match &g.mode {
        Mode::Pool(k) => Some(k),
        _ => None,
    };
    if let Some(w) = painter.status(&g.mode).or_else(|| pourer.status(pick, painter)) {
        note += &format!("\n{w}");
    }
    list.show(options(g, sel).into_iter().map(|o| o.0).collect(), note);
}

/// Does an edit (see `Op`) and says what it did; a ground made, made anew or taken away is a step, and
/// so is a pool poured, changed or taken away (#186).
fn apply(op: Op, g: &mut Ground, sel: &mut Selection, floor: bool, lists: Lists, say: &mut Say) {
    let painter = lists.painter;
    let only = "The ground tool works on the flat test map only";
    let step = |at: f32, by: f32, a: Amount, (lo, hi): (f32, f32)| match a {
        Amount::Less => (at / by).clamp(lo, hi),
        Amount::More => (at * by).clamp(lo, hi),
        Amount::To(v) => v.clamp(lo, hi),
    };
    match op {
        Op::New(size, spacing) => {
            if !floor {
                return say.say(only.into());
            }
            if let Some(v) = size {
                match SIZES.iter().position(|s| (s - v).abs() < 1e-3) {
                    Some(i) => g.size = i,
                    None => return say.say(format!("No ground of {v} m: the sizes are {SIZES:?}")),
                }
            }
            if let Some(v) = spacing {
                match SPACINGS.iter().position(|s| (s - v).abs() < 1e-3) {
                    Some(i) => g.spacing = i,
                    None => return say.say(format!("No spacing of {v} m: the spacings are {SPACINGS:?}")),
                }
            }
            let cells = (SIZES[g.size] / SPACINGS[g.spacing]).round() as u32;
            if cells > MAX_CELLS {
                return say.say(format!("{} m at {} m is {cells} cells a side: {MAX_CELLS} at most", SIZES[g.size], SPACINGS[g.spacing]));
            }
            make(g, sel, say);
        }
        Op::Remove => match g.shape.take() {
            Some(s) => {
                g.remade = true;
                sel.record_ground(Change::Remade { before: Some(s), after: None });
                say.say(format!("Ground taken away ({})", sel.depth()));
            }
            None => say.say("No ground to take away".into()),
        },
        Op::Brush(b) => {
            (g.brush, g.mode) = (b, Mode::Sculpt);
            let name = BRUSHES.iter().find(|x| x.0 == b).map_or("", |x| x.1);
            // (#714: a radius kept over the rock's cap, said)
            match radius_of(g) < g.radius {
                true => say.say(format!("Brush: {name} (radius {:.1} m: Carve's and Fill rock's most)", radius_of(g))),
                false => say.say(format!("Brush: {name}")),
            }
        }
        Op::Erase => {
            g.mode = Mode::Erase;
            // (#705: the shade too, Erase being back to the floor)
            say.say("Erase: the paint and the shade taken off, back to the floor".into());
        }
        Op::Shade => {
            g.mode = Mode::Paint(shade_key());
            // (short enough for the status line, which cuts a longer one off; Erase's own words say it
            // takes the shade off)
            say.say("Shade: the ground darkened, as by a level's baked light".into());
        }
        Op::Paint(words) => match painter.find(&words) {
            Some(key) => apply(Op::Texture(key), g, sel, floor, lists, say),
            None => say.say(format!("No ground texture {words}")),
        },
        Op::Liquid(words) => match lists.pourer.find(&words) {
            Some(key) => apply(Op::Pour(key), g, sel, floor, lists, say),
            None => say.say(format!("No liquid {words}")),
        },
        Op::Pour(key) => {
            say.say(format!("Pour {}: drag on the ground to mark a pool out", lists.pourer.kind_word(&key)));
            g.mode = Mode::Pool(key);
        }
        Op::Fill(from, to) => pour(g, sel, from, to, floor, lists.pourer, say),
        Op::PickPool(at) => {
            g.pool = super::editor_pools::pool_at(&g.pools, at);
            match g.pool {
                Some(i) => say.say(format!("Pool {} of {}: {}", i + 1, g.pools.len(), g.pools[i].describe(lists.pourer))),
                None => say.say(format!("No pool at {:.1}, {:.1}", at.x, at.y)),
            }
        }
        // (the surface up or down over the bed it has, so its depth goes with it: a pit's pool filled
        // higher or drained lower; Depth moves the bed under the surface)
        Op::Surface(a) => change_pool(g, sel, "pool's surface", lists.pourer, say, |p| {
            let (bed, (lo, hi)) = (p.bed(), super::editor_pools::POOL_DEPTHS);
            let surface = match a {
                Amount::Less => p.surface - super::editor_pools::SURFACE_STEP,
                Amount::More => p.surface + super::editor_pools::SURFACE_STEP,
                Amount::To(v) => GROUND + v,
            }.clamp(GROUND + DEPTH_RANGE.0, GROUND + DEPTH_RANGE.1).clamp(bed + lo, bed + hi);
            (p.surface, p.depth) = (surface, surface - bed);
        }),
        Op::Depth(a) => {
            let (lo, hi) = super::editor_pools::POOL_DEPTHS;
            let deeper = |d: f32| match a {
                Amount::Less => d - super::editor_pools::DEPTH_STEP,
                Amount::More => d + super::editor_pools::DEPTH_STEP,
                Amount::To(v) => v,
            }.clamp(lo, hi);
            if g.pool.is_some() {
                change_pool(g, sel, "pool's depth", lists.pourer, say, |p| p.depth = deeper(p.depth));
                g.depth = g.pool.and_then(|i| g.pools.get(i)).map_or(g.depth, |p| p.depth);
            } else {
                g.depth = deeper(g.depth);
                say.say(format!("The next pool dug {:.2} m deep", g.depth));
            }
        }
        Op::Width(a) | Op::Length(a) => {
            let k = if matches!(op, Op::Width(_)) { 0 } else { 1 };
            change_pool(g, sel, "pool's size", lists.pourer, say, |p| {
                let (mid, side) = ((p.lo[k] + p.hi[k]) * 0.5, p.hi[k] - p.lo[k]);
                let side = match a {
                    Amount::Less => side - super::editor_pools::SIDE_STEP,
                    Amount::More => side + super::editor_pools::SIDE_STEP,
                    Amount::To(v) => v,
                }.clamp(super::editor_pools::MIN_SIDE, super::editor_pools::MAX_SIDE);
                (p.lo[k], p.hi[k]) = (mid - side * 0.5, mid + side * 0.5);
            });
        }
        Op::Round(v) => match g.pool {
            Some(_) => {
                change_pool(g, sel, "pool's shape", lists.pourer, say, |p| p.round = v.unwrap_or(!p.round));
                g.round = g.pool.and_then(|i| g.pools.get(i)).map_or(g.round, |p| p.round);
            }
            None => {
                g.round = v.unwrap_or(!g.round);
                say.say(format!("The next pool {}", if g.round { "round" } else { "square" }));
            }
        },
        Op::Dig => {
            let Some(pool) = g.pool.and_then(|i| g.pools.get(i)).cloned() else { return say.say("No pool picked: click one".into()) };
            match dig_step(g, &pool) {
                Some(dug) => {
                    let pools = g.pools.clone();
                    sel.record_ground(Change::Pools { what: "pool's basin", before: pools.clone(), after: pools, dug: Some(Box::new(dug)) });
                    say.say(format!("Its basin dug to its bed, {:+.2} m ({})", pool.bed() - GROUND, sel.depth()));
                }
                None if g.shape.is_none() => say.say("No ground to dig".into()),
                None => say.say("Nothing to dig: the ground in it is at its bed or under it".into()),
            }
        }
        Op::Drain => {
            let Some(i) = g.pool.filter(|&i| i < g.pools.len()) else { return say.say("No pool picked: click one".into()) };
            let before = g.pools.clone();
            let gone = g.pools.remove(i);
            g.pool = None;
            sel.record_ground(Change::Pools { what: "pool's removal", before, after: g.pools.clone(), dug: None });
            say.say(format!("Pool {} taken away: {} ({})", i + 1, gone.describe(lists.pourer), sel.depth()));
        }
        Op::Texture(key) => {
            say.say(format!("Paint: {} h_{:08x} ({})", key.zone, painter.texture_of(&key).unwrap_or(key.material), painter.describe(&key)));
            g.mode = Mode::Paint(key);
        }
        // (#714: from the radius shown, within the pick's range: Carve and Fill rock to 12 m)
        Op::Radius(a) => {
            let range = radius_range(g);
            g.radius = step(radius_of(g), RADIUS_STEP, a, range);
            let most = if range.1 < RADIUS_RANGE.1 && g.radius >= range.1 { " (Carve's and Fill rock's most)" } else { "" };
            say.say(format!("Brush radius {:.1} m{most}", g.radius));
        }
        Op::Strength(a) => match g.mode {
            Mode::Sculpt => {
                g.strength = step(g.strength, STRENGTH_STEP, a, STRENGTH_RANGE);
                say.say(format!("Brush strength {:.2} m/s", g.strength));
            }
            _ => {
                g.paint = step(g.paint, PAINT_STEP, a, PAINT_RANGE);
                say.say(format!("Paint strength {:.2} a second", g.paint));
            }
        },
        Op::Falloff(v) => {
            g.falloff = match v {
                None => (g.falloff + 1) % FALLOFFS.len(),
                Some(v) => (0..FALLOFFS.len()).min_by(|&a, &b| (FALLOFFS[a] - v).abs().total_cmp(&(FALLOFFS[b] - v).abs())).unwrap_or(g.falloff),
            };
            say.say(format!("Brush falloff {:.0}%", FALLOFFS[g.falloff] * 100.0));
        }
        Op::Height(a) => {
            g.height = match a {
                Amount::Less => g.height - HEIGHT_STEP,
                Amount::More => g.height + HEIGHT_STEP,
                Amount::To(v) => v,
            }.clamp(DEPTH_RANGE.0, DEPTH_RANGE.1);
            say.say(format!("Set height: {:+.1} m over the floor", g.height));
        }
        Op::Size(v) => {
            g.size = match v {
                None => (g.size + 1) % SIZES.len(),
                Some(v) => match SIZES.iter().position(|s| (s - v).abs() < 1e-3) {
                    Some(i) => i,
                    None => return say.say(format!("No ground of {v} m: the sizes are {SIZES:?}")),
                },
            };
            // (the spacing made coarser where it would make too many cells)
            while SIZES[g.size] / SPACINGS[g.spacing] > MAX_CELLS as f32 + 0.5 && g.spacing + 1 < SPACINGS.len() {
                g.spacing += 1;
            }
            say.say(format!("Next ground {} m at {} m: New ground makes it", SIZES[g.size], SPACINGS[g.spacing]));
        }
        Op::Spacing(v) => {
            let fits = |i: usize| SIZES[g.size] / SPACINGS[i] <= MAX_CELLS as f32 + 0.5;
            g.spacing = match v {
                None => (1..=SPACINGS.len()).map(|k| (g.spacing + k) % SPACINGS.len()).find(|&i| fits(i)).unwrap_or(g.spacing),
                Some(v) => match SPACINGS.iter().position(|s| (s - v).abs() < 1e-3).filter(|&i| fits(i)) {
                    Some(i) => i,
                    None => return say.say(format!("No spacing of {v} m for a {} m ground (at most {MAX_CELLS} cells a side)", SIZES[g.size])),
                },
            };
            say.say(format!("Next ground {} m at {} m: New ground makes it", SIZES[g.size], SPACINGS[g.spacing]));
        }
        Op::Stroke { from, to, secs } => start_stroke(g, sel, Driver::Path { from, to, secs, t: 0.0 }, floor, say),
        // (#714: the brush, its radius and strength as the hook says, held to the buttons' ranges, then its stroke)
        Op::Rock { fill, from, to, radius, strength, secs } => {
            (g.brush, g.mode) = (if fill { Brush::Rock } else { Brush::Carve }, Mode::Sculpt);
            g.radius = radius.clamp(RADIUS_RANGE.0, ROCK_RADIUS);
            g.strength = strength.clamp(STRENGTH_RANGE.0, STRENGTH_RANGE.1);
            start_stroke(g, sel, Driver::Line { from, to, secs, t: 0.0 }, floor, say);
        }
        Op::Undo(n) => sel.ask_undo(false, n),
        Op::Redo(n) => sel.ask_undo(true, n),
    }
}

/// Pours a pool of the picked liquid over the box from `from` to `to` (x, z; #186, see
/// play_editor_pools.rs's notes): its surface at the lowest of the ground round its rim and its bed at
/// the lowest in it (`rim_and_bed`), or where that's flat its basin dug `Ground::depth` deep (`dig`); a
/// step, with the dig, and it's picked. With no ground one is made first (a step of its own), if the
/// pool will be on it; a pool stays a spacing in from the ground's edge.
fn pour(g: &mut Ground, sel: &mut Selection, from: Vec2, to: Vec2, floor: bool, pourer: &Pourer, say: &mut Say) {
    use super::editor_pools::{rim_and_bed, MAX_POOLS, MIN_SIDE, PIT};
    if !floor {
        return say.say("The ground tool works on the flat test map only".into());
    }
    let Mode::Pool(key) = g.mode.clone() else { return say.say("Pick a liquid to pour first".into()) };
    if pourer.kind_of(&key).is_none() {
        return say.say(format!("No liquid {} h_{:08x} in the list", key.zone, key.name));
    }
    if g.pools.len() >= MAX_POOLS {
        return say.say(format!("{MAX_POOLS} pools at most: take one away to pour another"));
    }
    let (lo, hi) = (from.min(to), from.max(to));
    if (hi - lo).min_element() < MIN_SIDE {
        return say.say(format!("A pool is {MIN_SIDE} m a side at least"));
    }
    // (on the ground a spacing in from its edge, which stays at the floor's height; with none yet, on
    // the one to be made, centred on the map's middle)
    let inside = |(glo, ghi): (Vec2, Vec2), spacing: f32| lo.cmpge(glo + Vec2::splat(spacing)).all() && hi.cmple(ghi - Vec2::splat(spacing)).all();
    if g.shape.is_none() {
        let half = Vec2::splat(SIZES[g.size] * 0.5);
        if !inside((-half, half), SPACINGS[g.spacing]) {
            return say.say(format!("Off the ground to be made ({} m round the map's middle): Size makes it bigger", SIZES[g.size]));
        }
        make(g, sel, say);
    }
    let Some(shape) = g.shape.as_ref() else { return };
    if !inside(shape.grid.bounds(), shape.grid.spacing) {
        return say.say("Off the ground: a pool is on it, a spacing in from its edge".into());
    }
    let mut pool = Pool { key, lo, hi, round: g.round, surface: GROUND, depth: g.depth };
    // (#692: a pool needs a bottom, so none is poured over a hole)
    if let Some(why) = super::editor_pools::bottomless(shape, &pool) {
        return say.say(why);
    }
    let (rim, bed) = rim_and_bed(Some(shape), &pool);
    let filled = rim - bed >= PIT;
    pool.surface = rim;
    if filled {
        pool.depth = rim - bed;
    }
    let before = g.pools.clone();
    let dug = if filled { None } else { dig_step(g, &pool) };
    g.pools.push(pool);
    g.pool = Some(g.pools.len() - 1);
    sel.record_ground(Change::Pools { what: "new pool", before, after: g.pools.clone(), dug: dug.map(Box::new) });
    let how = if filled { "filling the pit there" } else { "its basin dug" };
    say.say(format!("Pool {} poured: {}, {how} ({})", g.pools.len(), g.pools[g.pools.len() - 1].describe(pourer), sel.depth()));
}

/// Digs `pool`'s basin into the ground (play_editor_pools.rs `dig`): the vertices it moved marked
/// changed (the arena, the drawing and what stands there follow), and their heights before and after
/// (`Change::Heights`), if it moved any.
fn dig_step(g: &mut Ground, pool: &Pool) -> Option<Change> {
    let shape = g.shape.as_mut()?;
    let was = shape.heights.clone();
    let span = super::editor_pools::dig(shape, pool)?;
    let side = shape.grid.side();
    let change = Change::Heights { grid: shape.grid, span, before: cut(&was, side, span), after: cut(&shape.heights, side, span) };
    g.touch(span);
    Some(change)
}

/// Changes the picked pool by `edit` (#186): a step (`what`, in words) if it changed, and what it is
/// now said; with none picked, that said. A change that would put it over a hole is undone and the
/// hole said (#692: a pool needs a bottom, `editor_pools::bottomless`).
fn change_pool(g: &mut Ground, sel: &mut Selection, what: &'static str, pourer: &Pourer, say: &mut Say, edit: impl FnOnce(&mut Pool)) {
    let Some(i) = g.pool.filter(|&i| i < g.pools.len()) else { return say.say("No pool picked: click one".into()) };
    let before = g.pools.clone();
    edit(&mut g.pools[i]);
    if let Some(why) = g.shape.as_ref().and_then(|s| super::editor_pools::bottomless(s, &g.pools[i])) {
        g.pools[i] = before[i].clone();
        return say.say(why);
    }
    if g.pools[i] != before[i] {
        sel.record_ground(Change::Pools { what, before, after: g.pools.clone(), dug: None });
    }
    say.say(format!("Pool {}: {} ({})", i + 1, g.pools[i].describe(pourer), sel.depth()));
}

/// A new ground in place of the one there (none: the first), flat at the floor's height, the next
/// ground's size and spacing, centred on the map's middle: a step.
fn make(g: &mut Ground, sel: &mut Selection, say: &mut Say) {
    let shape = Shape::flat(SIZES[g.size], SPACINGS[g.spacing]);
    let cells = shape.grid.cells;
    let before = std::mem::replace(&mut g.shape, Some(shape.clone()));
    g.remade = true;
    sel.record_ground(Change::Remade { before, after: Some(shape) });
    say.say(format!("New ground {} m at {} m, {cells} cells a side ({})", SIZES[g.size], SPACINGS[g.spacing], sel.depth()));
}

/// A stroke begins (a click in the world, a hook), on the flat test map only: with no ground yet, one
/// is made first (a step of its own), if the brush is on it. A paint stroke of a texture the ground
/// hasn't got yet adds its layer, with no paint, after the other textures (#195; before the shade's,
/// #705): refused past MAX_LAYERS textures. A shade stroke adds the shade's layer last, if it's not
/// there. Pouring has none (#186: a hook's pool is `pour`).
fn start_stroke(g: &mut Ground, sel: &mut Selection, by: Driver, floor: bool, say: &mut Say) {
    if !floor {
        return say.say("The ground tool works on the flat test map only".into());
    }
    if matches!(g.mode, Mode::Pool(_)) {
        return say.say("Pouring: a drag on the ground marks a pool out, a brush or a texture sculpts or paints".into());
    }
    if g.shape.is_none() {
        let (size, at) = (SIZES[g.size], g.at.map(|a| a.xz()));
        let place = match by {
            Driver::Path { from: Some(f), .. } => Some(f),
            Driver::Line { from, .. } => Some(from.xz()),
            _ => at,
        };
        if place.is_some_and(|p| p.x.abs() >= size * 0.5 || p.y.abs() >= size * 0.5) {
            return say.say(format!("Off the ground to be made ({size} m round the map's middle): Size makes it bigger"));
        }
        make(g, sel, say);
    }
    let Some(shape) = g.shape.as_mut() else { return };
    let was = match &g.mode {
        // (#714: Carve or Fill rock, which this stroke stays)
        Mode::Sculpt if g.brush.rock() => Was::Rock { chunks: shape.volume.snapshot(), fill: g.brush == Brush::Rock },
        // (#692: Cut or Fill, which this stroke stays)
        Mode::Sculpt if g.brush.holes() => Was::Holes { holes: shape.holes.clone(), heights: shape.heights.clone(), fill: g.brush == Brush::Fill },
        Mode::Sculpt => Was::Heights(shape.heights.clone()),
        Mode::Erase => Was::Layers(shape.paint.clone()),
        Mode::Paint(key) => {
            let was = shape.paint.clone();
            if !shape.paint.iter().any(|l| l.key == *key) {
                let layer = Layer { key: key.clone(), weights: vec![0.0; shape.heights.len()] };
                // (#705: the shade's layer last; a texture's after the textures, before the shade's)
                let shade = shape.paint.iter().position(|l| is_shade(&l.key));
                if is_shade(key) {
                    shape.paint.push(layer);
                } else {
                    if shape.paint.len() - usize::from(shade.is_some()) >= MAX_LAYERS {
                        return say.say(format!("{MAX_LAYERS} textures on the ground at most: erase one's paint to paint another"));
                    }
                    shape.paint.insert(shade.unwrap_or(shape.paint.len()), layer);
                }
                g.relayered = true;
            }
            Was::Layers(was)
        }
        Mode::Pool(_) => return,
    };
    g.stroke = Some(Stroke { was, mode: g.mode.clone(), span: None, level: None, by, frames: 0, cells: None, kept: Default::default(),
                             fill_from_hole: None, began: None, shade_most: Vec::new() });
}

/// The stroke under way ends: the vertices it changed, before and after, a step (none if it changed
/// none). A paint stroke first takes off the layers it left with no paint (#195). A Cut or Fill stroke's
/// step is the cells it changed with the heights Fill gave (#692, `Change::Holes`); Cut says how many
/// cells under a pool it left alone.
fn end_stroke(g: &mut Ground, sel: &mut Selection, say: &mut Say) {
    let Some(s) = g.stroke.take() else { return };
    let Some(shape) = g.shape.as_mut() else { return };
    let side = shape.grid.side();
    match s.was {
        Was::Heights(was) => {
            let Some(span) = s.span else { return };
            let (before, after) = (cut(&was, side, span), cut(&shape.heights, side, span));
            if before == after {
                return;
            }
            let (lo, hi) = after.iter().fold((f32::MAX, f32::MIN), |(lo, hi), &h| (lo.min(h), hi.max(h)));
            sel.record_ground(Change::Heights { grid: shape.grid, span, before, after });
            say.say(format!("Sculpted: {} frames, the ground there now {:+.2} to {:+.2} m ({})", s.frames, lo - GROUND, hi - GROUND, sel.depth()));
        }
        Was::Layers(was) => {
            let (relayered, step) = paint_step(shape, &was, s.span);
            g.relayered |= relayered;
            let Some(step) = step else { return };
            // (#705: the shade's layer is no texture)
            let k = shape.paint.iter().filter(|l| !is_shade(&l.key)).count();
            sel.record_ground(step);
            let what = match &s.mode {
                Mode::Erase => "Erased",
                Mode::Paint(key) if is_shade(key) => "Shaded",
                _ => "Painted",
            };
            let shade = if shape.paint.iter().any(|l| is_shade(&l.key)) { " and shade" } else { "" };
            say.say(format!("{what}: {} frames, {k} texture{}{shade} on the ground ({})", s.frames, if k == 1 { "" } else { "s" }, sel.depth()));
        }
        Was::Holes { holes: was, heights, fill } => {
            let kept = match s.kept.len() {
                0 => String::new(),
                1 => ", 1 cell under a pool kept (a pool needs a bottom)".into(),
                k => format!(", {k} cells under a pool kept (a pool needs a bottom)"),
            };
            let n = shape.grid.cells as usize;
            let Some((cells, before, after)) = s.cells.map(|c| (c, cut(&was, n, c), cut(&shape.holes, n, c))).filter(|c| c.1 != c.2) else {
                if !kept.is_empty() {
                    say.say(format!("Cut: nothing taken out{kept}"));
                }
                return;
            };
            let k = before.iter().zip(&after).filter(|(a, b)| a != b).count();
            let side = shape.grid.side();
            let lifted = s.span.map(|span| (span, cut(&heights, side, span), cut(&shape.heights, side, span))).filter(|h| h.1 != h.2)
                .map(|(span, before, after)| Box::new(Change::Heights { grid: shape.grid, span, before, after }));
            sel.record_ground(Change::Holes { grid: shape.grid, cells, before, after, fill, heights: lifted });
            let cells = if k == 1 { "1 cell".to_string() } else { format!("{k} cells") };
            let what = if fill { format!("Filled: {} frames, {cells} put back", s.frames) } else { format!("Cut: {} frames, {cells} taken out{kept}", s.frames) };
            say.say(format!("{what} ({})", sel.depth()));
        }
        // (#714: the rock's chunks it changed, before and after)
        Was::Rock { chunks: was, fill } => {
            let (before, after) = shape.volume.changes(&was);
            if after.0.is_empty() {
                return;
            }
            let (k, taken) = (after.0.len(), shape.taken_flags().iter().filter(|t| **t).count());
            sel.record_ground(Change::Rock { grid: shape.grid, before, after, fill });
            let what = if fill { "Filled with rock" } else { "Carved" };
            say.say(format!("{what}: {} frames, {k} chunks of the rock changed, {taken} cells of rock ({})", s.frames, sel.depth()));
        }
    }
}

/// A paint stroke's end (#195): the layers it left with no paint taken off (and whether any were), and
/// its step (`Change::Paint`: the layers as they were, `was`, and as they are, over the vertices it
/// painted, `span`), None if it changed nothing.
fn paint_step(shape: &mut Shape, was: &[Layer], span: Option<Span>) -> (bool, Option<Change>) {
    let n = shape.paint.len();
    shape.paint.retain(|l| l.weights.iter().any(|&w| w > 0.0));
    let relayered = shape.paint.len() != n;
    let Some(span) = span else { return (relayered, None) };
    let side = shape.grid.side();
    let layers = |ls: &[Layer]| ls.iter().map(|l| (l.key.clone(), cut(&l.weights, side, span))).collect::<Vec<_>>();
    let (before, after) = (layers(was), layers(&shape.paint));
    (relayered, (before != after).then_some(Change::Paint { grid: shape.grid, span, before, after }))
}

/// What a frame of the brush does: which brush, its radius (m), how far it moves the ground at its
/// full weight this frame (m: the strength times the frame's time), its falloff (`FALLOFFS`), and the
/// height Flatten and Set height move toward.
struct Rule {
    brush: Brush,
    radius: f32,
    strength: f32,
    falloff: f32,
    goal: f32,
}

/// The steepest grade (rise over run, 1: 45 degrees) at which Cut and Fill measure in plan alone, as
/// they did before #716 (`brush_distance`, `sphere_share`): the ground under the brush's middle, and
/// the line from there to a point. So on flat ground and on a hill no steeper than this nothing
/// changes, to the bit (an 8 m Raise at 2 m/s held a second makes a hill of 38 degrees at most). The
/// demo's choice of 45: the grade at which a plan circle already reaches 1.41 times its radius down the
/// slope. (The sculpting brushes, paint and Shade measure in plan everywhere: the product owner's
/// choice after #716's fifth round, the module's notes.)
const PLAN_GRADE: f32 = 1.0;
/// The angles (rad) over which Cut's and Fill's measure goes from plan to a sphere (#716): from 45
/// degrees (PLAN_GRADE's) to 65, the steepest a body walks up (arena.rs FLOOR_NORMAL, 0x30c440, the
/// game's): a steeper face is a wall, and the brush is a sphere there. Linear in the angle between;
/// over these 20 degrees the footprint's reach down a slope falls all the way from the plan circle's
/// 1.41 radii to one (checked in `the_brush_measures_a_wall_in_3d`), so it has no bulge.
const PLAN_ANGLE: f32 = std::f32::consts::FRAC_PI_4;
const SPHERE_ANGLE: f32 = 65.0 * std::f32::consts::PI / 180.0;

/// How much of a sphere a slope of `grade` (rise over run) makes the brush (#716): none to PLAN_GRADE,
/// all from SPHERE_ANGLE, by the angle between.
fn steepness(grade: f32) -> f32 {
    if grade <= PLAN_GRADE {
        return 0.0;
    }
    ((grade.atan() - PLAN_ANGLE) / (SPHERE_ANGLE - PLAN_ANGLE)).clamp(0.0, 1.0)
}

/// How far (m) the pointer's point can be off the heights' surface under it and still count as on it
/// (#716 with #714's caves, `measured_from`). The demo's: the arena's ray and `height_of` meet the same
/// triangles (`GroundGrid::cell_tris`'s), so on the heights they agree to float error, far under it; a
/// point on the rock's mesh (a cave's floor, wall or roof, a lump) is off by as much as the cave is deep
/// (0.24 m to 8 m in #716's runs in #714's tunnel).
const ROCK_GAP: f32 = 0.01;

/// Where Cut and Fill measure from with the brush at `at` (#716 with #714's caves, `reach_of`, `rim`,
/// `cut_brush`): `at` itself, or, where the pointer met the volume ground's rock rather than the heights
/// (more than ROCK_GAP off them), the heights' top over or under it (`height_of`). Their measure reads
/// the heights alone: from a point inside a deep cave all of them were out of reach, so Cut took nothing
/// and its ring shrank to a point inside the rock; from a shallow cave's floor it could reach the hill's
/// top beside it. From the top, the ring is on the surface and Cut takes what it outlines there; the
/// rock's own cells stay whole either way (#714, `Shape::taken`, `cut_brush`). The coordinator's call on
/// #716's merge of #714: the demo's rule, the game's ground has neither caves nor holes.
fn measured_from(shape: &Shape, at: Vec3) -> Vec3 {
    let top = height_of(Some(shape), at.x, at.z);
    if shape.volume.is_empty() || (at.y - top).abs() <= ROCK_GAP {
        return at;
    }
    Vec3::new(at.x, top, at.z)
}

/// Whether the brush's middle at `at` is on the ground, not over a hole (#716's review): `sphere_share`
/// leaves a side over a hole out only from there.
fn on_ground_at(shape: &Shape, at: Vec3) -> bool {
    !shape.over_hole(at.x, at.z)
}

/// Which brush measures in 3D (#716, `reach_of`): Cut or Fill. Their rings are drawn by it (`ring`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Footprint {
    Cut,
    /// Fill, and whether its stroke began aimed over a hole (#716's third review: decided once, on the
    /// stroke's first frame, `Stroke::fill_from_hole`).
    Fill { from_hole: bool },
}

/// What Cut or Fill measures by from its middle (#716, `brush_distance`): how much of a sphere it is
/// there (`share`) and whether the line's slope to a point counts (`line`).
#[derive(Clone, Copy, Debug)]
struct Reach {
    share: f32,
    line: bool,
}

impl Reach {
    /// The plan circle's measure, as before #716: a Fill begun aimed on the ground (`reach_of`), and a
    /// ring with no ground to measure on (`ring`).
    const PLAN: Reach = Reach { share: 0.0, line: false };
}

/// How Cut or Fill (`kind`) at `at` measures (#716 and its review; `sphere_share`, `brush_distance`).
/// A hole keeps the heights the ground had as it was cut, which sculpting round it leaves behind, so:
///  - **Cut**: the line's slope always. Held still or dragged, from its second frame its middle is over
///    the hole its first frame cut; without the line a Cut held at a wall's foot or top took the wall's
///    whole column from there, the ticket's bug. Its cost: aimed into an older hole whose rim was raised
///    or lowered since, it measures from the rim's height to the leftovers and takes little (aim at the
///    rim);
///  - **Fill**: its cells are holes, their heights leftovers, so never the line's slope. Begun aimed on
///    the ground the plan circle (a Fill from a steep raised rim measured the leftovers below it as a
///    sphere and stalled); begun over a hole as much of a sphere as the slope under its middle, so a
///    wall's own hole fills as the wall's sphere. Decided as the stroke begins, not each frame: a Fill
///    held over a wall's hole puts back the cells under its middle, its middle is on the ground from its
///    second frame, and it took the plan circle's column of the wall from there, its ring jumping.
fn reach_of(shape: &Shape, at: Vec3, kind: Footprint) -> Reach {
    match kind {
        Footprint::Cut => Reach { share: sphere_share(shape, at), line: true },
        Footprint::Fill { from_hole: false } => Reach::PLAN,
        Footprint::Fill { from_hole: true } => Reach { share: sphere_share(shape, at), line: false },
    }
}

/// How much of a sphere the brush is at `at` (#716, `brush_distance`): by how steep the ground is
/// under its middle (`steepness`), the heights a cell either side of it along x and z (`height_of`,
/// a hole's leftovers too), so on a steep face it's the face's slope, not one triangle's. Aimed on the
/// ground, a side over a hole is left out (#716's review: its leftovers are the ground as it was cut,
/// and sculpting round it since makes a cliff of nothing there): the slope from the middle to the other
/// side, or none along that axis. Aimed over a hole, all four sides: a hole's leftovers (the ground as it
/// was cut) and the ground where a side falls on it.
fn sphere_share(shape: &Shape, at: Vec3) -> f32 {
    let e = shape.grid.spacing;
    let on = on_ground_at(shape, at);
    let h = |x: f32, z: f32| (!on || !shape.over_hole(x, z)).then(|| height_of(Some(shape), x, z));
    let axis = |up: Option<f32>, down: Option<f32>| match (up, down) {
        (Some(u), Some(d)) => (u - d) / (2.0 * e),
        (Some(u), None) => (u - at.y) / e,
        (None, Some(d)) => (at.y - d) / e,
        (None, None) => 0.0,
    };
    let slope = Vec2::new(axis(h(at.x + e, at.z), h(at.x - e, at.z)), axis(h(at.x, at.z + e), h(at.x, at.z - e)));
    steepness(slope.length())
}

/// How far the brush reaches to a point `plan` m from its middle seen from above and `rise` m over or
/// under it (#716): `sqrt(plan^2 + w rise^2)`, a squashed sphere, where `w` is the more of `share` (how
/// steep the ground under its middle is, `sphere_share`) and, with `line`, how steep the line to the
/// point is (`steepness`). `line` is false for Fill (#716's review, `reach_of`): its cells are holes,
/// whose heights are what the ground was when it was cut, which sculpting round it leaves behind, so
/// the line to them says nothing of the ground's slope now (a Fill measured by it left cells out);
/// `share`, from the leftovers, still makes a wall's own hole a sphere's. So:
///  - on flat ground and on a hill no steeper than PLAN_GRADE the plan distance, to the bit, as before;
///  - aimed at a face steeper than SPHERE_ANGLE, the straight-line distance: a sphere, so the brush takes
///    and the ring outlines the area round the aim on the face, not a stripe the plan circle's height
///    down it, and the same reach every way along the face;
///  - aimed at the flat beside a wall (its foot or its top), the plan distance over the flat and the
///    straight-line one up or down the wall, so the plan circle's column of the wall isn't taken.
///
/// Never less than the plan distance: a brush takes nothing outside its plan circle.
fn brush_distance(plan: f32, rise: f32, share: f32, line: bool) -> f32 {
    let rise = rise.abs();
    let w = if !line {
        share
    } else {
        share.max(if plan > 0.0 { steepness(rise / plan) } else if rise > 0.0 { 1.0 } else { 0.0 })
    };
    if w <= 0.0 || rise == 0.0 {
        return plan;
    }
    (plan * plan + w * rise * rise).sqrt()
}

/// The brush's weight `d` m from its middle (see the module's notes; Cut's and Fill's `d` by
/// `brush_distance`): 1 out to the falloff's share of the radius from the rim, then a half cosine down
/// to 0 at the rim.
fn weight(d: f32, radius: f32, falloff: f32) -> f32 {
    let inner = radius * (1.0 - falloff);
    if d >= radius {
        0.0
    } else if d <= inner {
        1.0
    } else {
        0.5 * (1.0 + (std::f32::consts::PI * (d - inner) / (radius - inner)).cos())
    }
}

/// A frame of the brush `rule` at `at` (x, z) on `shape` (see the module's notes): every vertex within
/// its radius but the edge's moved by its rule at its weight, within DEPTH_RANGE of the floor; not one
/// off the ground (#692: a corner of holes alone, `Shape::on_ground`), and Smooth evens one by its
/// neighbours on the ground (the others' heights are a cut's leftovers). The box of vertices it moved,
/// if any. Cut and Fill move none (`cut_brush`).
fn brush(shape: &mut Shape, at: Vec2, rule: &Rule) -> Option<Span> {
    let grid = shape.grid;
    let (n, side) = (grid.cells as usize, grid.side());
    let index = |x: f32| x / grid.spacing;
    let (fx, fz) = (index(at.x - grid.origin.x), index(at.y - grid.origin.y));
    let reach = index(rule.radius);
    let range = |f: f32| (((f - reach).floor().max(1.0)) as usize, ((f + reach).ceil().min(n as f32 - 1.0)).max(0.0) as usize);
    let ((i0, i1), (j0, j1)) = (range(fx), range(fz));
    if i0 > i1 || j0 > j1 || n < 2 || rule.brush.holes() {
        return None;
    }
    // (Smooth reads the heights as they were before this frame: its result doesn't hang on the order)
    let was = (rule.brush == Brush::Smooth).then(|| shape.heights.clone());
    let (lo, hi) = (GROUND + DEPTH_RANGE.0, GROUND + DEPTH_RANGE.1);
    let mut span: Option<Span> = None;
    for j in j0..=j1 {
        for i in i0..=i1 {
            let p = grid.point(i, j, 0.0);
            let w = weight(Vec2::new(p.x, p.z).distance(at), rule.radius, rule.falloff);
            let k = j * side + i;
            // (#692: a vertex on the ground alone, its own cells looked at; on a ground with no hole every one is. #714:
            // not a corner of the volume ground's cells, whose rock is its own)
            if w <= 0.0 || !shape.on_ground(i, j) || shape.frozen(i, j) {
                continue;
            }
            let h = shape.heights[k];
            let most = rule.strength * w;
            let toward = |goal: f32| h + (goal - h).clamp(-most, most);
            let new = match rule.brush {
                Brush::Raise => h + most,
                Brush::Lower => h - most,
                Brush::Smooth => {
                    let v = was.as_ref().expect("Smooth's heights");
                    // (by its neighbours on the ground, #692; none, it stays. All four on a ground with no hole, summed in the
                    // order they were before it had holes)
                    let near = [(i - 1, j, k - 1), (i + 1, j, k + 1), (i, j - 1, k - side), (i, j + 1, k + side)];
                    if near.iter().all(|&(a, b, _)| shape.on_ground(a, b)) {
                        toward((v[k - 1] + v[k + 1] + v[k - side] + v[k + side]) * 0.25)
                    } else {
                        let (sum, count) = near.into_iter().filter(|&(a, b, _)| shape.on_ground(a, b)).fold((0.0, 0), |(s, c), (_, _, q)| (s + v[q], c + 1));
                        if count == 0 { h } else { toward(sum / count as f32) }
                    }
                }
                Brush::Flatten | Brush::Set => toward(rule.goal),
                Brush::Cut | Brush::Fill | Brush::Carve | Brush::Rock => h,
            }.clamp(lo, hi);
            if new != h {
                shape.heights[k] = new;
                span = Some(join(span, ((i, j), (i, j))));
            }
        }
    }
    span
}

/// What a frame of the paint brush does (#195): the layer it paints (None: it erases), its radius (m),
/// how much it paints at its full weight this frame (the paint's strength times the frame's time) and
/// its falloff (`FALLOFFS`).
struct PaintRule {
    layer: Option<usize>,
    radius: f32,
    amount: f32,
    falloff: f32,
}

/// A lone frame of the paint brush (`stroke_paint` with no stroke's `had`: the tests').
#[cfg(test)]
fn paint(shape: &mut Shape, at: Vec2, rule: &PaintRule) -> Option<Painted> {
    stroke_paint(shape, at, rule, None)
}

/// A frame of the paint brush `rule` at `at` (x, z) on `shape` (see the module's notes): every vertex
/// within its radius, the edge's too, takes `amount` at its weight (`weight`) more of the layer it
/// paints, all of it at most, and as much less of each layer after that one, none at least, so what's
/// painted shows over what was (the layers are blended in their order); Erase takes as much off every
/// layer. The shade's layer (#705, last) isn't a texture's to cover: a texture's brush leaves it, and
/// the shade's own leaves the textures (all before it). The shade's brush raises a vertex's shade only
/// as far as the most weight the stroke's brush has had there (#705's review, the product owner's: its
/// falloff is the shade's edge, soft as a level's baked light, where shade added up to all of it
/// filled the radius to its rim with a step one cell wide): `had`, the stroke's, that most at each
/// vertex so far, kept up to date here (None: this frame's weight). So the brush gone on past a vertex
/// still adds to its shade, though this frame's weight there is less than an earlier one's (which
/// alone would stop it: a fast stroke's shade, each frame's brush far from the last, came out beaded
/// along it). Not a vertex off the ground (#692: a corner of holes alone, `Shape::on_ground`). The box
/// of vertices it changed and the layers it changed, if any.
fn stroke_paint(shape: &mut Shape, at: Vec2, rule: &PaintRule, mut had: Option<&mut [f32]>) -> Option<Painted> {
    let grid = shape.grid;
    let (n, side) = (grid.cells as usize, grid.side());
    let index = |x: f32| x / grid.spacing;
    let (fx, fz) = (index(at.x - grid.origin.x), index(at.y - grid.origin.y));
    let reach = index(rule.radius);
    let range = |f: f32| ((f - reach).floor().max(0.0) as usize, (f + reach).ceil().clamp(0.0, n as f32) as usize);
    let ((i0, i1), (j0, j1)) = (range(fx), range(fz));
    if i0 > i1 || j0 > j1 || shape.paint.is_empty() {
        return None;
    }
    let (mut span, mut layers): (Option<Span>, u64) = (None, 0);
    for j in j0..=j1 {
        for i in i0..=i1 {
            let p = grid.point(i, j, 0.0);
            let most = weight(Vec2::new(p.x, p.z).distance(at), rule.radius, rule.falloff);
            let w = most * rule.amount;
            // (#692: its own cells looked at; on a ground with no hole every vertex is on it)
            if w <= 0.0 || !shape.on_ground(i, j) {
                continue;
            }
            let k = j * side + i;
            let mut changed = false;
            for (l, layer) in shape.paint.iter_mut().enumerate() {
                let a = layer.weights[k];
                let new = match rule.layer {
                    // (#705's review: the shade up to the brush's weight here, or the most the stroke's
                    // has had, none taken off)
                    Some(t) if l == t && is_shade(&layer.key) => {
                        let most = match had.as_deref_mut() {
                            Some(h) => {
                                h[k] = h[k].max(most);
                                h[k]
                            }
                            None => most,
                        };
                        a.max((a + w).min(most))
                    }
                    Some(t) if l == t => (a + w).min(1.0),
                    Some(t) if l < t || is_shade(&layer.key) => continue,
                    _ => (a - w).max(0.0),
                };
                if new != a {
                    layer.weights[k] = new;
                    layers |= 1u64.checked_shl(l as u32).unwrap_or(0);
                    changed = true;
                }
            }
            if changed {
                span = Some(join(span, ((i, j), (i, j))));
            }
        }
    }
    span.map(|span| Painted { span, layers })
}

/// What a frame of Cut or Fill does (#692): its radius (m), its falloff (`FALLOFFS`), and whether it
/// fills.
struct CutRule {
    radius: f32,
    falloff: f32,
    fill: bool,
}

/// What a frame of Cut or Fill changed (#692): the box of cells whose holes it changed and how many,
/// and the box of vertices Fill gave heights (`fill_heights`), if any.
struct CutDone {
    cells: Option<Span>,
    count: usize,
    heights: Option<Span>,
}

/// A frame of Cut or Fill `rule` at `at` on `shape` (#692, see the module's notes; where the pointer
/// meets the ground, its height too, from which `brush_distance` measures, #716): every cell
/// under the brush, whole, cut out (Cut) or put back (Fill). A cell is under it where the brush's
/// weight at its middle is half or more (`weight`: within the radius less half its falloff's share),
/// and so is the cell under its middle, so the smallest brush takes one. Cut leaves a cell under one
/// of `pools` alone (a pool needs a bottom, `Pool::over_cell`) and puts it in `kept` (a cell's
/// number, `j cells + i`); Fill gives the vertices it puts back on the ground that were on none the
/// ground's heights round them (`fill_heights`). `from_hole`: Fill's stroke began aimed over a hole
/// (#716, `reach_of`; Cut's is unused).
///
/// `began` (Fill's alone, its stroke's begun over a hole; #716's seventh round): the ground as the stroke
/// began, and Fill takes a cell its measure reaches on either, the ground now or that one (from the
/// height there under the middle, `height_of`). The heights Fill gives the vertices it puts back
/// (`fill_heights`) are a surface across the hole from its rim, so a Fill dragged along a Cut's path up
/// a wall's face rode up the face on them: its middle 2 to 4 m over where the Cut's had been, the floor's
/// cells at the wall's foot out of its sphere, and 1 to 13 cells of the Cut were left (the tester's runs,
/// a 2 or 3 m Cut and Fill dragged along x 7 on the 10 m test cliff). On the ground as it began the Fill
/// reaches what a Fill begun there would; on the ground now, what the cells it put back make reachable
/// (a Fill held over a hole whose rim was raised takes the rest on its second frame from there). Never
/// past the plan circle either way.
fn cut_brush(shape: &mut Shape, at: Vec3, rule: &CutRule, from_hole: bool, began: Option<&Shape>, pools: &[Pool],
             kept: &mut std::collections::HashSet<usize>) -> CutDone {
    let kind = if rule.fill { Footprint::Fill { from_hole } } else { Footprint::Cut };
    let r = reach_of(shape, at, kind);
    // (the ground as the Fill's stroke began: its height under the middle, and its measure there)
    let then = began.filter(|_| rule.fill).map(|b| {
        let y = height_of(Some(b), at.x, at.z);
        (b, y, reach_of(b, Vec3::new(at.x, y, at.z), kind))
    });
    let (at, at_y) = (at.xz(), at.y);
    let mut done = CutDone { cells: None, count: 0, heights: None };
    let grid = shape.grid;
    let (n, s) = (grid.cells as usize, grid.spacing);
    if n == 0 {
        return done;
    }
    // (the cells whose middles may be within the radius, middle i at (i + 0.5) spacings, and the one
    // under its middle)
    let reach = rule.radius / s;
    let range = |f: f32| (((f - reach - 0.5).floor() as isize).max(0), ((f + reach - 0.5).ceil() as isize).min(n as isize - 1));
    let ((i0, i1), (j0, j1)) = (range((at.x - grid.origin.x) / s), range((at.y - grid.origin.y) / s));
    if i0 > i1 || j0 > j1 {
        return done;
    }
    let middle = grid.cell_at(at.x, at.y);
    let side = grid.side();
    let mut put = vec![];
    for j in j0 as usize..=j1 as usize {
        for i in i0 as usize..=i1 as usize {
            // (#714: not a cell of the volume ground's, whose rock has no hole)
            if shape.holes[j * n + i] != rule.fill || shape.taken(i, j) {
                continue;
            }
            let mid = grid.origin + Vec2::new(i as f32 + 0.5, j as f32 + 0.5) * s;
            // (#716: the middle at its height, the mean of its corners', measured in 3D on a steep face,
            // `brush_distance`, `reach_of`: Cut's cells are on the ground, Fill's holes)
            let mean = |h: &[f32]| (h[j * side + i] + h[j * side + i + 1] + h[(j + 1) * side + i] + h[(j + 1) * side + i + 1]) * 0.25;
            let plan = mid.distance(at);
            let mut d = brush_distance(plan, mean(&shape.heights) - at_y, r.share, r.line);
            if let Some((b, y, rb)) = then {
                d = d.min(brush_distance(plan, mean(&b.heights) - y, rb.share, rb.line));
            }
            if weight(d, rule.radius, rule.falloff) < 0.5 && middle != Some((i, j)) {
                continue;
            }
            if !rule.fill && pools.iter().any(|p| p.over_cell(mid - Vec2::splat(s * 0.5), mid + Vec2::splat(s * 0.5))) {
                kept.insert(j * n + i);
                continue;
            }
            put.push((i, j));
        }
    }
    if put.is_empty() {
        return done;
    }
    // (Fill: the corners off the ground before, which it puts back on it; not the edge's, which stay at
    // the floor's height)
    let mut fresh = vec![];
    if rule.fill {
        let mut seen = vec![false; side * side];
        for &(i, j) in &put {
            for (a, b) in [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)] {
                let k = b * side + a;
                if !seen[k] && a > 0 && b > 0 && a < n && b < n && !shape.on_ground(a, b) {
                    fresh.push(k);
                }
                seen[k] = true;
            }
        }
    }
    for &(i, j) in &put {
        shape.holes[j * n + i] = !rule.fill;
        done.cells = Some(join(done.cells, ((i, j), (i, j))));
    }
    done.count = put.len();
    if !fresh.is_empty() {
        done.heights = fill_heights(shape, &fresh);
    }
    done
}

/// How many times Fill evens the heights it gives (`fill_heights`, #692): enough to take the creases
/// out where its lines across the hole change from one vertex to the next. The demo's.
const FILL_PASSES: usize = 8;

/// Heights for the vertices of `shape` Fill put back on the ground from off it (#692: `fresh`, each
/// `j side + i`; their heights a cut's leftovers), from the ground round them (the vertices on it
/// already, whose heights stay):
///  - along x and along z, the line between the nearest vertices on the ground either side, the two
///    lines' heights blended by how short each is (the shorter, the more it counts); one line where
///    the other has the ground on one side alone;
///  - with neither (a hole round it that stays on both sides), ring by ring in from those given, each
///    the mean of its neighbours given by then; one nothing reaches (a patch put back in the middle of
///    a hole) keeps its heights;
///  - then evened FILL_PASSES times, each with its four neighbours on the ground the mean of them, all
///    from the last pass's heights.
///
/// So a hole put back in a slope takes the slope across it (to the rounding: the lines and the means
/// are a plane's own), in a pit's floor the floor's height, in a hill a surface across from its rim.
/// Within DEPTH_RANGE of the floor. The box of vertices whose heights changed, if any.
fn fill_heights(shape: &mut Shape, fresh: &[usize]) -> Option<Span> {
    let side = shape.grid.side();
    let (lo, hi) = (GROUND + DEPTH_RANGE.0, GROUND + DEPTH_RANGE.1);
    let mut is_fresh = vec![false; side * side];
    for &k in fresh {
        is_fresh[k] = true;
    }
    let mut known: Vec<bool> = (0..side * side).map(|k| !is_fresh[k] && shape.on_ground(k % side, k / side)).collect();
    // (the first vertex past the fresh ones from k along x or z, back or on, if it's on the ground: how
    // many vertices away, and its height)
    let reach = |k: usize, along_x: bool, back: bool| -> Option<(usize, f32)> {
        let (i, j) = (k % side, k / side);
        let (room, step) = if along_x { (if back { i } else { side - 1 - i }, 1) } else { (if back { j } else { side - 1 - j }, side) };
        (1..=room).map(|d| (d, if back { k - d * step } else { k + d * step })).find(|&(_, q)| !is_fresh[q]).filter(|&(_, q)| known[q])
            .map(|(d, q)| (d, shape.heights[q]))
    };
    let line = |k: usize, along_x: bool| match (reach(k, along_x, true), reach(k, along_x, false)) {
        (Some((a, ha)), Some((b, hb))) => Some((ha + (hb - ha) * a as f32 / (a + b) as f32, (a + b) as f32)),
        _ => None,
    };
    let (mut given, mut left) = (vec![], vec![]);
    for &k in fresh {
        match (line(k, true), line(k, false)) {
            (Some((hx, lx)), Some((hz, lz))) => given.push((k, (hx / lx + hz / lz) / (1.0 / lx + 1.0 / lz))),
            (Some((h, _)), None) | (None, Some((h, _))) => given.push((k, h)),
            (None, None) => left.push(k),
        }
    }
    let mut done: Vec<usize> = given.iter().map(|g| g.0).collect();
    for (k, h) in given {
        shape.heights[k] = h.clamp(lo, hi);
        known[k] = true;
    }
    let near = |k: usize| {
        let (i, j) = (k % side, k / side);
        [(i > 0).then(|| k - 1), (i + 1 < side).then(|| k + 1), (j > 0).then(|| k - side), (j + 1 < side).then(|| k + side)].into_iter().flatten()
    };
    // (ring by ring: a ring's heights from what was given before it only)
    while !left.is_empty() {
        let (mut ring, mut next) = (vec![], vec![]);
        for &k in &left {
            let (sum, count) = near(k).filter(|&q| known[q]).fold((0.0, 0), |(s, c), q| (s + shape.heights[q], c + 1));
            if count == 0 { next.push(k) } else { ring.push((k, sum / count as f32)) }
        }
        if ring.is_empty() {
            break;
        }
        for (k, h) in ring {
            shape.heights[k] = h.clamp(lo, hi);
            known[k] = true;
            done.push(k);
        }
        left = next;
    }
    // (evened: those with four neighbours on the ground, from the last pass's heights)
    let inner: Vec<usize> = done.iter().copied().filter(|&k| near(k).filter(|&q| known[q]).count() == 4).collect();
    for _ in 0..FILL_PASSES {
        let next: Vec<f32> = inner.iter().map(|&k| near(k).map(|q| shape.heights[q]).sum::<f32>() * 0.25).collect();
        for (&k, h) in inner.iter().zip(next) {
            shape.heights[k] = h.clamp(lo, hi);
        }
    }
    done.iter().fold(None, |span, &k| Some(join(span, ((k % side, k / side), (k % side, k / side)))))
}

/// A ring's spoke's step (`rim`, #716), a share of the ground's spacing, and how many halvings then
/// find where it crosses. The demo's: half-cell steps find a wall a cell wide (the steps a spoke are
/// its radius over them: 192 for the biggest brush, RADIUS_RANGE's 24 m, on the finest grid, 0.25 m),
/// and 12 halvings put the crossing within a tenth of a millimetre.
const RIM_STEP: f32 = 0.5;
const RIM_HALVINGS: usize = 12;

/// How far out from `at` (m, seen from above) along the plan direction `dir` (unit) a ring of `radius`
/// lies on the ground (#716): where Cut's or Fill's measure (`brush_distance`, from `at` to the ground
/// there, `height_of`, by `r`, `reach_of`'s at `at`) first comes to `radius`.
/// On flat or gentle ground that's `radius` itself, to the bit (the plan circle of before); on a steep
/// face less, so the ring is where the brush's sphere meets the ground. Walked out in steps a fraction
/// of a cell (RIM_STEP), then halved down to the crossing. The plan circle's measure (`Reach::PLAN`: a
/// Fill begun on the ground) is the radius at once, the same to the bit as the walk's end (#716's
/// review: a 24 m brush's two rings on a 0.25 m grid walk about 19,000 heights a frame, which Cut's and
/// a Fill's begun over a hole still do; editor.md's frame-time table).
fn rim(at: Vec3, dir: Vec2, radius: f32, shape: Option<&Shape>, r: Reach) -> f32 {
    let Some(s) = shape.filter(|_| r.share > 0.0 || r.line) else { return radius };
    let steps = ((radius / (s.grid.spacing * RIM_STEP)).ceil() as usize).max(1);
    let measure = |d: f32| {
        let (x, z) = (at.x + d * dir.x, at.z + d * dir.y);
        brush_distance(d, height_of(shape, x, z) - at.y, r.share, r.line)
    };
    let mut last = 0.0;
    for k in 1..=steps {
        let d = radius * (k as f32 / steps as f32);
        let m = measure(d);
        if m == radius {
            return d;
        }
        if m > radius {
            let (mut lo, mut hi) = (last, d);
            for _ in 0..RIM_HALVINGS {
                let mid = (lo + hi) * 0.5;
                if measure(mid) < radius { lo = mid } else { hi = mid }
            }
            return (lo + hi) * 0.5;
        }
        last = d;
    }
    radius
}

/// A ring of `radius` m round `at` on the ground, in `color`. The sculpting brushes', paint's and
/// Shade's (`kind` None): the plan circle, RING_LIFT over the ground (`height_of`), as before #716.
/// Cut's and Fill's (`kind`; `at` on the heights, `measured_from`): where their measure from `at` is
/// `radius` (#716, `rim`, `reach_of`: on flat or gentle ground the plan circle, on a steep face where its
/// sphere meets the face; Fill's aimed on the ground the plan circle), RING_LIFT over the ground, off a
/// face steeper than PLAN_GRADE along its normal (straight up, the line would lie in it). With `began`
/// (a Fill's stroke under way begun over a hole, `cut_brush`'s), each spoke the further of where the
/// measure reaches the radius on the ground now and on that ground, as the Fill takes cells.
fn ring(gizmos: &mut Gizmos, at: Vec3, radius: f32, shape: Option<&Shape>, kind: Option<Footprint>, began: Option<&Shape>, color: Color) {
    let Some(kind) = kind else {
        let points = (0..=RING_SEGMENTS).map(|k| {
            let a = k as f32 / RING_SEGMENTS as f32 * std::f32::consts::TAU;
            let (x, z) = (at.x + radius * a.cos(), at.z + radius * a.sin());
            Vec3::new(x, height_of(shape, x, z) + RING_LIFT, z)
        });
        gizmos.linestrip(points, color);
        return;
    };
    let r = shape.map_or(Reach::PLAN, |s| reach_of(s, at, kind));
    let then = began.map(|b| {
        let from = Vec3::new(at.x, height_of(Some(b), at.x, at.z), at.z);
        (b, from, reach_of(b, from, kind))
    });
    let points = (0..=RING_SEGMENTS).map(|k| {
        let a = k as f32 / RING_SEGMENTS as f32 * std::f32::consts::TAU;
        let dir = Vec2::new(a.cos(), a.sin());
        let mut d = rim(at, dir, radius, shape, r);
        if let Some((b, from, rb)) = then {
            d = d.max(rim(from, dir, radius, Some(b), rb));
        }
        let (x, z) = (at.x + d * a.cos(), at.z + d * a.sin());
        let y = height_of(shape, x, z);
        // (the face's slope by the heights either side, a tenth of a cell off)
        let e = shape.map_or(0.0, |s| s.grid.spacing * 0.1);
        let slope = if e > 0.0 {
            Vec2::new(height_of(shape, x + e, z) - height_of(shape, x - e, z), height_of(shape, x, z + e) - height_of(shape, x, z - e)) / (2.0 * e)
        } else {
            Vec2::ZERO
        };
        if slope.length() <= PLAN_GRADE {
            Vec3::new(x, y + RING_LIFT, z)
        } else {
            Vec3::new(x, y, z) + Vec3::new(-slope.x, 1.0, -slope.y).normalize() * RING_LIFT
        }
    });
    gizmos.linestrip(points, color);
}

/// The drawn pieces of a grid (see CHUNK): each one's place, in pieces from its least corner.
pub(super) fn chunks_of(grid: &GroundGrid) -> Vec<(usize, usize)> {
    let k = (grid.cells as usize).div_ceil(CHUNK);
    (0..k).flat_map(|cj| (0..k).map(move |ci| (ci, cj))).collect()
}

/// The vertices of piece `c` (its box: CHUNK cells a side from `c` times CHUNK, cut to the grid).
pub(super) fn chunk_span(grid: &GroundGrid, c: (usize, usize)) -> Span {
    let n = grid.cells as usize;
    let lo = (c.0 * CHUNK, c.1 * CHUNK);
    (lo, ((lo.0 + CHUNK).min(n), (lo.1 + CHUNK).min(n)))
}

/// The floor's plane's texture coordinates at (x, z): Bevy's plane mesh's ((x, z) across its FLOOR_SIZE
/// from its least corner, 0..1; play.rs `test_floor`), which its material repeats in 2 m squares.
fn floor_uv(x: f32, z: f32) -> [f32; 2] {
    [x / FLOOR_SIZE + 0.5, z / FLOOR_SIZE + 0.5]
}

/// Piece `c`'s mesh data from `shape`: its vertices' places (the world's), their normals and their
/// texture coordinates (`floor_uv`), and its box (for the view's culling). A normal is the slope along x
/// and along z between the heights either side of its vertex (the floor's height past the edge); at a
/// hole's rim (#692) the slope to the side still on the ground alone (`Shape::on_ground`), from the
/// vertex itself: a vertex of cut cells alone keeps a cut's leftover height, which drew a sculpted
/// rim's slope across the hole as a bevel (#692's review). Neither side on it, none. A piece with no
/// hole round it is as before.
pub(super) fn chunk_attributes(shape: &Shape, c: (usize, usize)) -> (Vec<[f32; 3]>, Vec<[f32; 3]>, Vec<[f32; 2]>, Aabb) {
    let grid = &shape.grid;
    let (side, n) = (grid.side(), grid.cells as usize);
    let ((i0, j0), (i1, j1)) = chunk_span(grid, c);
    let h = |i: isize, j: isize| if i < 0 || j < 0 || i > n as isize || j > n as isize { GROUND } else { shape.heights[j as usize * side + i as usize] };
    // (a vertex to slope to: past the edge, or on the ground; with no hole among the cells round the piece's vertices and their
    // neighbours, every one)
    let holed = (j0.saturating_sub(2)..(j1 + 2).min(n)).any(|j| (i0.saturating_sub(2)..(i1 + 2).min(n)).any(|i| shape.holes[j * n + i]));
    let on = |i: isize, j: isize| !holed || i < 0 || j < 0 || i > n as isize || j > n as isize || shape.on_ground(i as usize, j as usize);
    let slope = |(ia, ja): (isize, isize), (ib, jb): (isize, isize), here: f32| match (on(ia, ja), on(ib, jb)) {
        (true, true) => (h(ib, jb) - h(ia, ja)) / (2.0 * grid.spacing),
        (false, true) => (h(ib, jb) - here) / grid.spacing,
        (true, false) => (here - h(ia, ja)) / grid.spacing,
        (false, false) => 0.0,
    };
    let (mut pos, mut nor, mut uv) = (vec![], vec![], vec![]);
    let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
    for j in j0..=j1 {
        for i in i0..=i1 {
            let here = shape.heights[j * side + i];
            let p = grid.point(i, j, here);
            let (ii, jj) = (i as isize, j as isize);
            let dx = slope((ii - 1, jj), (ii + 1, jj), here);
            let dz = slope((ii, jj - 1), (ii, jj + 1), here);
            pos.push(p.to_array());
            nor.push(Vec3::new(-dx, 1.0, -dz).normalize().to_array());
            uv.push(floor_uv(p.x, p.z));
            (lo, hi) = (lo.min(p), hi.max(p));
        }
    }
    (pos, nor, uv, Aabb::from_min_max(lo, hi))
}

/// Piece `c`'s triangles: two a cell, split and wound as its collision's (`GroundGrid::cell_tris`),
/// so what's drawn is what's met, facing up; none for a cell cut out (#692: a hole is nothing, from
/// above or below) or taken by the volume ground (#714: its rock's faces are drawn there,
/// play_editor_volume.rs; `Shape::shown`). A piece cut out whole has one triangle of no size, at its
/// first vertex, which draws nothing (its index list isn't empty).
fn chunk_indices(shape: &Shape, c: (usize, usize)) -> Vec<u32> {
    let ((i0, j0), (i1, j1)) = chunk_span(&shape.grid, c);
    let w = i1 - i0 + 1;
    let k = |i: usize, j: usize| ((j - j0) * w + (i - i0)) as u32;
    let mut out = vec![];
    for j in j0..j1 {
        for i in i0..i1 {
            if shape.shown(i, j) {
                out.extend([k(i, j), k(i, j + 1), k(i + 1, j), k(i + 1, j), k(i, j + 1), k(i + 1, j + 1)]);
            }
        }
    }
    if out.is_empty() {
        out.extend([0, 0, 0]);
    }
    out
}

/// Piece `c`'s mesh from `shape`, and its box.
fn chunk_mesh(shape: &Shape, c: (usize, usize)) -> (Mesh, Aabb) {
    let (pos, nor, uv, aabb) = chunk_attributes(shape, c);
    let mesh = Mesh::new(PrimitiveTopology::TriangleList, bevy::asset::RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nor)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_indices(Indices::U32(chunk_indices(shape, c)));
    (mesh, aabb)
}

/// How far the floor's plane reaches each way from the map's middle round `grid` (m, `holed_plane`): its
/// own size's half (FLOOR_SIZE) round a ground on it (every size up to 192 m: drawn as before #693);
/// round a ground that reaches past it (#693: 256 m and up), as far past the ground's edge as the map's
/// own fog for the ground's size ends (play_editor_fog.rs `ground_fog`). So the checker runs on round the
/// ground into the fog, its edge never nearer than the fog's end from anywhere on the ground, as the
/// plain test map's edge (100 m out) is past its fog's end (90 m) from its middle; and no part of the
/// arena's flat floor that holds a body up round the ground (arena.rs `Arena::flat`) is left undrawn. The
/// demo's.
fn plane_half(grid: &GroundGrid) -> f32 {
    let half = FLOOR_SIZE * 0.5;
    let (lo, hi) = grid.bounds();
    let reach = (-lo.min_element()).max(hi.max_element());
    if reach <= half {
        return half;
    }
    reach + super::editor_fog::ground_fog(Some(grid.spacing * grid.cells as f32)).end
}

/// The floor's plane with a hole where `grid` is: four rectangles round it, out to `plane_half` each way
/// (the plane's own size round a ground on it, #693: farther round a bigger one), the plane's facing and
/// texture coordinates (`floor_uv`, so its 2 m squares run on where it's bigger), in its frame (its
/// entity stands at GROUND).
fn holed_plane(grid: &GroundGrid) -> Mesh {
    let half = plane_half(grid);
    let (lo, hi) = grid.bounds();
    let parts = [(-half, -half, lo.x, half), (hi.x, -half, half, half), (lo.x, -half, hi.x, lo.y), (lo.x, hi.y, hi.x, half)];
    let (mut pos, mut uv, mut idx) = (vec![], vec![], vec![]);
    for (x0, z0, x1, z1) in parts.into_iter().filter(|&(x0, z0, x1, z1)| x1 > x0 && z1 > z0) {
        let first = pos.len() as u32;
        for (x, z) in [(x0, z0), (x1, z0), (x0, z1), (x1, z1)] {
            pos.push([x, 0.0, z]);
            uv.push(floor_uv(x, z));
        }
        // (wound as Bevy's plane: (v1 - v0) x (v2 - v0) up)
        idx.extend([first, first + 2, first + 1, first + 1, first + 2, first + 3]);
    }
    let n = pos.len();
    Mesh::new(PrimitiveTopology::TriangleList, bevy::asset::RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; n])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_indices(Indices::U32(idx))
}

/// The ground's arena and drawing, when it has changed (after `reseat`, which measures from the arena
/// as it was): made anew (its collision in the floor's arena with its holes, `Arena::set_ground`; its
/// pieces; the floor's plane drawn with a hole there, or whole again, its box for the view's culling with
/// it, #693; the pillars it covers hidden),
/// or the cells round the vertices a stroke or an undo changed made again (`Arena::shape_ground`, and
/// the pieces they're in), and the cells whose holes changed taken out of what's met or put back
/// (#692, `Arena::cut_ground`; their pieces' triangles made again). Then settled (`Ground::settle`).
/// A map file's ground made anew with holes brings the squad standing over one onto the ground beside it
/// (#692, play_editor_edge.rs `squad_off_holes`), and the arena's last hole gone (filled, undone, a
/// ground with none in its place) has what fell through taken out (`seal`).
#[allow(clippy::too_many_arguments)]
fn draw_ground(mut commands: Commands, mut ground: ResMut<Ground>, floor: Option<Res<FloorParts>>, mut meshes: ResMut<Assets<Mesh>>,
               mut parts: Query<(&mut Mesh3d, &mut Visibility)>, places: Query<&Transform>, mut boxes: Query<&mut Aabb>, mut player: ResMut<Player>,
               mut squad: ResMut<Squad>) {
    let g = &mut *ground;
    // (the paint alone changed: its drawing has it, `settle` says so. #714: the rock alone, below)
    if !g.changed() && g.carved.is_none() {
        if g.painted.is_some() || g.relayered {
            g.settle();
        }
        return;
    }
    let started = Instant::now();
    let log = std::env::var("BF_GROUND_LOG").is_ok();
    // (#692: the arena's holes before, for its last one's going, below)
    let holes_before = world::arena().map_or(0, |a| a.holes());
    if g.remade {
        // (its collision; none on a level's arena, which `set_ground` leaves alone. On a map made with CREATE LEVEL, a bare
        // floor, the map ends at the ground's edge, the floor's plane gone: #674, play_editor_edge.rs)
        let bare = super::bare_floor();
        let put = world::Arena::set_ground(g.shape.as_ref().map(|s| (s.grid, &s.heights[..], &s.holes[..])), GROUND, bare).is_some();
        // (#692) a map file's: the squad stood where the map's start put it before this ground came, some of it over its holes
        if put && g.loaded {
            super::editor_edge::squad_off_holes(&mut player, &mut squad);
        }
        for (e, ..) in g.chunks.drain(..) {
            commands.entity(e).despawn();
        }
        if let (Some(s), Some(floor)) = (g.shape.as_ref(), floor.as_ref()) {
            for c in chunks_of(&s.grid) {
                let (mesh, aabb) = chunk_mesh(s, c);
                let h = meshes.add(mesh);
                let e = commands.spawn((Name::new("editor ground"), Mesh3d(h.clone()), MeshMaterial3d(floor.material.clone()), Transform::IDENTITY, aabb)).id();
                g.chunks.push((e, h, c));
            }
        }
        if let Some(floor) = floor.as_ref() {
            if let Ok((mut m, mut v)) = parts.get_mut(floor.plane) {
                let mesh = match g.shape.as_ref() {
                    Some(s) => {
                        g.plane_mesh.get_or_insert_with(|| m.0.clone());
                        Some(meshes.add(holed_plane(&s.grid)))
                    }
                    None => g.plane_mesh.take(),
                };
                if let Some(mesh) = mesh {
                    // (#693) and its box with it: bevy makes an entity's box once, from its first mesh (bevy_render
                    // 0.16.1 `calculate_bounds`), so the 200 m plane's culled the plane round a bigger ground whenever
                    // the floor's middle was out of view (TEST LEVEL's 1024 m ground, Tex run off its edge onto black).
                    // Up to 192 m the box is the plane's own, unchanged
                    if let (Some(aabb), Ok(mut b)) = (meshes.get(&mesh).and_then(MeshAabb::compute_aabb), boxes.get_mut(floor.plane)) {
                        if *b != aabb {
                            *b = aabb;
                        }
                    }
                    m.0 = mesh;
                }
                // (none of it drawn round a map that ends at its ground, #674: nothing is past the edge; the whole plane again
                // with no ground)
                let want = if bare && g.shape.is_some() { Visibility::Hidden } else { Visibility::Inherited };
                if *v != want {
                    *v = want;
                }
            }
            // (a pillar the ground covers is hidden, as `pillars` leaves it out of what stops things)
            for &p in &floor.pillars {
                let Ok(at) = places.get(p).map(|t| t.translation) else { continue };
                let want = if g.shape.as_ref().is_some_and(|s| s.grid.covers(at.x, at.z)) { Visibility::Hidden } else { Visibility::Inherited };
                if let Ok((_, mut v)) = parts.get_mut(p) {
                    if *v != want {
                        *v = want;
                    }
                }
            }
        }
        if log {
            println!("t {:.2}: ground: made anew ({}): {} pieces, {:.1} ms", player.sim_time, if put { "in the arena" } else { "no arena of the floor's" },
                     g.chunks.len(), started.elapsed().as_secs_f32() * 1000.0);
        }
    } else if let (Some((lo, hi)), Some(s)) = (g.holed_corners().map_or(g.dirty, |c| Some(join(g.dirty, c))), g.shape.as_ref()) {
        if let Some((lo, hi)) = g.dirty {
            world::Arena::shape_ground(&s.heights, lo, hi);
        }
        // (#692)
        if let Some((lo, hi)) = g.holed {
            world::Arena::cut_ground(&s.holes, lo, hi);
        }
        let arena = started.elapsed().as_secs_f32() * 1000.0;
        // (the pieces holding a cell round the changed vertices, the corners of the cells whose holes
        // changed among them; those their triangles too)
        let (clo, chi) = ((lo.0.saturating_sub(1) / CHUNK, lo.1.saturating_sub(1) / CHUNK), ((hi.0 + 1) / CHUNK, (hi.1 + 1) / CHUNK));
        let holes = g.holed.is_some();
        let mut made = 0;
        for (e, h, c) in &g.chunks {
            if c.0 < clo.0 || c.0 > chi.0 || c.1 < clo.1 || c.1 > chi.1 {
                continue;
            }
            let (pos, nor, uv, aabb) = chunk_attributes(s, *c);
            if let Some(m) = meshes.get_mut(h) {
                m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
                m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nor);
                m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
                if holes {
                    m.insert_indices(Indices::U32(chunk_indices(s, *c)));
                }
            }
            if let Ok(mut b) = boxes.get_mut(*e) {
                *b = aabb;
            }
            made += 1;
        }
        if log {
            let cut = g.holed.map_or(String::new(), |(a, b)| format!(", the holes of cells {a:?} to {b:?}"));
            println!("t {:.2}: ground: vertices {lo:?} to {hi:?}{cut}: arena {arena:.2} ms, {made} pieces drawn again, {:.2} ms in all", player.sim_time,
                     started.elapsed().as_secs_f32() * 1000.0);
        }
    }
    // (#714) the volume ground's rock: its arena and drawing (made anew with the ground; else the cells it took or gave back,
    // the cells round heights that changed under it, and the chunks round the samples a stroke or a step changed)
    let rock = Instant::now();
    if let Some(done) = super::editor_volume::settle(&mut commands, &mut meshes, floor.as_ref().map(|f| &f.material), &mut g.rock, g.shape.as_ref(), g.remade,
                                                       g.holed, g.dirty, g.carved) {
        if log {
            let (chunks, faces) = world::arena().map_or((0, 0), |a| a.volume_counts());
            println!("t {:.2}: ground: rock: {} chunks made again ({} faces), {} changed in the arena ({chunks} chunks, {faces} faces there): {:.2} ms \
                      (faces {:.2}, arena {:.2})", player.sim_time, done.chunks, done.faces, done.met, rock.elapsed().as_secs_f32() * 1000.0, done.faces_ms,
                     done.arena_ms);
        }
    }
    // (#692) the arena's last hole gone: what fell through it is taken out (play_editor_edge.rs `seal`)
    if holes_before > 0 && world::arena().is_some_and(|a| a.holes() == 0) {
        super::editor_edge::seal(player.sim_time);
    }
    g.settle();
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::render::mesh::VertexAttributeValues;

    /// The ground's height at (x, z) by its triangles.
    fn at(s: &Shape, x: f32, z: f32) -> f32 {
        s.grid.height_at(&s.heights, &s.holes, x, z).expect("on the ground")
    }

    /// Where the brush is over (x, z) of `at`: on the ground there (`height_of`, holes too), as the tool
    /// puts it (#716: Cut and Fill measure from its height).
    fn on(s: &Shape, at: Vec2) -> Vec3 {
        Vec3::new(at.x, height_of(Some(s), at.x, at.y), at.y)
    }

    /// `cut_brush` at (x, z) on the ground there (`on`), its Fill's footprint by whether that's over a
    /// hole, as a stroke's first frame decides it.
    fn cut_on(s: &mut Shape, at: Vec2, rule: &CutRule, pools: &[Pool], kept: &mut std::collections::HashSet<usize>) -> CutDone {
        let p = on(s, at);
        let from_hole = s.over_hole(at.x, at.y);
        cut_brush(s, p, rule, from_hole, None, pools, kept)
    }

    /// A rule of `brush` 2 m round, moving the ground `strength` m a frame at its full weight, with no
    /// falloff.
    fn rule(brush: Brush, strength: f32, goal: f32) -> Rule {
        Rule { brush, radius: 2.0, strength, falloff: 0.0, goal }
    }

    /// The brush's weight: whole inside where its falloff starts, half way down the ease at its middle,
    /// none at the rim and past it.
    #[test]
    fn the_brush_eases_to_its_rim() {
        assert_eq!(weight(0.0, 4.0, 0.5), 1.0);
        assert_eq!(weight(2.0, 4.0, 0.5), 1.0);
        assert!((weight(3.0, 4.0, 0.5) - 0.5).abs() < 1e-6);
        assert_eq!(weight(4.0, 4.0, 0.5), 0.0);
        assert_eq!(weight(5.0, 4.0, 0.5), 0.0);
        assert_eq!(weight(3.99, 4.0, 0.0), 1.0);
        assert!((weight(2.0, 4.0, 1.0) - 0.5).abs() < 1e-6);
    }

    /// Each brush by its rule: Raise lifts what's under it by the frame's strength (not past its
    /// radius, never the edge), Lower stops at the depth range, Set height goes to its height and holds
    /// there, Smooth evens a spike with its neighbours.
    #[test]
    fn the_brushes_move_the_ground_by_their_rules() {
        let mut s = Shape::flat(16.0, 0.5);
        let span = brush(&mut s, Vec2::ZERO, &rule(Brush::Raise, 0.3, 0.0)).expect("moved");
        assert!((at(&s, 0.0, 0.0) - (GROUND + 0.3)).abs() < 1e-6 && (at(&s, 1.5, 0.0) - (GROUND + 0.3)).abs() < 1e-6);
        assert_eq!(at(&s, 3.0, 0.0), GROUND);
        // (the vertices within 2 m of the middle, vertex 16 a side of the origin at -8)
        assert!(span.0 .0 >= 12 && span.1 .0 <= 20 && span.0 .1 >= 12 && span.1 .1 <= 20 && span.0 .0 <= 16 && span.1 .0 >= 16, "{span:?}");
        // (on the edge: the edge's vertices stay at the floor's height)
        let mut s = Shape::flat(16.0, 0.5);
        brush(&mut s, Vec2::new(-8.0, 0.0), &rule(Brush::Raise, 1.0, 0.0));
        let side = s.grid.side();
        assert!((0..side).all(|j| s.heights[j * side] == GROUND) && s.heights[side * 16 + 1] > GROUND);
        let mut s = Shape::flat(16.0, 0.5);
        for _ in 0..100 {
            brush(&mut s, Vec2::ZERO, &rule(Brush::Lower, 1.0, 0.0));
        }
        assert!((at(&s, 0.0, 0.0) - (GROUND + DEPTH_RANGE.0)).abs() < 1e-4);
        let mut s = Shape::flat(16.0, 0.5);
        for _ in 0..10 {
            brush(&mut s, Vec2::ZERO, &rule(Brush::Set, 0.5, GROUND + 2.0));
        }
        assert!((at(&s, 0.0, 0.0) - (GROUND + 2.0)).abs() < 1e-5);
        let mut s = Shape::flat(16.0, 0.5);
        let mid = 16 * side + 16;
        s.heights[mid] = GROUND + 1.0;
        brush(&mut s, Vec2::ZERO, &rule(Brush::Smooth, 10.0, 0.0));
        assert!((s.heights[mid] - GROUND).abs() < 1e-6 && (s.heights[mid + 1] - (GROUND + 0.25)).abs() < 1e-6);
    }

    /// A stroke's step undone puts the heights back as they were, redone as it left them; a step of
    /// another ground than the one there is refused.
    #[test]
    fn a_stroke_is_undone_and_redone() {
        let mut g = Ground { shape: Some(Shape::flat(16.0, 0.5)), ..default() };
        g.settle();
        let before = g.shape.as_ref().unwrap().heights.clone();
        let s = g.shape.as_mut().unwrap();
        let span = brush(s, Vec2::new(1.0, -2.0), &rule(Brush::Raise, 1.0, 0.0)).unwrap();
        let side = s.grid.side();
        let change = Change::Heights { grid: s.grid, span, before: cut(&before, side, span), after: cut(&s.heights, side, span) };
        let after = s.heights.clone();
        g.apply(&change, false).unwrap();
        assert_eq!(g.shape.as_ref().unwrap().heights, before);
        assert_eq!(g.dirty, Some(span));
        g.apply(&change, true).unwrap();
        assert_eq!(g.shape.as_ref().unwrap().heights, after);
        g.shape = Some(Shape::flat(32.0, 0.5));
        assert!(g.apply(&change, false).is_err());
    }

    /// #186: a pool's step and the dig of its basin go together: undone, the pools put back and the
    /// basin filled; redone, the basin dug and the pool put again; with the ground it was dug in gone
    /// (another ground in its place), it fails and neither changes.
    #[test]
    fn a_pools_step_goes_with_its_dig() {
        let mut g = Ground { shape: Some(Shape::flat(16.0, 0.5)), ..default() };
        let flat = g.shape.as_ref().unwrap().heights.clone();
        let pool = Pool { key: LiquidKey { zone: "sdm_e13".into(), name: 1 }, lo: Vec2::splat(-2.0), hi: Vec2::splat(2.0), round: false, surface: GROUND,
                          depth: 1.5 };
        let dug = dig_step(&mut g, &pool).expect("its basin dug");
        let deep = g.shape.as_ref().unwrap().heights.clone();
        assert_ne!(deep, flat);
        g.pools = vec![pool.clone()];
        let change = Change::Pools { what: "new pool", before: vec![], after: vec![pool], dug: Some(Box::new(dug)) };
        g.apply(&change, false).unwrap();
        assert!(g.pools.is_empty() && g.shape.as_ref().unwrap().heights == flat);
        g.apply(&change, true).unwrap();
        assert!(g.pools.len() == 1 && g.shape.as_ref().unwrap().heights == deep);
        g.shape = Some(Shape::flat(32.0, 0.5));
        let other = g.shape.as_ref().unwrap().heights.clone();
        assert!(g.apply(&change, false).is_err());
        assert!(g.pools.len() == 1 && g.shape.as_ref().unwrap().heights == other);
    }

    /// What stands on the ground is lifted with it, measured from the ground the arena still has: on
    /// the cells changed, not over them (on something higher), nor off them; once settled, nothing; the
    /// ground taken away, back down to the floor.
    #[test]
    fn what_stands_on_it_goes_with_it() {
        let mut g = Ground { shape: Some(Shape::flat(16.0, 0.5)), remade: true, ..default() };
        g.settle();
        let span = brush(g.shape.as_mut().unwrap(), Vec2::ZERO, &rule(Brush::Raise, 0.3, 0.0)).unwrap();
        g.touch(span);
        let lifts = g.lifts(&[Vec3::new(0.0, GROUND, 0.0), Vec3::new(0.0, GROUND + 3.0, 0.0), Vec3::new(6.0, GROUND, 6.0)]);
        assert!((lifts[0].unwrap() - 0.3).abs() < 1e-6, "{lifts:?}");
        assert_eq!(lifts[1..], [None, None]);
        g.settle();
        assert_eq!(g.lifts(&[Vec3::new(0.0, GROUND + 0.3, 0.0)]), [None]);
        (g.shape, g.remade) = (None, true);
        assert!((g.lifts(&[Vec3::new(0.0, GROUND + 0.3, 0.0)])[0].unwrap() + 0.3).abs() < 1e-6);
    }

    /// What's drawn is what's met: each piece's triangles are its cells' collision triangles
    /// (`GroundGrid::cell_tris`), corner for corner in their order (so they face up and split the
    /// same way), the pieces cover the grid once, and their normals face up.
    #[test]
    fn the_drawing_is_the_collision() {
        let mut s = Shape::flat(64.0, 0.5);
        let side = s.grid.side();
        for (k, h) in s.heights.iter_mut().enumerate() {
            let (i, j) = (k % side, k / side);
            if i > 0 && j > 0 && i + 1 < side && j + 1 < side {
                *h = GROUND + ((i * 7 + j * 3) % 11) as f32 * 0.1;
            }
        }
        let mut cells = 0;
        for c in chunks_of(&s.grid) {
            let (pos, nor, uv, _) = chunk_attributes(&s, c);
            let idx = chunk_indices(&s, c);
            let ((i0, j0), (i1, _)) = chunk_span(&s.grid, c);
            for (t, tri) in idx.chunks(3).enumerate() {
                let cell = t / 2;
                let (i, j) = (i0 + cell % (i1 - i0), j0 + cell / (i1 - i0));
                let want = s.grid.cell_tris(&s.heights, i, j)[t % 2];
                for k in 0..3 {
                    assert_eq!(Vec3::from(pos[tri[k] as usize]), want[k], "piece {c:?} cell {i}, {j}");
                }
            }
            cells += idx.len() / 6;
            assert!(nor.iter().all(|n| n[1] > 0.0) && uv.len() == pos.len());
        }
        assert_eq!(cells, 128 * 128);
    }

    /// A Cut (or Fill) rule 2 m round with half its radius eased: the cells whose middles are within
    /// 1.5 m of its middle are under it (#692).
    fn cut_rule(fill: bool) -> CutRule {
        CutRule { radius: 2.0, falloff: 0.5, fill }
    }

    /// #692: Cut takes out whole cells, those whose middles are where the brush's weight is half or
    /// more (here within 1.5 m) and no other, the heights left as they were; again, nothing more; Fill
    /// puts them back; the smallest brush takes the cell under its middle.
    #[test]
    fn cut_and_fill_take_whole_cells() {
        let mut s = Shape::flat(16.0, 0.5);
        let mut kept = std::collections::HashSet::new();
        let at = Vec2::new(0.1, -0.2);
        let done = cut_on(&mut s, at, &cut_rule(false), &[], &mut kept);
        let n = s.grid.cells as usize;
        for j in 0..n {
            for i in 0..n {
                let mid = s.grid.origin + Vec2::new(i as f32 + 0.5, j as f32 + 0.5) * 0.5;
                assert_eq!(s.hole(i, j), mid.distance(at) <= 1.5, "{i}, {j}");
            }
        }
        assert!(done.count > 20 && done.count == s.holes.iter().filter(|h| **h).count());
        assert!(done.heights.is_none() && kept.is_empty() && s.heights.iter().all(|&h| h == GROUND));
        assert!(cut_on(&mut s, at, &cut_rule(false), &[], &mut kept).cells.is_none());
        let back = cut_on(&mut s, at, &cut_rule(true), &[], &mut kept);
        assert!(!s.holes.contains(&true) && back.count == done.count && back.cells == done.cells);
        assert!(s.heights.iter().all(|&h| h == GROUND));
        let small = CutRule { radius: 0.1, falloff: 1.0, fill: false };
        cut_on(&mut s, Vec2::new(0.05, 0.05), &small, &[], &mut kept);
        assert!(s.hole(16, 16) && s.holes.iter().filter(|h| **h).count() == 1);
        // (a ground's holes are a flag a cell, `check`'s)
        assert!(check(&s).is_ok());
        s.holes.pop();
        assert!(check(&s).unwrap_err().contains("holes"));
    }

    /// #692: Fill gives the vertices it puts back on the ground from off it (their heights a cut's
    /// leftovers) the ground's round them: across a hole in a slope, the slope, to a few millimetres;
    /// in flat ground, the floor's height. What was on the ground keeps its height.
    #[test]
    fn fill_puts_the_slope_back() {
        let mut s = Shape::flat(16.0, 0.5);
        let side = s.grid.side();
        let plane = |k: usize| GROUND + 0.1 * (k % side) as f32 * 0.5;
        for k in 0..side * side {
            s.heights[k] = plane(k);
        }
        let mut kept = std::collections::HashSet::new();
        cut_on(&mut s, Vec2::ZERO, &CutRule { radius: 3.0, falloff: 0.0, fill: false }, &[], &mut kept);
        let off: Vec<usize> = (0..side * side).filter(|&k| !s.on_ground(k % side, k / side)).collect();
        assert!(off.len() > 80, "{}", off.len());
        for &k in &off {
            s.heights[k] = GROUND + 20.0;
        }
        let rim = s.heights.clone();
        // (#716: aimed over the hole, at its leftovers, as the pointer and the hooks put it)
        let done = cut_on(&mut s, Vec2::ZERO, &CutRule { radius: 3.0, falloff: 0.0, fill: true }, &[], &mut kept);
        assert!(!s.holes.contains(&true) && done.heights.is_some());
        let worst = off.iter().map(|&k| (s.heights[k] - plane(k)).abs()).fold(0.0, f32::max);
        assert!(worst < 1e-4, "{worst}");
        assert!((0..side * side).filter(|k| !off.contains(k)).all(|k| s.heights[k] == rim[k]));
    }

    /// #716: Cut's and Fill's measure is the plan distance on gentle ground, to the bit; the straight-line
    /// one aimed at a steep face (or to a point up or down a wall); never less than the plan distance;
    /// and up or down a slope from the flat its reach falls as the slope steepens (no bulge).
    #[test]
    fn the_brush_measures_a_wall_in_3d() {
        for (plan, rise) in [(3.0f32, 0.0f32), (3.0, 2.9), (3.0, -3.0), (0.0, 0.0), (1.7, 1.0)] {
            assert_eq!(brush_distance(plan, rise, 0.0, true).to_bits(), plan.to_bits(), "{plan} {rise}");
        }
        assert_eq!(steepness(1.0), 0.0);
        assert_eq!(steepness(SPHERE_ANGLE.tan() + 1e-4), 1.0);
        assert_eq!(brush_distance(0.0, 4.0, 0.0, true), 4.0);
        assert_eq!(brush_distance(3.0, 0.0, 1.0, true), 3.0);
        assert!((brush_distance(3.0, 2.0, 1.0, true) - 13f32.sqrt()).abs() < 1e-6);
        let mut last = 1.0 / std::f32::consts::FRAC_PI_4.cos();
        for deg in 46..=89 {
            let a = (deg as f32).to_radians();
            let d = brush_distance(a.cos(), a.sin(), 0.0, true);
            let reach = 1.0 / d;
            assert!(reach <= last + 1e-6 && reach >= 1.0 - 1e-6 && d >= a.cos(), "{deg}: {reach}");
            last = reach;
        }
        assert!((brush_distance(70f32.to_radians().cos(), 70f32.to_radians().sin(), 0.0, true) - 1.0).abs() < 1e-6);
    }

    /// A ground with a 10 m face rising along x from x 0 to 2 (79 degrees), flat on either side.
    fn cliff() -> Shape {
        let mut s = Shape::flat(32.0, 0.5);
        let side = s.grid.side();
        for k in 0..side * side {
            let x = s.grid.point(k % side, k / side, 0.0).x;
            s.heights[k] = GROUND + 10.0 * (x / 2.0).clamp(0.0, 1.0);
        }
        s
    }

    /// #716: Cut aimed half way up a steep face takes the cells round its aim on the face, across it
    /// its radius each way, not the plan circle's stripe from the floor below to the top.
    #[test]
    fn a_cut_on_a_wall_takes_what_is_round_it() {
        let mut s = cliff();
        let rule = CutRule { radius: 3.0, falloff: 0.0, fill: false };
        let done = cut_on(&mut s, Vec2::new(1.0, 0.0), &rule, &[], &mut std::collections::HashSet::new());
        assert!(done.count > 0);
        let n = s.grid.cells as usize;
        let mids: Vec<Vec2> = (0..n * n).filter(|&c| s.holes[c]).map(|c| s.grid.origin + Vec2::new((c % n) as f32 + 0.5, (c / n) as f32 + 0.5) * 0.5).collect();
        // (on the face alone, the 2 cells along x whose middles are 1.25 m over and under the aim; across
        // it, 2.25 m each way, the sphere's 3 m less the rise)
        assert!(mids.iter().all(|m| m.x > 0.0 && m.x < 2.0), "{mids:?}");
        assert_eq!(mids.iter().map(|m| m.y).fold(f32::MIN, f32::max), 2.25);
        assert_eq!(mids.iter().map(|m| m.y).fold(f32::MAX, f32::min), -2.25);
        assert!(mids.iter().all(|m| (m.x - 1.0).abs() == 0.25), "{mids:?}");
        // (the plan circle took the floor and the top too, from x -2 to 4)
        let mut plan = Shape::flat(32.0, 0.5);
        let done = cut_brush(&mut plan, Vec3::new(1.0, GROUND, 0.0), &rule, false, None, &[], &mut std::collections::HashSet::new());
        assert!(done.count > 2 * mids.len());
    }

    /// #716's sixth round (the product owner's choice): the heights brushes, paint and Shade measure in
    /// plan on a steep face too, as before #716: a 3 m Raise, paint and Shade aimed half way up the test
    /// cliff move and paint every vertex within 3 m seen from above, the floor and the top too, by the
    /// weight of its plan distance, the same as on flat ground.
    #[test]
    fn a_heights_brush_on_a_wall_measures_in_plan() {
        let raise = Rule { brush: Brush::Raise, radius: 3.0, strength: 0.1, falloff: 0.5, goal: 0.0 };
        let (mut s, mut flat) = (cliff(), Shape::flat(32.0, 0.5));
        let (was, side) = (s.heights.clone(), s.grid.side());
        let aim = Vec2::new(1.0, 0.0);
        assert_eq!(brush(&mut s, aim, &raise), brush(&mut flat, aim, &raise));
        let moved = |k: usize| s.heights[k] - was[k];
        assert!((0..side * side).all(|k| (moved(k) - (flat.heights[k] - GROUND)).abs() < 1e-5), "the cliff's rises are the flat ground's");
        // (the floor 1.5 m out from the face's foot and the top 1.5 m in from its edge both moved, as far
        // as the middle's 2.5 m off in plan, though 5 m under and over it)
        let at = |x: f32| ((x + 16.0) / 0.5) as usize + 32 * side;
        assert!((moved(at(1.0)) - 0.1).abs() < 1e-5 && moved(at(-1.5)) > 0.01 && (moved(at(-1.5)) - moved(at(3.5))).abs() < 1e-5);
        let layers = |s: &Shape| vec![Layer { key: key(0), weights: vec![0.0; s.heights.len()] }, Layer { key: shade_key(), weights: vec![0.0; s.heights.len()] }];
        let (mut s, mut flat) = (cliff(), Shape::flat(32.0, 0.5));
        (s.paint, flat.paint) = (layers(&s), layers(&flat));
        for layer in [0, 1] {
            let rule = PaintRule { layer: Some(layer), radius: 3.0, amount: 0.5, falloff: 0.5 };
            assert_eq!(paint(&mut s, aim, &rule).expect("painted"), paint(&mut flat, aim, &rule).expect("painted"));
            // (#716's review: the aim's vertex took the stroke's amount, so it painted, and so did the
            // floor and the top 2.5 m off in plan)
            assert_eq!(s.paint[layer].weights[at(1.0)], 0.5, "layer {layer}");
            assert!(s.paint[layer].weights[at(-1.5)] > 0.0 && s.paint[layer].weights[at(3.5)] > 0.0, "layer {layer}");
        }
        assert!(s.paint.iter().zip(&flat.paint).all(|(a, b)| a.weights == b.weights));
    }

    /// #716: a ring's spoke is the radius to the bit on flat ground and across a face, and shorter up
    /// and down a steep one, where Cut's sphere meets it.
    #[test]
    fn the_ring_is_where_the_sphere_meets_the_ground() {
        let flat = Shape::flat(32.0, 0.5);
        for a in 0..16 {
            let a = a as f32 * 0.4;
            assert_eq!(rim(Vec3::new(0.3, GROUND, -1.0), Vec2::new(a.cos(), a.sin()), 3.7, Some(&flat), reach_of(&flat, Vec3::new(0.3, GROUND, -1.0), Footprint::Cut)), 3.7);
        }
        let s = cliff();
        let at = Vec3::new(1.0, GROUND + 5.0, 0.0);
        let r = reach_of(&s, at, Footprint::Cut);
        assert_eq!(r.share, 1.0);
        assert_eq!(rim(at, Vec2::Y, 3.0, Some(&s), r), 3.0);
        for dir in [Vec2::X, -Vec2::X] {
            let d = rim(at, dir, 3.0, Some(&s), r);
            // (the face rises 5 m a metre: the sphere meets it 3 m along it, 0.59 m off in plan)
            assert!((d - 3.0 / 26f32.sqrt()).abs() < 0.01, "{dir}: {d}");
        }
    }

    /// #716's review: a hole's heights are what the ground was as it was cut, so sculpting round it after
    /// leaves them behind; measured from or to them Fill reaches as before #716. Fill aimed over a hole or
    /// at its raised rim takes back what main took (all of it from the middle; from the rim, its plan
    /// circle's), and a Cut on a wall's own hole still measures as the wall's sphere.
    #[test]
    fn a_hole_measures_as_the_ground_was() {
        let rule = |fill| CutRule { radius: 3.0, falloff: 0.0, fill };
        let new = || std::collections::HashSet::new();
        for (rise, aim, back) in [(6.0, Vec2::ZERO, 112), (6.0, Vec2::new(3.25, 0.0), 36), (2.0, Vec2::new(3.25, 0.0), 36)] {
            let mut s = Shape::flat(32.0, 0.5);
            assert_eq!(cut_on(&mut s, Vec2::ZERO, &rule(false), &[], &mut new()).count, 112);
            // (the ground round it raised `rise` m, an 8 m hill's falloff, its leftovers kept)
            let side = s.grid.side();
            for k in 0..side * side {
                let (i, j) = (k % side, k / side);
                if s.on_ground(i, j) {
                    let p = s.grid.point(i, j, 0.0);
                    s.heights[k] = GROUND + rise * weight(Vec2::new(p.x, p.z).length(), 8.0, 0.5);
                }
            }
            assert_eq!(cut_on(&mut s, aim, &rule(true), &[], &mut new()).count, back, "{rise} {aim}");
        }
        // (a wall's own hole: a second frame of Cut aimed over it measures as the wall's sphere)
        let mut c = cliff();
        let first = cut_on(&mut c, Vec2::new(1.0, 0.0), &rule(false), &[], &mut new()).count;
        let at = on(&c, Vec2::new(1.0, 0.4));
        assert!(c.over_hole(at.x, at.z) && sphere_share(&c, at) == 1.0);
        let second = cut_brush(&mut c, at, &rule(false), false, None, &[], &mut new()).count;
        assert!(first > 0 && second < first, "{first} {second}");
    }

    /// #716's third review: a Fill's footprint is decided on its stroke's first frame. Held over a
    /// wall's own hole it fills as the wall's sphere from its second frame too, with its middle on the
    /// ground it put back; taken again each frame, the plan circle's column took a second hole higher up
    /// the face from there.
    #[test]
    fn a_fill_held_over_a_wall_keeps_its_footprint() {
        let mut s = cliff();
        let (low, high) = (Vec2::new(0.25, 0.0), Vec2::new(1.75, 0.0));
        let small = CutRule { radius: 1.0, falloff: 0.0, fill: false };
        let new = std::collections::HashSet::new;
        let cut_low = cut_on(&mut s, low, &small, &[], &mut new()).count;
        let cut_high = cut_on(&mut s, high, &small, &[], &mut new()).count;
        assert!(cut_low > 0 && cut_high > 0);
        let fill = CutRule { radius: 3.0, falloff: 0.0, fill: true };
        let held = |from_second: Option<bool>| {
            let mut t = s.clone();
            let at = on(&t, low);
            let first = cut_brush(&mut t, at, &fill, true, None, &[], &mut new()).count;
            let at = on(&t, low);
            let second = cut_brush(&mut t, at, &fill, from_second.unwrap_or(true), None, &[], &mut new()).count;
            (first, second)
        };
        assert_eq!(held(None), (cut_low, 0));
        // (decided again on the second frame, the middle on the ground: the plan circle takes the high hole)
        assert_eq!(held(Some(false)), (cut_low, cut_high));
    }

    /// #716's second review: a Cut held at a wall's foot or on its top, or dragged along its foot, takes
    /// the wall's cells round the aim on its first frame and none of its column after, though from its
    /// second frame its middle is over the hole the first cut (the line's slope still counts).
    #[test]
    fn a_cut_held_beside_a_wall_keeps_to_its_sphere() {
        let rule = CutRule { radius: 3.0, falloff: 0.0, fill: false };
        let n = 64;
        let face = |s: &Shape| (0..n * n).filter(|&c| s.holes[c] && (0.0..2.0).contains(&(s.grid.origin.x + ((c % n) as f32 + 0.5) * 0.5))).count();
        for aim in [Vec2::new(-1.0, 0.0), Vec2::new(3.0, 0.0)] {
            let mut s = cliff();
            let first = cut_on(&mut s, aim, &rule, &[], &mut std::collections::HashSet::new()).count;
            let on_face = face(&s);
            assert!(first > 0 && on_face > 0 && on_face < 24, "{aim}: {first} {on_face}");
            for _ in 0..3 {
                assert!(s.over_hole(aim.x, aim.y));
                cut_on(&mut s, aim, &rule, &[], &mut std::collections::HashSet::new());
            }
            assert_eq!(face(&s), on_face, "{aim}");
        }
        // (dragged 4 m along the foot, a quarter metre a frame: the face cells within the sphere of each aim)
        let mut s = cliff();
        for k in 0..16 {
            cut_on(&mut s, Vec2::new(-1.0, -2.0 + 0.25 * k as f32), &rule, &[], &mut std::collections::HashSet::new());
        }
        assert!(face(&s) <= 24, "{}", face(&s));
    }

    /// #716's seventh round: a Cut dragged along a wall's face, then a Fill dragged back along its path,
    /// puts every cell back. The tool's way: each frame the brush on the ground under the path (`on`, a
    /// hole's leftovers too), the Fill's footprint and the ground as it began (`began`) taken on its
    /// first frame. Measured from the ground now alone, its middle rode up the face on the heights it gave
    /// the cells it put back and left the floor's cells at the foot.
    #[test]
    fn a_fill_dragged_over_a_cut_puts_it_all_back() {
        let new = std::collections::HashSet::new;
        let mut left = vec![];
        for (x, radius) in [(0.25, 2.0), (0.5, 2.0), (1.0, 2.0), (1.5, 2.0), (2.25, 2.0), (0.5, 3.0), (2.25, 3.0)] {
            let mut s = cliff();
            let path = |k: usize| Vec2::new(x, -4.0 + 0.5 * k as f32);
            let cut = CutRule { radius, falloff: 0.0, fill: false };
            for k in 0..=16 {
                cut_on(&mut s, path(k), &cut, &[], &mut new());
            }
            let cut_cells = s.holes.iter().filter(|h| **h).count();
            let fill = CutRule { radius, falloff: 0.0, fill: true };
            for with_began in [false, true] {
                let mut t = s.clone();
                let from_hole = t.over_hole(path(0).x, path(0).y);
                let began = t.clone();
                for k in 0..=16 {
                    let at = on(&t, path(k));
                    cut_brush(&mut t, at, &fill, from_hole, with_began.then_some(&began), &[], &mut new());
                }
                left.push((x, radius, with_began, cut_cells, t.holes.iter().filter(|h| **h).count()));
            }
        }
        assert!(left.iter().filter(|l| l.2).all(|l| l.3 > 0 && l.4 == 0), "{left:?}");
        // (the ground now alone: 8 of 84 left dragged up the face by its foot, 2 of
        // 116 on the top by its edge, 5 of 94 with 3 m by the foot)
        let alone: Vec<usize> = left.iter().filter(|l| !l.2).map(|l| l.4).collect();
        assert_eq!(alone, [8, 0, 0, 0, 2, 5, 0], "{left:?}");
    }

    /// #716's second review: Fill from a steep raised rim (a 3 m hole, then Raise, 6 m at 4 m/s held 3 s
    /// over it at 15 frames a second: a rim 12 m up) puts back its plan circle's holes at once, as main
    /// did: 36 aimed at (3.25, 0), 26 at (3.75, 0); its ring is the plan circle.
    #[test]
    fn fill_from_a_steep_rim_takes_its_plan_circle() {
        for (x, back) in [(3.25, 36), (3.75, 26)] {
            let mut s = Shape::flat(32.0, 0.5);
            cut_on(&mut s, Vec2::ZERO, &CutRule { radius: 3.0, falloff: 0.0, fill: false }, &[], &mut std::collections::HashSet::new());
            let raise = Rule { brush: Brush::Raise, radius: 6.0, strength: 4.0 / 15.0, falloff: 0.5, goal: 0.0 };
            for _ in 0..45 {
                brush(&mut s, Vec2::ZERO, &raise);
            }
            let aim = on(&s, Vec2::new(x, 0.0));
            assert!(aim.y > GROUND + 5.0 && !s.over_hole(aim.x, aim.z));
            let done = cut_on(&mut s, Vec2::new(x, 0.0), &CutRule { radius: 3.0, falloff: 0.0, fill: true }, &[], &mut std::collections::HashSet::new());
            assert_eq!(done.count, back, "{x}");
            let r = reach_of(&s, aim, Footprint::Fill { from_hole: false });
            assert_eq!(rim(aim, -Vec2::X, 3.0, Some(&s), r), 3.0);
        }
    }

    /// #692: the brushes leave a hole's vertices alone (those on no cell left) and sculpt its rim's;
    /// Smooth evens the rim by its neighbours on the ground, not by a hole's leftover heights; the paint
    /// brush paints the rim and not the hole.
    #[test]
    fn the_brushes_leave_a_hole_alone() {
        let mut s = Shape::flat(16.0, 0.5);
        cut_on(&mut s, Vec2::ZERO, &cut_rule(false), &[], &mut std::collections::HashSet::new());
        let side = s.grid.side();
        let off: Vec<usize> = (0..side * side).filter(|&k| !s.on_ground(k % side, k / side)).collect();
        let rim: Vec<usize> = (0..side * side).filter(|&k| s.on_ground(k % side, k / side) && {
            let (i, j) = (k % side, k / side);
            [(i.wrapping_sub(1), j.wrapping_sub(1)), (i, j.wrapping_sub(1)), (i.wrapping_sub(1), j), (i, j)].into_iter().any(|(a, b)| s.hole(a, b))
        }).collect();
        assert!(!off.is_empty() && !rim.is_empty());
        for &k in &off {
            s.heights[k] = GROUND + 10.0;
        }
        brush(&mut s, Vec2::ZERO, &Rule { brush: Brush::Smooth, radius: 3.0, strength: 100.0, falloff: 0.0, goal: 0.0 });
        assert!(rim.iter().all(|&k| s.heights[k] == GROUND) && off.iter().all(|&k| s.heights[k] == GROUND + 10.0));
        brush(&mut s, Vec2::ZERO, &Rule { brush: Brush::Raise, radius: 3.0, strength: 0.5, falloff: 0.0, goal: 0.0 });
        assert!(rim.iter().all(|&k| s.heights[k] == GROUND + 0.5) && off.iter().all(|&k| s.heights[k] == GROUND + 10.0));
        s.paint = vec![Layer { key: key(1), weights: vec![0.0; side * side] }];
        paint(&mut s, Vec2::ZERO, &PaintRule { layer: Some(0), radius: 3.0, amount: 1.0, falloff: 0.0 }).expect("painted");
        assert!(rim.iter().all(|&k| s.paint[0].weights[k] == 1.0) && off.iter().all(|&k| s.paint[0].weights[k] == 0.0));
    }

    /// #692: a Cut stroke's step undone puts its cells back, redone takes them out again; a Fill's puts
    /// the heights it gave back with them; one of another ground is refused. Their words.
    #[test]
    fn holes_are_undone_and_redone() {
        let mut g = Ground { shape: Some(Shape::flat(16.0, 0.5)), ..default() };
        g.settle();
        let s = g.shape.as_mut().unwrap();
        let (n, side, grid) = (s.grid.cells as usize, s.grid.side(), s.grid);
        let whole = s.holes.clone();
        let cells = cut_on(s, Vec2::ZERO, &cut_rule(false), &[], &mut std::collections::HashSet::new()).cells.expect("cut");
        let cutout = s.holes.clone();
        let change = Change::Holes { grid, cells, before: cut(&whole, n, cells), after: cut(&cutout, n, cells), fill: false, heights: None };
        assert_eq!(change.word(), "cut");
        g.apply(&change, false).unwrap();
        assert!(g.shape.as_ref().unwrap().holes == whole && g.holed == Some(cells));
        g.apply(&change, true).unwrap();
        assert_eq!(g.shape.as_ref().unwrap().holes, cutout);
        // (Fill, its leftover heights given the floor's)
        let s = g.shape.as_mut().unwrap();
        for k in 0..side * side {
            if !s.on_ground(k % side, k / side) {
                s.heights[k] = GROUND + 2.0;
            }
        }
        let left = s.heights.clone();
        let done = cut_on(s, Vec2::ZERO, &cut_rule(true), &[], &mut std::collections::HashSet::new());
        let (cells, span) = (done.cells.expect("filled"), done.heights.expect("heights given"));
        let filled = s.heights.clone();
        let heights = Change::Heights { grid, span, before: cut(&left, side, span), after: cut(&filled, side, span) };
        let change = Change::Holes { grid, cells, before: cut(&cutout, n, cells), after: cut(&whole, n, cells), fill: true, heights: Some(Box::new(heights)) };
        assert_eq!(change.word(), "filling");
        g.apply(&change, false).unwrap();
        assert!(g.shape.as_ref().unwrap().holes == cutout && g.shape.as_ref().unwrap().heights == left);
        g.apply(&change, true).unwrap();
        assert!(g.shape.as_ref().unwrap().holes == whole && g.shape.as_ref().unwrap().heights == filled);
        g.shape = Some(Shape::flat(32.0, 0.5));
        assert!(g.apply(&change, false).is_err());
    }

    /// #692, the product owner's rule: what's placed over a hole isn't lifted, cut out before or after:
    /// not by the cut, nor by a sculpting of the rim round it, nor by the fill that gives heights under
    /// it; what stands on the rim beside it is lifted with it as anywhere.
    #[test]
    fn what_is_over_a_hole_stays_there() {
        let mut g = Ground { shape: Some(Shape::flat(16.0, 0.5)), remade: true, ..default() };
        g.settle();
        let (over, beside) = (Vec3::new(0.1, GROUND, 0.1), Vec3::new(3.0, GROUND, 0.0));
        let mut kept = std::collections::HashSet::new();
        let done = cut_on(g.shape.as_mut().unwrap(), Vec2::ZERO, &cut_rule(false), &[], &mut kept);
        g.touch_cells(done.cells.unwrap());
        assert_eq!(g.lifts(&[over, beside]), [None, None]);
        g.settle();
        let span = brush(g.shape.as_mut().unwrap(), Vec2::ZERO, &Rule { brush: Brush::Raise, radius: 4.0, strength: 0.3, falloff: 0.0, goal: 0.0 }).unwrap();
        g.touch(span);
        let lifts = g.lifts(&[over, beside]);
        assert!(lifts[0].is_none() && (lifts[1].unwrap() - 0.3).abs() < 1e-6, "{lifts:?}");
        g.settle();
        let done = cut_on(g.shape.as_mut().unwrap(), Vec2::ZERO, &cut_rule(true), &[], &mut kept);
        g.touch_cells(done.cells.unwrap());
        g.touch(done.heights.expect("the rim's raised height given"));
        assert_eq!(g.lifts(&[over]), [None]);
    }

    /// #692: Cut leaves the cells under a pool alone and counts them (a pool needs a bottom); a pool
    /// isn't poured over a hole (`bottomless`, which says how many cells are in the way).
    #[test]
    fn a_pool_keeps_its_bottom() {
        let mut s = Shape::flat(16.0, 0.5);
        let pool = Pool { key: LiquidKey { zone: "sdm_e13".into(), name: 1 }, lo: Vec2::splat(-1.0), hi: Vec2::splat(1.0), round: false, surface: GROUND,
                          depth: 1.5 };
        let mut kept = std::collections::HashSet::new();
        cut_on(&mut s, Vec2::ZERO, &cut_rule(false), std::slice::from_ref(&pool), &mut kept);
        assert_eq!(kept.len(), 16);
        assert!(!s.hole(16, 16) && !s.hole(14, 17) && s.hole(13, 16) && s.hole(16, 18));
        assert!(super::super::editor_pools::bottomless(&s, &pool).is_none());
        let beside = Pool { lo: Vec2::new(-1.5, -0.25), hi: Vec2::new(-1.1, 0.25), ..pool };
        let why = super::super::editor_pools::bottomless(&s, &beside).expect("over a hole");
        assert!(why.contains("2 cells under it are cut out"), "{why}");
    }

    /// #692: the drawing has no triangle for a cell cut out, and a piece cut out whole one of no size.
    #[test]
    fn a_hole_is_not_drawn() {
        let mut s = Shape::flat(16.0, 0.5);
        s.holes[16 * 32 + 16] = true;
        let idx = chunk_indices(&s, (0, 0));
        assert_eq!(idx.len(), (32 * 32 - 1) * 6);
        // (no triangle has the cell's far corner and its near one: its two triangles are gone)
        let (near, far) = ((16 * 33 + 16) as u32, (17 * 33 + 17) as u32);
        assert!(idx.chunks(3).all(|t| !(t.contains(&near) && t.contains(&(near + 1)) && t.contains(&(near + 33)))));
        assert!(idx.chunks(3).all(|t| !(t.contains(&far) && t.contains(&(far - 1)) && t.contains(&(far - 33)))));
        s.holes = vec![true; 32 * 32];
        assert_eq!(chunk_indices(&s, (0, 0)), [0, 0, 0]);
    }

    /// #692: the pointer over a hole finds where its ground was (`hole_hit`), from above and at a slant,
    /// the first along the ray; short of it, past the hole, or with no hole, nothing.
    #[test]
    fn the_pointer_finds_a_hole() {
        let mut s = Shape::flat(16.0, 0.5);
        assert!(hole_hit(&s, Vec3::new(0.1, 10.0, 0.1), Vec3::NEG_Y, 100.0).is_none());
        cut_on(&mut s, Vec2::ZERO, &cut_rule(false), &[], &mut std::collections::HashSet::new());
        let t = hole_hit(&s, Vec3::new(0.1, 10.0, 0.1), Vec3::NEG_Y, 100.0).expect("over the hole");
        assert!((t - (10.0 - GROUND)).abs() < 1e-4, "{t}");
        let dir = Vec3::new(1.0, -1.0, 0.0).normalize();
        let from = Vec3::new(-5.0, GROUND + 5.0, 0.2);
        let t = hole_hit(&s, from, dir, 100.0).expect("at a slant");
        assert!((from + dir * t - Vec3::new(0.0, GROUND, 0.2)).length() < 1e-3);
        assert!(hole_hit(&s, from, dir, t - 0.1).is_none());
        assert!(hole_hit(&s, Vec3::new(5.0, 10.0, 5.0), Vec3::NEG_Y, 100.0).is_none());
        assert!(hole_hit(&s, Vec3::new(0.0, 10.0, 0.0), -dir, 100.0).is_none());
    }

    /// The floor's plane with its hole: faces up, covers the plane less the ground (its area), and
    /// nothing of it is over the ground; its texture coordinates are the plane's.
    #[test]
    fn the_plane_has_a_hole_where_the_ground_is() {
        let s = Shape::flat(64.0, 0.5);
        let mesh = holed_plane(&s.grid);
        let (Some(VertexAttributeValues::Float32x3(pos)), Some(VertexAttributeValues::Float32x2(uv)), Some(Indices::U32(idx))) =
            (mesh.attribute(Mesh::ATTRIBUTE_POSITION), mesh.attribute(Mesh::ATTRIBUTE_UV_0), mesh.indices()) else { panic!("its attributes") };
        let mut area = 0.0;
        for t in idx.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(pos[t[k] as usize]));
            let n = (b - a).cross(c - a);
            assert!(n.y > 0.0);
            area += n.y * 0.5;
            let mid = (a + b + c) / 3.0;
            assert!(!s.grid.covers(mid.x, mid.z));
        }
        assert!((area - (FLOOR_SIZE * FLOOR_SIZE - 64.0 * 64.0)).abs() < 1e-2, "{area}");
        for (p, t) in pos.iter().zip(uv) {
            assert_eq!(*t, floor_uv(p[0], p[2]));
        }
        assert_eq!(floor_uv(-100.0, 100.0), [0.0, 1.0]);
    }

    /// BF_EDITOR_GROUND's words, as the module's notes give them.
    #[test]
    fn the_hook_words() {
        let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(Op::read("new", &a(&["128", "0.5"])), [Op::New(Some(128.0), Some(0.5))]);
        assert_eq!(Op::read("brush", &a(&["Flatten"])), [Op::Brush(Brush::Flatten)]);
        assert_eq!(Op::read("brush", &a(&["cut"])), [Op::Brush(Brush::Cut)]);
        assert_eq!(Op::read("brush", &a(&["fill"])), [Op::Brush(Brush::Fill)]);
        assert_eq!(Op::read("radius", &a(&["+"])), [Op::Radius(Amount::More)]);
        assert_eq!(Op::read("height", &a(&["-3"])), [Op::Height(Amount::To(-3.0))]);
        assert_eq!(Op::read("stroke", &a(&["0", "0", "4", "0", "2"])), [Op::Stroke { from: Some(Vec2::ZERO), to: Some(Vec2::new(4.0, 0.0)), secs: 2.0 }]);
        assert_eq!(Op::read("hold", &a(&["3"])), [Op::Stroke { from: None, to: None, secs: 3.0 }]);
        assert_eq!(Op::read("hold", &a(&["1", "2"])), [Op::Stroke { from: Some(Vec2::new(1.0, 2.0)), to: None, secs: HOOK_SECS }]);
        assert_eq!(Op::read("undo", &a(&["2"])), [Op::Undo(2)]);
        assert!(Op::read("fly", &[]).is_empty() && Op::read("stroke", &a(&["1"])).is_empty());
        assert_eq!(Op::read("paint", &a(&["e34:2"])), [Op::Paint("e34:2".into())]);
        assert_eq!(Op::read("erase", &[]), [Op::Erase]);
        assert!(Op::read("paint", &[]).is_empty());
        // (the pools', #186)
        assert_eq!(Op::read("liquid", &a(&["sdm_e13:lava"])), [Op::Liquid("sdm_e13:lava".into())]);
        assert_eq!(Op::read("pour", &a(&["-4", "-10", "4", "-6"])), [Op::Fill(Vec2::new(-4.0, -10.0), Vec2::new(4.0, -6.0))]);
        assert_eq!(Op::read("pick", &a(&["1", "2"])), [Op::PickPool(Vec2::new(1.0, 2.0))]);
        assert_eq!(Op::read("surface", &a(&["+"])), [Op::Surface(Amount::More)]);
        assert_eq!(Op::read("depth", &a(&["2.5"])), [Op::Depth(Amount::To(2.5))]);
        assert_eq!(Op::read("width", &a(&["-"])), [Op::Width(Amount::Less)]);
        assert_eq!(Op::read("length", &a(&["6"])), [Op::Length(Amount::To(6.0))]);
        assert_eq!(Op::read("round", &[]), [Op::Round(None)]);
        assert_eq!(Op::read("round", &a(&["0"])), [Op::Round(Some(false))]);
        assert_eq!(Op::read("dig", &[]), [Op::Dig]);
        assert_eq!(Op::read("drain", &[]), [Op::Drain]);
        assert!(Op::read("pour", &a(&["1", "2", "3"])).is_empty() && Op::read("pick", &[]).is_empty() && Op::read("liquid", &[]).is_empty());
        // (#714's rock)
        assert_eq!(Op::read("brush", &a(&["carve"])), [Op::Brush(Brush::Carve)]);
        assert_eq!(Op::read("brush", &a(&["rock"])), [Op::Brush(Brush::Rock)]);
        let p = Vec3::new(1.0, 2.0, 3.0);
        assert_eq!(Op::read("carve", &a(&["1", "2", "3", "1.5", "4"])), [Op::Rock { fill: false, from: p, to: p, radius: 1.5, strength: 4.0, secs: HOOK_SECS }]);
        assert_eq!(Op::read("rock", &a(&["1", "2", "3", "1.5", "4", "2"])), [Op::Rock { fill: true, from: p, to: p, radius: 1.5, strength: 4.0, secs: 2.0 }]);
        assert_eq!(Op::read("carve", &a(&["1", "2", "3", "4", "5", "6", "2", "8", "3"])),
                   [Op::Rock { fill: false, from: p, to: Vec3::new(4.0, 5.0, 6.0), radius: 2.0, strength: 8.0, secs: 3.0 }]);
        assert!(Op::read("carve", &a(&["1", "2", "3"])).is_empty() && Op::read("rock", &a(&["1", "2", "3", "4", "x"])).is_empty());
    }

    /// Texture `m` of e34's key.
    fn key(m: u32) -> PaintKey {
        PaintKey { zone: "e34".into(), material: m }
    }

    /// A ground 16 m at 0.5 m with a layer of each of these textures, no paint, and its middle vertex.
    fn with_layers(keys: &[u32]) -> (Shape, usize) {
        let mut s = Shape::flat(16.0, 0.5);
        s.paint = keys.iter().map(|&m| Layer { key: key(m), weights: vec![0.0; s.heights.len()] }).collect();
        let mid = 16 * s.grid.side() + 16;
        (s, mid)
    }

    /// Whether two weights are the same but for rounding.
    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-6
    }

    /// The paint brush: the texture it paints rises at its weight, all of it at most, the layers after
    /// it fall as much, none at least, those before it stay; nothing changes past its radius; Erase
    /// takes off every layer; the edge's vertices are painted; a ground with no layers takes nothing.
    #[test]
    fn the_paint_brush_paints_over_what_was() {
        let (mut s, mid) = with_layers(&[1, 2, 3]);
        for l in &mut s.paint {
            l.weights[mid] = 0.5;
        }
        let rule = |layer, amount| PaintRule { layer, radius: 2.0, amount, falloff: 0.0 };
        let Painted { span, layers } = paint(&mut s, Vec2::ZERO, &rule(Some(1), 0.3)).expect("painted");
        assert_eq!(layers, 0b110);
        let at = |s: &Shape, k: usize| s.paint.iter().map(|l| l.weights[k]).collect::<Vec<_>>();
        let w = at(&s, mid);
        assert!(close(w[0], 0.5) && close(w[1], 0.8) && close(w[2], 0.2), "{w:?}");
        assert!(span.0 .0 <= 16 && span.1 .0 >= 16 && span.0 .0 >= 12 && span.1 .0 <= 20, "{span:?}");
        // (3 m off: untouched)
        assert_eq!(at(&s, mid + 6), [0.0, 0.0, 0.0]);
        paint(&mut s, Vec2::ZERO, &rule(Some(1), 0.5));
        let w = at(&s, mid);
        assert!(close(w[0], 0.5) && w[1] == 1.0 && w[2] == 0.0, "{w:?}");
        // (the last layer has none left there: Erase changes the first two)
        assert_eq!(paint(&mut s, Vec2::ZERO, &rule(None, 0.25)).map(|p| p.layers), Some(0b011));
        let w = at(&s, mid);
        assert!(close(w[0], 0.25) && close(w[1], 0.75) && w[2] == 0.0, "{w:?}");
        let (mut s, _) = with_layers(&[1]);
        paint(&mut s, Vec2::new(-8.0, 0.0), &rule(Some(0), 1.0)).expect("painted");
        assert_eq!(s.paint[0].weights[16 * s.grid.side()], 1.0);
        assert!(paint(&mut Shape::flat(16.0, 0.5), Vec2::ZERO, &rule(None, 1.0)).is_none());
    }

    /// A paint stroke's step: a layer it began is in its after alone, one it left with no paint is taken
    /// off and is in its before alone; undone and redone, the layers come back in their order with their
    /// paint, and the drawing is told the layers changed; a stroke that changed nothing is no step.
    #[test]
    fn a_paint_stroke_is_undone_and_redone() {
        // (texture 1 painted at the middle; a stroke paints texture 2 over it, a layer it begins)
        let (mut s, mid) = with_layers(&[1]);
        s.paint[0].weights[mid] = 0.5;
        let mut g = Ground { shape: Some(s), ..default() };
        let s = g.shape.as_mut().unwrap();
        let was = s.paint.clone();
        s.paint.push(Layer { key: key(2), weights: vec![0.0; s.heights.len()] });
        let span = paint(s, Vec2::ZERO, &PaintRule { layer: Some(1), radius: 1.0, amount: 1.0, falloff: 0.0 }).map(|p| p.span);
        let (relayered, step) = paint_step(s, &was, span);
        let step = step.expect("a step");
        assert!(!relayered && s.paint.len() == 2 && s.paint[1].weights[mid] == 1.0);
        let painted = s.paint.clone();
        g.apply(&step, false).unwrap();
        assert_eq!(g.shape.as_ref().unwrap().paint, was);
        assert!(g.relayered && g.painted.is_some());
        g.apply(&step, true).unwrap();
        assert_eq!(g.shape.as_ref().unwrap().paint, painted);
        // (a stroke erases it all: both layers left with no paint are taken off)
        let s = g.shape.as_mut().unwrap();
        let was = s.paint.clone();
        let span = paint(s, Vec2::ZERO, &PaintRule { layer: None, radius: 1.0, amount: 1.0, falloff: 0.0 }).map(|p| p.span);
        let (relayered, step) = paint_step(s, &was, span);
        assert!(relayered && s.paint.is_empty());
        let step = step.expect("a step");
        g.relayered = false;
        g.apply(&step, false).unwrap();
        assert_eq!(g.shape.as_ref().unwrap().paint, painted);
        assert!(g.relayered);
        g.apply(&step, true).unwrap();
        assert!(g.shape.as_ref().unwrap().paint.is_empty());
        // (nothing painted: a layer begun and not painted is taken off, no step)
        let s = g.shape.as_mut().unwrap();
        s.paint.push(Layer { key: key(3), weights: vec![0.0; s.heights.len()] });
        let (relayered, step) = paint_step(s, &[], None);
        assert!(relayered && step.is_none() && s.paint.is_empty());
        // (another ground's step is refused)
        g.shape = Some(Shape::flat(32.0, 0.5));
        assert!(g.apply(&step_of(&painted), false).is_err());
    }

    /// A paint step over the whole of a 16 m ground at 0.5 m, from no layers to `layers`.
    fn step_of(layers: &[Layer]) -> Change {
        let grid = Shape::flat(16.0, 0.5).grid;
        let span = ((0, 0), (32, 32));
        Change::Paint { grid, span, before: vec![], after: layers.iter().map(|l| (l.key.clone(), l.weights.clone())).collect() }
    }

    /// The buttons follow the pick, each the edit shown at its place: sculpting's with Set height's two,
    /// painting's and erasing's without, pouring's the pool's (#186); the rows are the brushes, the
    /// liquids, Erase, then the textures (none of either before their lists are in).
    #[test]
    fn the_buttons_and_rows_follow_the_pick() {
        let sel = Selection::default();
        let mut g = Ground::default();
        let sculpt = options(&g, &sel);
        assert_eq!(sculpt.len(), 13);
        assert_eq!(sculpt[7].1, Op::Height(Amount::Less));
        assert_eq!(sculpt[12].1, Op::Remove);
        g.mode = Mode::Erase;
        let erase = options(&g, &sel);
        assert_eq!(erase.len(), 11);
        assert_eq!(erase[7].1, Op::Size(None));
        assert!(erase.iter().all(|o| !o.0.text.starts_with("Set height")));
        g.mode = Mode::Pool(LiquidKey { zone: "sdm_e13".into(), name: 1 });
        let pour = options(&g, &sel);
        assert_eq!(pour.len(), 13);
        assert_eq!(pour[2].1, Op::Surface(Amount::Less));
        assert_eq!(pour[12].1, Op::Drain);
        assert!(pour[2..].iter().all(|o| !o.0.on));
        let (painter, pourer) = (super::super::editor_paint::Painter::default(), Pourer::default());
        let lists = Lists { painter: &painter, pourer: &pourer };
        assert_eq!(row_op(0, lists), Some(Op::Brush(Brush::Raise)));
        // (#692: Cut and Fill after the five; #714: Carve and Fill rock after them, under "Caves", before the liquids)
        assert_eq!((row_op(5, lists), row_op(6, lists)), (Some(Op::Brush(Brush::Cut)), Some(Op::Brush(Brush::Fill))));
        assert_eq!((row_op(7, lists), row_op(8, lists)), (Some(Op::Brush(Brush::Carve)), Some(Op::Brush(Brush::Rock))));
        assert_eq!(FIRST_LIQUID_ROW, 9);
        assert_eq!(row_op(FIRST_LIQUID_ROW, lists), Some(Op::Erase));
        // (#705: Shade after Erase, before the textures)
        assert_eq!(row_op(FIRST_LIQUID_ROW + 1, lists), Some(Op::Shade));
        assert_eq!(row_op(FIRST_LIQUID_ROW + 2, lists), None);
        let r = rows(lists);
        assert_eq!(r.len(), FIRST_LIQUID_ROW + 2);
        assert_eq!((r[6].category.as_str(), r[7].category.as_str(), r[8].label.as_str()), ("Sculpt", "Caves", "Fill rock"));
        assert_eq!((r[BRUSHES.len()].label.as_str(), r[BRUSHES.len()].category.as_str()), ("Erase", "Paint"));
        assert_eq!((r[BRUSHES.len() + 1].label.as_str(), r[BRUSHES.len() + 1].category.as_str()), ("Shade", "Paint"));
        assert_eq!(Op::read("shade", &[]), [Op::Shade]);
    }

    /// #705: the shade's layer stays after the textures (a texture's layer begun later goes before it)
    /// and isn't one of MAX_LAYERS; a texture's brush leaves it, its own brush leaves the textures, and
    /// Erase takes it off with them; `check` holds a file's shade after its textures.
    #[test]
    fn the_shade_is_a_layer_of_its_own() {
        let mut g = Ground { shape: Some(Shape::flat(16.0, 0.5)), ..default() };
        let mut sel = Selection::default();
        let (player, mut status) = (Player::new(3), UsePanel::default());
        let mut say = Say { player: &player, status: &mut status, log: false };
        let path = Driver::Path { from: Some(Vec2::ZERO), to: None, secs: 1.0, t: 0.0 };
        g.mode = Mode::Paint(shade_key());
        start_stroke(&mut g, &mut sel, path, true, &mut say);
        g.stroke = None;
        for m in 0..MAX_LAYERS as u32 {
            g.mode = Mode::Paint(key(m));
            start_stroke(&mut g, &mut sel, path, true, &mut say);
            g.stroke = None;
        }
        let s = g.shape.as_mut().unwrap();
        assert_eq!(s.paint.len(), MAX_LAYERS + 1);
        assert!(is_shade(&s.paint[MAX_LAYERS].key) && s.paint[..MAX_LAYERS].iter().all(|l| !is_shade(&l.key)));
        assert!(check(s).is_ok());
        // (a ninth texture is refused, the shade aside)
        g.mode = Mode::Paint(key(99));
        start_stroke(&mut g, &mut sel, path, true, &mut say);
        assert!(g.stroke.is_none() && say.status.message.as_ref().is_some_and(|(w, _)| w.contains("at most")));
        let s = g.shape.as_mut().unwrap();
        let mid = 16 * s.grid.side() + 16;
        let rule = |layer| PaintRule { layer: Some(layer), radius: 2.0, amount: 0.5, falloff: 0.0 };
        paint(s, Vec2::ZERO, &rule(MAX_LAYERS)).expect("shaded");
        assert_eq!(s.paint[MAX_LAYERS].weights[mid], 0.5);
        assert!(s.paint[..MAX_LAYERS].iter().all(|l| l.weights[mid] == 0.0));
        paint(s, Vec2::ZERO, &rule(0)).expect("painted");
        assert_eq!((s.paint[0].weights[mid], s.paint[MAX_LAYERS].weights[mid]), (0.5, 0.5));
        paint(s, Vec2::ZERO, &PaintRule { layer: None, radius: 2.0, amount: 0.25, falloff: 0.0 }).expect("erased");
        assert_eq!((s.paint[0].weights[mid], s.paint[MAX_LAYERS].weights[mid]), (0.25, 0.25));
        let mut wrong = s.clone();
        wrong.paint.swap(0, MAX_LAYERS);
        assert!(check(&wrong).is_err());
    }

    /// #705's review (the product owner's): the shade's brush, however long it's held, leaves its
    /// falloff as the shade's edge, each vertex shaded at most as much as the brush's weight there,
    /// where a texture's brush fills its radius to the rim; held again where it was it adds nothing, and
    /// nearer a vertex it shades it more. Erase still takes it off.
    #[test]
    fn the_shade_keeps_the_brushs_soft_edge() {
        let mut s = Shape::flat(16.0, 0.5);
        let n = s.heights.len();
        s.paint = vec![Layer { key: key(0), weights: vec![0.0; n] }, Layer { key: shade_key(), weights: vec![0.0; n] }];
        let side = s.grid.side();
        // (the vertex at the middle, and the one 1.5 m out along x: half way down a 2 m brush's falloff
        // of 0.5, `weight` 0.5 there)
        let (mid, out) = (16 * side + 16, 16 * side + 19);
        let rule = |layer| PaintRule { layer: Some(layer), radius: 2.0, amount: 10.0, falloff: 0.5 };
        paint(&mut s, Vec2::ZERO, &rule(1)).expect("shaded");
        paint(&mut s, Vec2::ZERO, &rule(0)).expect("painted");
        let half = s.paint[1].weights[out];
        assert!(s.paint[1].weights[mid] == 1.0 && (half - 0.5).abs() < 1e-6, "{half}");
        assert_eq!((s.paint[0].weights[mid], s.paint[0].weights[out]), (1.0, 1.0));
        assert!(paint(&mut s, Vec2::ZERO, &rule(1)).is_none_or(|p| p.layers & 2 == 0));
        assert_eq!(s.paint[1].weights[out], half);
        paint(&mut s, Vec2::new(1.0, 0.0), &rule(1)).expect("shaded nearer");
        assert_eq!(s.paint[1].weights[out], 1.0);
        paint(&mut s, Vec2::ZERO, &PaintRule { layer: None, radius: 2.0, amount: 0.25, falloff: 0.0 }).expect("erased");
        assert_eq!((s.paint[0].weights[out], s.paint[1].weights[out]), (0.75, 0.75));
    }

    /// #705's review: in a stroke the shade at a vertex goes up to the most weight the stroke's brush has
    /// had there, so the brush gone on past it still adds to it, where its frames alone stop at a frame's
    /// weight; and no further than that most, so the stroke's edge is its brush's falloff.
    #[test]
    fn a_shade_stroke_shades_up_to_the_most_its_brush_had() {
        let mut s = Shape::flat(16.0, 0.5);
        let n = s.heights.len();
        s.paint = vec![Layer { key: shade_key(), weights: vec![0.0; n] }];
        let mut alone = s.clone();
        let side = s.grid.side();
        // (the vertex at the middle and the one 3 m out along x)
        let (mid, edge) = (16 * side + 16, 16 * side + 22);
        let rule = PaintRule { layer: Some(0), radius: 2.0, amount: 0.5, falloff: 0.5 };
        let mut had = vec![0.0; n];
        // (the brush at the middle, then held 1.5 m on: its weight 0.5 at both vertices there)
        for x in [0.0, 1.5, 1.5, 1.5] {
            stroke_paint(&mut s, Vec2::new(x, 0.0), &rule, Some(&mut had));
            paint(&mut alone, Vec2::new(x, 0.0), &rule);
        }
        let near = |a: f32, b: f32| (a - b).abs() < 1e-6;
        let (w, a) = (&s.paint[0].weights, &alone.paint[0].weights);
        assert!(near(w[mid], 1.0) && near(a[mid], 0.5), "{} {}", w[mid], a[mid]);
        assert!(near(w[edge], 0.5) && w[edge] == had[edge] && near(a[edge], 0.5), "{} {}", w[edge], a[edge]);
        assert_eq!(had[mid], 1.0);
    }

    /// #714: the heights brushes leave the corners of the volume ground's cells alone, and Cut leaves
    /// its cells whole; elsewhere they work as before.
    #[test]
    fn the_brushes_leave_the_rock_alone() {
        let mut s = Shape::flat(16.0, 0.5);
        let rule = super::super::editor_volume::Rule { fill: false, radius: 1.0, amount: 0.5, falloff: 0.5 };
        let was = s.volume.snapshot();
        for _ in 0..4 {
            super::super::editor_volume::brush(&mut s, &was, Vec3::new(0.0, GROUND, 0.0), &rule);
        }
        let (i, j) = s.grid.cell_at(0.1, 0.1).unwrap();
        assert!(s.taken(i, j) && s.frozen(i, j) && !s.shown(i, j));
        let side = s.grid.side();
        let before = s.heights.clone();
        brush(&mut s, Vec2::ZERO, &Rule { brush: Brush::Raise, radius: 6.0, strength: 1.0, falloff: 0.0, goal: 0.0 });
        assert_eq!(s.heights[j * side + i], before[j * side + i], "a taken cell's corner");
        let (fi, fj) = s.grid.cell_at(5.6, 0.1).unwrap();
        assert!(!s.frozen(fi, fj) && s.heights[fj * side + fi] > before[fj * side + fi], "out of the rock it raised");
        let mut kept = std::collections::HashSet::new();
        // (#716: on the ground there, as the pointer aims; the cell under the middle is one Cut takes, but
        // the rock's)
        let done = cut_on(&mut s, Vec2::new(0.1, 0.1), &CutRule { radius: 0.3, falloff: 0.0, fill: false }, &[], &mut kept);
        assert!(!s.hole(i, j) && done.count == 0, "Cut leaves the rock's cell whole");
    }

    /// #716 with #714's caves (`measured_from`): Cut aimed at a cave's floor inside a plateau measures from
    /// the plateau's top over it, so it takes the top's cells round the aim, its plan circle, and leaves
    /// the rock's whole; from the floor itself the top, 7.5 m up, was out of reach of a 5 m Cut and it
    /// took nothing.
    /// On the heights, and on a ground with no rock, the pointer's point is kept as it is.
    #[test]
    fn a_cut_aimed_at_the_rock_measures_from_the_top() {
        let mut s = Shape::flat(32.0, 0.5);
        let side = s.grid.side();
        for k in 0..side * side {
            let p = s.grid.point(k % side, k / side, 0.0);
            if p.x.abs() <= 6.0 && p.z.abs() <= 6.0 {
                s.heights[k] = GROUND + 8.0;
            }
        }
        let floor = Vec3::new(0.1, GROUND + 0.5, 0.1);
        assert_eq!(measured_from(&s, floor), floor, "no rock: the point as it is");
        let rule = super::super::editor_volume::Rule { fill: false, radius: 1.0, amount: 0.5, falloff: 0.5 };
        let was = s.volume.snapshot();
        for _ in 0..4 {
            super::super::editor_volume::brush(&mut s, &was, Vec3::new(0.0, GROUND + 1.0, 0.0), &rule);
        }
        let (i, j) = s.grid.cell_at(0.1, 0.1).unwrap();
        assert!(s.taken(i, j), "the cave's cell is the rock's");
        let top = Vec3::new(0.1, GROUND + 8.0, 0.1);
        assert_eq!(measured_from(&s, floor), top);
        assert_eq!(measured_from(&s, on(&s, Vec2::new(3.3, -2.1))), on(&s, Vec2::new(3.3, -2.1)), "on the heights: as it is");
        let cut = CutRule { radius: 5.0, falloff: 0.0, fill: false };
        let mut from_floor = s.clone();
        assert_eq!(cut_brush(&mut from_floor, floor, &cut, false, None, &[], &mut Default::default()).count, 0);
        let aim = measured_from(&s, floor);
        let done = cut_brush(&mut s, aim, &cut, false, None, &[], &mut Default::default());
        let n = s.grid.cells as usize;
        let mid = |c: usize| s.grid.origin + Vec2::new((c % n) as f32 + 0.5, (c / n) as f32 + 0.5) * 0.5;
        let holes: Vec<usize> = (0..n * n).filter(|&c| s.holes[c]).collect();
        // (the plan circle's cells on the top, but the rock's: the cave's columns, 5 m across)
        let circle: Vec<usize> = (0..n * n).filter(|&c| mid(c).distance(top.xz()) < 5.0 && !from_floor.taken(c % n, c / n)).collect();
        assert!(done.count > 150 && holes == circle, "{} of {}", done.count, circle.len());
    }

    /// #714, the PO's cap: Carve and Fill rock go to 12 m (ROCK_RADIUS), the heights brushes to 24 m; a
    /// larger radius kept from a heights brush shows and acts as 12 m for the rock's, the buttons step from
    /// that, and the hooks' radius is held to it.
    #[test]
    fn the_rock_brushes_go_to_12_m() {
        let (painter, pourer) = (super::super::editor_paint::Painter::default(), Pourer::default());
        let lists = Lists { painter: &painter, pourer: &pourer };
        let (player, mut status, mut sel) = (Player::new(0), UsePanel::default(), Selection::default());
        let mut say = Say { player: &player, status: &mut status, log: false };
        let mut g = Ground::default();
        apply(Op::Radius(Amount::To(30.0)), &mut g, &mut sel, true, lists, &mut say);
        assert_eq!((g.radius, radius_of(&g)), (24.0, 24.0), "Raise's own range");
        apply(Op::Brush(Brush::Carve), &mut g, &mut sel, true, lists, &mut say);
        assert_eq!((g.radius, radius_of(&g)), (24.0, ROCK_RADIUS), "kept, shown as 12 m");
        assert!(say.status.message.as_ref().is_some_and(|m| m.0.contains("12.0 m")), "{:?}", say.status.message);
        apply(Op::Radius(Amount::More), &mut g, &mut sel, true, lists, &mut say);
        assert_eq!(g.radius, ROCK_RADIUS);
        apply(Op::Radius(Amount::Less), &mut g, &mut sel, true, lists, &mut say);
        assert_eq!(g.radius, ROCK_RADIUS / RADIUS_STEP, "a step down from the 12 m shown");
        apply(Op::Brush(Brush::Raise), &mut g, &mut sel, true, lists, &mut say);
        assert_eq!(radius_of(&g), ROCK_RADIUS / RADIUS_STEP);
        apply(Op::Brush(Brush::Rock), &mut g, &mut sel, true, lists, &mut say);
        apply(Op::Radius(Amount::To(20.0)), &mut g, &mut sel, true, lists, &mut say);
        assert_eq!(g.radius, ROCK_RADIUS);
        g.brush = Brush::Raise;
        let (p, q) = (Vec3::ZERO, Vec3::X);
        apply(Op::Rock { fill: false, from: p, to: q, radius: 20.0, strength: 2.0, secs: 1.0 }, &mut g, &mut sel, false, lists, &mut say);
        assert_eq!((g.brush, g.radius), (Brush::Carve, ROCK_RADIUS), "the hook's stroke");
    }

    /// Every size has a spacing within MAX_CELLS, and the first ground's is one; a flat ground of each at
    /// its finest such spacing is one `check` takes (#693: those past the floor's 200 m plane too), the
    /// biggest sizes at 1, 2 and 4 m the cap's own; one reaching past the biggest ground is refused.
    #[test]
    fn every_size_fits() {
        for size in SIZES {
            let finest = SPACINGS.iter().copied().find(|sp| size / sp <= MAX_CELLS as f32);
            let sp = finest.unwrap_or_else(|| panic!("{size} m has no spacing within {MAX_CELLS} cells"));
            assert_eq!(check(&Shape::flat(size, sp)), Ok(()), "{size} m at {sp} m");
        }
        assert!(SIZES[START_SIZE] / SPACINGS[START_SPACING] <= MAX_CELLS as f32);
        assert_eq!([(256.0, 1.0), (512.0, 2.0), (1024.0, 4.0)].map(|(s, sp)| Shape::flat(s, sp).grid.cells), [MAX_CELLS; 3]);
        assert_eq!(MAX_HALF, 512.0);
        let mut far = Shape::flat(16.0, 0.5);
        far.grid.origin = Vec2::new(MAX_HALF - 8.0, -8.0);
        assert!(check(&far).unwrap_err().contains("too far"));
    }

    /// The plane's area and that none of it is over `grid` (a triangle's middle on it), and that its
    /// texture coordinates are the plane's (`floor_uv`): the sum of its triangles' areas seen from above.
    fn plane_area(mesh: &Mesh, grid: &GroundGrid) -> f32 {
        let (Some(VertexAttributeValues::Float32x3(pos)), Some(VertexAttributeValues::Float32x2(uv)), Some(Indices::U32(idx))) =
            (mesh.attribute(Mesh::ATTRIBUTE_POSITION), mesh.attribute(Mesh::ATTRIBUTE_UV_0), mesh.indices()) else { panic!("its attributes") };
        let mut area = 0.0;
        for t in idx.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(pos[t[k] as usize]));
            let n = (b - a).cross(c - a);
            assert!(n.y > 0.0);
            area += n.y * 0.5;
            let mid = (a + b + c) / 3.0;
            assert!(!grid.covers(mid.x, mid.z));
        }
        for (p, t) in pos.iter().zip(uv) {
            assert_eq!(*t, floor_uv(p[0], p[2]));
        }
        area
    }

    /// #693: round a ground bigger than the floor's 200 m plane the plane goes on, as far past the
    /// ground's edge as the map's own fog for its size ends (`plane_half`), on every side, none of it over
    /// the ground, its box (`draw_ground` puts it on the plane's entity) as wide; round one on the plane
    /// (192 m, today's biggest) it's the plane's own size, and so is its box, the 200 m plane's.
    #[test]
    fn the_plane_goes_on_round_a_bigger_ground() {
        for (size, spacing) in [(256.0, 1.0), (512.0, 2.0), (1024.0, 4.0)] {
            let s = Shape::flat(size, spacing);
            let half = plane_half(&s.grid);
            let fog = super::super::editor_fog::ground_fog(Some(size));
            assert_eq!(half, size * 0.5 + fog.end, "{size} m");
            let plane = holed_plane(&s.grid);
            let area = plane_area(&plane, &s.grid);
            let want = (2.0 * half).powi(2) - size * size;
            assert!((area - want).abs() < want * 1e-5, "{size} m: {area} against {want}");
            assert_eq!(plane.compute_aabb().map(|b| Vec3::from(b.half_extents)), Some(Vec3::new(half, 0.0, half)), "{size} m");
        }
        let own = Plane3d::default().mesh().size(FLOOR_SIZE, FLOOR_SIZE).build().compute_aabb();
        for (size, spacing) in [(16.0, 0.5), (192.0, 1.0)] {
            let s = Shape::flat(size, spacing);
            assert_eq!(plane_half(&s.grid), FLOOR_SIZE * 0.5, "{size} m");
            assert_eq!(holed_plane(&s.grid).compute_aabb(), own, "{size} m");
        }
    }
}
