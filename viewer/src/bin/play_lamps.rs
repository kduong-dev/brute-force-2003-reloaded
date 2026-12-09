//! The lamps that go out with something (#308; viewer/docs/levels/terrain-hue-and-light-objects.md
//! "Lights that go with their object"): a lamp is a point light-object of the level (`LevelLamp`),
//! and the game takes one out of the world in two ways.
//!  * **With its object.** A light-object with a `<parent>` link of type 1 or 2 to a placed object
//!    goes out with it. The game's light-object ticks (vtable +0x6c, 0x14f1d0) and each tick asks
//!    its link (FUN_0015ed30) whether its object is still there; once the link's object pointer
//!    has been cleared (the object's destructor clears every weak pointer to it, FUN_001553f0 ->
//!    FUN_0008f720: the end of a break's countdown, FUN_0015ae30, or a destroyer's removal) that
//!    returns 1, the tick returns 0, and the world takes the light out (FUN_000d9840 ->
//!    FUN_000db3e0), whatever the link's type. So a torch's glow (m01_a, m01_b, m05_b, m05_y: a
//!    lamp on the holder's hardpoint, with the flame beside it, a placed effect:
//!    play_placed_fx.rs) is put out when its holder breaks, and m14_d's three lamps with the
//!    capsules they hang on. 15 lamps over 7 levels hang on a breakable object
//!    (`LevelLamp::parent`); more hang on one that only dies and stays (the 40 hp sconces), which
//!    never go.
//!  * **By a destroyer-trigger.** 1019 lamps over 25 levels are named by a destroyer (the mission
//!    levels' lamp posts and fixtures: m04_c has 140): each has a router listening to its
//!    fixture's DESTROYED and a destroyer behind it, and the destroyer takes the light out at
//!    once, FUN_00200b70 -> FUN_000db3e0 (a light-object has no debris list). play_triggers.rs
//!    runs the destroyer and hands the lamp here (`LampsOut::put_out`); before, it logged "removes
//!    the placed ..." and left the lamp lit for good.
//!  * **At the first tick, for a link with nothing.** A light-object whose link finds no object
//!    or hardpoint (an empty parent name, 7 lamps on m14_d and e16, or a hardpoint the parent's
//!    model lacks: none) is taken out at its first tick by the same test (0x14f1d0, FUN_0015ed30
//!    returns 1). It isn't in `Level::lamps` at all (`bf/level.rs` `Link`, #327), so nothing
//!    here puts it out.
//!
//! The level's lamps are lit by the level materials from a buffer they share (lamps.wgsl,
//! `LevelLamps`), and by the characters through `lamp_light_at`: a lamp put out has its colour
//! zeroed in the buffer and is skipped there (`LampsOut`).
//!
//! Test hooks: `BF_LINK_LOG=1` logs each lamp put out (and each placed effect taken away or
//! stopped, play_placed_fx.rs). The recipes are in scenery.md ("Verified").
//! `BF_TEST_LAMP=<x>,<y>,<z>,<range>,<r>,<g>,<b>[;...]` (#272) puts a lamp at each place from the
//! start, as the light effects' lamps are made (`level_scene::lamp_light`: bevy lights it by
//! colour x (1 - (d / range)^2) x N.L, src/lighting.wgsl; the colour 0-1 a channel as the game
//! keeps it): to light a surface by a known lamp and measure what it takes.

use std::collections::{HashMap, HashSet};

use bevy::render::storage::ShaderStorageBuffer;
use bf_viewer::level_scene::{lamp_move, lamp_off, touch_materials, LevelLamps, LevelMaterial};

use super::*;

/// The lamps put out on this map, and what's left to do about them.
#[derive(Resource, Default)]
pub struct LampsOut {
    /// the lamps put out so far: their indices in `Level::lamps`
    pub off: HashSet<usize>,
    /// the lamps that hang on a placed object that can go, with its breakable's number
    /// (`Arena::breakable`); made when the map's arena is up
    watch: Option<Vec<(usize, usize)>>,
    /// lamps a destroyer-trigger has taken out, not put out yet (`put_out`)
    pending: Vec<usize>,
    /// frames until the level materials are touched, after the buffer changed (`lamps_out`)
    touch: Option<u32>,
    /// the lamps the map editor's selection has moved with the object they hang on (#624,
    /// play_editor_follow.rs): where each is now, by its index in `Level::lamps` (the characters'
    /// light, `lamp_light_at`; the level materials' is in the light buffer, `move_lamp`)
    pub moved: HashMap<usize, Vec3>,
}

impl LampsOut {
    /// A destroyer-trigger takes lamp `lamp` (its index in `Level::lamps`) out of the world: it's
    /// put out on this frame's `lamps_out`, or the next if the triggers ran after it.
    pub fn put_out(&mut self, lamp: usize) {
        if !self.off.contains(&lamp) && !self.pending.contains(&lamp) {
            self.pending.push(lamp);
        }
    }

    /// Lamp `lamp` (its index in `Level::lamps`) put at `at` by the map editor's selection, with the
    /// object it hangs on (#624, play_editor_follow.rs): its place in the light buffer the level
    /// materials read (`lamp_move`, in `buffer`; their bind groups made again TOUCH_AFTER frames on
    /// at most, as after a lamp put out, so that a drag's frames, each moving it, don't put the touch
    /// off for good) and for the characters (`moved`). A lamp put out stays out where it's moved.
    pub fn move_lamp(&mut self, lamp: usize, at: Vec3, buffer: Option<&mut ShaderStorageBuffer>) {
        if let Some(b) = buffer {
            lamp_move(b, lamp, at);
        }
        self.moved.insert(lamp, at);
        self.touch.get_or_insert(TOUCH_AFTER);
    }
}

/// Frames the light buffer's change is given to reach the GPU before the materials' bind groups
/// are made again from it: a bind group made before the new buffer is prepared would still hold
/// the old one. One frame on, the lamp's light left the railing on m01_a in the frame its holder's
/// model did (the railing's mean red 79.48 -> 79.31); with two frames it took a frame more. Touched
/// in the same frame, the bind groups might be made before the buffer is prepared: not tried.
const TOUCH_AFTER: u32 = 1;

pub fn plugin(app: &mut App) {
    app.init_resource::<LampsOut>()
        .add_systems(OnEnter(AppState::Playing), (|mut commands: Commands| commands.insert_resource(LampsOut::default())).after(setup))
        .add_systems(OnEnter(AppState::Playing), test_lamps.after(setup))
        .add_systems(Update, lamps_out.after(super::scenery::SceneryStep).run_if(in_state(AppState::Playing)));
}

/// BF_TEST_LAMP's lamps: `<x>,<y>,<z>,<range>,<r>,<g>,<b>` separated by `;`, an entry that isn't
/// seven numbers skipped.
fn parse_test_lamps(text: &str) -> Vec<(Vec3, f32, [f32; 3])> {
    text.split(';').filter_map(|entry| {
        let f: Vec<f32> = entry.split(',').filter_map(|v| v.trim().parse().ok()).collect();
        (f.len() == 7).then(|| (Vec3::new(f[0], f[1], f[2]), f[3], [f[4], f[5], f[6]]))
    }).collect()
}

/// Test hook BF_TEST_LAMP (see the module notes): a lamp at each place it lists.
fn test_lamps(mut commands: Commands) {
    let Ok(text) = std::env::var("BF_TEST_LAMP") else { return };
    for (at, range, colour) in parse_test_lamps(&text) {
        println!("BF_TEST_LAMP: a lamp at {at:.2}, range {range:.2} m, colour {colour:?}");
        commands.spawn((bf_viewer::level_scene::lamp_light(colour, range), Transform::from_translation(at), Name::new("test lamp")));
    }
}

/// Puts out each lamp whose object has gone (`Arena::is_gone`) and each a destroyer has taken
/// (`LampsOut::put_out`), on that frame: in the light buffer the level materials read (`lamp_off`;
/// their bind groups are made again a frame on, `touch_materials`) and for the characters'
/// (`LampsOut::off`, `lamp_characters`).
#[allow(clippy::too_many_arguments)]
fn lamps_out(map: Res<MapLevel>, player: Res<Player>, lamps: Option<Res<LevelLamps>>, mut out: ResMut<LampsOut>,
             mut buffers: ResMut<Assets<ShaderStorageBuffer>>, mut materials: ResMut<Assets<LevelMaterial>>) {
    let Some(level) = map.0.as_ref() else { return };
    let arena = world::arena();
    if out.watch.is_none() {
        if let Some(arena) = &arena {
            let watch = level.lamps.iter().enumerate().filter(|(_, l)| l.parent != 0).filter_map(|(i, l)| {
                let object = level.objects.iter().position(|o| o.name == l.parent)?;
                Some((i, arena.breakable(object)?))
            }).collect();
            out.watch = Some(watch);
        }
    }
    let mut gone: Vec<(usize, &str)> = vec![];
    if let Some(arena) = &arena {
        gone.extend(out.watch.iter().flatten().filter(|(i, b)| !out.off.contains(i) && arena.is_gone(*b)).map(|&(i, _)| (i, "its object has gone")));
    }
    let pending = std::mem::take(&mut out.pending);
    for i in pending {
        if !out.off.contains(&i) && !gone.iter().any(|g| g.0 == i) {
            gone.push((i, "a destroyer takes it"));
        }
    }
    if !gone.is_empty() {
        if let Some(buffer) = lamps.and_then(|l| buffers.get_mut(&l.0)) {
            for &(i, _) in &gone {
                lamp_off(buffer, i);
            }
        }
        if std::env::var("BF_LINK_LOG").is_ok() {
            for &(i, why) in &gone {
                let l = &level.lamps[i];
                println!("t {:.2}: lamp h_{:08x} at {:.2} goes out: {why}", player.sim_time, l.name, out.moved.get(&i).unwrap_or(&l.at));
            }
        }
        out.off.extend(gone.iter().map(|g| g.0));
        out.touch = Some(TOUCH_AFTER);
    }
    if let Some(left) = out.touch {
        if left == 0 {
            let n = touch_materials(&mut materials);
            if std::env::var("BF_LINK_LOG").is_ok() {
                println!("t {:.2}: {n} level materials bound to the light buffer again", player.sim_time);
            }
            out.touch = None;
        } else {
            out.touch = Some(left - 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #272: BF_TEST_LAMP's entries are seven numbers each, the others skipped.
    #[test]
    fn test_lamps_are_seven_numbers() {
        let lamps = parse_test_lamps("0,1,2,5,1,0.5,0.25; bad;1,2,3,4,5,6;3,2,1,10,0.2,0.3,0.4");
        assert_eq!(lamps, vec![(Vec3::new(0.0, 1.0, 2.0), 5.0, [1.0, 0.5, 0.25]), (Vec3::new(3.0, 2.0, 1.0), 10.0, [0.2, 0.3, 0.4])]);
    }

    /// #624: a lamp the map editor moves keeps its new place for the characters and has the materials
    /// touched; a touch already counting down isn't put off by the next frame's move.
    #[test]
    fn a_moved_lamp_is_kept_and_touched() {
        let mut out = LampsOut::default();
        out.move_lamp(4, Vec3::new(1.0, 2.0, 3.0), None);
        assert_eq!((out.moved.get(&4), out.touch), (Some(&Vec3::new(1.0, 2.0, 3.0)), Some(TOUCH_AFTER)));
        out.touch = Some(0);
        out.move_lamp(4, Vec3::ZERO, None);
        assert_eq!((out.moved.get(&4), out.touch), (Some(&Vec3::ZERO), Some(0)));
    }

    /// #308: a lamp a destroyer takes is queued once, and not again once it's out.
    #[test]
    fn a_lamp_is_put_out_once() {
        let mut out = LampsOut::default();
        out.put_out(3);
        out.put_out(3);
        out.put_out(5);
        assert_eq!(out.pending, vec![3, 5]);
        out.pending.clear();
        out.off.insert(5);
        out.put_out(5);
        assert!(out.pending.is_empty());
        out.put_out(7);
        assert_eq!(out.pending, vec![7]);
    }
}
