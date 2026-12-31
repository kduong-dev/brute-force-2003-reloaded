//! The engines of the ships with rooms as they are drawn (#982, #975): the flames, the glow, the light and the dust of a ship's jets, for what
//! the ship is doing. The rules, the numbers and where they come from are the library's (`bf_viewer::ship_rooms::jets`), and so is
//! where each ship's jets are; a ship's own module hands those over with the rest of it (play_ship_kit.rs `Body::jets`). What the ship is
//! doing is the component `Flight` on the entity that its parts hang under (thrust, speed, height), all 0 for one that is parked: nothing of
//! this is seen then, and nothing flies the ships yet. What does is to write that component, and nothing else here. Each ship on the map has
//! its own, whoever put it there, a test hook or the map editor (#1016): they go with it where it is moved to, and when it goes, and the dust
//! that they raised goes then too.
//!
//!  - **The flames** (`burn`): a run of the game's effect a jet, carried by the ship, which makes its cards while the jet burns, with the
//!    factors on their size and speed that the jet asks for (`ale_fx::Factors`).
//!  - **The light**: a lamp a jet, as the game's effects have theirs (`level_scene::lamp_light`), without a shadow, as those.
//!  - **The glow** and **the dust** (`shine`): a mesh each for a ship, made anew every frame, as the effects' ribbons are.
//!
//! Test hook: `BF_TEST_SHIP_STATE=<thrust>,<speed>,<height>[;<s>,<thrust>,<speed>]...` (`Stage`).

use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::NoFrustumCulling;
use bf_viewer::ale_fx::{AleAssets, AleEffect, Factors};
use bf_viewer::bf::character::Address;
use bf_viewer::bf::hash::h;
use bf_viewer::level_scene::lamp_light;
use bf_viewer::scene::{mip_image, OffscreenView};
use bf_viewer::ship_rooms::jets::{Nozzle, Spot, Blow, Dust, Flame, Flight, Jets, DUST_PICTURE, FLAME, GLOW_PICTURE, LIGHT};

use super::ships::{numbers, settle, ShipsUpdate};
use super::*;

/// The pilot's engine start and stop are applied before the flames and dust, even in muted runs.
#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone)]
pub(super) struct Power;

/// Lift mouth for the ships without modelled collars. Reloaded's plume size is based on the Phoenix's.
const fn lift(x: f32, y: f32, z: f32, radius: f32) -> Nozzle {
    Nozzle { at: Vec3::new(x, y, z), radius, top: y + 0.4 }
}

/// Round blue halo across a tail port. Reloaded's choice of tint and brightness.
const fn halo(at: Vec3, diameter: f32) -> Spot {
    Spot { at, size: Vec2::splat(diameter), white: 0.25, strong: 0.85 }
}

/// Atlas flame origin inside the tail duct, from the shared lift-jets design (lift.py).
const TAIL: Vec3 = Vec3::new(0.0, 11.45, 22.6);

/// The Atlas row in #982's lift.py places the paired nozzles and defines their collar heights.
pub(super) const ATLAS_PORT: Vec3 = Vec3::new(0., 11.45, 26.8);

/// #983's three lift pairs and single large exhaust. The halo sits at the lip of the duct.
pub(super) const ATLAS: Jets = Jets {
    lift: &[
        Nozzle { at: Vec3::new(3.40, 2.74, -17.), radius: 0.55, top: 3.45 },
        Nozzle { at: Vec3::new(2.30, 3.19, 9.), radius: 0.55, top: 3.80 },
        Nozzle { at: Vec3::new(7., 10.38, 14.50), radius: 0.75, top: 10.95 },
    ],
    main: &[TAIL],
    cruise: Factors { wide: 1.18, long: 1.38, fast: 1.25, strong: 1.1 },
    full: Factors { wide: 1.28, long: 2.0, fast: 2.3, strong: 1.4 },
    spots: &[halo(ATLAS_PORT, 5.0)],
    lamps: &[(Vec3::new(0.0, 11.45, 27.5), 7.0)],
};

/// The Dropship's single pod and Ship-X's twin pods in #974. Port and vent positions are guesses
/// from the rear views. Only editor vehicles receive these effects, never a scripted campaign model.
pub(super) fn shrike(dropship: bool) -> &'static Jets {
    /// The rear edge of the Dropship's troop pod.
    const POD: Vec3 = Vec3::new(0., -4.2, 19.25);
    /// The backs of Ship-X's smaller pods.
    const PAIR: [Vec3; 2] = [Vec3::new(-11.6, -0.35, 16.1), Vec3::new(11.6, -0.35, 16.1)];
    /// The broad single jet below the pod's lip.
    const DROP: Jets = Jets {
        lift: &[lift(3.0, -6.4, 11.5, 0.8), lift(3.5, -5.4, -15.0, 0.65)],
        main: &[POD], spots: &[halo(POD, 4.0)], lamps: &[(POD, 6.)],
        cruise: Factors { wide: 1.0, long: 1.4, fast: 1.2, strong: 1.0 },
        full: ATLAS.full,
    };
    /// The twin jets and the lift vents below the two pods.
    const X: Jets = Jets {
        lift: &[lift(11.6, -2.5, 10.5, 0.65), lift(2.2, -2.1, -9.6, 0.5)],
        main: &PAIR, spots: &[halo(PAIR[0], 2.9), halo(PAIR[1], 2.9)], lamps: &[(PAIR[0], 5.), (PAIR[1], 5.)],
        cruise: Factors { wide: 0.8, long: 1.1, fast: 1.2, strong: 1.0 },
        full: DROP.cruise,
    };
    if dropship { &DROP } else { &X }
}

/// BF_TEST_SHIP_STATE=<thrust>,<speed>,<height>[;<s>,<thrust>,<speed>]...: the ships on the map do as if they flew so (`Flight`: the thrust 0 to
/// 1, the speed in m/s), for pictures of their jets. They hang so high (m) over the place where they would stand, with all they stop
/// (`Body::hangs`), and stay there; from `s` seconds after a ship was put there on it has the next thrust and speed. For example `0.1,0,6`
/// hovers 6 m up, `0.5,30,40` cruises, and `0.1,0,0;3,0.01,0` is down and lets its jets go out after 3 s.
#[derive(Resource, Clone, Debug, PartialEq)]
pub(super) struct Stage {
    first: Flight,
    /// from when on (s) which thrust and speed
    later: Vec<(f32, f32, f32)>,
}

impl Stage {
    /// The hook from the environment; None when it isn't set or doesn't read (said).
    fn from_env() -> Option<Stage> {
        let v = std::env::var("BF_TEST_SHIP_STATE").ok()?;
        let stage = Stage::parse(&v);
        if stage.is_none() {
            eprintln!("BF_TEST_SHIP_STATE={v:?}: wants <thrust>,<speed>,<height>[;<s>,<thrust>,<speed>]...: the ships are parked");
        }
        stage
    }

    /// `from_env` on a value, so that a test can read it without the environment.
    fn parse(v: &str) -> Option<Stage> {
        let mut parts = v.split(';').map(numbers);
        let first = match parts.next()??[..] {
            [thrust, speed, height] => Flight { thrust, speed, height },
            _ => return None,
        };
        let later = parts.map(|p| match p?[..] {
            [from, thrust, speed] => Some((from, thrust, speed)),
            _ => None,
        }).collect::<Option<Vec<_>>>()?;
        Some(Stage { first, later })
    }

    /// What a ship does `seconds` after it was put on the map.
    fn at(&self, seconds: f32) -> Flight {
        let now = self.later.iter().rfind(|l| l.0 <= seconds);
        now.map_or(self.first, |&(_, thrust, speed)| Flight { thrust, speed, ..self.first })
    }

    /// How high over their places the ships hang (m).
    pub(super) fn height(&self) -> f32 {
        self.first.height
    }
}

/// Farther than this (m) no ship flies in a frame: 40 m/s are 2.7 at 15 frames a second. So the map editor has put it elsewhere, and the dust that
/// it had raised goes, instead of hanging where the ship was for the seconds it has left. Reloaded's own.
const LEAP: f32 = 5.0;

/// A ship's engines, on the entity that its parts hang under, beside what it is doing (`Flight`).
#[derive(Component)]
#[require(Flight)]
pub(super) struct Engines {
    jets: &'static Jets,
    /// the ship's number in the arena, which it keeps when it stands anew (`Arena::stand`): its dust doesn't lie on the ship
    object: u32,
    blow: Blow,
    /// Pilot demand before spool and glow. Staged and unpiloted effects use their speed curve.
    pub(super) fan_demand: Option<f32>,
    dust: Dust,
    /// how long it has been there (s), for the test hook
    age: f32,
    /// where it was in the frame before (`LEAP`)
    was: Vec3,
}

impl Engines {
    /// The engines of the ship that is `object` in the arena, off.
    pub(super) fn new(jets: &'static Jets, object: u32) -> Engines {
        Engines { jets, object, blow: Blow::default(), fan_demand: None, dust: Dust::new(0x5EED ^ object), age: 0.0, was: Vec3::ZERO }
    }
}

/// One of the flames of the ship `of`, on the effect that draws it.
#[derive(Component)]
struct Burns {
    of: Entity,
    flame: Flame,
}

/// The light of one of the jets of the ship `of`, by its number (`Jets::lights`).
#[derive(Component)]
struct Shines {
    of: Entity,
    number: usize,
}

/// A mesh of cards that is made anew every frame: the glow of the ship `of`'s jets, or their dust.
#[derive(Component)]
struct Cards {
    of: Entity,
    dust: bool,
}

/// The ships' engines, with the hook that sets what the ships do: in the ships' own schedule, once they are where they are to be this frame. Without
/// a ship that has jets none of it runs.
pub(super) fn plugin(app: &mut App) {
    if let Some(stage) = Stage::from_env() {
        app.insert_resource(stage);
    }
    app.add_systems(ShipsUpdate, (fit, burn).chain().after(settle).after(Power).run_if(in_state(AppState::Playing).and(any_with_component::<Engines>)))
        .add_systems(ShipsUpdate, shine.after(burn).run_if(in_state(AppState::Playing).and(any_with_component::<Cards>)));
}

/// Gives a ship that has just been put on the map what its jets are drawn with: a run of the effect a flame, a lamp a jet, and the two meshes. Without
/// the effect or a picture in the player's files it goes without them, and the log says so.
#[allow(clippy::too_many_arguments)]
fn fit(mut commands: Commands, ships: Query<(Entity, &Engines), Added<Engines>>, mut game: ResMut<GameData>, mut ale: Option<ResMut<AleAssets>>,
       mut images: ResMut<Assets<Image>>, mut materials: ResMut<Assets<StandardMaterial>>, mut meshes: ResMut<Assets<Mesh>>) {
    for (ship, engines) in &ships {
        let jets = engines.jets;
        let fx = ale.as_deref_mut().and_then(|ale| {
            let strongest = |f: Flame| jets.burns(&f, Blow { lift: 1.0, main: 2.0, ..default() }).map_or(1.0, |f| f.strong);
            ale.brighten(&mut meshes, jets.flames().map(strongest).fold(1.0, f32::max));
            ale.load_recorded_facing(&mut game.0, &mut images, &mut materials, h(FLAME))
        });
        if fx.is_none() {
            eprintln!("the ships' jets have no flames: there is no effect {FLAME:?} in the game's files");
        }
        for (i, (flame, fx)) in jets.flames().zip(fx.iter().cycle()).enumerate() {
            let mut run = AleEffect::new(fx.clone(), 0.0, 0x9E37_79B9u32.wrapping_mul(i as u32 + 1)).with_carried().staying();
            run.active = false;
            // (the effect so that its emitter, which throws the cards along its y, is where the flame begins)
            let mouth = Transform::from_translation(flame.at).with_rotation(Quat::from_rotation_arc(Vec3::Y, flame.way));
            let at = Transform::from_matrix(mouth.compute_matrix() * fx.mouth().compute_matrix().inverse());
            commands.spawn((at, Visibility::default(), run, Burns { of: ship, flame }, ChildOf(ship)));
        }
        for (number, light) in jets.lights(Blow::default()).enumerate() {
            commands.spawn((lamp_light([0.0; 3], light.range), Transform::from_translation(light.at), Visibility::Hidden, Shines { of: ship, number }, ChildOf(ship)));
        }
        for (dust, id) in [(false, GLOW_PICTURE), (true, DUST_PICTURE)] {
            let Some(mut mips) = game.0.texture_mips(id) else {
                eprintln!("the ships' jets go without their {}: there is no picture h_{id:08x} in the game's files", if dust { "dust" } else { "glow" });
                continue;
            };
            if !dust {
                // (the glow is added by its colour alone, so its picture's alpha isn't to count)
                mips.map_texels(|p| p[3] = 255);
            }
            // (as the effects' own cards are drawn, ale_fx.rs `compile`: what is added by its stored numbers, the smoke by its alpha)
            let picture = images.add(mip_image(&mips, if dust { TextureFormat::Rgba8UnormSrgb } else { TextureFormat::Rgba8Unorm }, [Address::Clamp; 2]));
            let look = StandardMaterial { base_color: Color::WHITE, base_color_texture: Some(picture), unlit: true, double_sided: true, cull_mode: None, fog_enabled: false,
                                          alpha_mode: if dust { AlphaMode::Blend } else { AlphaMode::Add }, ..default() };
            // (one card of no size to begin with: bevy can't take in a mesh without anything in it)
            let drawn = (Mesh3d(meshes.add(cards(&[([Vec3::ZERO; 4], [0.0; 4])]))), MeshMaterial3d(materials.add(look)), NotShadowCaster, NoFrustumCulling, Transform::IDENTITY, Visibility::Hidden, Cards { of: ship, dust });
            // (the glow goes with the ship; the dust stays where it was raised)
            if dust { commands.spawn(drawn) } else { commands.spawn((drawn, ChildOf(ship))) };
        }
    }
}

/// Takes each ship's engines on by a frame for what the ship is doing, and sets their flames and their lamps to that.
fn burn(time: Res<Time>, stage: Option<Res<Stage>>, mut ships: Query<(&mut Engines, &mut Flight, &GlobalTransform)>, mut flames: Query<(&Burns, &mut AleEffect)>,
        mut lamps: Query<(&Shines, &mut PointLight, &mut Visibility)>) {
    let (dt, arena) = (time.delta_secs(), world::arena());
    for (mut engines, mut flight, at) in &mut ships {
        let Engines { jets, object, blow, fan_demand, dust, age, was } = &mut *engines;
        // (one that has come this frame has no place yet in what its parts go by, and raises nothing)
        let here = *age > 0.0;
        *age += dt;
        if let Some(stage) = &stage {
            *flight = stage.at(*age);
            blow.step(*flight, dt);
        } else if let Some(demand) = *fan_demand {
            blow.step_with_lift(*flight, demand, dt);
        } else {
            blow.step(*flight, dt);
        }
        if here && at.translation().distance(*was) > LEAP {
            *dust = Dust::new(0x5EED ^ *object);
        }
        *was = at.translation();
        if let Some(arena) = arena.as_ref().filter(|_| here) {
            // (none where there is water over it: that raises no dust, and what drifts out over it stays as high as it was)
            let ground = |at: Vec2, under: f32| {
                let floor = arena.floor_below_except(at.x, at.y, under, world::Body::Thing, &[*object])?.0;
                arena.liquid_at(at.x, at.y, floor).is_none().then_some(floor)
            };
            dust.step(jets, &at.compute_transform(), flight.height, blow.lift, dt, ground);
        }
    }
    for (burns, mut run) in &mut flames {
        let Ok((ship, ..)) = ships.get(burns.of) else { continue };
        let factors: Option<Factors> = ship.jets.burns(&burns.flame, ship.blow);
        run.active = factors.is_some();
        run.factors = factors.unwrap_or(run.factors);
    }
    for (shines, mut lamp, mut seen) in &mut lamps {
        let Ok((ship, ..)) = ships.get(shines.of) else { continue };
        let Some(light) = ship.jets.lights(ship.blow).nth(shines.number) else { continue };
        let lit = light.strong > 0.005;
        seen.set_if_neq(if lit { Visibility::Inherited } else { Visibility::Hidden });
        if lit {
            *lamp = lamp_light((LIGHT * light.strong).to_array(), light.range);
        }
    }
}

/// A mesh of flat cards, each with the whole of the picture on it: its corners, from the picture's lower left on round it, and its colour
/// (linear, its opacity last).
fn cards(all: &[([Vec3; 4], [f32; 4])]) -> Mesh {
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, all.iter().flat_map(|c| c.0).map(|p| p.to_array()).collect::<Vec<_>>())
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, all.iter().flat_map(|_| [[0.0f32, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]]).collect::<Vec<_>>())
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, all.iter().flat_map(|c| [c.1; 4]).collect::<Vec<_>>())
        .with_inserted_indices(Indices::U32((0..all.len() as u32).flat_map(|k| [0, 1, 2, 0, 2, 3].map(|i| 4 * k + i)).collect()))
}

/// Makes the meshes of each ship's glow and dust for this frame, turned to the camera where they are to be; hidden while there is nothing in them,
/// and left as they are then: a mesh that is touched is sent to the renderer again. The dust of a ship that is gone goes too.
fn shine(mut commands: Commands, ships: Query<(&Engines, &GlobalTransform)>, camera: Query<&GlobalTransform, (With<Camera3d>, Without<OffscreenView>)>,
         mut drawn: Query<(Entity, &Cards, &Mesh3d, &mut Transform, &mut Visibility)>, mut meshes: ResMut<Assets<Mesh>>) {
    let Some(camera) = camera.iter().next() else { return };
    let eye = camera.translation();
    for (on, of, mesh, mut at, mut seen) in &mut drawn {
        let Ok((ship, place)) = ships.get(of.of) else {
            // (the glow went with it)
            commands.entity(on).despawn();
            continue;
        };
        let mut all: Vec<([Vec3; 4], [f32; 4])> = vec![];
        if of.dust && !ship.dust.is_empty() {
            /// Nearer to the eye than the second (m) a puff begins to fade, and at the first it is gone: nobody looks through the edge of one.
            const NEAR: (f32, f32) = (1.5, 5.5);
            let (right, up, ahead) = (camera.right().as_vec3(), camera.up().as_vec3(), camera.forward().as_vec3());
            let mut puffs: Vec<_> = ship.dust.drawn().map(|p| ((p.at - eye).dot(ahead), p)).filter(|p| p.0 > NEAR.0).collect();
            puffs.sort_by(|a, b| b.0.total_cmp(&a.0));
            // (sorted among the rest that is seen through by the ship's own distance)
            at.translation = place.translation();
            for (far, p) in puffs {
                let (sin, cos) = p.turn.sin_cos();
                let (x, y) = ((right * cos + up * sin) * p.size / 2.0, (up * cos - right * sin) * p.size / 2.0);
                let middle = p.at - at.translation;
                let c = Color::srgb_from_array(p.colour.to_array()).to_linear();
                let alpha = p.alpha * ((far - NEAR.0) / (NEAR.1 - NEAR.0)).min(1.0);
                all.push(([middle - x - y, middle + x - y, middle + x + y, middle - x + y], [c.red, c.green, c.blue, alpha]));
            }
        } else if !of.dust {
            // (in the ship's frame, which its entity hangs in)
            let eye = place.affine().inverse().transform_point3(eye);
            all.extend(ship.jets.glow(ship.blow, eye).iter().map(|c| ([c.at - c.across - c.up, c.at + c.across - c.up, c.at + c.across + c.up, c.at - c.across + c.up], c.colour.extend(1.0).to_array())));
        }
        seen.set_if_neq(if all.is_empty() { Visibility::Hidden } else { Visibility::Inherited });
        if all.is_empty() {
            continue;
        }
        if let Some(mesh) = meshes.get_mut(&mesh.0) {
            *mesh = cards(&all);
        }
    }
}

#[cfg(test)]
mod tests {
    use bf_viewer::phoenix::jets::JETS;

    use super::*;

    /// The hook reads as its doc says, each state holds from its time on, and a value that doesn't read is none.
    #[test]
    fn the_hook_reads() {
        let stage = Stage::parse("0.1, 0, 6; 2,0.5,16 ;4,1,40").expect("a state");
        assert_eq!(stage.height(), 6.0);
        let at = |s: f32| { let f = stage.at(s); (f.thrust, f.speed, f.height) };
        assert_eq!([0.0, 1.9, 2.0, 5.0].map(at), [(0.1, 0.0, 6.0), (0.1, 0.0, 6.0), (0.5, 16.0, 6.0), (1.0, 40.0, 6.0)]);
        for bad in ["", "0.1", "0.1,0", "0.1,0,6;2", "0.1,0,6;", "a,0,6"] {
            assert_eq!(Stage::parse(bad), None, "{bad:?}");
        }
    }

    /// The dust that a ship has raised is there while it stands and as it flies on, and gone once the map editor has put the ship elsewhere.
    #[test]
    fn no_dust_stays_where_a_ship_was_taken_from() {
        let mut app = App::new();
        app.init_resource::<Time>().add_systems(Update, burn);
        let mut engines = Engines::new(&JETS, 1);
        engines.dust.step(&JETS, &Transform::from_xyz(0.0, 6.0, 0.0), 6.0, 1.0, 0.5, |_, _| Some(0.0));
        assert!(!engines.dust.is_empty(), "it raises some, 6 m up");
        let ship = app.world_mut().spawn((engines, GlobalTransform::default())).id();
        let left = [0.0, 0.0, 2.7, 40.0].map(|x| {
            *app.world_mut().get_mut::<GlobalTransform>(ship).unwrap() = GlobalTransform::from_xyz(x, 6.0, 0.0);
            app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_millis(66));
            app.update();
            !app.world().get::<Engines>(ship).unwrap().dust.is_empty()
        });
        assert_eq!(left, [true, true, true, false]);
    }
}
