//! A ship with rooms inside as it is made ready for a map, once for all of its kind that stand there (#1016). What is alike for both
//! ships is here; play_troop_ship.rs (the Atlas, #983) and play_phoenix.rs (#982) each put their own together with it, and play_ships.rs
//! stands them on the map.
//!
//!  - **Built** (`Model::build`, `Looks`, `Built`): read from the player's own files and put together, away from the game's assets, as it
//!    takes a sixth to half a second and the map editor goes on meanwhile (`Kit::begin`: a thread of its own). The editor's picture
//!    of a ship is made from the same (play_thumbs_build.rs).
//!  - **The kit** (`Kit`): what was built, handed to the game's assets once, on an entity of its own that goes with the map. Every ship of the
//!    kind has its meshes and, outside, its materials. What is lit by a room's lamps has a material a ship, as those are where the ship is.
//!  - **How it is drawn**: outside by the map's own lights, as a level draws a placed object (LU_GEOSET, the light-usage of the levels' own
//!    troop ships); inside by the lamps of the room it is in (`Light`). The furniture (`Looks::furniture`) is the game's own props, read
//!    from other levels' archives by the loader made for the hummer's cab (#984, bf/props.rs), put together into a mesh a room and material,
//!    each drawn as the levels draw it (the screens scroll by the liquids' clock). One that can't be read is said in the log and left out.
//!  - **What of it is more than a picture on its hull** (#982): what is to move by itself (`Piece`: the Phoenix's guns), its engines (`Body::jets`,
//!    drawn by play_ship_jets.rs), and what is left of it when it is brought down (`Wreck`, play_ship_wreck.rs).
//!  - **Its ramp** (`Gangway`): parts that are made once too, and only put elsewhere as it turns (#1043).

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Mutex;

use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::Face as Side;
use bf_viewer::bf::hash::h;
use bf_viewer::bf::level::LU_GEOSET;
use bf_viewer::level_scene::{indoor_lit, liquid_materials, material, Lamps, LevelMaterial, LiquidMaterial};
use bf_viewer::ship_rooms::clip::{fan, Vertex};
use bf_viewer::ship_rooms::furniture::Furniture;
use bf_viewer::ship_rooms::jets::Jets;
use bf_viewer::ship_rooms::ramp::Ramp;
use bf_viewer::ship_rooms::walls::Face;
use bf_viewer::ship_rooms::{Lamp, Sheet};

use super::ships::{Indoor, Shade};
use super::*;

/// The plain dark grey of a ship's ribs, dash and frames (linear). The designs'.
pub(super) const DARK: LinearRgba = LinearRgba::rgb(0.035, 0.04, 0.045);
/// The plain yellow of painted edges and rails (linear). The designs'.
pub(super) const HAZARD: LinearRgba = LinearRgba::rgb(0.5, 0.33, 0.03);
/// The plain grey of bare steel (linear): the lips of the Atlas's lift jets, the bars and the rods of the Phoenix's ramp. The designs'.
pub(super) const STEEL: LinearRgba = LinearRgba::rgb(0.25, 0.27, 0.30);
/// The materials of the lit faces of the lamps' fixtures, those of theirs without a picture: the ceilings' and the wall lamp's.
const LAMP_FACES: [u32; 2] = [0xF30B_D4A8, 0xED25_FE6A];
/// What that face is drawn with: a warm white that takes no light (linear). The designs', and as the hummer's cab has it (#984).
const LAMP_LIGHT: LinearRgba = LinearRgba::rgb(1.0, 0.93, 0.8);

/// The number of the ships' designs, to be raised with a change to how one looks from outside: the editor keeps its pictures of them on the disk by it
/// (play_thumbs.rs `disk_file`). 4 for the Phoenix ramp and gear (#1043), 5 for its ramp as it was designed and the bed for that in the belly, 6 for its
/// taller windows.
pub(super) const DESIGN: u32 = 6;
/// What a map file has a ship from (`Model::word` is its name there): Reloaded, whose own the ships are. The capital ship has the same (#1022).
pub(super) const SOURCE: &str = "reloaded";

/// The ships there are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Model {
    /// the troop ship with rooms (#983, play_troop_ship.rs)
    Atlas,
    /// the wreck of e40 and e06 made whole (#982, play_phoenix.rs)
    Phoenix,
}

impl Model {
    /// All of them, in the order of the map editor's list.
    pub(super) const ALL: [Model; 2] = [Model::Atlas, Model::Phoenix];

    /// Its name, the product owner's: in the log and in what the editor says; in lower case (`word`) in a map file.
    pub(super) fn name(self) -> &'static str {
        match self {
            Model::Atlas => "Atlas",
            Model::Phoenix => "Phoenix",
        }
    }

    /// What the map editor's list calls it (#1016).
    pub(super) fn title(self) -> &'static str {
        match self {
            Model::Atlas => "Atlas troop ship",
            Model::Phoenix => "Phoenix",
        }
    }

    /// Its name as a map file has it.
    pub(super) fn word(self) -> String {
        self.name().to_ascii_lowercase()
    }

    /// The ship a map file means by `word`, whatever its case; None for one this version doesn't have.
    pub(super) fn of_word(word: &str) -> Option<Model> {
        Model::ALL.into_iter().find(|m| m.name().eq_ignore_ascii_case(word))
    }

    /// Its number in the map editor's list and among its pictures: its word's hash, as everything there goes by hashes.
    pub(super) fn key(self) -> u32 {
        h(&self.word())
    }

    /// The ship whose number is `key`; None for a number that is another thing's.
    pub(super) fn of_key(key: u32) -> Option<Model> {
        Model::ALL.into_iter().find(|m| m.key() == key)
    }

    /// The seats in it, the pilot's first (the library's list, which its chairs are put down by): who sits in them is play_ship_seats.rs's.
    pub(super) fn seats(self) -> &'static [bf_viewer::ship_rooms::seats::Seat] {
        match self {
            Model::Atlas => &bf_viewer::troop_ship::props::SEATS,
            Model::Phoenix => &bf_viewer::phoenix::props::SEATS,
        }
    }

    /// How long it is from nose to tail (m), for the editor's list; what the editor keeps a copy clear of it by, and what of a map file it takes
    /// for being in it or by it.
    pub(super) fn long(self) -> f32 {
        match self {
            Model::Atlas => 54.0,
            Model::Phoenix => 35.2,
        }
    }

    /// The ship built out of the archives in `dir`, `base` as `Game::scenery_base` gives it; with its wreck, if it has one, where something is
    /// to bring it down (`falls`). Blocks while they are read. An error says what is missing.
    pub(super) fn build(self, base: Game, dir: &Path, falls: bool) -> Result<Built, String> {
        match self {
            Model::Atlas => troop_ship::build(base, dir),
            Model::Phoenix => phoenix::build(base, dir, falls),
        }
    }
}

/// What lights a part of a ship.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Light {
    /// the map's own lights; `indoor`: those that a level's indoor scenery has
    Map { indoor: bool },
    /// the lamps of one of its rooms, by its place among those that are lit by themselves
    Room(usize),
}

/// What a part of a ship is drawn with, and what lights it.
#[derive(Clone)]
pub(super) struct Look {
    pub(super) base: StandardMaterial,
    pub(super) light: Light,
}

/// A part of a ship as it is drawn, in the ship's frame.
pub(super) struct Part {
    pub(super) mesh: Mesh,
    pub(super) look: Look,
}

/// A piece of a ship that is to move by itself, as its guns are: an entity of its own under the ship's, with what is drawn of it under that.
/// The guns, the legs and the wheel doors are outside, the Atlas's inner door leaves inside. `P` is a part as the ship's others are at the
/// time (`Built::parts`, `Stock::parts`).
pub(super) struct Piece<P> {
    /// the entity's name
    pub(super) name: &'static str,
    /// where it is in the ship's frame, about the point it turns on
    pub(super) at: Transform,
    pub(super) parts: Vec<P>,
}

/// What takes a ship's place when it is brought down (play_ship_wreck.rs), its parts as a `Piece`'s.
pub(super) struct Wreck<P> {
    /// what is drawn of it, and what it stops, with the world materials, both in its own frame
    pub(super) parts: Vec<P>,
    pub(super) solid: Vec<([Vec3; 3], u8)>,
    /// where it lies of a ship that comes down at (x, z) with its nose toward so far (rad), on the ground that the last gives
    pub(super) lies: fn(Vec2, f32, &dyn Fn(Vec2) -> f32) -> Transform,
}

/// A ship's ramp, let down until its foot is on the ground: each ship's own. Everything of it is in the ship's frame, turned `down` (rad)
/// from where it is shut or level.
pub(super) trait Gangway: Send + Sync {
    /// How far it is turned down at the least for people to get up it, and at the most.
    fn turns(&self) -> (f32, f32);
    /// Its foot, which is to meet the ground.
    fn foot(&self, down: f32) -> Vec3;
    /// Where each of its parts is (`Built::ramp`), in their order.
    fn poses(&self, down: f32) -> Vec<Transform>;
    /// What it stops, with its world material.
    fn solid(&self, down: f32) -> Vec<([Vec3; 3], u8)>;
    /// What it has for people alone: what keeps them out of its sides and leads them up it.
    fn walls(&self, down: f32) -> Vec<([Vec3; 3], u8)>;
    /// What the AI has to know of it when the ship stands at `ship`.
    fn way_round(&self, down: f32, ship: Transform) -> Option<Ramp>;
}

/// What the game has of a ship besides its picture, in the ship's frame.
pub(super) struct Body {
    /// what it stops, and what holds people alone, its ramp's left out, with their world materials
    pub(super) solid: Vec<([Vec3; 3], u8)>,
    pub(super) blocker: Vec<([Vec3; 3], u8)>,
    pub(super) ramp: Box<dyn Gangway>,
    /// what it stands on, and how high the ground is there (y)
    pub(super) feet: Vec<Vec3>,
    pub(super) sole: f32,
    /// its lamps, each in one of its `rooms` that are lit by themselves, and the rest of its light
    pub(super) lamps: Vec<Lamp<usize>>,
    pub(super) rooms: usize,
    pub(super) indoor: Indoor,
    /// the light of its own that its outside gives off, for a ship that has some
    pub(super) shade: Option<Shade>,
    /// its jets (play_ship_jets.rs); None for one whose engines show nothing yet
    pub(super) jets: Option<&'static Jets>,
    /// how high over the place where it would stand it hangs (m): 0 but with the test hook for the engines (`ship_jets::Stage`), which has it
    /// there (`Yard::unpack`)
    pub(super) hangs: f32,
}

/// A ship built from the player's files, before any of it is among the game's assets. What of it has a picture has that by its number in
/// `images`, which the game's own assets don't know (`Kit::unpack`).
pub(super) struct Built {
    /// what is drawn, but for the ramp
    pub(super) parts: Vec<Part>,
    /// the ramp's parts, as many as it has places for (`Gangway::poses`, `Looks::built`)
    pub(super) ramp: Vec<Part>,
    pub(super) pieces: Vec<Piece<Part>>,
    /// None for a ship that has none, and where nothing is to bring it down (`Model::build`)
    pub(super) wreck: Option<Wreck<Part>>,
    /// the furniture's screens: each one's mesh and the passes it is drawn in, by their number in `liquids`
    screens: Vec<(Mesh, Vec<AssetId<LiquidMaterial>>)>,
    liquids: Vec<(AssetId<LiquidMaterial>, LiquidMaterial)>,
    pub(super) images: Vec<(AssetId<Image>, Image)>,
    pub(super) body: Body,
    /// what the log says about it
    pub(super) said: Vec<String>,
}

/// What one of a ship's finishes is drawn with: one of the game's materials, its picture as that has it or in this tint (linear, 1 and
/// white as it is), or a plain colour.
#[derive(Clone, Copy, Debug)]
pub(super) enum Picture {
    Game(u32, Option<LinearRgba>),
    Plain(LinearRgba),
}

/// What of a ship is drawn, as its own module puts it together: the files its materials are read from, stores to make them in that are
/// none of the game's, and what there is so far. `R` is the ship's rooms.
pub(super) struct Looks<R> {
    game: Game,
    /// the rooms that are lit by themselves, in the order that `Light::Room` goes by
    rooms: Vec<R>,
    materials: Assets<LevelMaterial>,
    images: Assets<Image>,
    liquids: Assets<LiquidMaterial>,
    made: HashMap<u32, Handle<LevelMaterial>>,
    pub(super) parts: Vec<Part>,
    pub(super) ramp: Vec<Part>,
    pub(super) pieces: Vec<Piece<Part>>,
    pub(super) wreck: Option<Wreck<Part>>,
    pub(super) screens: Vec<(Mesh, Vec<Handle<LiquidMaterial>>)>,
}

impl<R: Copy + PartialEq> Looks<R> {
    /// Nothing yet of a ship that is read from `game` and has these rooms with a light of their own.
    pub(super) fn new(game: Game, rooms: &[R]) -> Self {
        Looks { game, rooms: rooms.to_vec(), materials: default(), images: default(), liquids: default(), made: default(), parts: vec![], ramp: vec![], pieces: vec![], wreck: None,
                screens: vec![] }
    }

    /// A room's place among those with a light of their own; the first one's for a room that isn't among them.
    fn place(&self, room: R) -> usize {
        self.rooms.iter().position(|r| *r == room).unwrap_or(0)
    }

    /// What lights a part in `room`, or outside (None) by the map's outdoor lights.
    fn light(&self, room: Option<R>) -> Light {
        room.map_or(Light::Map { indoor: false }, |r| Light::Room(self.place(r)))
    }

    /// The game's material `id` as the levels draw it (`level_scene::material`), without its light.
    fn of(&mut self, id: u32) -> StandardMaterial {
        let made = material(&mut self.game, &mut self.images, &mut self.materials, &Lamps::default(), &mut self.made, id, false, true);
        self.materials.get(&made).map(|m| m.base.clone()).unwrap_or_default()
    }

    /// What the game's mesh `sheets` are drawn with: lit by the lamps of `room`, or outside (None) by the map's lights, each geoset by the
    /// pair its own flag says (LU_GEOSET, as the levels' ships are); as the levels draw them, but for what `change` does to that.
    fn of_sheets(&mut self, sheets: &[Sheet], room: Option<R>, change: impl Fn(&mut StandardMaterial)) -> Vec<Look> {
        sheets.iter().map(|s| {
            let light = room.map_or(Light::Map { indoor: indoor_lit(LU_GEOSET, s.indoor) }, |r| Light::Room(self.place(r)));
            let mut base = self.of(s.material);
            change(&mut base);
            Look { base, light }
        }).collect()
    }

    /// The parts of the game's mesh `sheets`, drawn as `of_sheets` says: for a piece of the ship or its wreck.
    pub(super) fn dressed(&mut self, sheets: &[Sheet], room: Option<R>, change: impl Fn(&mut StandardMaterial)) -> Vec<Part> {
        self.of_sheets(sheets, room, change).into_iter().zip(sheets).map(|(look, s)| Part { mesh: mesh(&s.tris), look }).collect()
    }

    /// The same among the ship's own parts.
    pub(super) fn sheets(&mut self, sheets: &[Sheet], room: Option<R>, change: impl Fn(&mut StandardMaterial)) {
        let parts = self.dressed(sheets, room, change);
        self.parts.extend(parts);
    }

    /// What a finish of the rooms' is drawn with, in the light of `room` or outside (None) by the map's: from its front alone or from
    /// `both` sides (`walls::Look::sheet`).
    pub(super) fn finish(&mut self, picture: Picture, room: Option<R>, both: bool) -> Look {
        let mut base = match picture {
            Picture::Game(id, _) => self.of(id),
            Picture::Plain(colour) => StandardMaterial { base_color: colour.into(), perceptual_roughness: 0.9, reflectance: 0.2, ..default() },
        };
        if let Picture::Game(_, Some(tint)) = picture {
            base.base_color = tint.into();
        }
        (base.cull_mode, base.double_sided) = (Some(Side::Back).filter(|_| !both), both);
        Look { base, light: self.light(room) }
    }

    /// A ship's windows (`glass`, linear, its opacity last): seen through from both sides, in the map's lights.
    pub(super) fn glass(&mut self, panes: &[[Vertex; 3]], glass: LinearRgba) {
        let base = StandardMaterial { base_color: glass.into(), alpha_mode: AlphaMode::Blend, perceptual_roughness: 0.2, cull_mode: None, double_sided: true, ..default() };
        self.parts.push(Part { mesh: mesh(panes), look: Look { base, light: Light::Map { indoor: false } } });
    }

    /// From here on the game's materials are read from `game`.
    pub(super) fn read_from(&mut self, game: Game) {
        (self.game, self.made) = (game, HashMap::new());
    }

    /// Preserve the texture and room lighting of an independently controlled prop face (#1043).
    pub(super) fn room_look(&mut self, id: u32, room: R) -> Look {
        Look { base: self.of(id), light: self.light(Some(room)) }
    }

    /// A ship's furniture, each prop in the light of the room it stands in: what is drawn as the rest of the ship is, the lamps' own face
    /// as a light, and the screens, whose picture moves, by their material's own class.
    pub(super) fn furniture(&mut self, furniture: &Furniture<R>) {
        let mut moving = HashMap::new();
        for part in &furniture.shapes.parts {
            let (room, id) = part.look;
            if let Some(passes) = liquid_materials(&mut self.game, &mut self.images, &mut self.liquids, &mut moving, id, false, [0.0; 3]) {
                self.screens.push((part.mesh(), passes));
                continue;
            }
            let base = if LAMP_FACES.contains(&id) { StandardMaterial { base_color: LAMP_LIGHT.into(), unlit: true, ..default() } } else { self.of(id) };
            self.parts.push(Part { mesh: part.mesh(), look: Look { base, light: self.light(Some(room)) } });
        }
    }

    /// The ship's lamps by their rooms' places.
    pub(super) fn lamps(&self, lamps: &[Lamp<R>]) -> Vec<Lamp<usize>> {
        lamps.iter().map(|l| Lamp { at: l.at, colour: l.colour, range: l.range, room: self.place(l.room) }).collect()
    }

    /// The ship, all of it made: with the rest of it, and what the log says about it. An error if its ramp hasn't a place for each part of it
    /// (`Gangway::poses`), let down as little and as far as it goes. The two go together by their order alone, so with one short a part would be left
    /// out or be where another is.
    pub(super) fn built(mut self, body: Body, said: Vec<String>) -> Result<Built, String> {
        let (parts, (least, most)) = (self.ramp.len(), body.ramp.turns());
        if let Some(places) = [least, most].map(|down| body.ramp.poses(down).len()).into_iter().find(|places| *places != parts) {
            return Err(format!("its ramp has {parts} parts and {places} places for them"));
        }
        let ids: Vec<_> = self.images.ids().collect();
        let images = ids.into_iter().filter_map(|id| self.images.remove_untracked(id).map(|i| (id, i))).collect();
        let liquids = self.liquids.iter().map(|(id, l)| (id, l.clone())).collect();
        let screens = self.screens.into_iter().map(|(mesh, passes)| (mesh, passes.iter().map(Handle::id).collect())).collect();
        Ok(Built { parts: self.parts, ramp: self.ramp, pieces: self.pieces, wreck: self.wreck, screens, liquids, images, body, said })
    }
}

/// A mesh of these triangles, each corner with a normal and a place on its picture of its own.
pub(super) fn mesh(tris: &[[Vertex; 3]]) -> Mesh {
    let corners = || tris.iter().flatten();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners().map(|c| c.at.to_array()).collect::<Vec<_>>())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, corners().map(|c| c.normal.to_array()).collect::<Vec<_>>())
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, corners().map(|c| c.uv.to_array()).collect::<Vec<_>>())
        .with_inserted_indices(Indices::U32((0..3 * tris.len() as u32).collect()))
}

/// The faces of a ship's own that are drawn, as triangles, by what they are drawn with and whether from both sides (a mesh each, in a fixed
/// order).
pub(super) fn faces<L: Copy + Ord>(faces: &[Face<L>]) -> BTreeMap<(L, bool), Vec<[Vertex; 3]>> {
    let mut out = BTreeMap::<_, Vec<_>>::new();
    for (f, with) in faces.iter().filter_map(|f| f.look.drawn.map(|with| (f, with))) {
        let corner = |p: Vec3| Vertex { at: p, normal: f.normal, uv: f.uv(p) };
        out.entry((with, f.look.both)).or_default().extend(fan(&f.points).map(|t| t.map(corner)));
    }
    out
}

/// How many triangles there are in `sheets`, for the log.
pub(super) fn count(sheets: &[Sheet]) -> usize {
    sheets.iter().map(|s| s.tris.len()).sum()
}

/// The least and the greatest corner of a ship's own faces: what the AI's way round its ramp takes for its rooms (`Ramp::of`, which goes by
/// the box round them).
pub(super) fn corners<L>(faces: &[Face<L>]) -> [Vec3; 2] {
    faces.iter().flat_map(|f| &f.points).fold([Vec3::MAX, Vec3::MIN], |[lo, hi], p| [lo.min(*p), hi.max(*p)])
}

/// The images a look has: its picture, and what glows of it. `level_scene::material` sets no others.
pub(super) fn pictures(base: &mut StandardMaterial) -> impl Iterator<Item = &mut Handle<Image>> {
    [&mut base.base_color_texture, &mut base.emissive_texture].into_iter().flatten()
}

/// What a part is drawn with once its ship's kit is among the game's assets.
pub(super) enum Dress {
    /// outside: every ship of the kind has this one
    Shared(Handle<LevelMaterial>),
    /// in one of the rooms (`Light::Room`): a material a ship is made of this
    Room(usize, StandardMaterial),
}

/// What of a ship is among the game's assets, for as many of its kind as stand on the map.
pub(super) struct Stock {
    pub(super) body: Body,
    pub(super) parts: Vec<(Handle<Mesh>, Dress)>,
    /// the ramp's parts, each where that has it (`Gangway::poses`)
    pub(super) ramp: Vec<(Handle<Mesh>, Dress)>,
    pub(super) pieces: Vec<Piece<(Handle<Mesh>, Dress)>>,
    pub(super) wreck: Option<Wreck<(Handle<Mesh>, Dress)>>,
    pub(super) screens: Vec<(Handle<Mesh>, Vec<Handle<LiquidMaterial>>)>,
    /// the materials that give off light of their own (`Body::shade`), each with its colour in full
    pub(super) lifted: Vec<(Handle<LevelMaterial>, LinearRgba)>,
}

/// The stores of the game that a ship's kit goes in.
pub(super) struct Stores<'a> {
    pub(super) meshes: &'a mut Assets<Mesh>,
    pub(super) materials: &'a mut Assets<LevelMaterial>,
    pub(super) liquids: &'a mut Assets<LiquidMaterial>,
    pub(super) images: &'a mut Assets<Image>,
}

impl Stock {
    /// What was built put among the game's assets, its outside lit by the map's lights `map`. The images go to the renderer alone: nothing
    /// reads them here, and they are some megabytes.
    pub(super) fn unpack(built: Built, map: &Lamps, stores: Stores) -> Stock {
        let images: HashMap<_, _> = built.images.into_iter().map(|(id, image)| (id, stores.images.add(Image { asset_usage: RenderAssetUsages::RENDER_WORLD, ..image }))).collect();
        let ours = |handle: &mut Handle<Image>| if let Some(image) = images.get(&handle.id()) { *handle = image.clone() };
        let mut lifted = vec![];
        // (`of_ship`: the wreck is drawn as the levels draw theirs)
        let mut dress = |mut look: Look, of_ship: bool| {
            pictures(&mut look.base).for_each(ours);
            let indoor = match look.light {
                Light::Room(room) => return Dress::Room(room, look.base),
                Light::Map { indoor } => indoor,
            };
            // (what is seen through gives off nothing: the windows)
            let colour = built.body.shade.filter(|_| of_ship && look.base.alpha_mode != AlphaMode::Blend).map(|_| look.base.base_color.to_linear());
            let made = stores.materials.add(LevelMaterial { base: look.base, extension: Lamps { indoor, ..map.clone() } });
            lifted.extend(colour.map(|c| (made.clone(), c)));
            Dress::Shared(made)
        };
        let mut worn = |parts: Vec<Part>, of_ship: bool| parts.into_iter().map(|p| (stores.meshes.add(p.mesh), dress(p.look, of_ship))).collect::<Vec<_>>();
        let parts = worn(built.parts, true);
        let pieces = built.pieces.into_iter().map(|p| Piece { name: p.name, at: p.at, parts: worn(p.parts, true) }).collect();
        let wreck = built.wreck.map(|w| Wreck { parts: worn(w.parts, false), solid: w.solid, lies: w.lies });
        let ramp = worn(built.ramp, true);
        let liquids: HashMap<_, _> = built.liquids.into_iter().map(|(id, mut liquid)| {
            let LiquidMaterial { base, extension } = &mut liquid;
            pictures(base).chain([&mut extension.layer0, &mut extension.layer1, &mut extension.ramp].into_iter().flatten()).for_each(ours);
            (id, stores.liquids.add(liquid))
        }).collect();
        let screens = built.screens.into_iter().map(|(mesh, passes)| (stores.meshes.add(mesh), passes.iter().filter_map(|p| liquids.get(p).cloned()).collect())).collect();
        Stock { body: built.body, parts, ramp, pieces, wreck, screens, lifted }
    }
}

/// How far a kit is.
pub(super) enum Stage {
    /// being built on a thread
    Building(Mutex<Receiver<Result<Built, String>>>),
    Ready(Stock),
    /// it can't be built, and why, as short as the editor says it (`in_short`)
    Lost(String),
}

/// Why a ship can't be built (`why`) in as few words as a line of the editor has room for: where that is about a file, only which one, without
/// the folders it isn't in. The log has the whole of it.
pub(super) fn in_short(why: &str) -> String {
    match why.rsplit_once(['/', '\\']) {
        Some((_, file)) => format!("can't read {}", file.split(": ").next().unwrap_or(file)),
        None => why.into(),
    }
}

/// A kind of ship on this map: on an entity of its own, which goes with the map as every other does (play.rs `end_play`).
#[derive(Component)]
pub(super) struct Kit {
    pub(super) model: Model,
    pub(super) stage: Stage,
}

impl Kit {
    /// Begins to build `model` from the files that `game` is read from, on a thread of its own, with its wreck if it is to be brought down
    /// (`falls`).
    pub(super) fn begin(model: Model, game: &Game, falls: bool) -> Kit {
        let (base, (tx, rx)) = (game.scenery_base(), channel());
        let build = move || drop(tx.send(model.build(base, &data_dir(), falls)));
        let stage = match std::thread::Builder::new().name(format!("{} builder", model.name())).spawn(build) {
            Ok(_) => Stage::Building(Mutex::new(rx)),
            Err(e) => Stage::Lost(format!("no thread to build it on: {e}")),
        };
        Kit { model, stage }
    }

    /// What its thread has built so far: None while it is at it, unless it is to be waited for (`wait`). A thread that stopped in the
    /// middle has built nothing.
    pub(super) fn built(&mut self, wait: bool) -> Option<Result<Built, String>> {
        let Stage::Building(rx) = &mut self.stage else { return None };
        let rx = rx.get_mut().unwrap_or_else(|e| e.into_inner());
        let stopped = || Err("its builder stopped".to_string());
        if wait {
            return Some(rx.recv().unwrap_or_else(|_| stopped()));
        }
        match rx.try_recv() {
            Ok(built) => Some(built),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(stopped()),
        }
    }

    /// The ship ready to be stood on the map, once it is.
    pub(super) fn ready(&self) -> Option<&Stock> {
        if let Stage::Ready(stock) = &self.stage { Some(stock) } else { None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A map file's word finds its ship in any case, and a word that names none finds none. The two have numbers of their own.
    #[test]
    fn a_ship_is_found_by_its_word() {
        for m in Model::ALL {
            assert_eq!([m.word(), m.name().to_uppercase()].map(|w| Model::of_word(&w)), [Some(m); 2]);
            assert!(m.title().starts_with(m.name()), "{}", m.title());
        }
        assert_eq!(["", "atlas troop ship", "capital_ship"].map(Model::of_word), [None; 3]);
        assert_ne!(Model::Atlas.key(), Model::Phoenix.key());
    }

    /// An archive that isn't there is named without its folders, and what is about no file is said as it is.
    #[test]
    fn a_lost_ship_is_explained_in_short() {
        let gone = "The system cannot find the file specified. (os error 2)";
        assert_eq!(in_short(&format!("no wreck: C:/Games/Brute Force/data\\e06.tgz: {gone}")), "can't read e06.tgz");
        assert_eq!(in_short(&format!("/home/me/data/sdm_e10.tgz: {gone}")), "can't read sdm_e10.tgz");
        assert_eq!(in_short("its builder stopped"), "its builder stopped");
    }

    /// Out of a kit's own stores into the game's: every picture is one of the game's then, each made once however many parts have it;
    /// what is outside has one material for all ships, lit by the map's lights, and what is in a room is left for each ship to light. Of a
    /// ship whose outside gives off light all of that does but its windows, its guns too; its wreck gives off none.
    #[test]
    fn a_kit_is_unpacked_into_the_games_stores() {
        let mut images = Assets::<Image>::default();
        let [hull, wall] = [0; 2].map(|_| images.add(Image::default()));
        let mut liquids = Assets::<LiquidMaterial>::default();
        let mut screen = LiquidMaterial::default();
        screen.extension.layer0 = Some(wall.clone());
        let screen = liquids.add(screen);
        let look = |picture: &Handle<Image>, light| Look { base: StandardMaterial { base_color_texture: Some(picture.clone()), ..default() }, light };
        let part = |look| Part { mesh: mesh(&[]), look };
        let glass = Look { base: StandardMaterial { alpha_mode: AlphaMode::Blend, ..default() }, light: Light::Map { indoor: false } };
        let looks = Looks::<u8> {
            game: Game::empty(default()), rooms: vec![3, 7], materials: default(), images, liquids, made: default(),
            parts: vec![part(look(&hull, Light::Map { indoor: true })), part(look(&wall, Light::Room(1))), part(glass)],
            ramp: vec![part(look(&hull, Light::Map { indoor: false })), part(look(&wall, Light::Room(0)))], screens: vec![(mesh(&[]), vec![screen.clone()]); 2],
            pieces: vec![Piece { name: "guns", at: Transform::from_xyz(0.0, -2.0, -11.0), parts: vec![part(look(&hull, Light::Map { indoor: false }))] }],
            wreck: Some(Wreck { parts: vec![part(look(&hull, Light::Map { indoor: false }))], solid: vec![], lies: |at, yaw, _| Transform::from_xyz(at.x, yaw, at.y) }),
        };
        assert_eq!((looks.light(Some(7)), looks.light(None)), (Light::Room(1), Light::Map { indoor: false }));
        let lamps = looks.lamps(&[Lamp { at: Vec3::X, colour: [1.0; 3], range: 4.0, room: 7 }]);
        assert_eq!((lamps[0].room, lamps[0].at), (1, Vec3::X));
        let body = Body { lamps, shade: Some(Shade { glow: 0.1, taken: 0.9 }), ..with_a_ramp(2, 2) };
        let built = looks.built(body, vec![]).expect("a ship");
        let (mut meshes, mut materials, mut liquids, mut images) = (Assets::default(), Assets::default(), Assets::default(), Assets::default());
        // (the game's own come first, so that a number of the kit's is another picture there)
        let others = [0; 3].map(|_| images.add(Image::default()));
        let mut buffers = Assets::<bevy::render::storage::ShaderStorageBuffer>::default();
        let map = Lamps { lamps: buffers.add(bevy::render::storage::ShaderStorageBuffer::default()), ..default() };
        let stock = Stock::unpack(built, &map, Stores { meshes: &mut meshes, materials: &mut materials, liquids: &mut liquids, images: &mut images });
        assert_eq!((images.len(), materials.len(), liquids.len(), meshes.len()), (5, 5, 1, 9));
        let picture = |base: &StandardMaterial| base.base_color_texture.clone().expect("a picture");
        let of = |made: &Handle<LevelMaterial>| materials.get(made).expect("a material");
        let [(_, Dress::Shared(outside)), (_, Dress::Room(1, inside)), (_, Dress::Shared(_))] = &stock.parts[..] else { panic!("other parts") };
        // (the ramp's underside is of the ship's outside, its top is lit by a room's lamps)
        let [(_, Dress::Shared(under)), (_, Dress::Room(0, top))] = &stock.ramp[..] else { panic!("another ramp") };
        assert_eq!((picture(&of(outside).base), picture(inside)), (picture(&of(under).base), picture(top)));
        assert!(of(outside).extension.indoor && !of(under).extension.indoor && of(outside).extension.lamps == map.lamps);
        let layer = liquids.get(&stock.screens[0].1[0]).expect("a screen").extension.layer0.clone().expect("its picture");
        assert_eq!((picture(inside), stock.screens[0].1.clone()), (layer.clone(), stock.screens[1].1.clone()));
        assert!([picture(&of(outside).base), layer].iter().all(|p| images.contains(p) && !others.contains(p)));
        // (the guns are of the ship's outside; its wreck is drawn as the levels draw theirs)
        let [(_, Dress::Shared(guns))] = &stock.pieces[0].parts[..] else { panic!("other guns") };
        assert_eq!(stock.lifted.iter().map(|l| &l.0).collect::<Vec<_>>(), [outside, guns, under]);
        assert_eq!((stock.pieces[0].name, stock.pieces[0].at.translation.z), ("guns", -11.0));
        let wreck = stock.wreck.as_ref().expect("a wreck");
        assert_eq!((wreck.parts.len(), (wreck.lies)(Vec2::new(3.0, 4.0), 1.0, &|_| 0.0).translation), (1, Vec3::new(3.0, 1.0, 4.0)));
    }

    /// A ship whose ramp hasn't as many places as parts, whether it is let down a little or far, isn't built, and it's said why; whatever lights its parts.
    #[test]
    fn a_ramp_has_a_place_for_every_part() {
        let built = |lights: &[Light], little: usize, far: usize| {
            let mut ship = Looks::<u8>::new(Game::empty(default()), &[3]);
            ship.ramp = lights.iter().map(|&light| Part { mesh: mesh(&[]), look: Look { base: default(), light } }).collect();
            ship.built(with_a_ramp(little, far), vec![]).map(|b| b.ramp.len())
        };
        let (map, room) = (Light::Map { indoor: false }, Light::Room(0));
        assert_eq!((built(&[], 0, 0), built(&[map, room], 2, 2)), (Ok(0), Ok(2)));
        let why = |parts: usize, places: usize| Err(format!("its ramp has {parts} parts and {places} places for them"));
        assert_eq!([built(&[map; 2], 3, 3), built(&[map; 2], 1, 1), built(&[map; 2], 2, 1)], [why(2, 3), why(2, 1), why(2, 1)]);
        assert_eq!(in_short(&why(2, 3).expect_err("a fault")), "its ramp has 2 parts and 3 places for them");
    }

    /// A ship for the tests that is nothing but its ramp: that with so many places for parts let down a little, and so many let down far.
    fn with_a_ramp(little: usize, far: usize) -> Body {
        Body { solid: vec![], blocker: vec![], ramp: Box::new(Boards { little, far }), feet: vec![], sole: 0.0, lamps: vec![], rooms: 2,
               indoor: Indoor { ambient: [0.0; 3], key: [0.0; 3], characters: 0.0 }, shade: None, jets: None, hangs: 0.0 }
    }

    /// A ramp for the tests: so many places for its parts let down a little, and so many let down far.
    struct Boards {
        little: usize,
        far: usize,
    }

    impl Gangway for Boards {
        fn turns(&self) -> (f32, f32) {
            (0.2, 0.6)
        }
        fn foot(&self, _: f32) -> Vec3 {
            Vec3::ZERO
        }
        fn poses(&self, down: f32) -> Vec<Transform> {
            vec![Transform::IDENTITY; if down > 0.4 { self.far } else { self.little }]
        }
        fn solid(&self, _: f32) -> Vec<([Vec3; 3], u8)> {
            vec![]
        }
        fn walls(&self, _: f32) -> Vec<([Vec3; 3], u8)> {
            vec![]
        }
        fn way_round(&self, _: f32, _: Transform) -> Option<Ramp> {
            None
        }
    }
}
