//! Vehicles (#985, under the vehicles epic #552): what the interiors of Reloaded's vehicles have in common, whichever vehicle they are in:
//! the hummer's cab (play_vehicle_cab.rs, #984) and the chopper's cockpit (play_cockpit.rs). Each interior's own module says what it is made
//! of (`Plan`) and which vehicles have it; here its props are read, its meshes and materials made, and it is hung in each vehicle.
//!
//! **The props on their way** (`Reader`). An interior is furnished with the game's own props out of other levels' archives
//! (`bf_viewer::bf::props`). play.rs `load_map` starts reading them on a thread as soon as it finds the vehicle among the level's objects
//! (`borrow`) and waits for them at its end (`wait`), so an interior is there from the map's first frame; a vehicle put down later on a map
//! without one starts it then, and gets its interior when they're read. Each interior's are read once a session, and a map without its
//! vehicle reads none. What more than one interior wants is unpacked once for them all (`props::Props::read`).
//!
//! **What can't be read** is said in the log and left out; an interior that can't be made at all is said too (`refuse`), and its vehicles
//! stay as the game has them for the rest of the session, a later map's too: its props are read once and spent on the one try.
//!
//! **Made once** (`Interior`), a mesh a look, whatever number of vehicles shares it.
//!
//! **Hung in each vehicle** of its kind (`Fitter::fit`), whoever drew it: a level's, the map editor's, one drawn again at a new round (#800).
//! It goes under the model's root, on nodes of its own, so it goes with the model when the wreck takes its place. A window's part of the
//! model is taken off and drawn as glass, a pane each, so that each is sorted among what is see-through (smoke, sparks) by its own place.
//! Whoever sees out of them with his own eyes (#1002) sees them clear (`look_out`).
//!
//! **Its light** is the hull's own: its materials take the buffer and the pair (outdoors, or indoors in a hangar) that the vehicle's own
//! parts are drawn by (`Lamps`), so it is right in every place a vehicle is drawn. As every level mesh, it casts no shadow and the roof
//! throws none on it. What the map editor's light switch (#705) makes of a vehicle it makes of its interior with it, fitted before the
//! switch or after.
//!
//! **Hook.** BF_CAB_LOG=1 (`log`): what each interior was read from, how long that took and how much of it was waited for, what it is made
//! of, and each vehicle fitted.

use std::collections::HashMap;
use std::sync::Mutex;
use std::thread::JoinHandle;
use std::time::Instant;

use bevy::ecs::system::SystemParam;
use bevy::render::mesh::VertexAttributeValues;
use bevy::render::render_resource::TextureFormat;
use bevy::render::storage::ShaderStorageBuffer;
use bf_viewer::bf::props::{Props, Want};
use bf_viewer::level_scene::{self, Lamps, LevelMaterial};
use bf_viewer::shapes::Shapes;

use super::driving::Roots;
use super::editor_indoor::OwnLook;
use super::interior_build::{Look, SCREEN_PICTURE};
use super::vehicles::{name_of, Vehicle, VehicleControl};
use super::*;

/// How rough an interior's glass is and how much it reflects (bevy's `reflectance`). **Not the hummer's design's 0.1 and 0.5**, whose
/// pictures happen to show no light in the glass: on a level a pane mirrored one of the two outdoor lights as a round white spot as big as a
/// head, a lamp lit in the cab (m08_b, the front passenger's window seen from beside it). With these it is a faint sheen over the pane. A
/// fit, by eye.
const GLASS_ROUGHNESS: f32 = 0.35;
const GLASS_REFLECTANCE: f32 = 0.3;
/// The glass of the windows one sees out of with one's own eyes (`look_out`, #1002): its colour (linear), and how much of what's behind it it
/// hides. No light falls on it. **Reloaded's own**, a fit by eye: enough of a tint to see that there is glass. Its own (`Plan::glass`) hides a
/// fifth and shines with the level's light, and from the seat, where it is all over the picture, that is a haze: on mp6 it had the night sky
/// ahead at (41, 58, 23) of 255, which is at (22, 21, 19) through this.
const SEEN_OUT_OF: [f32; 4] = [0.02, 0.035, 0.04, 0.08];

/// Whether BF_CAB_LOG is set.
pub(super) fn log() -> bool {
    std::env::var("BF_CAB_LOG").is_ok()
}

/// One interior's props on their way from the player's files. Each interior has its own in a static, since a level is loaded on a thread of
/// its own with no world at hand (play.rs `load_map`).
pub(super) struct Reader {
    /// what its lines in the log begin with ("cab")
    tag: &'static str,
    /// whose interior it is, in a warning ("the hummer's cab")
    whose: &'static str,
    wants: &'static [Want],
    reading: Mutex<Reading>,
}

/// Where the reading of an interior's props is.
enum Reading {
    /// no vehicle has wanted them yet this session
    Unasked,
    /// being read, since when
    Thread(JoinHandle<Props>, Instant),
    /// read, not yet made into an interior
    Read(Box<Props>),
    /// made into one (`take`), or the reader failed: nothing more to read
    Done,
}

impl Reader {
    /// The reader of an interior, for its module's static (the fields' own words).
    pub(super) const fn new(tag: &'static str, whose: &'static str, wants: &'static [Want]) -> Reader {
        Reader { tag, whose, wants, reading: Mutex::new(Reading::Unasked) }
    }

    /// Start reading on a thread, `game` giving the data's schemas and common's textures. Nothing once it has started: they're read once a
    /// session.
    pub(super) fn borrow(&self, game: &Game) {
        let Ok(mut reading) = self.reading.lock() else { return };
        if !matches!(*reading, Reading::Unasked) {
            return;
        }
        let (base, dir, wants) = (game.scenery_base(), data_dir(), self.wants);
        *reading = Reading::Thread(std::thread::spawn(move || Props::read(&base, &dir, wants)), Instant::now());
    }

    /// Wait for the reading `borrow` started, if one is on (play.rs `load_map`, at its end: the level's other work has run beside it).
    /// BF_CAB_LOG says how long the wait was. That isn't all an interior costs: the thread has shared the machine with that work, and the
    /// interior is made after, in the map's first frame (`Fitter::fit`).
    pub(super) fn wait(&self) {
        self.read(true);
    }

    /// Take the thread's result as it comes in, waiting for it if asked; whether the reading is over. What couldn't be read is warned of,
    /// once.
    fn read(&self, wait: bool) -> bool {
        let Ok(mut reading) = self.reading.lock() else { return true };
        if !matches!(&*reading, Reading::Thread(t, _) if wait || t.is_finished()) {
            return !matches!(*reading, Reading::Unasked | Reading::Thread(..));
        }
        let Reading::Thread(thread, began) = std::mem::replace(&mut *reading, Reading::Done) else { return true };
        let waited = Instant::now();
        match thread.join() {
            Ok(props) => {
                for (thing, why) in &props.missing {
                    warn!("{} goes without {thing}: {why}", self.whose);
                }
                if log() {
                    println!("{}: read {}, {:.0} ms in all, {:.0} ms of them waited for", self.tag, props.summary(), began.elapsed().as_secs_f32() * 1e3,
                             waited.elapsed().as_secs_f32() * 1e3);
                }
                *reading = Reading::Read(Box::new(props));
            }
            Err(_) => self.refuse("its reader panicked"),
        }
        true
    }

    /// The props, to make the interior of, once: their reading started if nothing has yet (`borrow`), None while it's on (a run that must
    /// repeat waits for it, `determinism::on`), and None ever after.
    pub(super) fn take(&self, game: &Game) -> Option<Props> {
        self.borrow(game);
        if !self.read(determinism::on()) {
            return None;
        }
        match std::mem::replace(&mut *self.reading.lock().ok()?, Reading::Done) {
            Reading::Read(props) => Some(*props),
            _ => None,
        }
    }

    /// Say that the interior can't be made, and `why`. (`take` gives its props once, so this is said once a session and nothing tries again.)
    pub(super) fn refuse(&self, why: &str) {
        warn!("{} can't be made, it stays as the game has it: {why}", self.whose);
    }
}

/// An interior as its vehicle's module has put it together, for `Fitter::make`.
pub(super) struct Plan {
    /// what it hangs from under the vehicle's root: the interior itself first
    pub(super) nodes: Vec<Node>,
    /// what it makes of each geoset of the vehicle's mesh
    pub(super) hull: Vec<HullPart<Mesh>>,
    /// its glass (`Look::Glass`), its windows' first: the colour (linear), and how much of what's behind it it hides
    pub(super) glass: &'static [[f32; 4]],
    /// how much of its picture's brightness the interior's own lamps give a material of the game's, whatever the level's light: a ceiling's
    /// (`Look::Lamplit`) the most, the others' little or none; and how bright a grey (linear) they give the plain shapes (`Look::Plain`)
    pub(super) lamplight: fn(Look) -> f32,
}

/// A node of an interior: its name, where it hangs in the vehicle's frame, and the shapes drawn there, about it.
pub(super) struct Node {
    pub(super) name: &'static str,
    pub(super) at: Vec3,
    pub(super) shapes: Shapes<Look>,
}

/// A geoset of a vehicle's mesh, and what the interior makes of it, as meshes or, once made, their handles.
pub(super) struct HullPart<M> {
    /// its corners, by which the model's part that draws it is known (`Fitter::hang`)
    pub(super) positions: Vec<[f32; 3]>,
    /// what is left of that part of the model
    pub(super) left: Left<M>,
    /// a window's panes of glass, each with its middle (`shapes::Part::centred`), drawn in place of the model's part; empty for the rest
    pub(super) panes: Vec<(Vec3, M)>,
    /// what is drawn again in the part's own material, each with the node it hangs from (its place in `Plan::nodes`): the hull's lining, and
    /// a door cut out of it
    pub(super) pieces: Vec<(usize, M)>,
}

/// What an interior leaves of a part of its vehicle's model.
pub(super) enum Left<M> {
    /// all of it, as the model has it
    Whole,
    /// this much of it, in its own material: the rest is cut out, for a door
    Cut(M),
    /// nothing, and the part is taken off: a window, drawn as glass
    Nothing,
}

impl<M> Left<M> {
    /// The same, its mesh made into another thing: a handle.
    fn map<T>(self, with: impl FnOnce(M) -> T) -> Left<T> {
        match self {
            Left::Whole => Left::Whole,
            Left::Cut(m) => Left::Cut(with(m)),
            Left::Nothing => Left::Nothing,
        }
    }
}

/// An interior, made once and shared by every vehicle of its kind.
pub(super) struct Interior {
    /// what its lines in the log begin with (`Reader::tag`)
    tag: &'static str,
    nodes: Vec<(&'static str, Vec3)>,
    /// its meshes: the node each hangs from, where from it, and what it is drawn with
    parts: Vec<(usize, Vec3, Look, Handle<Mesh>)>,
    hull: Vec<HullPart<Handle<Mesh>>>,
    /// each look's material as it is drawn by no particular light
    looks: Vec<(Look, StandardMaterial)>,
    /// `looks` as the last vehicles fitted take them, by light: a level's lamps and which pair of them
    lit: Vec<((AssetId<ShaderStorageBuffer>, bool), Vec<Handle<LevelMaterial>>)>,
}

impl Interior {
    /// The materials for a vehicle drawn by `lamps` (its own parts' light), one for each of `looks`, made the first time a light is asked
    /// for. A new level's lamps let the last one's go.
    fn lit_by(&mut self, lamps: &Lamps, materials: &mut Assets<LevelMaterial>) -> Vec<Handle<LevelMaterial>> {
        let key = (lamps.lamps.id(), lamps.indoor);
        if let Some((_, lit)) = self.lit.iter().find(|(k, _)| *k == key) {
            return lit.clone();
        }
        self.lit.retain(|(k, _)| k.0 == key.0);
        let lit: Vec<_> = self.looks.iter().map(|(_, base)| {
            materials.add(LevelMaterial { base: base.clone(), extension: Lamps { lamps: lamps.lamps.clone(), indoor: lamps.indoor, ..default() } })
        }).collect();
        self.lit.push((key, lit.clone()));
        lit
    }
}

/// On a vehicle's model root whose interior is fitted (`Fitter::fit`), or whose model it doesn't fit (`Fitter::hang`).
#[derive(Component)]
pub(super) struct Fitted;

/// A window's pane of glass, in the place of the model's own (`Fitter::hang`).
#[derive(Component)]
pub(super) struct Pane;

/// On a pane that someone sees out of: its own glass, for afterwards (`look_out`).
#[derive(Component)]
pub(super) struct SeenOutOf(Handle<LevelMaterial>);

/// The glass of colour `c` (`Plan::glass`), drawn from both sides.
fn glass(c: [f32; 4]) -> StandardMaterial {
    StandardMaterial { base_color: Color::linear_rgba(c[0], c[1], c[2], c[3]), perceptual_roughness: GLASS_ROUGHNESS, reflectance: GLASS_REFLECTANCE,
                       alpha_mode: AlphaMode::Blend, double_sided: true, cull_mode: None, ..default() }
}

/// What making an interior and hanging it in the vehicles reads and changes.
#[derive(SystemParam)]
pub(super) struct Fitter<'w, 's> {
    commands: Commands<'w, 's>,
    game: Res<'w, GameData>,
    roots: Roots<'w, 's, (Option<&'static Children>, Has<Fitted>)>,
    parts: Query<'w, 's, (&'static Mesh3d, &'static MeshMaterial3d<LevelMaterial>, Option<&'static OwnLook>)>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<LevelMaterial>>,
    images: ResMut<'w, Assets<Image>>,
}

impl Fitter<'_, '_> {
    /// Fit each of `vehicles` whose model hasn't one yet with the interior `made` holds. The first time one is wanted it is made, of the
    /// props `reader` reads, as `plan` has it with them and the loaded game (and what else the module keeps of it, `T`). Nothing on a map
    /// without such a vehicle, and nothing once each has its own. A vehicle waits for its interior while the props are read, its windows as
    /// the game has them till then.
    pub(super) fn fit<'a, T>(&mut self, vehicles: impl Iterator<Item = &'a Vehicle>, reader: &Reader, made: &mut Option<(Interior, T)>,
                             plan: fn(&Props, &Game) -> Result<(Plan, T), String>) {
        for v in vehicles {
            let drawn = self.roots.iter().find(|(_, l, p, _)| super::driving::draws(*l, *p, v.object as u32));
            let Some((root, _, _, (Some(_), false))) = drawn else { continue };
            if made.is_none() {
                let Some(mut props) = reader.take(&self.game.0) else { return };
                let began = Instant::now();
                match plan(&props, &self.game.0) {
                    Ok((plan, own)) => *made = Some((self.make(reader.tag, plan, &mut props, began), own)),
                    Err(why) => reader.refuse(&why),
                }
            }
            let Some((interior, _)) = made.as_mut() else { return };
            self.hang(interior, root, &name_of(v.name));
        }
    }

    /// The interior made: its looks (the game's materials as `level_scene::material` makes a level's), its glass and its meshes. `began`:
    /// when its plan was, for the log.
    fn make(&mut self, tag: &'static str, plan: Plan, props: &mut Props, began: Instant) -> Interior {
        let mut cache = HashMap::new();
        let mut looks: Vec<(Look, StandardMaterial)> = vec![];
        let used = plan.nodes.iter().flat_map(|n| n.shapes.parts.iter().map(|p| p.look));
        for look in used.chain([Look::Glass(0)]) {
            if looks.iter().any(|(l, _)| *l == look) {
                continue;
            }
            let plain = StandardMaterial { perceptual_roughness: 0.9, reflectance: 0.2, ..default() };
            let material = match look {
                Look::Game(id) | Look::Dull(id) | Look::Lamplit(id) => {
                    let made = level_scene::material(&mut props.materials, &mut self.images, &mut self.materials, &Lamps::default(), &mut cache, id, false, true);
                    let mut m = self.materials.get(&made).map_or(plain, |m| m.base.clone());
                    // (one that glows by itself keeps its own glow, but for the two looks that are there to change it)
                    let (glows, light) = (m.emissive != LinearRgba::BLACK, (plan.lamplight)(look));
                    if matches!(look, Look::Dull(_)) || (light > 0.0 && (!glows || matches!(look, Look::Lamplit(_)))) {
                        (m.emissive, m.emissive_texture) = (LinearRgba::gray(light), m.base_color_texture.clone().filter(|_| light > 0.0));
                    }
                    m
                }
                Look::Plain => StandardMaterial { emissive: LinearRgba::gray((plan.lamplight)(look)), ..plain },
                Look::Screen => {
                    let picture = props.materials.texture_mips(SCREEN_PICTURE)
                        .map(|mips| self.images.add(bf_viewer::scene::mip_image(&mips, TextureFormat::Rgba8UnormSrgb, default())));
                    StandardMaterial { base_color_texture: picture, unlit: true, ..default() }
                }
                Look::Lit => StandardMaterial { unlit: true, ..default() },
                Look::Glass(n) => glass(plan.glass.get(n as usize).copied().unwrap_or_default()),
            };
            looks.push((look, material));
        }
        let hull: Vec<HullPart<Handle<Mesh>>> = plan.hull.into_iter().map(|h| HullPart {
            positions: h.positions,
            left: h.left.map(|m| self.meshes.add(m)),
            panes: h.panes.into_iter().map(|(at, m)| (at, self.meshes.add(m))).collect(),
            pieces: h.pieces.into_iter().map(|(n, m)| (n, self.meshes.add(m))).collect(),
        }).collect();
        let shapes = || plan.nodes.iter().enumerate().flat_map(|(n, node)| node.shapes.parts.iter().map(move |p| (n, p)));
        if log() {
            println!("{tag}: made of {} parts, {} triangles, {} pieces of the hull, {} panes, in {:.0} ms", shapes().count(),
                     shapes().map(|(_, p)| p.indices.len() / 3).sum::<usize>(), hull.iter().map(|h| h.pieces.len()).sum::<usize>(),
                     hull.iter().map(|h| h.panes.len()).sum::<usize>(), began.elapsed().as_secs_f32() * 1e3);
        }
        let parts = shapes().map(|(n, p)| {
            // (glass of its own is sorted by its own place too)
            let (at, mesh) = if matches!(p.look, Look::Glass(_)) { p.centred() } else { (Vec3::ZERO, p.mesh()) };
            (n, at, p.look, self.meshes.add(mesh))
        }).collect();
        Interior { tag, nodes: plan.nodes.iter().map(|n| (n.name, n.at)).collect(), parts, hull, looks, lit: vec![] }
    }

    /// Hang `interior` in the model under `root`, `name`'s: its nodes with its parts, and what it makes of the hull's, the windows' own
    /// taken off and what is cut drawn with what is left of it. Where none of the hull's parts is found that is said, once, and the vehicle
    /// stays as the game has it.
    ///
    /// A vehicle the map editor's light switch has turned indoors or outdoors meanwhile (#705, play_editor_indoor.rs `OwnLook`) is fitted as
    /// it was put down: a piece of the hull takes the part's material and its own look with it, as a cut wheel does (play_driving.rs
    /// `pose_wheels`), and the interior and the panes take the light of the hull's own look; the switch, which runs later in every frame,
    /// turns what it finds under the vehicle's root, and turns it back with the rest.
    fn hang(&mut self, interior: &mut Interior, root: Entity, name: &str) {
        let Ok((.., (Some(children), _))) = self.roots.get(root) else { return };
        // (the model's part that draws each geoset of the hull: the one with its corners. The wheels' cut leaves the hull's parts whole)
        let drawn = |m: &Mesh, h: &HullPart<Handle<Mesh>>| {
            matches!(m.attribute(Mesh::ATTRIBUTE_POSITION), Some(VertexAttributeValues::Float32x3(p)) if *p == h.positions)
        };
        let of_hull: Vec<(usize, Entity, Handle<LevelMaterial>, Option<OwnLook>)> = children.iter().filter_map(|c| {
            let (mesh, material, own) = self.parts.get(c).ok()?;
            let mesh = self.meshes.get(&mesh.0)?;
            Some((interior.hull.iter().position(|h| drawn(mesh, h))?, c, material.0.clone(), own.cloned()))
        }).collect();
        let Some((_, _, now, own)) = of_hull.first() else {
            warn!("{}: {name}'s model has none of the hull its interior is made for, it stays as the game has it", interior.tag);
            self.commands.entity(root).insert(Fitted);
            return;
        };
        let own_look = if let Some(OwnLook::Level(m)) = own { m } else { now };
        let Some(lamps) = self.materials.get(own_look).map(|m| m.extension.clone()) else { return };
        let lit = interior.lit_by(&lamps, &mut self.materials);
        let lit = |look: Look| interior.looks.iter().zip(&lit).find(|((l, _), _)| *l == look).map(|(_, m)| m.clone()).unwrap_or_default();
        let nodes: Vec<Entity> = interior.nodes.iter().map(|&(name, at)| {
            self.commands.spawn((Transform::from_translation(at), Visibility::default(), Name::new(name), ChildOf(root))).id()
        }).collect();
        let mut hang = |node: usize, at: Vec3, mesh: &Handle<Mesh>, material: Handle<LevelMaterial>, own: Option<&OwnLook>| {
            let mut e = self.commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material), Transform::from_translation(at), NotShadowCaster, ChildOf(nodes[node])));
            if let Some(own) = own {
                e.insert(own.clone());
            }
            e.id()
        };
        for (node, at, look, mesh) in &interior.parts {
            hang(*node, *at, mesh, lit(*look), None);
        }
        let (mut cut, mut gone, mut panes) = (vec![], vec![], vec![]);
        for (i, part, now, own) in &of_hull {
            let h = &interior.hull[*i];
            for (node, piece) in &h.pieces {
                hang(*node, Vec3::ZERO, piece, now.clone(), own.as_ref());
            }
            for (at, pane) in &h.panes {
                panes.push(hang(0, *at, pane, lit(Look::Glass(0)), None));
            }
            match &h.left {
                Left::Whole => {}
                Left::Cut(mesh) => cut.push((*part, mesh.clone())),
                Left::Nothing => gone.push(*part),
            }
        }
        if log() {
            println!("{}: {name} fitted, {} of its model's parts found, {} windows made glass{}, lit {}", interior.tag, of_hull.len(), gone.len(),
                     if cut.is_empty() { String::new() } else { format!(", {} parts cut", cut.len()) }, if lamps.indoor { "indoors" } else { "outdoors" });
        }
        for pane in panes {
            self.commands.entity(pane).insert(Pane);
        }
        for (part, mesh) in cut {
            self.commands.entity(part).insert(Mesh3d(mesh));
        }
        for part in gone {
            self.commands.entity(part).despawn();
        }
        self.commands.entity(root).insert(Fitted);
    }
}

/// Draws the windows of the vehicle the player sees out of with the eyes of his body in it clear (`SEEN_OUT_OF`), and any others as they are
/// (#1002, play_vehicle_eyes.rs `behind_glass`). The frame he gets out in is still seen from the seat, so nothing changes in it. Last in the
/// interiors' schedules (play_cockpit.rs `CockpitUpdate`), so that it finds what they have hung in the frame, in either vehicle.
#[allow(clippy::type_complexity)]
pub(super) fn look_out(mut commands: Commands, ctl: Res<VehicleControl>, player: Res<Player>, view: Res<first_person::FirstPerson>, roots: Roots,
                       parents: Query<&ChildOf>, panes: Query<(Entity, &MeshMaterial3d<LevelMaterial>, Option<&SeenOutOf>), With<Pane>>,
                       mut materials: ResMut<Assets<LevelMaterial>>, mut clear: Local<Option<Handle<LevelMaterial>>>) {
    let ride = ctl.session.as_ref();
    if ride.is_some_and(|s| s.ending) {
        return;
    }
    let from = ride.filter(|s| vehicle_eyes::behind_glass(s, &player, &view));
    let root = from.and_then(|s| super::driving::root_of(&roots, s.vehicle.object as u32));
    for (pane, now, own) in &panes {
        let seen_out_of = root.is_some_and(|r| parents.iter_ancestors(pane).any(|a| a == r));
        if let (true, None) = (seen_out_of, own) {
            let clear = clear.get_or_insert_with(|| {
                let [r, g, b, a] = SEEN_OUT_OF;
                materials.add(LevelMaterial { base: StandardMaterial { base_color: Color::linear_rgba(r, g, b, a), unlit: true, ..glass(SEEN_OUT_OF) }, extension: default() })
            });
            commands.entity(pane).try_insert((SeenOutOf(now.0.clone()), MeshMaterial3d(clear.clone())));
        } else if let (false, Some(own)) = (seen_out_of, own) {
            commands.entity(pane).try_remove::<SeenOutOf>().try_insert(MeshMaterial3d(own.0.clone()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::SystemState;
    use bf_viewer::bf::bxml::SchemaSet;
    use bf_viewer::level_scene::LevelObject;
    use bf_viewer::shapes::Paint;

    /// A model's part drawn by `material` under `root`: a triangle at height `y`, by which its geoset is known.
    fn part(world: &mut World, root: Entity, y: f32, material: &Handle<LevelMaterial>) -> Entity {
        let mesh = world.resource_mut::<Assets<Mesh>>().add(triangle(y));
        world.spawn((Mesh3d(mesh), MeshMaterial3d(material.clone()), ChildOf(root))).id()
    }

    /// A triangle at height `y` as the renderer has it, and its corners.
    fn triangle(y: f32) -> Mesh {
        Mesh::new(bevy::render::mesh::PrimitiveTopology::TriangleList, default()).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners(y))
    }
    fn corners(y: f32) -> Vec<[f32; 3]> {
        vec![[0.0, y, 0.0], [1.0, y, 0.0], [0.0, y, 1.0]]
    }

    /// An interior of one plain block, and a door of its own, over a hull of three geosets: a wall at height 1 with a lining, a window at
    /// height 2, and a wall at height 3 that is cut, what is left of it at height 4 and the door's piece at height 5.
    fn interior(world: &mut World) -> Interior {
        let mut shapes = Shapes::default();
        shapes.block(Paint::plain(Look::Plain), Vec3::ZERO, Vec3::ONE, 1.0);
        let hull = vec![HullPart { positions: corners(1.0), left: Left::Whole, panes: vec![], pieces: vec![(0, triangle(1.0))] },
                        HullPart { positions: corners(2.0), left: Left::Nothing, panes: vec![(Vec3::Y * 2.0, triangle(0.0))], pieces: vec![] },
                        HullPart { positions: corners(3.0), left: Left::Cut(triangle(4.0)), panes: vec![], pieces: vec![(1, triangle(5.0))] }];
        let nodes = vec![Node { name: "interior", at: Vec3::ZERO, shapes }, Node { name: "door", at: Vec3::X, shapes: Shapes::default() }];
        let plan = Plan { nodes, hull, glass: &[[0.1, 0.2, 0.3, 0.4]], lamplight: |_| 0.0 };
        let mut props = Props { meshes: HashMap::new(), surfaces: HashMap::new(), materials: Game::empty(SchemaSet::default()), missing: vec![], archives: vec![] };
        let mut state = SystemState::<Fitter>::new(world);
        state.get_mut(world).make("test", plan, &mut props, Instant::now())
    }

    /// A world with what `Fitter` reads and changes, empty.
    fn world() -> World {
        let mut world = World::new();
        world.insert_resource(GameData(Game::empty(SchemaSet::default())));
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<LevelMaterial>>();
        world.init_resource::<Assets<Image>>();
        world
    }

    /// A vehicle whose model has none of the interior's hull (`Fitter::hang`) keeps its model as it is, with nothing hung in it, and is marked,
    /// so that `Fitter::fit` doesn't try, and say so, again every frame.
    #[test]
    fn a_vehicle_with_another_hull_stays_as_it_is() {
        let mut world = world();
        let mut made = interior(&mut world);
        let root = world.spawn((LevelObject(0), Transform::default())).id();
        let other = part(&mut world, root, 9.0, &Handle::default());
        let mut state = SystemState::<Fitter>::new(&mut world);
        state.get_mut(&mut world).hang(&mut made, root, "a vehicle");
        state.apply(&mut world);
        assert!(world.get::<Fitted>(root).is_some());
        assert_eq!(world.get::<Children>(root).map(|c| c.to_vec()), Some(vec![other]));
    }

    /// A vehicle that the map editor's light switch had turned indoors before it was fitted (`Fitter::hang`): its lining is drawn as the part
    /// it's of is now, with that part's own look on it to go back to, and the interior and the panes by the part's own light, outdoors, for
    /// the switch to turn with the rest. The window's part is gone, the cut one is drawn with what is left of it and what is cut out hangs
    /// from the door's own node, both as the switch has them too; and the vehicle is marked.
    #[test]
    fn a_vehicle_already_switched_is_fitted_in_its_own_light() {
        let mut world = world();
        let lit = |indoor: bool| LevelMaterial { base: default(), extension: Lamps { indoor, ..default() } };
        let [own, switched] = [false, true].map(|indoor| world.resource_mut::<Assets<LevelMaterial>>().add(lit(indoor)));
        let mut made = interior(&mut world);
        let root = world.spawn((LevelObject(0), Transform::default())).id();
        let [wall, window, cut] = [1.0, 2.0, 3.0].map(|y| part(&mut world, root, y, &switched));
        for p in [wall, window, cut] {
            world.entity_mut(p).insert(OwnLook::Level(own.clone()));
        }
        let mut state = SystemState::<Fitter>::new(&mut world);
        state.get_mut(&mut world).hang(&mut made, root, "a vehicle");
        state.apply(&mut world);
        assert!(world.get::<Fitted>(root).is_some() && world.get_entity(window).is_err() && world.get_entity(wall).is_ok());
        let mut hung = world.query::<(&MeshMaterial3d<LevelMaterial>, Option<&OwnLook>, &Transform)>();
        let hung: Vec<_> = hung.iter(&world).filter(|(m, ..)| m.0 != switched).map(|(m, o, t)| (m.0.clone(), o.is_some(), t.translation)).collect();
        // (the block and the pane, each lit outdoors)
        assert_eq!(hung.len(), 2);
        let materials = world.resource::<Assets<LevelMaterial>>();
        for (material, own, _) in &hung {
            assert!(!own && !materials.get(material).expect("made").extension.indoor);
        }
        assert!(hung.iter().any(|(m, _, at)| *at == Vec3::Y * 2.0 && matches!(materials.get(m).map(|m| m.base.alpha_mode), Some(AlphaMode::Blend))));
        // (the wall and its lining, what is left of the cut one and the door's piece, as the switch has them, each with its own look kept)
        let mut of_hull = world.query::<(&MeshMaterial3d<LevelMaterial>, &OwnLook, &Mesh3d, &ChildOf)>();
        let mut of_hull: Vec<(f32, Entity)> = of_hull.iter(&world).filter(|(m, o, ..)| m.0 == switched && matches!(o, OwnLook::Level(l) if *l == own)).map(|(_, _, mesh, of)| {
            let mesh = world.resource::<Assets<Mesh>>().get(&mesh.0).expect("made");
            let Some(VertexAttributeValues::Float32x3(p)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { panic!("no corners") };
            (p[0][1], of.parent())
        }).collect();
        let node = |name: &str, world: &mut World| world.query::<(Entity, &Name)>().iter(world).find(|(_, n)| n.as_str() == name).expect("a node").0;
        let (inside, door) = (node("interior", &mut world), node("door", &mut world));
        of_hull.sort_by_key(|&(y, e)| (y as i32, e != root));
        assert_eq!(of_hull, vec![(1.0, root), (1.0, inside), (4.0, root), (5.0, door)]);
        assert_eq!(world.get::<Transform>(door).map(|t| t.translation), Some(Vec3::X));
    }
}
