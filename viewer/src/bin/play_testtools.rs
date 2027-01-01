//! The test map's developer tools (#111): demo tooling for trying features out, not part of the
//! game (no footage behind it; the keys, speeds and layout are the demo's choices). Only in a
//! test session (`cargo run --bin bf_play -- --test`), on the test map or any level it switched
//! to (play_testworld.rs: the sky, music and level menus, Y, U, L). None of the game's controls
//! use these keys.
//!
//!  - F: a free camera. The mouse looks (once captured), WASD flies along the view, Space up,
//!    Ctrl down, Shift four times faster; the character stands still meanwhile. Left click
//!    teleports the controlled character to the ground under the crosshair, right click to
//!    the ground under the camera, both back to the normal camera; F leaves it where it was.
//!  - N: the NPC menu. Up / Down (or the wheel) picks a row of its list, J the team (friend or
//!    enemy), ; the behaviour (dummy or fight) and ' whether it follows the controlled character
//!    (#364), for the next one; Enter or a click spawns the row picked on the ground under the
//!    crosshair, facing the controlled character. N or Esc closes it.
//!    The list: the predefined squads first (play_testsquad.rs #339: the campaign squad,
//!    game-options' five squad deathmatch squads and the four deathmatch class squads), under
//!    "[predefined squads]", then the character types under "[character types]" (#128): the
//!    squad's four, then every other character type the loaded archives define
//!    (`Game::character_types`), by display name with its archive and HP. A squad's row spawns
//!    its members together, the member in Tex's place at the crosshair and the others at their
//!    places in formation round it (`place_in_formation`).
//!    In the map editor the list is the NPC tool's browser list, the squads under "squads", and
//!    the click is at the mouse pointer, where a see-through copy shows the type or the squad's
//!    members (play_npc_ghost.rs).
//!    Spawned characters are `Player`s at the end of `Squad` with `npc` set: everything that
//!    acts on the squad acts on them (shots, blasts, Sentries, ragdolls, blood), but they're not
//!    in the formation, can't be taken control of and don't show on the HUD's portraits.
//!    - A type of the squad's is that squad slot's character. Any other type is slot OTHER: its
//!      model, clips, HP, weapons, flesh, blood decals and damage (its factors, hit parts and
//!      damage-multiplier, play_damage.rs) are its type's; what's still looked up by the
//!      squad's names (chatter, skills) reads nothing for it, so it's silent and has no skill
//!      (the species tickets, #129-#134).
//!    - Teams: the friend side is the squad's (team 0), the enemy side ENEMY_TEAM; the hooks can
//!      put one on any of the game's ten (`neutral`, NEUTRAL_TEAM, among them). An enemy sets
//!      off the squad's Sentries (play_sentry.rs); the crosshair turns red on one in its lock box
//!      and green on a friend under its centre (play_reticle.rs).
//!    - A dummy stands still where it was put (it doesn't dive from grenades), a target for the
//!      player only: the AI never fires at it (the product owner's choice: the squad shoots only
//!      enemies set to fight). One set to fight stays put (but dives from a grenade, as the
//!      squad does) and aims and fires at any hostile in sight with the squad AI's fire
//!      (`ai_fire`), and the squad AI fires back (play_brain.rs `glance`): a squadmate's shots stop
//!      at the first body in their way, as the player's do. NPCs take no pickups.
//!    - **Follow** (#364, the product owner's request, not the game's): a friend (the controlled
//!      character's team) set to follow trails the controlled character, whoever that is after a
//!      hand-over, by the squad's own follow in FOLLOW (Cover Me): play.rs `update_player` gives
//!      it to `orders::think` as it gives a squad member, so it runs play_follow.rs's states (it
//!      holds while he's within 11.2 m, chases a route to his point at the dash beyond it, stops
//!      within 9.8 m of him once he stops, and takes a cover point near him where the level has
//!      one, never one that another follower or a squad member has) with the squad's routes,
//!      steering and speeds (play_routes.rs, play_avoid.rs, play_speed.rs). It is the tutorial
//!      marines' follow (play_brain.rs) without a brain, and no squad slot: it joins no
//!      formation list, so its leader is always the controlled character. It combines with dummy
//!      and fight: a follower set to fight still fires at the hostile it sees (as it trails him,
//!      the upper body on the target) and a dummy one never fires. Set to stay again it stops
//!      where it is, facing the way it was going. An enemy (another team than the controlled
//!      character's) keeps the setting and doesn't act on it.
//!    - Outside the menu J switches the team of the NPC under the crosshair, ; its behaviour,
//!      ' whether it follows, Delete removes it; Shift+Delete removes every NPC.
//!  - O: the object menu, a list of every pickup type, every hand weapon (the rack's list),
//!    each grenade type, the breakable scenery, the four turret types and the hummer. Up / Down picks (Page Up / Down jumps a
//!    group); a see-through copy follows the crosshair on the ground; the wheel turns it 15
//!    degrees a notch; a click (or Enter) puts one there, and the menu stays open for more. O or
//!    Esc closes it. In the free camera the copy hangs in the air on the crosshair's ray
//!    (AIR_DISTANCE, Shift + the wheel), a line down to where it will land: a loose one placed
//!    there drops (play_pickups.rs's physics), scenery hangs where it's put (#116).
//!    - A pickup is a level's inventory-object, as the test map's grid (play_pickups.rs:
//!      `LatePickup`): walked over it is taken as on a map (the medkits and fruit, the ammo
//!      boxes and grenade packs, the OrgSen, the power-ups) and gone for good; everything is
//!      loose. Home puts the taken ones back where they were (play_testpickups.rs).
//!    - A weapon lies on its side, a lying gun with a full clip as the rack's (#17,
//!      play_weapon_pickups.rs): the prompt offers it, X held swaps it in, and it's gone; walked
//!      over, a squad member takes its rounds as from any lying gun.
//!    - A grenade lies as modelled; walking over it (the walk-over's reach, `powerups::in_reach`)
//!      adds one of its type, up to its stack-limit (the test map starts with a full stack, so
//!      only once some are used).
//!    - Breakable scenery (BREAKABLES: the radiation barrel, the missile rack, the supply crate)
//!      joins play_scenery.rs's list as a map's does (`LateBreakable`): shots, blasts and other
//!      objects' damage areas break it, it explodes and chains. With no collision on the flat
//!      floor, shots meet its model's box and characters walk through it.
//!    - Turrets (TURRETS, #538): the four turret types the levels define, each put as a level's
//!      turret-object is (play_placed_turrets.rs: its model with the hinges, its collision and its
//!      wreck's, its hit points and damage, its AI, the contact list, the lock and the HUD, as
//!      `find_turrets` makes a level's): the squad can take one over by holding X at it (A leaves,
//!      Y reprograms or destroys it) and a hostile one fires at the squad. It hangs where it's put,
//!      like the scenery. J in the menu (or its fifth button) sets the next one's team: hostile
//!      (ENEMY_TEAM, the level placements') or the squad's side (0).
//!    - The human turret's stand (#614): e05, e16, m03_b and m08_b stand each human turret on a static
//!      base at its own transform (`HUMAN_TURRET_STAND`, 40 hit points, no debris). The "scenery" group
//!      has the base alone ("Turret stand", with its hit points and collision: it dies of enough damage and
//!      stays) and the "turrets" group "Human turret on its stand": the base and e05's turret at one spot,
//!      one placement (the demo's own convenience: the levels place them as two objects), the turret's
//!      team as any turret's. play_placed_turrets.rs makes both.
//!    - The hummer (VEHICLES, #662) and the choppers (VEHICLES, #824: the attack chopper and a makeshift transport chopper), in a
//!      "vehicles" group: the drivable hummer a level places
//!      (play_placed_vehicles.rs: drawn as a level draws its own and lit by the level, its collision
//!      and blocker, its 100 hit points, the prompt, the ride, the exits, its sounds, its death and its
//!      wreck), named `vehicle:<n>` in hooks and logs. Put in the air it falls to the ground under the
//!      car physics (the PO's choice).
//!    - Effects for a body (EFFECTS, #397): two effect types of common's objecttypes that nothing in
//!      the game spawns, the Vengar aura (unused in the game) and `pshield` (an unspawned duplicate
//!      of the shields' hit-effect: the game plays its effect as a 0.3 s burst at a shield hit, so
//!      run continuously here it is the demo's). A click or Enter puts one on the controlled
//!      character, wherever the crosshair is (play_effects.rs `BodyRequests`: it rides the
//!      character's hips and goes with it), and again takes it off.
//!    - Effects with damage areas (DAMAGE_GROUP, #691): every effect type of the loaded data with a
//!      `<Damage>` record, the levels' fires, clouds and blasts (44 in the levels' and common's object
//!      types). A click or Enter starts the picked one once where the crosshair meets the world, as
//!      BF_TEST_EFFECT starts one: its ALE effects, light, sounds, shakes and damage areas, which hurt.
//!      A label two types share has each one's hash after it (`damage_label`), by which a hook names it.
//!    - ALE effects nothing starts (play_testfx.rs `UNUSED_ALE`, #397): the 139 effects of the
//!      effect library that no object type, trigger, script or the XBE names, in a group of their
//!      own. A click or Enter plays the picked one once where the crosshair meets the world (a ring
//!      marks the place), turned as the wheel has turned the copy.
//!    - Once or Stays (#691): J in the menu with an effect of the three groups picked (or its fifth
//!      button, BF_TEST_STAYS) sets how the effects are put from then. Once (at first) is as above;
//!      Stays places the effect where the crosshair meets the world (in the air in the free camera,
//!      where it hangs; an effect for a body too, at the spot), a placement that runs on and starts
//!      again as its emitters end, the last run's particles living out their lives
//!      (play_editor_effects.rs), saved with the map.
//!  - P: the scenery menu (play_testscenery.rs, #185): any level's buildings and static scenery,
//!    with the object menu's see-through copy, turn and air placement, drawn as its level draws
//!    it and joining the map's collision.
//!  - T: the squad menu (play_testsquad.rs, #302): any character type the NPC menu offers in
//!    each of the squad's four slots (real squad members, not NPCs), or a slot emptied; the
//!    controlled character's own type changed in place. Or a whole predefined squad (#339): the
//!    campaign squad or one of squad deathmatch's five, all four slots at once.
//!  - [: the gallery of the game's unused pictures and faces (play_testgallery.rs, #397): the
//!    textures nothing in the game uses, at their own size, a page at a time (Up / Down).
//!  - F5: the map editor's edit mode (play_editor.rs, #191): the squad leaves the world and the
//!    camera flies free (the right mouse button held looks), the tools acting at the mouse
//!    pointer; F5 again plays from where the pointer is. The menus' keys are the editor's tool
//!    registry's (`editor::TOOLS`), and what they put down is listed in its `Placements`. There
//!    the menus show on the editor's screen (play_editor_screen.rs, #520) in place of this panel:
//!    each publishes its list, pick and options to it (`editor_screen::ToolLists`) and takes the
//!    rows and buttons clicked there; their keys work as before.
//!  - Home: puts back every pickup taken on the map (play_testpickups.rs): the test map's grid
//!    and the ones the object tool put down, each where it was. Taken pickups are gone for good,
//!    as on a level; this is the test map's way to try them again.
//!
//! Not done: the enemy species' own behaviour (#110's sub-issues: their reactions, blood, death
//! clips), moving NPCs, removing placed objects, saving a layout.
//!
//! NPCs share the squad's characters, so what reaches a body later tells them apart by
//! `Player::who` (play_energy.rs's bolts, play_sonic.rs's rings), and a blast's thrower share
//! (play_grenade.rs, play_gas.rs) is the squad thrower's only.

use super::*;
use super::editor::{no_number, MAX_ID};
use bf_viewer::bf::hash::h;
use bf_viewer::level_scene::{ModelPart, Placed};

/// The tools' line in the controls panel (H).
pub const HELP: &str = "tools:   F5 edit mode (the map editor: the squad out, a free camera, the tools at the mouse pointer; F5 again plays from there)   Backspace twice: leave for the menu\n\
                        F free camera (WASD fly, Space / Ctrl up / down, Shift faster; left click: teleport to the crosshair, right click: under the camera)\n\
                        N spawn NPC   O place object (in the free camera: in the air, Shift + wheel: distance)   J / ; / ' / Delete: team / fight / follow you / remove the NPC under the crosshair (Shift+Delete: all)\n\
                        \\ place any level's buildings and scenery (P in edit mode)   P first-person view   Y sky   U music (Left / Right: previous / next; Shift+Enter: a bank's tracks one by one; the last five are bank tracks)   L switch level\n\
                        T squad: any character type in each of its four slots (1-4), or empty, your own too (Left / Right slot, Up / Down type, Enter put, Delete empty); or a predefined squad in all four (the campaign's, squad deathmatch's: the first rows)\n\
                        [ gallery of the game's unused pictures and faces (Up / Down: page)\n\
                        Home: put back every pickup taken (the grid's, and the ones placed with O), where they were   F6 the squad takes no damage (on / off: the map editor's invincibility, demo-own)\n\
                        F7 freeze the world (on / off: the map editor's freeze, demo-own; the AI, the shots and the effects stand, the camera and the tools work on)";
/// The NPC tool's follow key (#364): the apostrophe, beside ; (the fight key) as ; is beside J (the
/// team key), the home row's. Every letter is another control's in the demo (the game's, the test
/// map's, the hint and Squad Command panels'), and so are the digits 1-4, so the next punctuation
/// key takes it. In the NPC menu it sets whether the next one follows, outside it whether the NPC
/// under the crosshair does.
const FOLLOW_KEY: KeyCode = KeyCode::Quote;
/// The enemy side's team (`Player::team`): any number but the squad's 0 and the game's
/// self-hostile 7 (play_sentry.rs); BF_TEST_HOSTILE uses the same.
pub const ENEMY_TEAM: u8 = 1;
/// A neutral NPC's team (the hooks' `neutral`): the game's ALIGN_NEUTRAL (the ALIGN_ table
/// 0x3bc94c). In the team table only PC_NO_TEAM (7) and it are hostile to each other, so the
/// squad's crosshair stays blue on one (#141 take08 2.7-5.6 s).
pub const NEUTRAL_TEAM: u8 = 2;
/// The free camera's speed (m/s), Shift's factor, and the mouse's turn (rad per pixel: the
/// follow camera's, read_input). The editor's wheel changes the speed (`Tools::speed`).
const FLY_SPEED: f32 = 6.0;
const FLY_FAST: f32 = 4.0;
const LOOK: f32 = 0.004;
/// The free camera looks no further up or down than this (rad).
const FLY_PITCH: f32 = 1.5;
/// How far (m) the crosshair reaches for the ground, an NPC or a placement.
pub(super) const PICK_RANGE: f32 = 300.0;
/// An NPC within this far (m, across) of the crosshair's ground point counts as under it (a
/// body on the ground, or a near miss).
const NPC_REACH: f32 = 1.2;
/// A notch of the wheel turns the object this far (rad): 15 degrees.
pub(super) const TURN_STEP: f32 = std::f32::consts::PI / 12.0;
/// The object's see-through copy: its colour's alpha, and a glow added so it reads as a preview
/// on dark and light ground alike.
pub(super) const GHOST_ALPHA: f32 = 0.6;
pub(super) const GHOST_GLOW: LinearRgba = LinearRgba::rgb(0.05, 0.15, 0.2);
/// How many lines of the object list show at once.
pub(super) const LIST_LINES: usize = 9;
/// How long a tool's message shows (s): the test map's.
pub(super) const MESSAGE_TIME: f32 = 2.0;
/// How far along the crosshair (m) the free camera puts an object in the air at first (the
/// demo's choice).
const AIR_DISTANCE: f32 = 4.0;
/// How far (m) a notch of Shift + the wheel moves it along the crosshair (the demo's).
pub(super) const AIR_STEP: f32 = 0.5;
/// The nearest and furthest (m) it goes along the crosshair (the demo's).
pub(super) const AIR_RANGE: (f32, f32) = (1.0, 40.0);
/// How far short (m) of what the crosshair's ray meets first it stops, so it isn't put inside a
/// wall or the floor (the demo's).
const AIR_CLEAR: f32 = 0.3;
/// An object whose lowest point would be less than this (m) above the ground is put on it.
pub(super) const AIR_MIN_HEIGHT: f32 = 0.05;
/// The preview's mark for an object that drops (the demo's): a cyan line down to where it lands
/// and a ring there.
const DROP_MARK: Color = Color::srgb(0.3, 0.85, 1.0);
/// The preview's mark for one that hangs where it's put (scenery; the demo's): a yellow ring
/// round its foot.
pub(super) const HANG_MARK: Color = Color::srgb(1.0, 0.8, 0.25);
/// The marks' ring radius (m, the demo's).
pub(super) const MARK_RING: f32 = 0.35;


/// A character the NPC tool spawned (`Player::npc`): its number (1, 2, ... in the order
/// spawned; the hooks' `<n>`), whether it fights, the way it stands facing, and whether it
/// follows the controlled character.
#[derive(Clone, Copy, Debug)]
pub struct Npc {
    pub id: u32,
    pub fight: bool,
    /// the way it stands facing (the way it was put; the way it was going when it stopped
    /// following)
    pub face: f32,
    /// set to follow the controlled character (#364, the module's notes): a friend of his follows
    /// by the squad's follow (play_follow.rs `npc_follows`, `orders::think`), an enemy keeps the
    /// setting and stands. Never set on the level's characters, whose brains follow by
    /// `Brain::follows`
    pub follow: bool,
}

/// The demo's yaw (0 faces -z, `Player::yaw`) for a facing given as the xemu watch logs give
/// it: a bearing in degrees, atan2(dz, dx) of the way it faces, so 0 faces +x and 90 faces +z
/// (xemu.md: the character's yaw +0x434 is 90 degrees less the bearing). BF_TEST_NPC's
/// optional facing (#167).
fn bearing_yaw(bearing: f32) -> f32 {
    let (dz, dx) = bearing.to_radians().sin_cos();
    (-dx).atan2(-dz)
}

/// The free camera: where it is and where it looks (yaw about +Y, 0 down -z; pitch up). The
/// play mode's F and the map editor's edit camera (play_editor.rs).
#[derive(Clone, Copy)]
pub(super) struct FreeCam {
    pub(super) pos: Vec3,
    pub(super) yaw: f32,
    pub(super) pitch: f32,
}

impl FreeCam {
    pub(super) fn rotation(&self) -> Quat {
        Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, 0.0)
    }

    /// The ray through the HUD's crosshair, which sits CROSSHAIR_UP above the middle (as
    /// `aim_ray`).
    fn ray(&self) -> Vec3 {
        self.ray_through(Vec2::new(0.0, CROSSHAIR_UP), 1.0)
    }

    /// The ray through a point of the view: `ndc` from -1 (left, bottom) to 1 (right, top), the
    /// view `aspect` (width / height) wide, FOV_Y high (the editor's mouse pointer).
    pub(super) fn ray_through(&self, ndc: Vec2, aspect: f32) -> Vec3 {
        let t = (FOV_Y * 0.5).tan();
        (self.rotation() * Vec3::new(ndc.x * t * aspect, ndc.y * t, -1.0)).normalize()
    }

    /// From where a camera is, looking its way (no roll).
    pub(super) fn from_transform(t: &Transform) -> FreeCam {
        let f = t.forward();
        FreeCam { pos: t.translation, yaw: (-f.x).atan2(-f.z), pitch: f.y.clamp(-1.0, 1.0).asin() }
    }
}

/// Which menu is open (Sky, Music, Levels: play_testworld.rs; Scenery: play_testscenery.rs;
/// Squad: play_testsquad.rs; Gallery: play_testgallery.rs; Select: the map editor's selection,
/// play_editor_select.rs, edit mode's only; Ground: its ground tool, play_editor_ground.rs, #194,
/// edit mode's only; Lights: its light tool, play_editor_lights.rs, #189, edit mode's only; Lighting:
/// its map lighting, play_editor_lighting.rs, #704, a page of the sky tool's, edit mode's only). The
/// editor's screen keeps each one's list by it (play_editor_screen.rs `ToolLists`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub(super) enum Panel {
    #[default]
    None,
    Npcs,
    Objects,
    Sky,
    Music,
    Levels,
    Scenery,
    Squad,
    Gallery,
    Select,
    Ground,
    Lights,
    Lighting,
}

/// The player's aim and crouch, and whether the mouse was captured, before `read_input` (the free
/// camera keeps the character's aim as it was; the click that captures the mouse doesn't place or
/// spawn).
#[derive(Clone, Copy, Default)]
pub(super) struct Before {
    yaw: f32,
    pitch: f32,
    crouch: bool,
    pub(super) captured: bool,
}

/// The tools' state (a map's: `reset` as each map starts).
#[derive(Resource, Default)]
pub(super) struct Tools {
    pub(super) freecam: Option<FreeCam>,
    pub(super) panel: Panel,
    /// the NPC menu: the entry picked (a predefined squad or a character type: `testsquad::Row`,
    /// the squads first in its list, in play and in the map editor), the team and behaviour of the
    /// next one, and whether it follows the controlled character (#364)
    npc_pick: super::testsquad::Row,
    npc_team: u8,
    npc_fight: bool,
    npc_follow: bool,
    /// how far the next NPC is turned from facing the controlled character (rad): in edit mode the
    /// wheel over the world and the tool's Turn buttons turn it a TURN_STEP a notch, as the object
    /// tool's copy (#521); its see-through copy shows it (play_npc_ghost.rs). Edit mode's only: in play
    /// the menu's NPCs face the controlled character
    pub(super) npc_turn: f32,
    /// the NPCs spawned so far (the last one's number; a map file's load keeps its NPCs' numbers,
    /// `reserve_npcs_up_to`, and gives one whose number is taken a new one, `reserve_npc`): MAX_ID at
    /// most (play_editor.rs)
    spawned: u32,
    /// the object menu: the entry picked (into `Catalogue`) and its turn (rad)
    object: usize,
    yaw: f32,
    /// the team the next turret put down takes (#538: ENEMY_TEAM, the level placements', or 0, the
    /// squad's own side; J, the menu's button, BF_TEST_PLACE's team)
    turret_team: u8,
    /// how the object menu's effects are put (#691; J, the menu's fifth button, BF_TEST_STAYS): false,
    /// Once (at first, as they always were: an effect for a body on the controlled character, the
    /// others started once where they're put); true, Stays (each a placement that runs on where it's
    /// put and starts again as its emitters end, play_editor_effects.rs)
    pub(super) effect_stays: bool,
    /// the object menu is open with an entry picked whose fifth button J works (set by `object_tool`
    /// each frame): a turret's (its team, #538) or an effect's (Once / Stays, #691). J is that button's
    /// then, and the NPC under the crosshair keeps its own team (`npc_tool`)
    j_pick: bool,
    /// the see-through copy and the entry it shows
    ghost: Option<(Entity, usize)>,
    /// how far along the crosshair (m) the free camera puts an object in the air (AIR_DISTANCE
    /// at first; Shift + the wheel): the object menu's and the scenery menu's
    pub(super) air: f32,
    pub(super) before: Before,
    /// BF_TEST_FLY: until when (the hooks' clock: the sim time and the time the map editor's freeze
    /// held it, #192), the move (right, up, forward), fast
    fly: Option<(f32, Vec3, bool)>,
    /// the map editor's edit mode is on (play_editor.rs `EditorMode::Edit`, set from it each
    /// frame): `freecam` is the edit camera, and the tools act at the mouse pointer
    pub(super) edit: bool,
    /// in edit mode, where the mouse pointer is in the view (-1..1 across, left to right, and up,
    /// bottom to top; None: no pointer, so the crosshair's place, as under BF_BACKGROUND), and
    /// the view's width over its height
    pub(super) pointer: Option<Vec2>,
    pub(super) aspect: f32,
    /// a click of the left button for the world this frame: in play, not the one that captures
    /// the mouse; in edit mode, not one on the tools' panel (`before_input`)
    pub(super) click: bool,
    /// the free camera's speed (m/s; FLY_SPEED at first, the editor's wheel changes it)
    pub(super) speed: f32,
    /// a menu's list within a list is open (the music menu's tracks of one bank, play_testworld.rs
    /// #398; the Sky tool's fog view, play_editor_fog.rs #699): Esc goes back to the menu instead of
    /// closing it, and Backspace, the demo's leave key, goes back too (`testworld::hold_back`)
    pub(super) submenu: bool,
}

impl Tools {
    /// The NPC menu's pick (`npc_pick`), None when the list has no such row (a map with fewer
    /// squads or types than the pick's own). `squads` predefined squads come before the `types`
    /// character types (`testsquad::row`).
    pub(super) fn npc_picked(&self, squads: usize, types: usize) -> Option<super::testsquad::Row> {
        match self.npc_pick {
            super::testsquad::Row::Squad(i) => (i < squads).then_some(self.npc_pick),
            super::testsquad::Row::Type(i) => (i < types).then_some(self.npc_pick),
        }
    }

    /// The NPC menu's pick as its row in the map editor's list (`ToolList::pick`): the predefined
    /// squads first, then the types (`testsquad::position`), None when the list has no such row.
    pub(super) fn npc_row(&self, squads: usize, types: usize) -> Option<usize> {
        self.npc_picked(squads, types).map(|r| super::testsquad::position(r, squads))
    }

    /// The NPC numbers up to `n` kept for NPCs still to be spawned under them (#188: a map file's), so
    /// one spawned meanwhile takes a number after them (#188's review). A file's numbers are MAX_ID at
    /// most (play_editor_maps.rs `id_at`), and `reserve_npc` gives none past it.
    pub(super) fn reserve_npcs_up_to(&mut self, n: u32) {
        self.spawned = self.spawned.max(n);
    }

    /// The NPC number for a new NPC (the NPC tool's, a hook's, a paste's; #188: a map file's NPC whose
    /// number an NPC spawned before the load has, play_editor_maps.rs `keep_numbers`): no other NPC
    /// takes it. None once MAX_ID is given (#188's review: a file's NPC numbered MAX_ID loaded, and the
    /// NPCs spawned after it were numbered past it, saved, and skipped on the next load): the NPC isn't
    /// spawned then, saying so (play_editor.rs `no_number`).
    pub(super) fn reserve_npc(&mut self) -> Option<u32> {
        (self.spawned < MAX_ID).then(|| {
            self.spawned += 1;
            self.spawned
        })
    }

    /// Whether no NPC number is left for a new NPC (`reserve_npc` would give none): the selection's
    /// paste of an NPC says so at once (play_editor_select.rs `paste`).
    pub(super) fn npcs_full(&self) -> bool {
        self.spawned >= MAX_ID
    }
}

/// The way an NPC put at `ground` faces (rad, the characters' yaw): toward the controlled character,
/// as the NPC tool has always spawned one, turned `turn` more (`Tools::npc_turn`, #521). The spawn's
/// and its see-through copy's (play_npc_ghost.rs), so the two face the same way.
pub(super) fn npc_facing(player: &Player, ground: Vec3, turn: f32) -> f32 {
    let to = player.position - Vec3::new(ground.x, ground.y - GROUND, ground.z);
    wrap_angle((-to.x).atan2(-to.z) + turn)
}

/// A see-through copy of a model's material, the tools' ghost look (GHOST_ALPHA, a faint blue glow
/// GHOST_GLOW, blended): the object copy's (`spawn_parts`) and the NPC copy's (play_npc_ghost.rs). An
/// opaque surface's texture alpha is no coverage (a shine or glow mask: the medkit's is about 0, so its
/// copy didn't show at all), so its texture is copied with its alpha made full: its colours only.
pub(super) fn ghost_material(assets: &mut ModelAssets, mat: Handle<StandardMaterial>) -> Handle<StandardMaterial> {
    let Some(mut m) = assets.materials.get(&mat).cloned() else { return mat };
    if m.alpha_mode == AlphaMode::Opaque {
        let solid = m.base_color_texture.as_ref().and_then(|t| assets.images.get(t)).cloned().and_then(|mut img| {
            use bevy::render::render_resource::TextureFormat;
            let four = matches!(img.texture_descriptor.format, TextureFormat::Rgba8UnormSrgb | TextureFormat::Rgba8Unorm);
            img.data.as_mut().filter(|_| four)?.chunks_exact_mut(4).for_each(|p| p[3] = 255);
            Some(assets.images.add(img))
        });
        if solid.is_some() {
            m.base_color_texture = solid;
        }
    }
    m.base_color = m.base_color.with_alpha(GHOST_ALPHA);
    m.alpha_mode = AlphaMode::Blend;
    m.emissive = GHOST_GLOW;
    assets.materials.add(m)
}

/// What an object entry places (see the module's notes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// an inventory-object type (a `Game::items` key)
    Pickup(u32),
    /// a hand weapon (a `Game::weapons` key)
    Weapon(u32),
    /// a grenade type (a `GrenadeKits` index)
    Grenade(usize),
    /// breakable scenery (a `Game::breakable` key, see BREAKABLES)
    Breakable(u32),
    /// an effect type nothing spawns, put on a body here (an `effect_type_defs` key, #397: vengar
    /// and pshield, see EFFECTS): Once, it goes on the controlled character (play_effects.rs
    /// `BodyRequests`) wherever the crosshair is, and again takes it off; Stays (#691), it's placed
    /// where it's put, as `Effect` is
    Body(u32),
    /// an ALE effect nothing in the game starts, by its name's hash (play_testfx.rs `UNUSED_ALE`,
    /// #397): Once, played once where it's put (an `EffectSpawn` that `start_effects` looks up as an
    /// ALE effect); Stays (#691), placed there (play_editor_effects.rs)
    Ale(u32),
    /// an effect type with damage areas (an `effect_type_defs` key with a `<Damage>` record, #691: see
    /// DAMAGE_GROUP): Once, started where it's put as BF_TEST_EFFECT starts one (an `EffectSpawn`: its
    /// ALE effects, light, sounds, damage areas and shakes); Stays, placed there (play_editor_effects.rs)
    Effect(u32),
    /// a turret type (a `Game::turret_types` key, see TURRETS, #538): it is put as a level's turret
    /// is (play_placed_turrets.rs), on the side `Tools::turret_team` says, and hangs where it's put
    Turret(u32),
    /// the human turrets' static base on its own (`HUMAN_TURRET_STAND`, a `Game::shootable` type of
    /// the loaded data, #614): put as a level's static object with hit points (play_placed_turrets.rs
    /// `LateStand`), and hangs where it's put
    Stand(u32),
    /// e05's human turret (the type) on its base, the demo's own pairing (#614): a turret as `Turret`
    /// puts it and, at the same transform, a `Stand`, as the levels place the two; one placement
    OnStand(u32),
    /// a vehicle type (a Shrike ship that hangs where placed, the hummer, `vehicles::HUMMER`, or a chopper, play_chopper.rs `CHOPPER` and `TRANSPORT`, see VEHICLES, #662,
    /// #824): made the drivable hummer or the flyable chopper a level places, by play_placed_vehicles.rs (`LateVehicle`) and drawn as a
    /// level draws its own; a hummer put in the air falls, a chopper hangs there
    Vehicle(u32),
    /// a ship with rooms (#1016, the Atlas and the Phoenix): play_placed_ships.rs makes it (`Orders`), on its legs on
    /// the ground
    Ship(super::ship_kit::Model),
}

impl Kind {
    /// Whether it is a turret, with a team the tool's J and fifth button set (`Turret`, and the turret
    /// on its stand).
    fn is_turret(self) -> bool {
        matches!(self, Kind::Turret(_) | Kind::OnStand(_))
    }

    /// Whether it is an effect (`Body`, `Ale`, `Effect`), put Once or Stays as the tool's J and fifth
    /// button set (#691): with Stays a placement of play_editor_effects.rs's, not an object of
    /// `place`'s.
    pub(super) fn is_effect(self) -> bool {
        matches!(self, Kind::Body(_) | Kind::Ale(_) | Kind::Effect(_))
    }

    /// The ship it is, if it is one (#1016).
    pub(super) fn ship(self) -> Option<super::ship_kit::Model> {
        if let Kind::Ship(model) = self { Some(model) } else { None }
    }
}

/// The object tool's kind for an effect type a map file names (#691, play_editor_maps.rs's `effect`):
/// one of the effects group's (EFFECTS: Vengar's aura, pshield) is a `Body`, any other an `Effect`.
pub(super) fn effect_type_kind(key: u32) -> Kind {
    if EFFECTS.iter().any(|e| e.1 == key) { Kind::Body(key) } else { Kind::Effect(key) }
}

/// The breakable scenery the object menu has: sdm_e34's three kinds (play_scenery.rs' notes),
/// by object type, with the names the demo gives them.
const BREAKABLES: [(&str, u32); 3] = [("Radiation barrel", 0xE04E_5A0E), ("Missile rack", 0xFBDC_D828), ("Supply crate", 0x09A6_856D)];

/// The turrets the object menu has (#538): the four turret types the levels define (`Game::turret_types`,
/// docs/play/turrets.md's table: e05's, e16's and m08_b's h_13e090b2 on the human turret's model,
/// m03_b's h_fb6e2a46 on the same model with 9999 hit points and no reward, m09's h_e2bbcbc5 and m14's
/// h_f35e1e0e on the Shrike turret's), with the names the demo gives them (the types' own aren't
/// recovered): the model's, then the level that defines the type first and its hit points where
/// they set it apart (no comma or semicolon in a label: the hooks split on them). Words for finding
/// one by a hook: `human`, `shrike`, `e05`, `m03_b`, `m09`, `m14` (`find_entry` takes the first whose
/// label contains the word).
const TURRETS: [(&str, u32); 4] = [
    ("Human turret (e05)", 0x13E0_90B2),
    ("Human turret (m03_b - 9999 hp)", 0xFB6E_2A46),
    ("Shrike turret (m09)", 0xE2BB_CBC5),
    ("Shrike turret (m14)", 0xF35E_1E0E),
];
/// The turrets group's name in the menu.
const TURRETS_GROUP: &str = "turrets";

/// The human turrets' static base on its own, in the object menu's "scenery" group (#614): the type
/// `HUMAN_TURRET_STAND`, with the name the demo gives it (the type's own isn't recovered; the level's
/// instance is h_06bc85b3 on e05). No `e05` or `human` in the label: BF_TEST_PLACE's words find the turrets.
const STAND: (&str, u32) = ("Turret stand (the levels' base)", bf_viewer::bf::turret::HUMAN_TURRET_STAND);
/// The pair's label, in the "turrets" group (#614): e05's human turret (`TURRETS[0]`) on `STAND`, at
/// one transform as e05 places them. The ticket's name for it.
const ON_STAND: &str = "Human turret on its stand";

/// The vehicles the object menu has (#662, #824): the hummer, the one vehicle the demo drives (play_vehicles.rs), and the two
/// choppers it flies (play_chopper.rs): the attack chopper (`fv_chopper`, the Confed chopper a level places, 400 hp) and the
/// makeshift transport chopper (the original `xv_transport`, 40 hp, flown as the chopper is until #973 gives it its own flight). The
/// types and their models come with the test session's data levels (play_testmap.rs `TEST_LEVELS`: mp8, mp6 and m01_a), with the names
/// the demo gives them (the types' display names have no string). Last, so every entry before keeps its place in the list.
/// The Shrike ships (#974) follow them, from m14_b and m14_c.
const VEHICLES: [(&str, u32); 5] = [("Hummer", super::vehicles::HUMMER), ("Attack chopper", super::chopper::CHOPPER),
                                    ("Transport chopper", super::chopper::TRANSPORT), ("Shrike Dropship", super::placed_vehicles::DROPSHIP),
                                    ("Shrike Ship-X", super::placed_vehicles::SHIP_X)];
/// The vehicles group's name in the menu.
const VEHICLES_GROUP: &str = "vehicles";

/// The object menu's effects group (#397): the two effect types of common's objecttypes that nothing
/// in the game spawns (the cut-content catalogue, 3.1), each put on the controlled character's body
/// (play_effects.rs `BodyRequests`: a click puts it on, another takes it off), with the names the
/// demo gives them (the types' own aren't recovered; "vengar" and "pshield" are their ALE
/// effects'). Only the first is unused in the game: h_13687abf is a duplicate, but for its name,
/// of h_1218cdc1, the shields' hit-effect, which plays the same ALE effect `pshield` as a 0.3 s
/// burst when a shielded character is hit; run continuously on a body it is the demo's.
const EFFECTS: [(&str, u32); 2] = [
    ("Vengar aura (unused effect vengar)", super::effects::VENGAR_TYPE),
    ("pshield, the shields' hit effect (unspawned duplicate type)", super::effects::PSHIELD_TYPE),
];
/// The effects group's name in the menu: types nothing spawns (the first of them is unused in the
/// game, the second's twin is played at a shield hit).
const EFFECTS_GROUP: &str = "effects (unspawned types)";
/// The group of the ALE effects nothing starts (play_testfx.rs): played where they're put.
const ALE_GROUP: &str = "ALE effects (unused in the game)";
/// The group of the effect types with damage areas (#691, the product owner's call): every effect type
/// of the loaded data with a `<Damage>` record (`EffectType::damage`; 44 in the levels' and common's
/// object types), the fires, clouds and blasts the game starts where a barrel, a gas main, a rack or a
/// tank goes up, where the Molotov Mutant's cloud burns, and on the firehound's body. Each is labelled
/// by `damage_label`, and its row's detail is its first area's time (`damage_detail`). Before the ALE
/// group, so a hook's word that both have finds the type (`find_entry`).
const DAMAGE_GROUP: &str = "effects with damage areas (fires, clouds, blasts)";
/// The damage types' words for the labels (#691), lower case: the DTYPE_ name table at 0x3bd9d4 (its
/// parser FUN_001849f0; viewer/docs/code-map/damage-and-combat.md), by `AreaDamage::damage_type`.
const DAMAGE_WORDS: [&str; 12] = ["normal", "ballistic", "bladed", "bioreactive", "gas", "flame", "particle", "sonic", "laser", "psychic", "explosion",
                                  "powerblade"];
/// An area's time (s) at or past which the row's detail says it has no end (`damage_detail`): the
/// firehound's body's 1e8 s, where the others' are 0.1-3 s. The demo's cut.
const NO_END: f32 = 1e6;

/// An effect type's label in DAMAGE_GROUP (#691): its first ALE effect's name (the types' own names
/// aren't recovered; "effect h_xxxxxxxx" if none is in the library), then its first damage area's type
/// (DAMAGE_WORDS), amount a second (FUN_0021ade0 deals amount x dt a frame) and range, and how many more
/// areas it has: "boss_mutant_molotov (flame 78/s 7 m)", "exp_ionbeam (laser 300/s 5 m +1)". No comma or
/// semicolon, which the hooks split on. Types can share one (the 44 make 41: exp-chopper-master's two,
/// h_0e8aaf9c and h_ff51bc30, and exp-gas-smoke's three, h_02b37a16, h_0e2865cd and h_fbb764a6), and
/// `catalogue` puts each such type's hash after it, as it does for any label two entries share
/// ("exp-gas-smoke (explosion 80/s 3 m) h_fbb764a6"), so a hook reaches each one by its hash
/// (BF_TEST_PLACE=1,h_fbb764a6,0,-8: `find_entry` takes a label that contains the word).
fn damage_label(game: &Game, kind: u32, def: &bf_viewer::bf::character::EffectType) -> String {
    let name = def.effects.iter().find_map(|e| game.effects.effects.get(e)).map_or_else(|| format!("effect h_{kind:08x}"), |e| e.name.clone());
    let Some(d) = def.damage.first() else { return name };
    let word = usize::try_from(d.damage_type).ok().and_then(|i| DAMAGE_WORDS.get(i)).copied().unwrap_or("damage");
    let more = if def.damage.len() > 1 { format!(" +{}", def.damage.len() - 1) } else { String::new() };
    format!("{name} ({word} {}/s {} m{more})", d.amount, d.range).replace([',', ';'], " ")
}

/// The detail of an effect type's row in DAMAGE_GROUP (#691, the editor's browser shows it at the row's
/// right): how long its first area burns, from when if it waits ("1 s", "0.5 s from 1 s"), or "no end"
/// (NO_END and more).
fn damage_detail(def: &bf_viewer::bf::character::EffectType) -> String {
    let Some(d) = def.damage.first() else { return String::new() };
    let time = if d.duration >= NO_END { "no end".to_string() } else { format!("{} s", d.duration) };
    if d.delay > 0.0 { format!("{time} from {} s", d.delay) } else { time }
}

/// One entry of the object menu: its name, its group's name, what it places, its model, the
/// pose it's put in (`rest`, before its turn) and how far its origin sits above the ground in
/// that pose (its lowest vertex).
struct Entry {
    label: String,
    group: &'static str,
    kind: Kind,
    model: WeaponModel,
    rest: Quat,
    lift: f32,
}

/// The object menu's entries, in groups: pickups, weapons, grenades, scenery (built once the
/// grenade types are loaded).
#[derive(Resource, Default)]
pub(super) struct Catalogue(Vec<Entry>);

impl Catalogue {
    /// Whether the entries are built (the object tool builds them in its first frame with the grenade
    /// types in): what a map file's objects are checked against (#188, play_editor_maps.rs).
    pub(super) fn ready(&self) -> bool {
        !self.0.is_empty()
    }
}

/// A grenade put on the ground by the object tool: its type (a `GrenadeKits` index).
#[derive(Component)]
struct GroundGrenade(usize);

/// The see-through copy that follows the crosshair.
#[derive(Component)]
struct Ghost;

/// The tools' panel (right of the middle of the screen, clear of the HUD's radar and panels).
#[derive(Component)]
pub(super) struct ToolPanel;

/// Which NPC a hook (or key) acts on: the n-th spawned, the one under the crosshair, or all.
#[derive(Clone, Copy, Debug)]
pub(super) enum Pick {
    Nth(u32),
    Aim,
    All,
}

/// A test hook's action (see `Script`; Sky to Level: play_testworld.rs).
#[derive(Clone, Debug)]
pub(super) enum Hook {
    Help,
    Freecam(Option<FreeCam>),
    FreecamOff,
    Fly(f32, Vec3, bool),
    Teleport { camera: bool },
    NpcMenu,
    Close,
    /// a key pressed as a keyboard presses it (`press_keys`, BF_TEST_KEYS: #364): for the frame (None), or held down that long
    /// (s, on the hooks' clock: #826's E held through a ride's start, the chopper's Space and Shift, the hummer's Space brake)
    Key(KeyCode, Option<f32>),
    /// `character`: the type as the hook names it (see `npc_kind`); `at`: x, z, the height the
    /// ground is looked for under (None: 50 m over the controlled character) and the yaw it faces
    /// (the demo's, radians, from the hook's bearing: `bearing_yaw`; None: facing the controlled
    /// character); `frozen`: a dummy whose brain is off (play_enemies.rs: no hit reactions);
    /// `follow`: it follows the controlled character (`Npc::follow`); `weapon`: the gun it holds
    /// (#629, as `Hook::Gun` names one)
    Npc { character: String, team: u8, fight: bool, frozen: bool, follow: bool, at: Option<(Vec2, Option<f32>, Option<f32>)>, weapon: Option<String> },
    /// the team to put them on (None: switch friend <-> enemy, as J does)
    Team(Pick, Option<u8>),
    /// whether they follow the controlled character (None: switch it, as ' does)
    Follow(Pick, Option<bool>),
    /// the radar-contact to give them (`Player::radar_contact`)
    Radar(Pick, u8),
    /// drive them in a motion type to a point (play_enemies.rs `drive`): the motion type, the
    /// point (x, z; None: in place), the ready-script's clips (else the script's)
    Motion(Pick, i64, Option<Vec2>, bool),
    /// the hit points to give them, both the current and the maximum (#35 take04's trainer `hp
    /// spawned 999 999`, so a target outlives a long burst); with a maximum of its own (`hp/max`),
    /// the current under that maximum: a hurt character a heal can raise (#204's friends at 5/75)
    Health(Pick, f32, Option<f32>),
    Fight(Pick),
    Remove(Pick),
    /// BF_TEST_NPC_WEAPON (#629, play_gun_choice.rs): the gun to give them, as `weapon_named` reads
    /// the name (`own`: their type's again)
    Gun(Pick, String),
    /// BF_TEST_NPC_WEAPON naming a squad slot (as `slot_named` does: `brutus`, `flint`, `hawk`,
    /// `tex`, `me`): given in play_gun_choice.rs `give_guns`
    SquadGun { slot: String, weapon: String },
    Placer { object: String, yaw: f32 },
    /// `at`: x, z, yaw and a height above the ground (in the air, to drop); `team`: the team the
    /// turrets put down from now take (`Tools::turret_team`, #538), as the NPC hooks name one
    Place { object: Option<String>, at: Option<(Vec2, f32, f32)>, team: Option<u8> },
    /// how the object tool puts its effects (`Tools::effect_stays`, #691; J or its fifth button with an
    /// effect picked): Stays (Some(true)), Once (Some(false)), or the other of the two (None)
    Stays(Option<bool>),
    /// the free camera's air distance (m)
    Air(f32),
    /// P: the scenery menu (play_testscenery.rs)
    SceneryMenu,
    /// P with a piece picked (`<level>:<piece>`, play_testscenery.rs `find_piece`), turned `yaw`
    Scenery { piece: String, yaw: f32 },
    /// the scenery menu's click (None: the picked piece at the crosshair), or that piece put at
    /// x, z turned `yaw`, a height above the ground (in the air)
    SceneryPlace { piece: Option<String>, at: Option<(Vec2, f32, f32)> },
    SkyMenu,
    MusicMenu,
    LevelMenu,
    /// a sky by level (`none`, `map`), a music bank by level (`off`, `map`, `next`, `prev`,
    /// `bank:<name>`: one of the five bank tracks, `unused:<name>` being its first name and still
    /// taken as an alias; `track:<level>:<which>`: one track of that level's bank alone;
    /// `tracks:<level>`: the menu opens on that level's track list, #398), a level to switch to
    Sky(String),
    Music(String),
    Level(String),
    /// the map editor (play_editor.rs): edit mode, the edit camera put there (None: where it
    /// last was, else where the camera is)
    Edit(Option<FreeCam>),
    /// play from where the pointer is; `start`: from the map's start
    Play { start: bool },
    /// the edit mode's mouse pointer put at this place of the window (0..1 across and down
    /// from the top left), as if the mouse were there
    Pointer(Vec2),
    /// T: the squad menu (play_testsquad.rs, #302)
    SquadMenu,
    /// the squad menu's Enter or Delete: squad slot `slot` (as the hook names it:
    /// play_testsquad.rs `slot_named`) to the type `kind` names (`npc_kind`), None: emptied
    SquadSlot { slot: String, kind: Option<String> },
    /// the squad menu's Enter on a predefined squad (#339): all four slots to that squad's
    /// members; the squad as the hook names it (play_testsquad.rs `preset_named`)
    SquadPreset(String),
    /// T with a row of its list picked (a predefined squad as `SquadPreset` names one, else a
    /// character type as `SquadSlot` names one) and, if given, a slot: the picks Up / Down and
    /// Left / Right would make (play_testsquad.rs)
    SquadPick { row: String, slot: Option<String> },
    /// a squad slot given its guns in place of its member's type's own: a loaded map's squad
    /// loadout (play_editor_maps.rs; play_testsquad.rs's `Ask::Guns`), the slot named as
    /// `SquadSlot` names one, `weapons` in the inventory's order (empty: its type's own)
    SquadGuns { slot: String, weapons: Vec<u32> },
    /// Home: every pickup taken is put back where it was (play_testpickups.rs)
    ResetPickups,
    /// [: the gallery of unused pictures opens (play_testgallery.rs, #397), at a page if one is named
    /// (its number from 1, or a group's name: `testgallery::page_named`)
    Gallery(Option<String>),
    /// the editor's screen (play_editor_screen.rs, #520; edit mode): a click on the toolbar's entry
    /// of the tool named (`none`: the one open closes)
    EditorTool(String),
    /// the open tool's search box given this text
    EditorSearch(String),
    /// a click on the n-th row (from 0) of the open tool's list as the search leaves it, once the
    /// list is in
    EditorRow(usize),
    /// a click on the open tool's n-th option button (from 0)
    EditorOption(usize),
    /// the open tool's list scrolled by this many lines (down for more than 0)
    EditorScroll(i32),
    /// the screen's pointer at this place of the window (px from its top left; None: no pointer):
    /// what it hovers is marked
    EditorHover(Option<Vec2>),
    /// a left click at this place of the window (px from its top left), on whatever of the screen
    /// is there
    EditorClick(Vec2),
    /// the open tool's browser as a grid of pictures (Some(true)), as a list (Some(false)), or the
    /// other of the two (None): a click on the count line's List or Grid (#521)
    EditorGrid(Option<bool>),
    /// the open tool's rows, as its search leaves them (only those whose category has `category`'s
    /// text, if it's given), rendered as thumbnails into the folder `dir` once the list is in (#521,
    /// play_thumbs.rs `Thumbs::dump`)
    EditorThumbs { dir: String, category: Option<String> },
    /// the squad's invincibility switch (play_invincible.rs, #618; the toolbar's button too): set
    /// to Some(on), or flipped (None)
    Invincible(Option<bool>),
    /// the map editor's freeze (play_editor_freeze.rs, #192; F7 and the toolbar's button too): the world
    /// frozen (Some(true)), running (Some(false)), or the other of the two (None)
    Freeze(Option<bool>),
    /// the map editor's selection (#187, play_editor_select.rs; edit mode): an edit by its word and its
    /// values as BF_EDITOR_EDIT gives them (`editor_select::Op::read` reads them)
    EditorEdit(String, Vec<String>),
    /// a drag of the left button in the world (#187): the pointer from `from` to `to` (0..1 across and
    /// down the window, as BF_TEST_POINTER's), over `secs` s, Shift held if `shift` and Alt held all
    /// along if `alt` (#769: the selection's way under the ground); the selection's, or with the Ground
    /// tool open the ground tool's (#186)
    EditorDrag { from: Vec2, to: Vec2, secs: f32, shift: bool, alt: bool },
    /// the mouse wheel turned that many notches over the world (up more than 0), as the map editor's
    /// selection reads it with the keys held then (#769, play_editor_select.rs `keys_ops`: with a thing
    /// selected a turn a notch, with Shift a step up or down, with Alt too under the ground)
    EditorWheel(f32),
    /// the map editor's ground tool (#194, play_editor_ground.rs; edit mode): an edit by its word and
    /// its values as BF_EDITOR_GROUND gives them (`editor_ground::Op::read` reads them)
    EditorGround(String, Vec<String>),
    /// the map editor's light tool (#189, play_editor_lights.rs): an edit by its word and its values as
    /// BF_EDITOR_LIGHT gives them (`editor_lights::Op::read` reads them)
    EditorLight(String, Vec<String>),
    /// the map editor's map lighting (#704, play_editor_lighting.rs): an edit by its word and its values
    /// as BF_EDITOR_LIGHTING gives them (`editor_lighting::Op::read` reads them)
    EditorLighting(String, Vec<String>),
    /// the map's fog (#699, play_editor_fog.rs): an edit by its word and its values as BF_EDITOR_FOG
    /// gives them (`editor_fog::Op::read` reads them)
    EditorFog(String, Vec<String>),
    /// the map saved to a map file (#188, play_editor_maps.rs), under this name (None: the map's own
    /// name, the one it was loaded or last saved under, else the next free one)
    MapSave(Option<String>),
    /// a map file loaded (#188): a saved map's name, or a file's path
    MapLoad(String),
}

impl std::fmt::Debug for FreeCam {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:.1} yaw {:.2} pitch {:.2}", self.pos, self.yaw, self.pitch)
    }
}

/// The test hooks' actions, by time (the controlled character's sim time, and the time the map
/// editor's freeze held it: `run_script`), read when the map starts; `now` holds those due this frame. The hooks (times in s; several entries of one
/// hook are separated by `;`; yaw and pitch in degrees):
///  - BF_TEST_HELP=<s>[;<s>...]: H.
///  - BF_TEST_FREECAM=<s>[,<x>,<y>,<z>,<yaw>,<pitch>]: F, the free camera from where the camera
///    is, or put there. BF_TEST_FREECAM_OFF=<s>: F again (no teleport).
///  - BF_TEST_FLY=<from>,<to>,<right>,<up>,<forward>[,fast]: fly that way (each -1..1) then.
///  - BF_TEST_TELEPORT=<s>[,camera]: the left click in the free camera (teleport to the ground
///    under the crosshair); `camera`: the right click (under the camera).
///  - BF_TEST_NPC_MENU=<s>: N (the menu opens). BF_TEST_TOOL_CLOSE=<s>: Esc (a menu closes).
///  - BF_TEST_KEYS=<s>,<key>[,<hold s>]: that key pressed at that time, as a keyboard presses it (#364:
///    `key_named`, `press_keys`): the NPC menu's N, J, ;, ', Enter and Up / Down, the NPC keys
///    outside it, any other the tools read. Several entries, `;`-separated, make a sequence:
///    `BF_TEST_KEYS="1,n;1.2,j;1.4,semicolon;1.6,quote;1.8,enter"`. With a hold (s, more than 0) the
///    key stays down that long on the hooks' clock, pressed at its first frame alone, as a held key is
///    (#826: `BF_TEST_KEYS="1,e,2"` holds E for 2 s, through a ride's start; `space` and `shift` held
///    fly the chopper, `space` held brakes the hummer); without one it is let go the next frame.
///  - BF_TEST_NPC=<s>,<character>,<friend|enemy|neutral|team>,<dummy|fight|frozen>[+follow][,<x>,<z>[,<y>[,<bearing>[,<weapon>]]]]: spawn
///    one on the ground at x, z, or under the crosshair, facing the controlled character, or
///    `bearing` (degrees, the xemu watch logs' atan2(dz, dx): 0 faces +x, 90 faces +z; an empty y
///    keeps its default: `x,z,,90`; #167) when given. Its team:
///    friend 0, enemy ENEMY_TEAM, neutral NEUTRAL_TEAM, or a number 0-9 (`team_of`). The character: a
///    squad name or 0-3, or any loaded character type (#128) by its display name (any case; the
///    first loaded of that name, e.g. `shrike soldier`), `name@archive` (`shrike soldier@m09_a`)
///    or `name@library` (`shrike soldier@sdm_shrike`), its `<base name>` (`mp_brutus`) or its key
///    `h_xxxxxxxx` (`npc_kind`). The ground is the
///    first floor under y (world height), by default 50 m above the controlled character: a y
///    just over the floor wanted puts it under a roof or a gate's top (#73's takes 14, 16, 22
///    and 23 at sdm_e34's gate). The behaviour word may carry the follow flag (#364): `fight+follow`
///    and `dummy+follow` (`follow` alone is a dummy that follows) trail the controlled character
///    as the squad does (`Npc::follow`; `frozen+follow` follows without hit reactions).
///    The ninth value is the gun it holds in place of its own (#629): a weapon as BF_TEST_NPC_WEAPON
///    names one (`BF_TEST_NPC=1,shrike soldier,enemy,fight,,,,,Jax-iC`: the empty values keep
///    their defaults).
///  - BF_TEST_NPC_WEAPON=<s>,<who>,<weapon>[;...] (#629, play_gun_choice.rs): gives `who` that gun in place
///    of the one in its hand (the first slot if it has none), its clip full: `who` is an NPC's number,
///    `aim` (the one under the crosshair) or `all`, or a squad name (`brutus`, `flint`, `hawk`, `tex`, or `me`,
///    the controlled character's slot), which in edit mode is kept for F5's squad; `weapon` is a label in
///    any case or a hash, as BF_TEST_WEAPON names one, or `own` (the type's own gun again).
///  - BF_TEST_NPC_TEAM / BF_TEST_NPC_FIGHT / BF_TEST_NPC_REMOVE=<s>,<n|aim|all>: switch the
///    team / the behaviour of, or remove, the n-th NPC spawned, the one under the crosshair, or
///    every one. BF_TEST_NPC_TEAM=<s>,<n|aim|all>,<team> puts them on that team instead (as
///    BF_TEST_NPC names one).
///  - BF_TEST_NPC_FOLLOW=<s>,<n|aim|all>[,<on|off>]: the ' key (#364): switch whether they follow
///    the controlled character, or set it (`on`, `off`).
///  - BF_TEST_NPC_RADAR=<s>,<n|aim|all>,<value>: gives them that radar-contact (every character
///    has 1; 2 or 4 turns the crosshair yellow on them, play_reticle.rs), as #141's take08 rewrote
///    the Shrike's.
///  - BF_TEST_NPC_MOTION=<s>,<n|aim|all>,<motion>[,<x>,<z>[,relaxed]]: drives an enemy NPC (a type
///    of its own, #129) in that motion type (MT_ name or number: walk, run, dash, move_left,
///    move_right_back_slow, backpedal, backstep, dizzy, knockdown, dodge_left ...) to x, z, or in
///    place: its MOTION table's clip (the ready-script's, the gun raised as the takes' Shrikes
///    hold it; `relaxed`: the script's) at its type's speed for the motion type
///    (play_enemies.rs). A motion that plays once (a reaction, a dodge) plays through. The
///    fighting AI that moves enemies in the game isn't in the demo.
///  - BF_TEST_NPC's character may also be a placement of a loaded level by its name
///    (`h_1c5780f8`: `<character-object name>`, #129): its type, with the placement's weapons and
///    personality (e34's Shrikes' A50s, Saryl-45s, Rail RVRs, and h_0bb586cf's knock-downs).
///  - BF_TEST_NPC_HP=<s>,<n|aim|all>,<hp>[/<max>]: gives them that many hit points, now and at most
///    (once they're loaded: a spawn's own come with its model the frame after), as #35 take04's
///    trainer gave its Shrike 999. With `/<max>`, the maximum is that and the hit points the first
///    number under it: a hurt NPC, as BF_TEST_SQUAD_HP's form makes a hurt squad member (#204's
///    friends at `5/75` for the Breath of Vengar's heal). (An enemy's heavy-hit and blood-decal
///    thresholds are shares of its max hit points, so at 999 a Shrike takes no heavy hit and lays
///    almost no decals: play_enemies.rs, play_fx.rs.)
///  - BF_TEST_PLACER=<s>,<object>[,<yaw>]: O with that object picked (by its label, any case;
///    else the first whose label contains it), turned that way: its copy follows the crosshair.
///  - BF_TEST_PLACE=<s>[,<object>,<x>,<z>[,<yaw>[,<height>[,<team>]]]]: a click with the object menu open
///    (the picked object at the crosshair: in the air in the free camera); or that object put at
///    x, z turned that way, `height` m above the ground (in the air: it drops, scenery and turrets
///    hang). `team` (`friend`, `enemy`, `neutral` or 0-9, as BF_TEST_NPC names one) sets the team the
///    turrets put down from then take (#538: J in the object menu with a turret picked; at first
///    ENEMY_TEAM, as the level placements', `friend` is the squad's own side).
///  - BF_TEST_STAYS=<s>[,stays|once][;...]: how the object menu's effects are put from then (#691: J in
///    the menu with an effect picked, or its fifth button): `stays` (or `on`) each a placement that runs on
///    where it's put and starts again as its emitters end (play_editor_effects.rs), `once` (or `off`) as they
///    always were, or the other of the two with no second word. Once at first, on each map.
///  - BF_TEST_AIR=<s>,<m>: the free camera's air distance (Shift + the wheel).
///  - BF_TEST_SCENERY_MENU=<s>: the scenery menu opens (P in edit mode, `\` in play, play_testscenery.rs).
///    BF_TEST_SCENERY=<s>,<level>:<piece>[,<yaw>]: the menu opened with that level's piece picked (its type or
///    archetype `h_xxxxxxxx`, or its place in the level's list, 0 the largest), turned that way.
///    BF_TEST_SCENERY_PLACE=<s>[,<level>:<piece>[,<x>,<z>[,<yaw>[,<height>]]]]: the scenery
///    menu's click (the picked piece at the crosshair), that piece at the crosshair, or that piece
///    put at x, z, `height` m up (it hangs there; a door that much over its lift, #1001); each placed once its archive is loaded and
///    it's built. BF_TEST_SCENERY_FAIL=<level>[,<level>...] (#1045, play_testscenery.rs): those levels'
///    archives fail to load, as a broken one does; BF_TEST_SCENERY_HANG, the same, never finish.
///  - BF_TEST_SKY_MENU / BF_TEST_MUSIC_MENU / BF_TEST_LEVEL_MENU=<s>: Y / U / L (the menu opens).
///  - BF_TEST_SKY=<s>,<level|none|map>: that level's sky (by its archive's name, e.g. sdm_e10),
///    none, or the map's own.
///  - BF_TEST_MUSIC=<s>,<level|off|map|next|prev|bank:<name>|track:<level>:<track>|tracks:<level>>:
///    that level's music bank, none, the map's own, the next / previous bank of the list (the music
///    menu's Right / Left), one of the five "bank tracks" whose sound entries are named otherwise
///    than their waves (`bank:creepy_estuary_mutant_01`, its name in any case, a part of it or its
///    place from 0: play_testworld.rs `BANK_TRACKS`, #396; `unused:` was its first name, still
///    taken), one track of a level's bank alone (`track:m03_b:caspian_action7`: the track by its
///    place in the bank from 0, its name in any case, or a part of it, #398), or the music menu
///    opened on that level's track list (`tracks:m03_b`, as Shift+Enter on the bank).
///  - BF_TEST_LEVEL=<s>,<level>[;<s>,<level>...]: switch to that level (`flat` or `test`: the
///    test map). Each entry is for one map in turn: the first is due on the first map, the second
///    on the map it went to, and so on, each on its own map's clock.
///  - BF_TEST_EDIT=<s>[,<x>,<y>,<z>,<yaw>,<pitch>]: F5 in play, the map editor's edit mode
///    (play_editor.rs), the edit camera put there (else where it last was, else where the camera
///    is). BF_TEST_PLAY=<s>[,start]: F5 in edit mode, play from where the pointer is (`start`:
///    Shift+F5, from the map's start). BF_TEST_POINTER=<s>,<x>,<y>: the edit mode's pointer at
///    that place of the window (0..1 across and down from the top left), as if the mouse were
///    there. In edit mode BF_TEST_FREECAM's pose moves the edit camera.
///  - BF_TEST_SQUAD_MENU=<s>: T (the squad menu opens, play_testsquad.rs, #302).
///    BF_TEST_SQUAD_SLOT=<s>,<slot>,<type|empty>[;...]: the squad menu's Enter or Delete: that
///    squad slot (0-3 or brutus / flint / hawk / tex: its place, as BF_TEST_SELECT names it; `me`
///    the controlled character's) gets that type (as BF_TEST_NPC names one) or is emptied; the
///    controlled character's slot changes its type.
///    BF_TEST_SQUAD_PRESET=<s>,<squad>[;...]: the squad menu's Enter on a predefined squad (#339):
///    all four slots get that squad's members, the controlled character's changing in place.
///    The squad: its number in the menu's list from 0, its name (`shrike raiders`), its library
///    (`sdm_shrike` or `shrike`; `common`) or a word of its name (`campaign`, `raiders`), any case.
///    BF_TEST_SQUAD_PICK=<s>,<row>[,<slot>]: T with that row picked (a squad as above, else a
///    character type as BF_TEST_NPC names one) and that slot (as BF_TEST_SQUAD_SLOT names one):
///    the picks the keys make, so the panel shows what Enter would do there.
///  - BF_TEST_RESET_PICKUPS=<s>[;<s>...]: Home (play_testpickups.rs): every pickup taken on the
///    map is put back where it was, the grid's and the object tool's.
///  - BF_TEST_GALLERY=<s>[,<page>][;...]: [ (the gallery of unused pictures opens, play_testgallery.rs,
///    #397), at that page when one is named: its number from 1, or a group's name (`faces`).
///    Entries at later times page through it.
///  - The editor's screen (play_editor_screen.rs, #520; edit mode only, else ignored with a line
///    saying so): BF_EDITOR_TOOL=<s>,<tool> (a click on the toolbar's entry: `scenery`, `objects`,
///    `npcs`, `squad`, `sky`, `music`, `level`, `gallery`, `select`, `ground`, any case, a plural's s optional;
///    `none` closes the one open), BF_EDITOR_SEARCH=<s>,<text> (the open tool's search box given the text;
///    empty clears it), BF_EDITOR_ROW=<s>,<n> (a click on the n-th row from 0 of the list as the search
///    leaves it, once the list is in: the pick, or for the squad, sky and music the row taken),
///    BF_EDITOR_OPTION=<s>,<n> (a click on the n-th option button from 0), BF_EDITOR_SCROLL=<s>,<lines>
///    (the list scrolled, down for more than 0), BF_EDITOR_HOVER=<s>,<x>,<y> (the screen's pointer at
///    that place of the window, in pixels from its top left, as if the mouse were there; `off`: none)
///    and BF_EDITOR_CLICK=<s>,<x>,<y> (a left click there, on the toolbar, a heading, a row, the search
///    box or a button).
///  - BF_EDITOR_INVINCIBLE=<s>[,on|off][;...]: the squad's invincibility switch (play_invincible.rs,
///    #618; the demo's own, F6 and the toolbar's button): set, or flipped with no second word, at
///    `s`; in edit mode and in play. `0,on` is invincible from the start.
///  - BF_EDITOR_FREEZE=<s>[,on|off][;...]: the map editor's freeze (play_editor_freeze.rs, #192; the
///    demo's own, F7 and the toolbar's button): the world frozen (`on`), running (`off`), or the other
///    with no second word, from the next frame; in edit mode and in play. `0,on` freezes it from the
///    start. Not BF_TEST_NPC's `frozen`, a dummy whose brain is off.
///  - The map editor's selection (play_editor_select.rs, #187; edit mode only): BF_EDITOR_EDIT=<s>,<edit>
///    [,<values>][;...] (an edit as its key or button does it: select, move, moveto, nudge, drop, turn,
///    turnto, copy, paste, duplicate, delete, undo, redo, snap, look; their values in that module's
///    notes), BF_EDITOR_DRAG=<s>,<x0>,<y0>,<x1>,<y1>[,<secs>[,shift][,alt]] (the left button pressed at
///    (x0, y0) of the window, 0..1 as BF_TEST_POINTER's, taken to (x1, y1) over `secs` s and let go,
///    Shift held as it starts if `shift`, Alt held all along if `alt`, #769; with the Ground tool open,
///    the ground tool's, #186) and BF_EDITOR_WHEEL=<s>,<notches> (the wheel turned over the world, up
///    more than 0, as the selection reads it with the keys held then: BF_TEST_KEYS' `shift` and `alt`
///    due at the same time are held with it, #769).
///  - The map editor's ground tool (play_editor_ground.rs, #194; edit mode only, the flat test map's):
///    BF_EDITOR_GROUND=<s>,<word>[,<values>][;...] (new, remove, brush, radius, strength, falloff,
///    height, size, spacing, stroke, hold, undo, redo; #195's paint and erase; #186's liquid, pour,
///    pick, surface, depth, width, length, round, dig and drain; their values in that module's notes).
///  - The map editor's light tool (play_editor_lights.rs, #189; in edit mode and in play):
///    BF_EDITOR_LIGHT=<s>,<word>[,<values>][;...] (row, colour, intensity, range, height, place, lamps;
///    their values in that module's notes).
///  - The map editor's map lighting (play_editor_lighting.rs, #704; in edit mode and in play):
///    BF_EDITOR_LIGHTING=<s>,<word>[,<values>][;...] (open, row, own, night, day, level, sun, fill,
///    ambient, colour, turn, height; their values in that module's notes).
///  - The map's fog (play_editor_fog.rs, #699; in edit mode and in play): BF_EDITOR_FOG=<s>,<word>
///    [,<values>][;...] (on, off, toggle, own, as, colour, palette, sky, red, green, blue, start, end,
///    view; their values in that module's notes).
///  - The map editor's map files (play_editor_maps.rs, #188; in edit mode and in play):
///    BF_EDITOR_SAVE=<s>[,<name>][;...] (the map saved, as the level tool's Save does: under that name,
///    else the map's own) and BF_EDITOR_LOAD=<s>,<name or path> (a saved map, or a file, loaded as the
///    level tool's Load does: its level switched to, then what it holds made). BF_TEST_MAP_FILE=<path>
///    and BF_MAPS_DIR=<folder> are read once, at the start (that module's notes).
///
/// Every hook but BF_TEST_LEVEL acts on one map of the session only (a switch would otherwise
/// replay them on each map): the first, or the n-th with BF_TEST_ON_MAP=<n> (the tools on a map
/// a switch went to). BF_TOOLS_LOG=1 prints each step as it's due, and what it did (a
/// teleport's place, an NPC spawned, switched or removed, an object placed, a sky or music
/// bank, a switch and what each map starts and ends with).
#[derive(Resource, Default)]
pub(super) struct Script {
    steps: Vec<(f32, Hook)>,
    next: usize,
    pub(super) now: Vec<Hook>,
    /// the hooks' clock at this frame's `run_script` (play_editor_freeze.rs `hooks_clock`): when a held key is let go (`press_keys`,
    /// #826)
    clock: f32,
}

impl Script {
    /// `hooks` due at `at` (the hooks' clock: play_editor_freeze.rs `hooks_clock`, #192), after the steps
    /// due by then: a map file being loaded (#188, play_editor_maps.rs) has its sky, its music, its squad
    /// and its level switch made by the hooks that make them, due in the next frame (`run_script`).
    pub(super) fn insert(&mut self, at: f32, hooks: Vec<Hook>) {
        let i = self.next + self.steps[self.next..].iter().take_while(|s| s.0 <= at).count();
        self.steps.splice(i..i, hooks.into_iter().map(|h| (at, h)));
    }

    /// Whether a step due by `at` hasn't run yet (the steps are in their order of time): a map file's
    /// load waits for the hooks it inserted (#188's review: its "Loaded" came before the sky's).
    pub(super) fn due_by(&self, at: f32) -> bool {
        self.steps.get(self.next).is_some_and(|s| s.0 <= at)
    }
}

/// The test session (from `--test` to the window closing, across level switches): how many
/// maps have started, the first 1.
#[derive(Resource, Default)]
pub(super) struct Session {
    pub(super) maps: usize,
}

/// The tools' systems: the hooks and the mouse first, then (after `read_input`) the menus' keys
/// (the editor's tool registry, `editor::open_tools`) and the tools, and late the free camera
/// and the panel.
pub fn plugin(app: &mut App) {
    app.init_resource::<Tools>().init_resource::<Catalogue>().init_resource::<NpcList>().init_resource::<Script>().init_resource::<Session>()
        .add_systems(OnEnter(AppState::Playing), (reset, spawn_panel).after(setup).run_if(resource_exists::<TestMap>))
        .add_systems(Update, (run_script, press_keys, before_input).chain().before(read_input).run_if(active))
        .add_systems(Update, (gate_input, super::editor::open_tools, camera_tool, npc_tool, object_tool).chain().after(read_input).before(squad_control)
            .run_if(active))
        .add_systems(Update, take_grenades.after(update_player).run_if(active))
        .add_systems(Update, (fly, show_panel).chain().after(deathcam::death_cam).before(update_hud).run_if(active));
}

/// The tools run on the test map, while it's played.
pub(super) fn active(state: Res<State<AppState>>, test: Option<Res<TestMap>>) -> bool {
    *state.get() == AppState::Playing && test.is_some()
}

use super::testmap::TestMap;

/// A new map: the tools closed, nothing spawned, the object and NPC lists to be built again (a
/// level switch loads more data), the hooks read (all of them on the session's first map, else
/// only its BF_TEST_LEVEL entry).
pub(super) fn reset(mut tools: ResMut<Tools>, mut script: ResMut<Script>, mut hits: ResMut<AiHits>, mut list: ResMut<Catalogue>,
                    mut npcs: ResMut<NpcList>, mut session: ResMut<Session>) {
    *tools = Tools { npc_team: ENEMY_TEAM, turret_team: ENEMY_TEAM, air: AIR_DISTANCE, speed: FLY_SPEED, aspect: 1.0, ..default() };
    // (built again once this map's grenade types are in: its entries index them)
    list.0.clear();
    npcs.0.clear();
    hits.0.clear();
    session.maps += 1;
    *script = Script { steps: read_hooks(session.maps), ..default() };
    if !script.steps.is_empty() {
        println!("test tools: {} hook steps: {:?}", script.steps.len(), script.steps);
    }
}

/// The character type a hook or the menu names: a squad slot's (0-3) or any loaded type by name
/// (`Game::find_character_type`: brutus, mp_brutus, a display name, `name@archive` or
/// `name@library`, h_xxxxxxxx).
pub(super) fn npc_kind(game: &Game, s: &str) -> Option<u32> {
    let s = s.trim();
    s.parse::<usize>().ok().filter(|&i| i < SQUAD).map(squad_type).or_else(|| game.find_character_type(s))
}

/// A placement of the loaded levels named by a hook (`h_xxxxxxxx`, its `<character-object name>`)
/// whose type is loaded: what BF_TEST_NPC spawns with its weapons and personality (#129).
fn npc_placement(game: &Game, s: &str) -> Option<bf_viewer::bf::character_type::Placement> {
    let k = s.trim().strip_prefix("h_").and_then(|x| u32::from_str_radix(x, 16).ok())?;
    game.placements.iter().find(|p| p.name == k && game.character_type(p.kind).is_some()).cloned()
}

/// `n`, `aim` or `all`.
fn pick(s: &str) -> Option<Pick> {
    match s.trim().to_ascii_lowercase().as_str() {
        "aim" => Some(Pick::Aim),
        "all" => Some(Pick::All),
        n => n.parse().ok().map(Pick::Nth),
    }
}

/// BF_TEST_NPC_HP's hit points: `<hp>` (the current and the maximum alike) or `<hp>/<max>` (a maximum of
/// its own, above 0), as BF_TEST_SQUAD_HP reads its value (play_heal.rs `test_hooks`). None for one
/// that isn't a number, or a maximum that isn't one above 0.
fn parse_hp(v: &str) -> Option<(f32, Option<f32>)> {
    match v.split_once('/') {
        None => Some((v.trim().parse().ok()?, None)),
        Some((hp, max)) => {
            let max = max.trim().parse::<f32>().ok().filter(|&m| m > 0.0)?;
            Some((hp.trim().parse().ok()?, Some(max)))
        }
    }
}

/// The hooks' steps (see `Script`) for the session's `map`-th map (the first is 1), by time.
fn read_hooks(map: usize) -> Vec<(f32, Hook)> {
    let mut out = vec![];
    let entries = |k: &str| -> Vec<Vec<String>> {
        std::env::var(k).ok().map(|v| v.split(';').map(|e| e.split(',').map(|x| x.trim().to_string()).collect::<Vec<_>>())
            .filter(|e| !e[0].is_empty()).collect()).unwrap_or_default()
    };
    let num = |e: &[String], i: usize| e.get(i).and_then(|x| x.parse::<f32>().ok());
    let mut add = |at: Option<f32>, hook: Option<Hook>| if let (Some(at), Some(hook)) = (at, hook) { out.push((at, hook)) };
    // (the map's own switch; the rest are one map's: the first, or BF_TEST_ON_MAP's)
    if let Some(e) = entries("BF_TEST_LEVEL").get(map.wrapping_sub(1)) {
        add(num(e, 0), e.get(1).map(|l| Hook::Level(l.clone())));
    }
    if map != std::env::var("BF_TEST_ON_MAP").ok().and_then(|v| v.parse().ok()).unwrap_or(1) {
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        return out;
    }
    for e in entries("BF_TEST_HELP") {
        for t in &e {
            add(t.parse().ok(), Some(Hook::Help));
        }
    }
    // (a pose: x, y, z, yaw and pitch in degrees, from the entry's second value)
    let pose = |e: &[String]| (|| Some(FreeCam { pos: Vec3::new(num(e, 1)?, num(e, 2)?, num(e, 3)?), yaw: num(e, 4)?.to_radians(), pitch: num(e, 5)?.to_radians() }))();
    for e in entries("BF_TEST_FREECAM") {
        add(num(&e, 0), Some(Hook::Freecam(pose(&e))));
    }
    for e in entries("BF_TEST_EDIT") {
        add(num(&e, 0), Some(Hook::Edit(pose(&e))));
    }
    for e in entries("BF_TEST_PLAY") {
        add(num(&e, 0), Some(Hook::Play { start: e.get(1).is_some_and(|x| x.eq_ignore_ascii_case("start")) }));
    }
    for e in entries("BF_TEST_POINTER") {
        add(num(&e, 0), num(&e, 1).zip(num(&e, 2)).map(|(x, y)| Hook::Pointer(Vec2::new(x, y))));
    }
    for e in entries("BF_TEST_FREECAM_OFF") {
        add(num(&e, 0), Some(Hook::FreecamOff));
    }
    for e in entries("BF_TEST_FLY") {
        let v = (|| Some(Vec3::new(num(&e, 2)?, num(&e, 3)?, num(&e, 4)?)))();
        add(num(&e, 0), v.zip(num(&e, 1)).map(|(v, to)| Hook::Fly(to, v, e.get(5).is_some_and(|x| x == "fast"))));
    }
    for e in entries("BF_TEST_TELEPORT") {
        add(num(&e, 0), Some(Hook::Teleport { camera: e.get(1).is_some_and(|x| x == "camera") }));
    }
    for e in entries("BF_TEST_NPC_MENU") {
        add(num(&e, 0), Some(Hook::NpcMenu));
    }
    for e in entries("BF_TEST_TOOL_CLOSE") {
        add(num(&e, 0), Some(Hook::Close));
    }
    for e in entries("BF_TEST_KEYS") {
        // (a hold more than 0 keeps it down that long, #826; none, or 0, is the frame's tap)
        match e.get(1).and_then(|k| key_named(k)) {
            Some(k) => add(num(&e, 0), Some(Hook::Key(k, num(&e, 2).filter(|&h| h > 0.0)))),
            None => warn!("BF_TEST_KEYS: {:?} isn't a key it presses; skipped", e.get(1)),
        }
    }
    for e in entries("BF_TEST_NPC") {
        // (a team it doesn't know: a friend, as before the team numbers, with a warning)
        if let Some(t) = e.get(2).filter(|t| team_of(t).is_none()) {
            warn!("BF_TEST_NPC: {t} isn't friend, enemy, neutral or a team 0-9; spawned as a friend");
        }
        if let Some(w) = e.get(3) {
            for word in unknown_words(w) {
                warn!("BF_TEST_NPC: {word:?} isn't dummy, fight, frozen or follow; ignored");
            }
        }
        let hook = (|| {
            let how = behaviour(e.get(3)?);
            Some(Hook::Npc {
                character: e.get(1)?.clone(),
                team: team_of(e.get(2)?).unwrap_or(0),
                fight: how.fight,
                frozen: how.frozen,
                follow: how.follow,
                at: num(&e, 4).zip(num(&e, 5)).map(|(x, z)| (Vec2::new(x, z), num(&e, 6), num(&e, 7).map(bearing_yaw))),
                weapon: e.get(8).filter(|w| !w.is_empty()).cloned(),
            })
        })();
        add(num(&e, 0), hook);
    }
    for e in entries("BF_TEST_NPC_FOLLOW") {
        // (the third value: on or off; none switches, as the key does)
        let to = match e.get(2).map(|v| v.to_ascii_lowercase()).as_deref() {
            None => Some(None),
            Some("on" | "1" | "true") => Some(Some(true)),
            Some("off" | "0" | "false") => Some(Some(false)),
            Some(v) => {
                warn!("BF_TEST_NPC_FOLLOW: {v} isn't on or off; skipped");
                None
            }
        };
        add(num(&e, 0), e.get(1).and_then(|p| pick(p)).zip(to).map(|(p, to)| Hook::Follow(p, to)));
    }
    for e in entries("BF_TEST_NPC_TEAM") {
        // (a team named: that one, or nothing if it isn't one; none: the J key's switch)
        let team = match e.get(2) {
            Some(t) => match team_of(t) {
                Some(team) => Some(team),
                None => {
                    warn!("BF_TEST_NPC_TEAM: {t} isn't friend, enemy, neutral or a team 0-9; skipped");
                    continue;
                }
            },
            None => None,
        };
        add(num(&e, 0), e.get(1).and_then(|p| pick(p)).map(|p| Hook::Team(p, team)));
    }
    for e in entries("BF_TEST_NPC_RADAR") {
        let value = e.get(2).and_then(|v| v.parse::<u8>().ok());
        add(num(&e, 0), e.get(1).and_then(|p| pick(p)).zip(value).map(|(p, v)| Hook::Radar(p, v)));
    }
    for e in entries("BF_TEST_NPC_MOTION") {
        let mt = e.get(2).and_then(|m| super::enemies::motion_type(m));
        if mt.is_none() {
            warn!("BF_TEST_NPC_MOTION: {:?} isn't a motion type; skipped", e.get(2));
        }
        let goal = num(&e, 3).zip(num(&e, 4)).map(|(x, z)| Vec2::new(x, z));
        let ready = !e.iter().any(|x| x.eq_ignore_ascii_case("relaxed"));
        add(num(&e, 0), e.get(1).and_then(|p| pick(p)).zip(mt).map(|(p, mt)| Hook::Motion(p, mt, goal, ready)));
    }
    for e in entries("BF_TEST_NPC_WEAPON") {
        // (an NPC by its number, the one under the crosshair or every one, else a squad name)
        let who = e.get(1).map(|w| match pick(w) {
            Some(p) => Hook::Gun(p, e.get(2).cloned().unwrap_or_default()),
            None => Hook::SquadGun { slot: w.clone(), weapon: e.get(2).cloned().unwrap_or_default() },
        });
        if e.get(2).is_none() {
            warn!("BF_TEST_NPC_WEAPON: no weapon in {e:?}; skipped");
            continue;
        }
        add(num(&e, 0), who);
    }
    for e in entries("BF_TEST_NPC_HP") {
        // (`<hp>` or `<hp>/<max>`, as BF_TEST_SQUAD_HP's: play_heal.rs `test_hooks`)
        let hp = e.get(2).and_then(|v| parse_hp(v));
        if e.get(2).is_some() && hp.is_none() {
            warn!("BF_TEST_NPC_HP: {:?} isn't <hp> or <hp>/<max>; skipped", e.get(2));
        }
        add(num(&e, 0), e.get(1).and_then(|p| pick(p)).zip(hp).map(|(p, (hp, max))| Hook::Health(p, hp, max)));
    }
    for (k, make) in [("BF_TEST_NPC_FIGHT", Hook::Fight as fn(Pick) -> Hook), ("BF_TEST_NPC_REMOVE", Hook::Remove)] {
        for e in entries(k) {
            add(num(&e, 0), e.get(1).and_then(|p| pick(p)).map(make));
        }
    }
    for e in entries("BF_TEST_PLACER") {
        add(num(&e, 0), e.get(1).map(|o| Hook::Placer { object: o.clone(), yaw: num(&e, 2).unwrap_or(0.0).to_radians() }));
    }
    for e in entries("BF_TEST_PLACE") {
        let at = num(&e, 2).zip(num(&e, 3)).map(|(x, z)| (Vec2::new(x, z), num(&e, 4).unwrap_or(0.0).to_radians(), num(&e, 5).unwrap_or(0.0)));
        // (the seventh value, a turret's team as BF_TEST_NPC's names one; one it doesn't know is said and left)
        let team = e.get(6).filter(|t| !t.is_empty()).and_then(|t| {
            let team = team_of(t);
            if team.is_none() {
                warn!("BF_TEST_PLACE: {t} isn't friend, enemy, neutral or a team 0-9; the turrets' team is left as it is");
            }
            team
        });
        add(num(&e, 0), Some(Hook::Place { object: e.get(1).cloned(), at, team }));
    }
    // (#691: `stays` / `on`, `once` / `off`, or nothing to flip it)
    for e in entries("BF_TEST_STAYS") {
        let set = match e.get(1).map(|x| x.to_ascii_lowercase()).as_deref() {
            None | Some("") | Some("toggle") => Some(None),
            Some("stays" | "on" | "1") => Some(Some(true)),
            Some("once" | "off" | "0") => Some(Some(false)),
            Some(x) => {
                println!("test tools: BF_TEST_STAYS: {x}? (stays, once, or nothing to flip it)");
                None
            }
        };
        add(num(&e, 0), set.map(Hook::Stays));
    }
    for e in entries("BF_TEST_AIR") {
        add(num(&e, 0), num(&e, 1).map(Hook::Air));
    }
    for e in entries("BF_TEST_SCENERY_MENU") {
        add(num(&e, 0), Some(Hook::SceneryMenu));
    }
    for e in entries("BF_TEST_SCENERY") {
        add(num(&e, 0), e.get(1).map(|p| Hook::Scenery { piece: p.clone(), yaw: num(&e, 2).unwrap_or(0.0).to_radians() }));
    }
    for e in entries("BF_TEST_SCENERY_PLACE") {
        let at = num(&e, 2).zip(num(&e, 3)).map(|(x, z)| (Vec2::new(x, z), num(&e, 4).unwrap_or(0.0).to_radians(), num(&e, 5).unwrap_or(0.0)));
        add(num(&e, 0), Some(Hook::SceneryPlace { piece: e.get(1).cloned(), at }));
    }
    for (k, hook) in [("BF_TEST_SKY_MENU", Hook::SkyMenu), ("BF_TEST_MUSIC_MENU", Hook::MusicMenu), ("BF_TEST_LEVEL_MENU", Hook::LevelMenu)] {
        for e in entries(k) {
            add(num(&e, 0), Some(hook.clone()));
        }
    }
    for e in entries("BF_TEST_SKY") {
        add(num(&e, 0), e.get(1).map(|l| Hook::Sky(l.clone())));
    }
    for e in entries("BF_TEST_MUSIC") {
        add(num(&e, 0), e.get(1).map(|l| Hook::Music(l.clone())));
    }
    for e in entries("BF_TEST_SQUAD_MENU") {
        add(num(&e, 0), Some(Hook::SquadMenu));
    }
    for e in entries("BF_TEST_SQUAD_SLOT") {
        let kind = e.get(2).map(|k| (!k.eq_ignore_ascii_case("empty")).then(|| k.clone()));
        add(num(&e, 0), e.get(1).zip(kind).map(|(slot, kind)| Hook::SquadSlot { slot: slot.clone(), kind }));
    }
    for e in entries("BF_TEST_SQUAD_PRESET") {
        add(num(&e, 0), e.get(1).map(|n| Hook::SquadPreset(n.clone())));
    }
    for e in entries("BF_TEST_SQUAD_PICK") {
        add(num(&e, 0), e.get(1).map(|r| Hook::SquadPick { row: r.clone(), slot: e.get(2).cloned() }));
    }
    for e in entries("BF_TEST_RESET_PICKUPS") {
        add(num(&e, 0), Some(Hook::ResetPickups));
    }
    for e in entries("BF_TEST_GALLERY") {
        add(num(&e, 0), Some(Hook::Gallery(e.get(1).cloned())));
    }
    // the editor's screen (play_editor_screen.rs): a search's text may hold commas (put back)
    for e in entries("BF_EDITOR_TOOL") {
        add(num(&e, 0), e.get(1).map(|t| Hook::EditorTool(t.clone())));
    }
    for e in entries("BF_EDITOR_SEARCH") {
        add(num(&e, 0), Some(Hook::EditorSearch(e.get(1..).map_or(String::new(), |w| w.join(",")))));
    }
    for e in entries("BF_EDITOR_ROW") {
        add(num(&e, 0), e.get(1).and_then(|n| n.parse().ok()).map(Hook::EditorRow));
    }
    for e in entries("BF_EDITOR_OPTION") {
        add(num(&e, 0), e.get(1).and_then(|n| n.parse().ok()).map(Hook::EditorOption));
    }
    for e in entries("BF_EDITOR_SCROLL") {
        add(num(&e, 0), e.get(1).and_then(|n| n.parse().ok()).map(Hook::EditorScroll));
    }
    for e in entries("BF_EDITOR_HOVER") {
        let off = e.get(1).is_some_and(|x| x.eq_ignore_ascii_case("off"));
        add(num(&e, 0), if off { Some(Hook::EditorHover(None)) } else { num(&e, 1).zip(num(&e, 2)).map(|(x, y)| Hook::EditorHover(Some(Vec2::new(x, y)))) });
    }
    for e in entries("BF_EDITOR_CLICK") {
        add(num(&e, 0), num(&e, 1).zip(num(&e, 2)).map(|(x, y)| Hook::EditorClick(Vec2::new(x, y))));
    }
    // (#521: `on` / `grid`, `off` / `list`, or nothing for the other)
    for e in entries("BF_EDITOR_GRID") {
        let set = match e.get(1).map(|x| x.to_ascii_lowercase()).as_deref() {
            None | Some("") | Some("toggle") => Some(None),
            Some("on" | "grid" | "1") => Some(Some(true)),
            Some("off" | "list" | "0") => Some(Some(false)),
            Some(x) => {
                println!("test tools: BF_EDITOR_GRID: {x}? (on, off, or nothing for the other)");
                None
            }
        };
        add(num(&e, 0), set.map(Hook::EditorGrid));
    }
    // (#618: `on` / `off`, or nothing to flip it)
    for e in entries("BF_EDITOR_INVINCIBLE") {
        let set = match e.get(1).map(|x| x.to_ascii_lowercase()).as_deref() {
            None | Some("") | Some("toggle") => Some(None),
            Some("on" | "1") => Some(Some(true)),
            Some("off" | "0") => Some(Some(false)),
            Some(x) => {
                println!("test tools: BF_EDITOR_INVINCIBLE: {x}? (on, off, or nothing to flip it)");
                None
            }
        };
        add(num(&e, 0), set.map(Hook::Invincible));
    }
    // (#192: `on` / `off`, or nothing to flip it)
    for e in entries("BF_EDITOR_FREEZE") {
        let set = match e.get(1).map(|x| x.to_ascii_lowercase()).as_deref() {
            None | Some("") | Some("toggle") => Some(None),
            Some("on" | "1") => Some(Some(true)),
            Some("off" | "0") => Some(Some(false)),
            Some(x) => {
                println!("test tools: BF_EDITOR_FREEZE: {x}? (on, off, or nothing to flip it)");
                None
            }
        };
        add(num(&e, 0), set.map(Hook::Freeze));
    }
    for e in entries("BF_EDITOR_THUMBS") {
        let category = e.get(2).filter(|c| !c.is_empty()).cloned();
        add(num(&e, 0), e.get(1).filter(|d| !d.is_empty()).map(|d| Hook::EditorThumbs { dir: d.clone(), category }));
    }
    // the map editor's selection (#187, play_editor_select.rs): an edit's word and its values; a drag
    // in the world (0.5 s and no Shift by default)
    for e in entries("BF_EDITOR_EDIT") {
        add(num(&e, 0), e.get(1).filter(|w| !w.is_empty()).map(|w| Hook::EditorEdit(w.to_ascii_lowercase(), e[2..].to_vec())));
    }
    for e in entries("BF_EDITOR_DRAG") {
        let word = |w: &str| e.iter().skip(5).any(|x| x.eq_ignore_ascii_case(w));
        let drag = (|| Some(Hook::EditorDrag { from: Vec2::new(num(&e, 1)?, num(&e, 2)?), to: Vec2::new(num(&e, 3)?, num(&e, 4)?),
                                              secs: num(&e, 5).unwrap_or(0.5).max(0.0), shift: word("shift"), alt: word("alt") }))();
        if drag.is_none() {
            warn!("BF_EDITOR_DRAG: {e:?} wants <s>,<x0>,<y0>,<x1>,<y1>[,<secs>[,shift][,alt]]; skipped");
        }
        add(num(&e, 0), drag);
    }
    // the wheel over the world, as the selection reads it (#769)
    for e in entries("BF_EDITOR_WHEEL") {
        let wheel = num(&e, 1).filter(|n| *n != 0.0).map(Hook::EditorWheel);
        if wheel.is_none() {
            warn!("BF_EDITOR_WHEEL: {e:?} wants <s>,<notches> (not 0); skipped");
        }
        add(num(&e, 0), wheel);
    }
    // the map editor's ground tool (#194, play_editor_ground.rs): an edit's word and its values
    for e in entries("BF_EDITOR_GROUND") {
        add(num(&e, 0), e.get(1).filter(|w| !w.is_empty()).map(|w| Hook::EditorGround(w.to_ascii_lowercase(), e[2..].to_vec())));
    }
    // the map editor's light tool (#189, play_editor_lights.rs): an edit's word and its values
    for e in entries("BF_EDITOR_LIGHT") {
        add(num(&e, 0), e.get(1).filter(|w| !w.is_empty()).map(|w| Hook::EditorLight(w.to_ascii_lowercase(), e[2..].to_vec())));
    }
    // the map editor's map lighting (#704, play_editor_lighting.rs): an edit's word and its values
    for e in entries("BF_EDITOR_LIGHTING") {
        add(num(&e, 0), e.get(1).filter(|w| !w.is_empty()).map(|w| Hook::EditorLighting(w.to_ascii_lowercase(), e[2..].to_vec())));
    }
    // the map's fog (#699, play_editor_fog.rs): an edit's word and its values
    for e in entries("BF_EDITOR_FOG") {
        add(num(&e, 0), e.get(1).filter(|w| !w.is_empty()).map(|w| Hook::EditorFog(w.to_ascii_lowercase(), e[2..].to_vec())));
    }
    // the map editor's map files (#188, play_editor_maps.rs): a name (a path may hold commas: put back)
    for e in entries("BF_EDITOR_SAVE") {
        add(num(&e, 0), Some(Hook::MapSave(e.get(1..).map(|w| w.join(",")).filter(|n| !n.trim().is_empty()))));
    }
    for e in entries("BF_EDITOR_LOAD") {
        add(num(&e, 0), e.get(1..).map(|w| w.join(",")).filter(|n| !n.trim().is_empty()).map(Hook::MapLoad));
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

/// The hooks due this frame into `Script::now`, on the hooks' clock: the controlled character's sim
/// time, plus the time the map editor's freeze held it (play_editor_freeze.rs `hooks_clock`, #192;
/// the sim time itself on a map never frozen).
pub(super) fn run_script(player: Res<Player>, mut script: ResMut<Script>) {
    script.now.clear();
    let now = super::editor_freeze::hooks_clock(&player);
    script.clock = now;
    while let Some((at, hook)) = script.steps.get(script.next).cloned() {
        if now < at {
            break;
        }
        script.next += 1;
        if std::env::var("BF_TOOLS_LOG").is_ok() {
            println!("t {now:.2}: hook {hook:?}");
        }
        script.now.push(hook);
    }
}

/// A key as BF_TEST_KEYS names it (#364): a letter (any case), `semicolon`, `quote` (or `'`),
/// `bracketleft` (or `[`, the gallery's key, #397), `enter`, `delete`, `up`, `down`, `pageup`,
/// `pagedown`, `left`, `right`, `esc`, `space`, `backspace` or `shift` (the music menu's
/// Shift+Enter, #398: two entries at the same time press both together) or `backslash` (the scenery
/// tool's key in play, #268) or `f6` (the squad's invincibility switch, #618) or `f7` (the map editor's
/// freeze, #192) or `ctrl` (the left one: the map editor's Ctrl+S, #188, two entries at the same time
/// again) or `alt` (the left one: the map editor's selection taken under the ground with Page Down or
/// Shift + the wheel, #769, at the same time as its key or BF_EDITOR_WHEEL) or `end` (the selection's
/// End, onto the ground, #769): the ones the tools' menus read. (`semicolon` and not `;`: the hooks'
/// entries are separated by that.)
fn key_named(s: &str) -> Option<KeyCode> {
    use KeyCode::*;
    let letters = [KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN, KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW,
                   KeyX, KeyY, KeyZ];
    let s = s.trim().to_ascii_lowercase();
    match s.as_bytes() {
        [c @ b'a'..=b'z'] => Some(letters[(c - b'a') as usize]),
        _ => match s.as_str() {
            "semicolon" => Some(Semicolon),
            "quote" | "'" => Some(Quote),
            "bracketleft" | "[" => Some(BracketLeft),
            "enter" => Some(Enter),
            "delete" | "del" => Some(Delete),
            "up" => Some(ArrowUp),
            "down" => Some(ArrowDown),
            "pageup" => Some(PageUp),
            "pagedown" => Some(PageDown),
            "left" => Some(ArrowLeft),
            "right" => Some(ArrowRight),
            "esc" | "escape" => Some(Escape),
            "space" => Some(Space),
            "backspace" => Some(Backspace),
            "shift" => Some(ShiftLeft),
            "backslash" => Some(Backslash),
            "f6" => Some(F6),
            "f7" => Some(F7),
            "ctrl" | "control" => Some(ControlLeft),
            "alt" => Some(AltLeft),
            "end" => Some(End),
            _ => None,
        },
    }
}

/// BF_TEST_KEYS (#364): the keys due this frame pressed as a keyboard presses them (`just_pressed`
/// for the frame), and let go the next, so a press reaches the systems that read the keys in
/// `Update` (this runs there, before `read_input`): the tools' menus and the NPC keys (the window
/// needs no focus, which BF_BACKGROUND takes away from the real keyboard). The systems that read
/// them in `PreUpdate` (the Squad Command menu's `menu_input`, the objectives menu, the panels)
/// run after bevy_input has cleared the frame's presses, so they never see one: BF_TEST_COMMAND
/// drives the squad menu (play_squad_menu.rs). The editor's screen reads the keys after it
/// (play_editor_screen.rs `screen_input`), so a hook's Up / Down move its list as the keyboard's do.
/// A key with a hold (#826) stays down until the hooks' clock (`Script::clock`) reaches its press's
/// time and the hold, pressed at its first frame alone, as a held key is; while the game's clock
/// stands (the pause menu) it stays down. A key due again while it is down is let go and pressed in
/// the same frame: a press again.
pub(super) fn press_keys(script: Res<Script>, mut keys: ResMut<ButtonInput<KeyCode>>, mut held: Local<Vec<(KeyCode, Option<f32>)>>) {
    // (the taps of the last frame, and the holds that are over, let go)
    held.retain(|&(k, until)| {
        let down = until.is_some_and(|u| script.clock < u);
        if !down {
            keys.release(k);
        }
        down
    });
    for hook in &script.now {
        if let Hook::Key(k, hold) = hook {
            if let Some(i) = held.iter().position(|h| h.0 == *k) {
                held.remove(i);
                keys.release(*k);
            }
            keys.press(*k);
            held.push((*k, hold.map(|h| script.clock + h)));
            if std::env::var("BF_TOOLS_LOG").is_ok() {
                println!("test tools: key {k:?} pressed{}", hold.map(|h| format!(", held {h} s")).unwrap_or_default());
            }
        }
    }
}

/// Keeps the player's camera, crouch and the mouse's capture as they are before `read_input`,
/// and whether the left button clicked in the world (`Tools::click`): in play, not the click
/// that captures the mouse; in edit mode (the mouse free), not one on the editor's screen
/// (play_editor_screen.rs `screen_input` runs first and takes those off the input) or the tools'
/// panel.
pub(super) fn before_input(mut tools: ResMut<Tools>, player: Res<Player>, mouse: Res<ButtonInput<MouseButton>>,
                           windows: Query<&Window, With<PrimaryWindow>>, panel: Query<&bevy::ui::RelativeCursorPosition, With<ToolPanel>>) {
    let captured = windows.single().is_ok_and(|w| w.cursor_options.grab_mode != CursorGrabMode::None);
    tools.before = Before {
        yaw: player.cam_yaw,
        pitch: player.cam_pitch,
        crouch: player.crouch_wanted,
        captured,
    };
    let on_panel = panel.single().is_ok_and(|p| p.mouse_over());
    tools.click = mouse.just_pressed(MouseButton::Left) && if tools.edit { !on_panel } else { captured };
}

/// Undoes what `read_input` took that a tool has: in the free camera, the character stands
/// still (no move, aim, fire, jump, item; its camera stays); with a menu open, the click doesn't
/// fire. (In edit mode `read_input` doesn't run: nothing to undo.)
/// The test hooks that act as input (play_ammo.rs `test_trigger`, play_brain.rs `aim_hostile`)
/// run after it, so they drive the character under the free camera too.
pub(super) fn gate_input(tools: Res<Tools>, mut player: ResMut<Player>) {
    let b = tools.before;
    if tools.edit {
        return;
    }
    if tools.freecam.is_some() {
        player.cam_yaw = b.yaw;
        player.cam_pitch = b.pitch;
        player.crouch_wanted = b.crouch;
        player.move_input = Vec2::ZERO;
        player.sprint = false;
        player.walk = false;
        player.aim = false;
        player.fire = false;
        player.jump_pressed = false;
        player.dodge_pressed = false;
        player.switch_pressed = false;
        player.reload_pressed = false;
        player.throw_held = false;
        player.item_use = false;
        player.use_held = false;
        player.next_surface = false;
    } else if tools.panel != Panel::None {
        player.fire = false;
    }
}

/// The crosshair's ray: the free camera's (in edit mode, through the mouse pointer if there is
/// one), else the player's.
pub(super) fn crosshair(player: &Player, tools: &Tools) -> (Vec3, Vec3) {
    match (tools.freecam, tools.pointer.filter(|_| tools.edit)) {
        (Some(c), Some(p)) => (c.pos, c.ray_through(p, tools.aspect)),
        (Some(c), None) => (c.pos, c.ray()),
        (None, _) => aim_ray(player),
    }
}

/// What the tools act at, for their panels: the mouse pointer in edit mode, else the crosshair.
pub(super) fn aim_word(tools: &Tools) -> &'static str {
    if tools.edit && tools.pointer.is_some() { "the pointer" } else { "the crosshair" }
}

/// The ground point under the crosshair (where its ray meets the world, dropped to the floor
/// there; on the map editor's ground never under its terrain, so a steep face's own point, #194:
/// play.rs `stand_y`), if the ray meets anything within PICK_RANGE.
pub(super) fn ground_point(origin: Vec3, dir: Vec3) -> Option<Vec3> {
    let t = ray_hit(origin, dir, PICK_RANGE)?;
    let p = origin + dir * t;
    Some(Vec3::new(p.x, super::stand_y(p.x, p.z, p.y + 0.5, world::Body::Character), p.z))
}

/// Puts the controlled character on the ground at `to`, facing `yaw` with the camera behind
/// (a standing start: no fall, no slide). A ride's end sets the body down so (play_vehicles.rs `leave`), and so does the map
/// editor's selection an NPC it moves (play_editor_select.rs, #187).
pub(super) fn teleport(player: &mut Player, to: Vec3, yaw: f32) {
    player.position = Vec3::new(to.x, to.y - GROUND, to.z);
    player.prev_xz = Vec2::new(to.x, to.z);
    player.height = 0.0;
    player.vy = 0.0;
    player.air_velocity = Vec3::ZERO;
    player.last_velocity = Vec3::ZERO;
    player.fall_from = to.y;
    player.was_air = false;
    player.slide_vel = Vec3::ZERO;
    player.slide_amount = 0.0;
    if player.action.airborne() {
        player.action = Action::None;
    }
    player.yaw = yaw;
    player.cam_yaw = yaw;
    // (the follow camera cut there: play_camera.rs `Rig::cut`)
    player.rig.cut = true;
}

/// F and the free camera's teleports (left click: the crosshair's ground; right click: the
/// camera's), H's hook, and Esc closing a menu (the mouse stays captured). In the map editor's
/// edit mode (play_editor.rs) the camera is the edit camera, always on, and there's no character
/// to teleport: F and the clicks do nothing there, BF_TEST_FREECAM's pose moves the edit camera,
/// and Esc only closes the menu (the mouse is free already).
#[allow(clippy::too_many_arguments)]
pub(super) fn camera_tool(keys: Res<ButtonInput<KeyCode>>, mouse: Res<ButtonInput<MouseButton>>, mut tools: ResMut<Tools>, mut player: ResMut<Player>,
               script: Res<Script>, mut status: ResMut<UsePanel>, cam: Query<&Transform, With<MainCamera>>,
               mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    let edit = tools.edit;
    let mut toggle = keys.just_pressed(KeyCode::KeyF) && !edit;
    let mut set: Option<FreeCam> = None;
    let mut port = None;
    let mut close = false;
    if tools.freecam.is_some() && tools.before.captured && !edit {
        if mouse.just_pressed(MouseButton::Left) {
            port = Some(false);
        } else if mouse.just_pressed(MouseButton::Right) {
            port = Some(true);
        }
    }
    for hook in &script.now {
        match hook {
            // (the edit mode's help is the editor's)
            Hook::Help if !edit => player.show_help = !player.show_help,
            Hook::Freecam(Some(pose)) if edit => tools.freecam = Some(*pose),
            Hook::Freecam(pose) if !edit => {
                toggle = tools.freecam.is_none();
                set = *pose;
            }
            Hook::FreecamOff if !edit => toggle = tools.freecam.is_some(),
            Hook::Fly(until, v, fast) => tools.fly = Some((*until, *v, *fast)),
            Hook::Teleport { camera } if !edit => port = Some(*camera),
            Hook::Teleport { .. } => println!("test tools: no teleport in edit mode (no character to put there)"),
            Hook::Close => close = true,
            _ => {}
        }
    }
    if keys.just_pressed(KeyCode::Escape) && tools.panel != Panel::None {
        // (a list within a menu goes back to the menu: that's the menu's, play_testworld.rs)
        close = !tools.submenu;
        // (read_input let the mouse go: a menu's Esc only closes it. Never grabbed under
        // BF_BACKGROUND, play_background.rs; nor in edit mode, where the mouse is free)
        if let (false, false, Ok(mut w)) = (super::background::on(), edit, windows.single_mut()) {
            w.cursor_options.grab_mode = CursorGrabMode::Locked;
            w.cursor_options.visible = false;
        }
    }
    if close {
        tools.panel = Panel::None;
    }
    if toggle {
        tools.freecam = match tools.freecam {
            Some(_) => None,
            // from where the camera is, looking its way
            None => Some(set.unwrap_or_else(|| FreeCam::from_transform(&cam.single().copied().unwrap_or_default()))),
        };
        status.message = Some((if tools.freecam.is_some() { "Free camera" } else { "Camera back" }.into(), MESSAGE_TIME));
    }
    if let (Some(camera), Some(c)) = (port, tools.freecam) {
        let to = if camera {
            Some(Vec3::new(c.pos.x, floor_y(c.pos.x, c.pos.z, c.pos.y, world::Body::Character), c.pos.z))
        } else {
            ground_point(c.pos, c.ray())
        };
        match to {
            Some(to) => {
                teleport(&mut player, to, c.yaw);
                tools.freecam = None;
                status.message = Some((format!("Teleported to {:.1}, {:.1}", to.x, to.z), MESSAGE_TIME));
                if std::env::var("BF_TOOLS_LOG").is_ok() {
                    println!("t {:.2}: teleported {} to {to:.2}", player.sim_time, unit_name(&player));
                }
            }
            None => status.message = Some(("Nothing under the crosshair".into(), MESSAGE_TIME)),
        }
    }
}

/// The NPC menu's entries (label, character type), built once a map's data is in (`npc_list`).
#[derive(Resource, Default)]
pub(super) struct NpcList(pub(super) Vec<(String, u32)>);

/// The character types the NPC menu offers (#128): the squad's four by name (each its slot's
/// type), then every other type the loaded archives define whose model is loaded, by display
/// name with where it's defined and its HP (41 militia definitions share 7 names: those tell
/// them apart), and its key when two still read the same (as the object menu's entries).
/// Reloaded's own types (#832, own_types.rs `own_types`: its deathmatch characters in "reloaded/dm",
/// each of its squads' member types in "reloaded/<library>", the Feral Outcast Pack's Feral Meancast
/// and the Seer Zealots' Lesser Priest and Seer Slave among them) are listed as their squads spawn
/// them: with a member type's seat round the radar after the place and the guns each carries after
/// the HP (`OwnWords`), so a squad's group lists its members as the squad has them (The Red Hand's
/// two MK-ASLTs, at the right and the bottom). An old key's copy of a member type (own_types.rs
/// `OLD_KEYS`, `OwnType::listed`, #843: `mp_vsquad_marine`, the V-Squad's marine) is left out: the
/// member type is listed under its squad, and a map or a hook naming the old key still makes it.
pub(super) fn npc_list(game: &Game) -> Vec<(String, u32)> {
    let mut out: Vec<(String, u32)> = (0..SQUAD).map(|c| (title(CHARACTERS[c]), squad_type(c))).collect();
    let mut others: Vec<(String, u32)> = game.character_type_order.iter().copied().filter(|&k| squad_of(k) == OTHER && npc_listed(k)).filter_map(|k| {
        let t = game.character_type(k)?;
        let label = match OwnWords::of(game, k) {
            Some(w) => format!("{} ({}{}, {} hp){}", game.type_label(k), t.place(), w.seat_words(), t.hitpoints, w.gun_words()),
            None => format!("{} ({}, {} hp)", game.type_label(k), t.place(), t.hitpoints),
        };
        game.has_model(t).then_some((label, k))
    }).collect();
    let labels: Vec<String> = others.iter().map(|o| o.0.clone()).collect();
    for (label, k) in others.iter_mut() {
        if labels.iter().filter(|l| l.as_str() == label.as_str()).count() > 1 {
            *label = format!("{label} h_{k:08x}");
        }
    }
    others.sort_by(|a, b| a.0.cmp(&b.0));
    out.extend(others);
    out
}

/// Whether the NPC menu's list (`npc_list`) shows the type `k`: any type of the data's and every one of
/// Reloaded's own but an old key's copy of a member type (own_types.rs `OwnType::listed`, `OLD_KEYS`,
/// #843: `mp_vsquad_marine`), whose member type the list shows instead.
pub(super) fn npc_listed(k: u32) -> bool {
    bf_viewer::bf::own_types::own_type(k).is_none_or(|o| o.listed())
}

/// An NPC's name for the menu and the messages: its squad name ("Brutus") or its type's.
fn npc_name(game: &Game, m: &Player) -> String {
    display_name(m, game)
}

/// "brutus" -> "Brutus".
pub(super) fn title(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// The NPC under the crosshair (a `Squad` index): a standing one the ray passes through before
/// the world, else the nearest within NPC_REACH of where the ray meets the ground (a body lying
/// there, or a near miss).
fn npc_at(squad: &Squad, origin: Vec3, dir: Vec3) -> Option<usize> {
    let wall = ray_hit(origin, dir, PICK_RANGE).unwrap_or(PICK_RANGE);
    let npcs = || squad.0.iter().enumerate().filter(|(_, m)| m.npc.is_some());
    npcs().filter(|(_, m)| !m.dead).filter_map(|(i, m)| ray_body(origin, dir, m, wall).map(|t| (i, t)))
        .min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i)
        .or_else(|| {
            let g = origin + dir * wall;
            npcs().map(|(i, m)| (i, Vec2::new(g.x, g.z).distance(m.body_at.unwrap_or(m.position).xz())))
                .filter(|&(_, d)| d < NPC_REACH).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i)
        })
}

/// The NPCs a pick means (`Squad` indices).
fn picked(squad: &Squad, pick: Pick, aimed: Option<usize>) -> Vec<usize> {
    match pick {
        Pick::Nth(n) => squad.0.iter().position(|m| m.npc.is_some_and(|c| c.id == n)).into_iter().collect(),
        Pick::Aim => aimed.into_iter().collect(),
        Pick::All => squad.0.iter().enumerate().filter(|(_, m)| m.npc.is_some()).map(|(i, _)| i).collect(),
    }
}

/// "friend", "enemy", "neutral" or "team n".
fn side(team: u8) -> String {
    match team {
        0 => "friend".into(),
        ENEMY_TEAM => "enemy".into(),
        NEUTRAL_TEAM => "neutral".into(),
        n => format!("team {n}"),
    }
}

/// A team as a hook names it: `friend` (the squad's 0), `enemy` (ENEMY_TEAM), `neutral`
/// (NEUTRAL_TEAM) or a number of the game's team table, 0-9 (play_damage.rs's `TEAM_TABLE`).
fn team_of(s: &str) -> Option<u8> {
    match s.trim().to_ascii_lowercase().as_str() {
        "friend" => Some(0),
        "enemy" => Some(ENEMY_TEAM),
        "neutral" => Some(NEUTRAL_TEAM),
        n => n.parse::<u8>().ok().filter(|&t| t < 10),
    }
}

/// What a hook's behaviour word asks for (BF_TEST_NPC's fourth value): `fight`, `frozen` or a
/// dummy (anything else, `dummy`), each with `+follow` for the follow flag (#364), `follow` alone
/// being a dummy that follows. The words are the demo's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct How {
    fight: bool,
    frozen: bool,
    follow: bool,
}

/// The behaviour a hook's word names (`How`): `dummy`, `fight`, `frozen`, `fight+follow`, `follow`, ...
/// in any case.
fn behaviour(s: &str) -> How {
    let words: Vec<String> = s.split('+').map(|w| w.trim().to_ascii_lowercase()).collect();
    let has = |w: &str| words.iter().any(|x| x == w);
    How { fight: has("fight"), frozen: has("frozen"), follow: has("follow") }
}

/// The words of a hook's behaviour word that `behaviour` doesn't know (anything but `dummy`,
/// `fight`, `frozen` and `follow`, in any case), for a warning: they count as nothing.
fn unknown_words(s: &str) -> Vec<String> {
    s.split('+').map(|w| w.trim()).filter(|w| !["dummy", "fight", "frozen", "follow"].iter().any(|k| w.eq_ignore_ascii_case(k)))
        .map(str::to_string).collect()
}

/// An NPC's behaviour in words, for the messages and the logs: "dummy", "fight" or "frozen", then
/// ", follow" when it's set to follow the controlled character, and for one that isn't his friend
/// (another team than `leader`'s) " (idle: only a friend follows)".
fn how_word(npc: &Npc, frozen: bool, team: u8, leader: u8) -> String {
    let base = if npc.fight { "fight" } else if frozen { "frozen" } else { "dummy" };
    match (npc.follow, team == leader) {
        (false, _) => base.to_string(),
        (true, true) => format!("{base}, follow"),
        (true, false) => format!("{base}, follow (idle: only a friend follows)"),
    }
}

/// The NPC menu's list, made once a map's data is in (`npc_list`): the NPC menu's and the squad
/// menu's (play_testsquad.rs, #302), whichever wants it first. BF_TOOLS_LOG prints its entries.
pub(super) fn fill_npc_list(npcs: &mut NpcList, game: &Game) {
    if !npcs.0.is_empty() {
        return;
    }
    npcs.0 = npc_list(game);
    if std::env::var("BF_TOOLS_LOG").is_ok() {
        println!("NPC menu: {} entries", npcs.0.len());
        for (label, k) in &npcs.0 {
            println!("  {label} (h_{k:08x})");
        }
    }
}

/// What the NPC menu's lists say of one of Reloaded's own types (#832, own_types.rs `own_type`)
/// beside a type of the data's name, place and HP (`npc_list`, `type_rows`).
struct OwnWords {
    /// its key's name ("mp_red_hand@red_hand:2"), to search by
    name: &'static str,
    /// a squad's member type's seat round the radar, its slot's place (own_types.rs `slot_word`:
    /// "right"); None for a deathmatch character's type
    seat: Option<String>,
    /// the guns it carries, as the squad spawns it (its type's weapons: a member type carries its
    /// seat's loadout), by the guns' names (play_gun_choice.rs `gun_label`)
    guns: Vec<String>,
}

impl OwnWords {
    /// The words of the type `k` if it is one of Reloaded's own, else None.
    fn of(game: &Game, k: u32) -> Option<OwnWords> {
        let own = bf_viewer::bf::own_types::own_type(k)?;
        let t = game.character_type(k).filter(|t| t.is_own())?;
        Some(OwnWords {
            name: own.name.as_str(),
            seat: own.squad().map(|_| bf_viewer::bf::own_types::slot_word(own.slot())),
            guns: t.weapons.iter().map(|&w| super::gun_choice::gun_label(&game.weapons, Some(w))).collect(),
        })
    }

    /// The seat after the place in the menu's label (", right"), "" for none.
    fn seat_words(&self) -> String {
        self.seat.as_ref().map_or_else(String::new, |s| format!(", {s}"))
    }

    /// The guns at the end of a label (" [MK-ASLT]", the squad menu's log's way), "" for none (the
    /// Hunter Lodge's hounds).
    fn gun_words(&self) -> String {
        if self.guns.is_empty() { String::new() } else { format!(" [{}]", self.guns.join(", ")) }
    }
}

/// The NPC menu's setting keys (open): J the team, ; dummy or fight and ' (`FOLLOW_KEY`) whether
/// it follows the controlled character, for the next NPC spawned.
fn menu_keys(keys: &ButtonInput<KeyCode>, tools: &mut Tools) {
    if keys.just_pressed(KeyCode::KeyJ) {
        tools.npc_team = if tools.npc_team == 0 { ENEMY_TEAM } else { 0 };
    }
    if keys.just_pressed(KeyCode::Semicolon) {
        tools.npc_fight = !tools.npc_fight;
    }
    if keys.just_pressed(FOLLOW_KEY) {
        tools.npc_follow = !tools.npc_follow;
    }
}

/// The NPC keys outside the menu: J switches the team, ; dummy and fight and ' (`FOLLOW_KEY`)
/// follow and stay of the NPC under the crosshair (the acts the hooks BF_TEST_NPC_TEAM, _FIGHT and
/// _FOLLOW with `aim` make).
fn npc_keys(keys: &ButtonInput<KeyCode>) -> Vec<Hook> {
    let mut acts = vec![];
    if keys.just_pressed(KeyCode::KeyJ) {
        acts.push(Hook::Team(Pick::Aim, None));
    }
    if keys.just_pressed(KeyCode::Semicolon) {
        acts.push(Hook::Fight(Pick::Aim));
    }
    if keys.just_pressed(FOLLOW_KEY) {
        acts.push(Hook::Follow(Pick::Aim, None));
    }
    acts
}

/// The NPC keys outside the menu as `npc_tool` acts on them: `npc_keys`, but J is left to the
/// object tool's fifth button while the object menu has an entry picked that has one (`Tools::j_pick`:
/// a turret's team, #538; an effect's Once / Stays, #691), so the same key doesn't also switch the team
/// of the NPC under the crosshair.
fn npc_keys_outside_menu(keys: &ButtonInput<KeyCode>, j_pick: bool) -> Vec<Hook> {
    let mut acts = npc_keys(keys);
    if j_pick {
        acts.retain(|a| !matches!(a, Hook::Team(..)));
    }
    acts
}

/// One NPC to spawn this frame (`npc_tool`): the menu's pick or a hook's.
struct Spawn {
    /// its character type
    kind: u32,
    /// a squad's member the NPC menu spawns with the squad (the map editor's squad rows): its
    /// place in the formation round the leader at the pointer (`place_in_formation`), None for
    /// the leader and a single NPC
    place: Option<usize>,
    team: u8,
    fight: bool,
    /// follows the controlled character (`Npc::follow`)
    follow: bool,
    frozen: bool,
    /// the hook's place: x, z, the height the ground is looked for under, the yaw it faces
    at: Option<(Vec2, Option<f32>, Option<f32>)>,
    /// the level placement it is spawned from (its weapons and personality)
    placed: Option<bf_viewer::bf::character_type::Placement>,
    /// made by the map editor's selection (#187, play_editor_select.rs) or by a map file's load (#188): the
    /// NPC number it keeps and its place in its listing (an undo or a redo makes it again as it was, a load
    /// as it was saved; None: a paste, a new one), and the number it's listed under in `Placements`
    again: Option<(Option<(u32, Vec3)>, u32)>,
    /// the gun it holds in place of its own (#629, play_gun_choice.rs: the NPC tool's, the hook's, or
    /// the one an NPC made again had); a `Game::weapons` key
    gun: Option<u32>,
    /// a predefined squad's loadout for the member spawned from its row (play_testsquad.rs
    /// `Preset::guns_in`): its guns in place of its type's own, in the inventory's order; None for
    /// its type's own
    loadout: Option<&'static [u32]>,
}

/// The NPC menu's list in the map editor: the predefined squads first (play_testsquad.rs #339: the
/// campaign squad, game-options' five squad deathmatch squads and Reloaded's thirteen, #795), under
/// "squads", as the squad menu lists them (its name, and to search by where its types are, its
/// library, its aliases and its members) with the NPCs a click spawns and the squad's picture
/// (`pictures`: play_testsquad.rs `SquadPictures`, the squad icon where the data has none); then the
/// types (`type_rows`).
pub(super) fn npc_rows(game: &Game, presets: &super::testsquad::Presets, pictures: &super::testsquad::SquadPictures,
                       types: &[(String, u32)]) -> Vec<super::editor_screen::ListRow> {
    let squads = presets.0.iter().map(|p| {
        let members: Vec<String> = p.slots.iter().flatten().map(|&k| super::testsquad::short_name(k, game)).collect();
        super::editor_screen::ListRow {
            label: p.name.clone(),
            category: "squads".into(),
            detail: format!("{} NPCs", members.len()),
            keys: format!("{} {} {} {} {}", p.place, p.library, p.aliases.join(" "), members.join(" "), super::testsquad::gun_words(p, &game.weapons)),
            thumb: pictures.thumb(p.picture),
        }
    });
    squads.chain(type_rows(game, types)).collect()
}

/// The NPC menu's list as the editor's screen's rows (play_editor_screen.rs `ListRow`): a squad type
/// by its name and with no category (first, under no heading), any other by its display name under
/// where it's defined (`CharacterType::place`), with its HP at the right and its key to search by;
/// two of a name in one place told apart by their keys, as the menu's labels are (`npc_list`); each
/// with its standing figure's thumbnail (play_thumbs.rs, #521). One of Reloaded's own types (#832)
/// has the guns it carries after its name and a member type its seat before its HP (`OwnWords`),
/// and its key's name to search by too ("ghents_crew:3"), so a squad's group ("reloaded/red_hand")
/// lists its members as the squad has them. The squad menu's types too (play_testsquad.rs).
pub(super) fn type_rows(game: &Game, types: &[(String, u32)]) -> Vec<super::editor_screen::ListRow> {
    types.iter().map(|(label, k)| {
        let key = format!("h_{k:08x}");
        let t = game.character_type(*k);
        let hp = t.map_or(String::new(), |t| format!("{} hp", t.hitpoints));
        let thumb = super::thumbs::Thumb::Character(*k);
        match (squad_of(*k), t) {
            (OTHER, Some(t)) => {
                let name = if label.ends_with(&key) { format!("{} {key}", game.type_label(*k)) } else { game.type_label(*k) };
                let (name, detail, keys) = match OwnWords::of(game, *k) {
                    Some(w) => (format!("{name}{}", w.gun_words()), w.seat.map_or(hp.clone(), |s| format!("{s}, {hp}")), format!("{key} {}", w.name)),
                    None => (name, hp, key),
                };
                super::editor_screen::ListRow { label: name, category: t.place(), detail, keys, thumb }
            }
            _ => super::editor_screen::ListRow { label: label.clone(), category: String::new(), detail: hp, keys: key, thumb },
        }
    }).collect()
}

/// The NPC menu's settings as the editor's screen's buttons (play_editor_screen.rs `ToolButton`),
/// each naming its key: the team (J), fight or dummy (;) and follow or stay ('); then the next NPC's
/// turn a wheel's notch either way (TURN_STEP, #521), as the object copy's turn buttons; then the
/// gun it holds (#629: `gun`, the label of the choice, `Guns::npc`; the button opens the gun list).
fn npc_buttons(tools: &Tools, gun: &str) -> Vec<super::editor_screen::ToolButton> {
    let button = |text: String, on: bool| super::editor_screen::ToolButton { text, on };
    let deg = TURN_STEP.to_degrees();
    vec![button(format!("Team: {} (J)", side(tools.npc_team)), false),
         button(if tools.npc_fight { "Fight (;)" } else { "Dummy (;)" }.into(), tools.npc_fight),
         button(if tools.npc_follow { "Follow (')" } else { "Stay (')" }.into(), tools.npc_follow),
         button(format!("Turn -{deg:.0} (wheel)"), false),
         button(format!("Turn +{deg:.0} (wheel)"), false),
         button(format!("Gun: {gun}"), gun != NPC_OWN_GUN)]
}

/// The NPC menu's gun button when no gun is chosen (`Guns::npc` None): its type's own.
const NPC_OWN_GUN: &str = "its own";

/// The NPC menu's lists: the character types (`NpcList`) and the predefined squads (`Presets`) the
/// map editor's list puts before them, with their pictures (`SquadPictures`, #795).
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct NpcMenu<'w> {
    npcs: ResMut<'w, NpcList>,
    presets: ResMut<'w, super::testsquad::Presets>,
    pictures: Res<'w, super::testsquad::SquadPictures>,
}

/// The NPC menu (N: its key is the tool registry's, `editor::open_tools`) and the NPC keys (J,
/// ; (B before: B is the Black button's Medkit shortcut everywhere now), ' (#364), Delete) and
/// hooks: spawn, switch team, behaviour or follow, remove. Each NPC spawned is listed in the
/// editor's `Placements` (its team, behaviour and follow kept up to date there), and one removed
/// is struck off. In edit mode its list, pick and settings are the editor's screen's too
/// (play_editor_screen.rs `ToolLists`): a row clicked there is the pick (a click in the world
/// spawns it), a button the setting's key; there the wheel over the world turns the next NPC
/// (`Tools::npc_turn`, as the object copy's wheel turns it, #521) where in play it moves the pick,
/// and its see-through copy shows where it will stand and which way it will face (play_npc_ghost.rs).
#[allow(clippy::too_many_arguments)]
pub(super) fn npc_tool(mut commands: Commands, keys: Res<ButtonInput<KeyCode>>,
            scroll: Res<AccumulatedMouseScroll>, mut tools: ResMut<Tools>, mut player: ResMut<Player>, mut squad: ResMut<Squad>,
            mut hits: ResMut<AiHits>, script: Res<Script>, mut status: ResMut<UsePanel>, game: Res<GameData>, mut menu: NpcMenu,
            mut placements: ResMut<super::editor::Placements>, mut nav: ResMut<super::nav::Nav>,
            mut seam: ResMut<super::editor_screen::ToolLists>, mut asks: ResMut<super::editor_select::Asks>, mut guns: ResMut<super::gun_choice::Guns>) {
    fill_npc_list(&mut menu.npcs, &game.0);
    super::testsquad::fill_presets(&mut menu.presets, &game.0);
    let types = &menu.npcs.0;
    let presets = &menu.presets;
    let open = tools.panel == Panel::Npcs;
    let mut spawns: Vec<Spawn> = vec![];
    let mut acts: Vec<Hook> = vec![];
    if script.now.iter().any(|h| matches!(h, Hook::NpcMenu)) {
        tools.panel = if open { Panel::None } else { Panel::Npcs };
    }
    // the editor's screen's requests: a row is the pick, a button its setting's key; with the gun list
    // open (#629) its rows and its Back are the requests, a row chosen the gun the next NPCs hold
    let gun_list = guns.open == Some(Panel::Npcs);
    let (want, press) = if gun_list {
        if let Some(g) = super::gun_choice::choose(&mut seam, Panel::Npcs, &mut guns, keys.just_pressed(KeyCode::Enter)) {
            guns.npc = g;
            status.message = Some((format!("The next NPCs hold {}", super::gun_choice::gun_label(&game.0.weapons, g)), MESSAGE_TIME));
        }
        (None, None)
    } else {
        seam.of(Panel::Npcs).take()
    };
    if let Some(i) = want.map(|a| a.row()) {
        if i < presets.0.len() + types.len() {
            tools.npc_pick = super::testsquad::row(i, presets.0.len());
        }
    }
    match press {
        Some(0) => tools.npc_team = if tools.npc_team == 0 { ENEMY_TEAM } else { 0 },
        Some(1) => tools.npc_fight = !tools.npc_fight,
        Some(2) => tools.npc_follow = !tools.npc_follow,
        Some(3) => tools.npc_turn = wrap_angle(tools.npc_turn - TURN_STEP),
        Some(4) => tools.npc_turn = wrap_angle(tools.npc_turn + TURN_STEP),
        Some(5) => {
            let now = guns.npc;
            guns.open(Panel::Npcs, now);
        }
        _ => {}
    }
    // what the menu's click or Enter spawns: the row its list picked (the predefined squads first:
    // a squad's members together, or one type's NPC), in play and in the map editor
    let pick = tools.npc_picked(presets.0.len(), types.len());
    // (the squad spawned this frame and how many of its members came, for its one message and log line)
    let mut squad_spawn: Option<String> = None;
    let mut squad_count = 0usize;
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    if open {
        // (with the gun list open Up, Down and Enter are the list's, not the NPC types' and the spawn's)
        let step = |k: KeyCode| (!gun_list && keys.just_pressed(k)) as i32;
        // (in edit mode the wheel turns the next NPC, as the object copy's; in play it picks)
        let wheel = if scroll.delta.y < 0.0 { 1 } else if scroll.delta.y > 0.0 { -1 } else { 0 };
        let wheel = if tools.edit {
            if wheel != 0 {
                tools.npc_turn = wrap_angle(tools.npc_turn - TURN_STEP * wheel as f32);
            }
            0
        } else {
            wheel
        };
        let d = step(KeyCode::ArrowDown) - step(KeyCode::ArrowUp) + wheel;
        // (in play the keys and the wheel move the pick through the list, the predefined squads
        // first; in the map editor the screen's list does, and the wheel turns the next NPC)
        if !tools.edit {
            tools.npc_pick = super::testsquad::step_row(tools.npc_pick, d, presets.0.len(), types.len());
        }
        menu_keys(&keys, &mut tools);
        if (keys.just_pressed(KeyCode::Enter) && !gun_list) || tools.click {
            let one = |kind: u32, place: Option<usize>, loadout: Option<&'static [u32]>| Spawn { kind, team: tools.npc_team, fight: tools.npc_fight,
                                                                                  follow: tools.npc_follow, frozen: false, at: None, placed: None,
                                                                                  again: None, gun: guns.npc, loadout, place };
            match pick {
                // (a squad's row: its leader at the pointer, the other members at their places in
                // formation round it, each a placed NPC of its own: `Preset::members`, and the guns
                // the squad gives its members: `Preset::guns_in`)
                Some(super::testsquad::Row::Squad(i)) => {
                    if let Some(p) = presets.0.get(i) {
                        for (kind, place) in p.members() {
                            spawns.push(one(kind, place, p.guns_in(place)));
                        }
                        squad_spawn = Some(p.name.clone());
                    }
                }
                Some(super::testsquad::Row::Type(t)) => {
                    if let Some(&(_, kind)) = types.get(t) {
                        spawns.push(one(kind, None, None));
                    }
                }
                None => {}
            }
        }
    } else {
        // (J is the next turret's team while the object menu has a turret picked, #538, and Once / Stays
        // with an effect picked, #691: not the NPC under the crosshair's then)
        acts.extend(npc_keys_outside_menu(&keys, tools.j_pick));
    }
    // (not with the gun list open: Delete there would take the NPC under the pointer off the map)
    if keys.just_pressed(KeyCode::Delete) && !gun_list && matches!(tools.panel, Panel::None | Panel::Npcs) {
        acts.push(Hook::Remove(if shift { Pick::All } else { Pick::Aim }));
    }
    for hook in &script.now {
        match hook {
            Hook::Npc { character, team, fight, frozen, follow, at, weapon } => {
                // (a gun the data lacks, with no clip (a grenade) or whose model doesn't load: the NPC is
                // spawned with its own, saying so)
                let gun = weapon.as_ref().and_then(|w| {
                    super::gun_choice::weapon_named(&game.0.weapons, w)
                        .and_then(|g| g.map_or(Ok(None), |k| super::gun_choice::gun_usable(&game.0, k).map(|()| Some(k))))
                        .unwrap_or_else(|why| {
                            println!("test tools: BF_TEST_NPC: {why}: spawned with its own");
                            None
                        })
                });
                let spawn = |kind: u32, placed: Option<bf_viewer::bf::character_type::Placement>| Spawn { kind, place: None, team: *team, fight: *fight, follow: *follow, frozen: *frozen,
                                                                                              at: *at, placed, again: None, gun, loadout: None };
                match (npc_kind(&game.0, character), npc_placement(&game.0, character)) {
                    (Some(kind), _) => spawns.push(spawn(kind, None)),
                    (None, Some(placed)) => spawns.push(spawn(placed.kind, Some(placed))),
                    (None, None) => {
                        println!("test tools: no character type {character} in the loaded data");
                        status.message = Some((format!("No character type {character}"), MESSAGE_TIME));
                    }
                }
            }
            Hook::Team(..) | Hook::Follow(..) | Hook::Radar(..) | Hook::Health(..) | Hook::Fight(_) | Hook::Remove(_) | Hook::Motion(..) | Hook::Gun(..) => acts.push(hook.clone()),
            _ => {}
        }
    }
    // the map editor's selection (#187, play_editor_select.rs): the NPCs it deleted, taken off as
    // BF_TEST_NPC_REMOVE takes one off, and the ones it makes again (an undo or a redo: its number
    // and listing as they were) or anew (a paste), each where its listing has it, facing its way
    // (the selection says what it did, "Deleted ... Ctrl+Z brings it back": its removals say nothing)
    let quiet_from = acts.len();
    acts.extend(asks.remove_npcs.drain(..).map(|n| Hook::Remove(Pick::Nth(n))));
    for r in asks.take(|t| matches!(t, super::editor::Thing::Npc { .. })) {
        let super::editor::Thing::Npc { id, kind, team, fight, follow, frozen, placement, weapon } = r.thing else { continue };
        let placed = placement.and_then(|p| game.0.placements.iter().find(|q| q.name == p).cloned());
        spawns.push(Spawn { kind, place: None, team, fight, follow, frozen, at: Some((r.at.xz(), Some(r.at.y + STEP_UP), Some(r.yaw))), placed,
                            again: Some((r.same.then_some((id, r.at)), r.id)), gun: weapon, loadout: None });
    }
    let log = std::env::var("BF_TOOLS_LOG").is_ok();
    let (origin, dir) = crosshair(&player, &tools);
    for Spawn { kind, place, team, fight, follow, frozen, at, placed, again, gun, loadout } in spawns {
        let ground = match at {
            // (#674) a place past the edge of a map that ends at its ground (an NPC put down before the ground was made
            // smaller, made again from its map file) on the ground inside it, not in the void (play_editor_edge.rs); one
            // on something that stands there, a rock or a platform, stays on it (#1022, #1045: any place out there was
            // brought onto the ground, however good its floor)
            Some((p, from, _)) => {
                let floor = floor_y(p.x, p.y, from.unwrap_or(player.position.y + GROUND + 50.0), world::Body::Character);
                // (its place's own height, a step under `from`, for one the selection makes again; the hook's height is only
                // where the floor is looked for from)
                let feet = from.filter(|_| again.is_some()).map_or(floor, |y| y - STEP_UP);
                Some(super::editor_edge::off_void(Vec3::new(p.x, feet, p.y), None, world::Body::Character).unwrap_or(Vec3::new(p.x, floor, p.y)))
            }
            None => ground_point(origin, dir),
        };
        let Some(ground) = ground else {
            status.message = Some(("Nothing under the crosshair".into(), MESSAGE_TIME));
            continue;
        };
        // (one the selection makes again keeps its number, #187; the next new one's comes after it: a
        // map file's NPCs are made again under their own numbers, #188. A new one takes the next thing
        // number too, where the selection's and a file's have theirs. With no number left, MAX_ID given,
        // it isn't spawned, saying so; one the selection asked for is told back, `Asks::unmade`: #188's
        // review)
        let id = match again.and_then(|a| a.0) {
            Some((n, _)) => {
                tools.reserve_npcs_up_to(n);
                Some(n)
            }
            None => tools.reserve_npc(),
        };
        let number = match again {
            Some(a) => Some(a.1),
            None => id.and_then(|_| placements.reserve()),
        };
        let (Some(id), Some(number)) = (id, number) else {
            let why = no_number("spawn", &game.0.type_label(kind));
            println!("test tools: {why}");
            if let Some(a) = again {
                asks.unmade.push((a.1, why.clone()));
            }
            status.message = Some((why, MESSAGE_TIME));
            continue;
        };
        // a squad type is its slot's character; any other is OTHER with its own type
        let mut m = Player::new(squad_of(kind));
        m.kind = kind;
        m.position = Vec3::new(ground.x, ground.y - GROUND, ground.z);
        m.prev_xz = Vec2::new(ground.x, ground.z);
        m.fall_from = ground.y;
        // facing the hook's bearing, else the controlled character turned as the tool's turn says (its
        // see-through copy's way: play_npc_ghost.rs)
        // (the turn is edit mode's, where the copy shows it; in play an NPC faces the controlled
        // character as it always has)
        let turn = if tools.edit { tools.npc_turn } else { 0.0 };
        m.yaw = at.and_then(|a| a.2).unwrap_or_else(|| npc_facing(&player, ground, turn));
        m.cam_yaw = m.yaw;
        m.face_yaw = Some(m.yaw);
        // (a squad's other members: their places in formation round the leader at the clicked point)
        let mut feet = ground;
        if let Some(place) = place {
            let yaw = m.yaw;
            super::place_in_formation(&mut m, Some((ground, yaw)), place);
            feet = Vec3::new(m.position.x, m.position.y + GROUND, m.position.z);
            m.fall_from = feet.y;
        }
        m.team = team;
        let npc = Npc { id, fight, face: m.yaw, follow };
        m.npc = Some(npc);
        // (its own random stream: hit reactions, bursts)
        m.rng ^= id.wrapping_mul(0x9E37_79B9) | 1;
        // its brain off (no hit reactions: play_enemies.rs)
        m.enemy.frozen = frozen;
        // a placement's: its weapons and personality (play_enemies.rs; its type's otherwise), and
        // its sight (its `<ai>`'s vision and field-of-view, play_brain.rs `Sensor`)
        if let Some(pl) = &placed {
            m.enemy.weapons = Some(pl.weapons.iter().map(|w| w.0).collect());
            m.enemy.personality = pl.ai.personalities[0];
            m.enemy.ai = Some(pl.ai.clone());
        }
        // (a predefined squad's member: the guns the squad gives it, in place of its type's own)
        if let Some(guns) = loadout {
            m.enemy.weapons = Some(guns.to_vec());
        }
        // (its sensor from the spawn on: the model's load sets it again, play.rs `spawn_unit`)
        m.sensor.set(game.0.character_type(kind), m.enemy.ai.as_ref());
        // the gun chosen for it (#629): the first slot's, which `spawn_unit` puts in its inventory
        m.enemy.gun = gun.map(|g| (0, g));
        let label = format!("{} {} ({})", side(team), npc_name(&game.0, &m), how_word(&npc, frozen, team, player.team));
        if log {
            let from = placed.as_ref().map_or(String::new(), |pl| format!(", placement h_{:08x} [{}] weapons {:?} personality h_{:08x}", pl.name, pl.archive,
                pl.weapons.iter().map(|(w, _)| game.0.weapons.get(w).map_or(format!("h_{w:08x}"), |d| d.label.clone())).collect::<Vec<_>>(), pl.ai.personalities[0]));
            let gun = gun.map_or(String::new(), |g| format!(", gun {}", super::gun_choice::gun_label(&game.0.weapons, Some(g))));
            let words = loadout.map_or(String::new(), |g| format!(", guns [{}]", g.iter().map(|&w| super::gun_choice::gun_label(&game.0.weapons, Some(w))).collect::<Vec<_>>().join(", ")));
            println!("t {:.2}: NPC {id}: {label} at {feet:.2} facing {:.0} deg, type h_{kind:08x}{from}{words}{gun}", player.sim_time, m.yaw.to_degrees());
        }
        // (the selection says what its undo or paste did: play_editor_select.rs)
        if again.is_none() {
            status.message = Some((format!("Spawned {label}"), MESSAGE_TIME));
        }
        let thing = super::editor::Thing::Npc { id, kind, team, fight, follow, frozen, placement: placed.as_ref().map(|pl| pl.name), weapon: gun };
        // (one made again keeps its place in its listing, as an object made again does (`place`), wherever it stands for
        // now: with the piece under it left out of this map, a save still has it where it was, #1045)
        let listed = again.and_then(|a| a.0).map_or(feet, |(_, at)| at);
        placements.add_as(number, thing, listed, m.yaw, false, None);
        if squad_spawn.is_some() {
            squad_count += 1;
        }
        squad.0.push(m);
    }
    // (a squad's: one message and one log line after its members')
    if let (Some(name), true) = (squad_spawn, squad_count > 0) {
        let words = format!("Spawned {name} ({squad_count} NPCs)");
        status.message = Some((words.clone(), MESSAGE_TIME));
        if log {
            println!("t {:.2}: {words}", player.sim_time);
        }
    }
    let aimed = npc_at(&squad, origin, dir);
    for (nth, act) in acts.into_iter().enumerate() {
        match act {
            Hook::Motion(p, mt, goal, ready) => {
                for i in picked(&squad, p, aimed) {
                    let m = &mut squad.0[i];
                    super::enemies::drive(m, mt, goal, ready);
                    if log {
                        println!("t {:.2}: NPC {}: motion {mt} to {goal:?}{}", player.sim_time, m.npc.map_or(0, |n| n.id), if ready { "" } else { " (relaxed)" });
                    }
                }
            }
            Hook::Team(p, _) | Hook::Follow(p, _) | Hook::Radar(p, _) | Hook::Health(p, ..) | Hook::Fight(p) => {
                let list = picked(&squad, p, aimed);
                if list.is_empty() {
                    status.message = Some(("No NPC under the crosshair".into(), MESSAGE_TIME));
                }
                for i in list {
                    let m = &mut squad.0[i];
                    let Some(mut npc) = m.npc else { continue };
                    // (a level character's brain follows by its own rule: the follow setting is the tool's NPCs')
                    if matches!(act, Hook::Follow(..)) && m.brain.is_some() {
                        continue;
                    }
                    match act {
                        Hook::Team(_, Some(team)) => m.team = team,
                        Hook::Team(_, None) => m.team = if m.team == 0 { ENEMY_TEAM } else { 0 },
                        Hook::Follow(_, to) => npc.follow = to.unwrap_or(!npc.follow),
                        Hook::Radar(_, value) => m.radar_contact = value,
                        Hook::Health(_, hp, None) => (m.health, m.max_health) = (hp, hp),
                        Hook::Health(_, hp, Some(max)) => (m.health, m.max_health) = (hp.clamp(0.0, max), max),
                        _ => npc.fight = !npc.fight,
                    }
                    m.npc = Some(npc);
                    // (its listing keeps what it's set to: the edited map's)
                    placements.set_npc(npc.id, m.team, npc.fight, npc.follow);
                    // (its radar-contact when a hook has changed it from every character's 1)
                    let radar = if m.radar_contact != 1 { format!(", radar-contact {}", m.radar_contact) } else { String::new() };
                    let hp = match act {
                        Hook::Health(_, _, None) => format!(", {:.0} HP", m.health),
                        Hook::Health(_, _, Some(_)) => format!(", {:.0}/{:.0} HP", m.health, m.max_health),
                        _ => String::new(),
                    };
                    let label = format!("NPC {} ({}): {} {}{radar}{hp}", npc.id, npc_name(&game.0, m), side(m.team), how_word(&npc, false, m.team, player.team));
                    if log {
                        println!("t {:.2}: {label}", player.sim_time);
                    }
                    status.message = Some((label, MESSAGE_TIME));
                }
            }
            // BF_TEST_NPC_WEAPON (#629): the gun to each NPC picked, given in play_gun_choice.rs `give_guns`
            Hook::Gun(p, name) => {
                let list = picked(&squad, p, aimed);
                if list.is_empty() {
                    // (the console says so too, as the hook's docs promise: a `who` nobody answers to)
                    let nobody = match p {
                        Pick::Nth(n) => format!("No NPC {n} on the map"),
                        Pick::Aim => "No NPC under the crosshair".to_string(),
                        Pick::All => "No NPC on the map".to_string(),
                    };
                    println!("test tools: BF_TEST_NPC_WEAPON: {nobody}: {name} not given");
                    status.message = Some((nobody, MESSAGE_TIME));
                }
                match super::gun_choice::weapon_named(&game.0.weapons, &name) {
                    Ok(gun) => {
                        for n in list.into_iter().filter_map(|i| squad.0[i].npc.map(|n| n.id)) {
                            guns.give(super::gun_choice::Holder::Npc(n), gun);
                        }
                    }
                    Err(why) => {
                        println!("test tools: BF_TEST_NPC_WEAPON: {why}");
                        status.message = Some((why, MESSAGE_TIME));
                    }
                }
            }
            Hook::Remove(p) => {
                let list = picked(&squad, p, aimed);
                if list.is_empty() {
                    status.message = Some(("No NPC under the crosshair".into(), MESSAGE_TIME));
                    continue;
                }
                let mut k = 0;
                squad.0.retain_mut(|m| {
                    let gone = list.contains(&k);
                    k += 1;
                    if gone {
                        if let Some(l) = m.loaded.take() {
                            commands.entity(l.root).despawn();
                        }
                        if let Some(e) = m.slide_fx.take() {
                            commands.entity(e).despawn();
                        }
                        // (a follower's cover point and route let go of: no `sync` after it)
                        super::follow::taken_off(m, nav.graph.as_mut());
                        // (taken off the map, not lost in play: struck off its listing)
                        if let Some(n) = m.npc {
                            placements.remove_npc(n.id);
                        }
                    }
                    !gone
                });
                // (the shots on their way are counted by place in the squad)
                hits.0.clear();
                player.pending_hits.clear();
                if log {
                    println!("t {:.2}: removed {} NPCs, {} left", player.sim_time, list.len(), squad.0.iter().filter(|m| m.npc.is_some()).count());
                }
                if nth < quiet_from {
                    status.message = Some((format!("Removed {} NPC{}", list.len(), if list.len() == 1 { "" } else { "s" }), MESSAGE_TIME));
                }
            }
            _ => {}
        }
    }
    // the editor's screen: the list, the pick, the settings and how many are out; with the gun list
    // open (#629) the guns instead
    if tools.edit && tools.panel == Panel::Npcs {
        let out = squad.0.iter().filter(|m| m.npc.is_some()).count();
        if guns.open == Some(Panel::Npcs) {
            let now = super::gun_choice::gun_label(&game.0.weapons, guns.npc);
            let what = if matches!(pick, Some(super::testsquad::Row::Squad(_))) { "the squad" } else { "one" };
            super::gun_choice::show(&mut seam, Panel::Npcs, &guns, format!("the next NPCs hold: {now}\n{out} spawned: a row picks their gun\na click in the world spawns {what}"));
            return;
        }
        let tool = seam.of(Panel::Npcs);
        let squads = presets.0.len();
        tool.rows_of("npcs", squads + types.len(), || npc_rows(&game.0, presets, &menu.pictures, types));
        tool.pick = tools.npc_row(squads, types.len());
        let at = aim_word(&tools);
        let gun = guns.npc.map_or(NPC_OWN_GUN.to_string(), |g| super::gun_choice::gun_label(&game.0.weapons, Some(g)));
        // (the turn on a line of its own, as the object copy's note has it)
        let click = match pick {
            Some(super::testsquad::Row::Squad(_)) => "a click in the world spawns the squad",
            _ => "a click in the world spawns one",
        };
        tool.show(npc_buttons(&tools, &gun), format!("turned {:.0} deg\n{out} spawned: {click}\nJ ; ' Delete: the NPC under {at}", tools.npc_turn.to_degrees()));
    }
}

/// The test map's NPC "AI" (see the module's notes), in place of the squad AI: it stands where
/// it was put; a dummy faces the way it was put and holds fire; one set to fight aims and fires
/// at `target` (a hostile in sight, from play_brain.rs `glance`: its type's sight distance and
/// field of view, or its placement's) with the squad AI's `ai_fire`; with nothing to fire at,
/// one set to fight turns to `toward` (a known enemy's last place: one that shot it from behind).
pub(super) fn npc_ai(m: &mut Player, target: Option<Vec3>, toward: Option<Vec3>) {
    let Some(npc) = m.npc else { return };
    m.move_input = Vec2::ZERO;
    m.sprint = false;
    m.walk = false;
    m.jump_pressed = false;
    m.dodge_pressed = false;
    m.dodge_request = None;
    m.switch_pressed = false;
    m.reload_pressed = false;
    m.throw_held = false;
    m.item_use = false;
    m.use_held = false;
    m.next_surface = false;
    m.crouch_wanted = false;
    m.cam_yaw = npc.face;
    m.face_yaw = Some(npc.face);
    let target = target.filter(|_| npc.fight);
    // (one set to fight, with nothing to fire at, turns to a known enemy's last place, gun up:
    // `toward`, play_brain.rs `glance`)
    let turned = npc.fight && target.is_none() && toward.is_some_and(|p| super::face_toward(m, p));
    m.aim = target.is_some() || turned;
    ai_fire(m, target);
}

/// The object menu's entries (see `Catalogue`).
fn catalogue(game: &Game, kits: &grenade::GrenadeKits) -> Vec<Entry> {
    // how far below its origin a model reaches, turned `rest`
    let lift = |model: &WeaponModel, rest: Quat| -model.parts.iter()
        .flat_map(|p| p.geosets.iter().flat_map(move |g| g.positions.iter().map(move |v| (rest * (p.offset + p.rotation * Vec3::from(*v))).y)))
        .fold(f32::MAX, f32::min).min(1e3);
    let mut out = vec![];
    for (kind, label, model) in super::testmap::pickup_types(game) {
        out.push(Entry { label, group: "pickups", kind: Kind::Pickup(kind), lift: lift(&model, Quat::IDENTITY), rest: Quat::IDENTITY, model });
    }
    // a weapon lies on its side (the demo's choice: modelled as held, upright, it would stand
    // on its grip)
    let side = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    for (key, def, model) in super::testmap::hand_weapons(game, false) {
        out.push(Entry { label: def.label, group: "weapons", kind: Kind::Weapon(key), lift: lift(&model, side), rest: side, model });
    }
    for (i, k) in kits.0.iter().enumerate() {
        let Ok(model) = WeaponModel::load(game, k.def.archetype) else { continue };
        out.push(Entry { label: k.def.label.clone(), group: "grenades", kind: Kind::Grenade(i), lift: lift(&model, Quat::IDENTITY), rest: Quat::IDENTITY, model });
    }
    for (label, kind) in BREAKABLES {
        let model = game.breakable(kind).and(game.object_meshes.get(&kind)).and_then(|&a| WeaponModel::load(game, a).ok());
        match model {
            Some(model) => out.push(Entry { label: label.into(), group: "scenery", kind: Kind::Breakable(kind), lift: lift(&model, Quat::IDENTITY),
                                            rest: Quat::IDENTITY, model }),
            None => println!("test tools: no {label} (h_{kind:08x}) in the loaded data"),
        }
    }
    // the turret types (#538): the model as a level's turret-object has it, the hinges at rest; its
    // origin goes on the ground as a level's does (the base stands on it), not its lowest vertex
    for (label, kind) in TURRETS {
        let model = game.turret_types.get(&kind).and(game.object_meshes.get(&kind)).and_then(|&a| WeaponModel::load(game, a).ok());
        match model {
            Some(model) => out.push(Entry { label: label.into(), group: TURRETS_GROUP, kind: Kind::Turret(kind), lift: 0.0, rest: Quat::IDENTITY, model }),
            None => println!("test tools: no {label} (h_{kind:08x}) in the loaded data"),
        }
    }
    // the human turret's base (#614), in the scenery group: the model hangs below its origin (e05's tower
    // stands under the turret's transform, its foot 3 m under it), so its lowest vertex goes on the
    // ground as any scenery's does; a type with hit points (`shootable`)
    let stand = |kind: u32| game.shootable(kind).and(game.object_meshes.get(&kind)).and_then(|&a| WeaponModel::load(game, a).ok());
    if let Some(model) = stand(STAND.1) {
        let at = out.iter().position(|e| e.group == TURRETS_GROUP).unwrap_or(out.len());
        out.insert(at, Entry { label: STAND.0.into(), group: "scenery", kind: Kind::Stand(STAND.1), lift: lift(&model, Quat::IDENTITY), rest: Quat::IDENTITY, model });
    } else {
        println!("test tools: no {} (h_{:08x}) in the loaded data", STAND.0, STAND.1);
    }
    // the pair (#614): the base's parts then e05's turret's, one model for the copy and the thumbnail
    // (`place` makes the two objects from the stand's and the turret's own entries). Both go at the one
    // transform, as the level places them (the offset between them is zero: the turret's origin is the
    // top of the tower), the pair's foot on the ground, which is the base's: the turret stands higher
    let (turret, base) = (TURRETS[0].1, STAND.1);
    let both = game.turret_types.get(&turret).and(game.object_meshes.get(&turret)).and_then(|&a| WeaponModel::load(game, a).ok())
        .zip(stand(base)).map(|(t, b)| WeaponModel { parts: b.parts.into_iter().chain(t.parts).collect(), hardpoints: t.hardpoints });
    match both {
        Some(model) => out.push(Entry { label: ON_STAND.into(), group: TURRETS_GROUP, kind: Kind::OnStand(turret), lift: lift(&model, Quat::IDENTITY),
                                        rest: Quat::IDENTITY, model }),
        None => println!("test tools: no {ON_STAND} (h_{turret:08x} on h_{base:08x}) in the loaded data"),
    }
    // the effect types made for a body (#397): no model, so the see-through copy is empty
    for (label, kind) in EFFECTS {
        if game.effect_type_defs.contains_key(&kind) {
            out.push(Entry { label: label.into(), group: EFFECTS_GROUP, kind: Kind::Body(kind), lift: 0.0, rest: Quat::IDENTITY,
                             model: WeaponModel { parts: vec![], hardpoints: Default::default() } });
        } else {
            println!("test tools: no {label} (h_{kind:08x}) in the loaded data");
        }
    }
    // the effect types with damage areas (#691): every one of the loaded data, by label then type (the
    // map's order of them is another in every process)
    let mut hurting: Vec<(String, u32)> = game.effect_type_defs.iter().filter(|(_, d)| !d.damage.is_empty())
        .map(|(&kind, d)| (damage_label(game, kind, d), kind)).collect();
    hurting.sort();
    println!("test tools: {} effect types with damage areas", hurting.len());
    for (label, kind) in hurting {
        out.push(Entry { label, group: DAMAGE_GROUP, kind: Kind::Effect(kind), lift: 0.0, rest: Quat::IDENTITY,
                         model: WeaponModel { parts: vec![], hardpoints: Default::default() } });
    }
    // the ALE effects nothing starts (play_testfx.rs): the ones the effect library of the loaded
    // data has, each under its own name (no model either)
    for (name, hash) in super::testfx::UNUSED_ALE {
        if game.effects.effects.contains_key(&hash) {
            out.push(Entry { label: name.into(), group: ALE_GROUP, kind: Kind::Ale(hash), lift: 0.0, rest: Quat::IDENTITY,
                             model: WeaponModel { parts: vec![], hardpoints: Default::default() } });
        }
    }
    // the vehicles (#662): the hummer, a type with hit points and its model as a level's placement draws it, its lowest vertex (its
    // tyres') on the ground, as a level's stands on its wheels. Last, so every entry before keeps its place in the list
    for (label, kind) in VEHICLES {
        let model = game.shootable(kind).and(game.object_meshes.get(&kind)).and_then(|&a| WeaponModel::load(game, a).ok());
        match model {
            Some(model) => out.push(Entry { label: label.into(), group: VEHICLES_GROUP, kind: Kind::Vehicle(kind), lift: lift(&model, Quat::IDENTITY),
                                            rest: Quat::IDENTITY, model }),
            None => println!("test tools: no {label} (h_{kind:08x}) in the loaded data"),
        }
    }
    // the ships with rooms (#1016): made of other levels' archives, which are read when one is picked or placed, and
    // drawn at the pointer by play_placed_ships.rs, so there's no model here
    out.extend(super::ship_kit::Model::ALL.map(|m| Entry { label: m.title().into(), group: VEHICLES_GROUP, kind: Kind::Ship(m), lift: 0.0,
                                                           rest: Quat::IDENTITY, model: WeaponModel { parts: vec![], hardpoints: Default::default() } }));
    // (two of a name - the placed and the carried Medkit, two Bio Ammo - by their hash too)
    let labels: Vec<String> = out.iter().map(|e| e.label.clone()).collect();
    for e in out.iter_mut() {
        if labels.iter().filter(|l| **l == e.label).count() > 1 {
            e.label = format!("{} h_{:08x}", e.label, kind_key(e.kind));
        }
        if !e.lift.is_finite() || e.lift.abs() > 5.0 {
            e.lift = 0.0;
        }
    }
    out
}

/// An entry by name: its label in any case, else the first whose label contains it.
fn find_entry(list: &[Entry], name: &str) -> Option<usize> {
    let n = name.to_ascii_lowercase();
    list.iter().position(|e| e.label.to_ascii_lowercase() == n)
        .or_else(|| list.iter().position(|e| e.label.to_ascii_lowercase().contains(&n)))
}

/// The model an object entry draws and the pose it's put in (`Entry::model`, `Entry::rest`): the
/// entry of group `group` whose key (`kind_key`) is `key`. The object tool's thumbnails are made
/// from it (play_thumbs.rs, #521).
pub(super) fn object_model<'a>(list: &'a Catalogue, group: &str, key: u32) -> Option<(&'a WeaponModel, Quat)> {
    list.0.iter().find(|e| e.group == group && kind_key(e.kind) == key).map(|e| (&e.model, e.rest))
}

/// The picture an object entry's row shows in the editor's browser (play_thumbs.rs, #521): its model's
/// thumbnail, or an icon for an effect (a body's, an ALE effect's, one with damage areas, #691: they have
/// no model).
fn object_thumb(e: &Entry) -> super::thumbs::Thumb {
    use super::thumbs::{Icon, Thumb};
    match e.kind {
        Kind::Body(_) => Thumb::Icon(Icon::Aura),
        Kind::Ale(_) | Kind::Effect(_) => Thumb::Icon(Icon::Effect),
        k => Thumb::Object { group: e.group, key: kind_key(k) },
    }
}

/// The picture of a row of the map editor's selection (#187, play_editor_select.rs) for an object
/// placed as `kind` (or a level's of that type): the object tool's entry's (`object_thumb`), none if no
/// entry places it.
pub(super) fn placed_object_thumb(list: &Catalogue, kind: Kind) -> super::thumbs::Thumb {
    list.0.iter().find(|e| e.kind == kind).map_or_else(Default::default, object_thumb)
}

/// The label of the object tool's entry that places `kind`, if one does: the map editor's selection
/// copies a level's pickup, gun or breakable as that entry (#187, play_editor_select.rs).
pub(super) fn object_label(list: &Catalogue, kind: Kind) -> Option<String> {
    list.0.iter().find(|e| e.kind == kind).map(|e| e.label.clone())
}

/// The object tool's guns (its "weapons" group: every definition with a clip whose model loads, one a
/// model, `testmap::hand_weapons`): each one's key, label and row picture, in the tool's order. The
/// map editor's gun list (#629, play_gun_choice.rs) is made of them.
pub(super) fn weapon_entries(list: &Catalogue) -> Vec<(u32, String, super::thumbs::Thumb)> {
    list.0.iter().filter_map(|e| match e.kind {
        Kind::Weapon(k) => Some((k, e.label.trim().to_string(), object_thumb(e))),
        _ => None,
    }).collect()
}

/// Spawns a model's `parts` under `root` (as modelled); `ghost`: in see-through copies of its
/// materials (`ghost_material`), casting no shadow. A turret's parts (#538: `pose_parts`) are marked
/// `ModelPart`, as a level's are (level_scene.rs `spawn_level`), so play_turrets.rs `pose_turrets`
/// finds them and poses them as the turret's hinges say.
fn spawn_parts(commands: &mut Commands, game: &mut Game, assets: &mut ModelAssets, parts: &[bf_viewer::bf::weapon::WeaponPart], pose_parts: bool, root: Entity, ghost: bool) {
    for part in parts {
        let pe = commands.spawn((Transform::from_translation(part.offset).with_rotation(part.rotation), Visibility::Inherited, ChildOf(root))).id();
        if !ghost {
            if pose_parts {
                commands.entity(pe).insert(ModelPart(part.name));
            }
            spawn_static(commands, game, &part.geosets, assets, pe, true);
            continue;
        }
        for (mesh, mat) in bf_viewer::scene::static_meshes(game, &part.geosets, assets, true) {
            let see_through = ghost_material(assets, mat);
            commands.spawn((Mesh3d(mesh), MeshMaterial3d(see_through), Transform::default(), NotShadowCaster, ChildOf(pe)));
        }
    }
}

/// Where entry `e` stands put on the ground at `at` turned `yaw`.
fn placed_at(e: &Entry, at: Vec3, yaw: f32) -> Transform {
    Transform::from_translation(at + Vec3::Y * e.lift).with_rotation(Quat::from_rotation_y(yaw) * e.rest)
}

/// Where an object goes: on the ground at a point, or (the free camera) in the air with its
/// lowest point at `at`, the ground under it at `below`.
#[derive(Clone, Copy, Debug)]
pub(super) enum Spot {
    Ground(Vec3),
    Air { at: Vec3, below: Vec3 },
}

impl Spot {
    /// Where the object's lowest point goes.
    pub(super) fn at(self) -> Vec3 {
        match self {
            Spot::Ground(p) | Spot::Air { at: p, .. } => p,
        }
    }
}

/// Whether entry kind `k` drops when put in the air (the loose ones: pickups, weapons and
/// grenades fall under play_pickups.rs's loose-body physics); breakable scenery hangs where it's
/// put, as a level's scenery never moves (the ticket's choice, #116); an effect for a body goes
/// on the character, and an ALE effect plays where it's put (#397), as an effect with damage areas does,
/// and with Stays each hangs where it's put (#691); a turret hangs too (#538: a level's
/// turret is fixed where it was placed, one hangs from a doorway's head on m14_a), and so does its stand (#614).
/// A hummer drops (#662, the PO's choice: it falls to the ground under play_driving.rs's car physics, as a
/// driven one does off a ledge). A ship (#1016) is never in the air.
fn drops(k: Kind) -> bool {
    // (#824: a hummer put in the air falls; a chopper hangs there, as it flies where it is put)
    if let Kind::Vehicle(kind) = k {
        return !super::placed_vehicles::is_chopper(kind) && !super::placed_vehicles::is_shrike(kind);
    }
    !matches!(k, Kind::Breakable(_) | Kind::Body(_) | Kind::Ale(_) | Kind::Effect(_) | Kind::Turret(_) | Kind::Stand(_) | Kind::OnStand(_) | Kind::Ship(_))
}

/// Where the crosshair puts an object. Following the character: on the ground under it. In the
/// free camera: in the air, `air` m along its ray (short of what the ray meets first, by
/// AIR_CLEAR), unless that's on (or under) the ground there.
pub(super) fn spot_at(origin: Vec3, dir: Vec3, freecam: bool, air: f32) -> Option<Spot> {
    if !freecam {
        return ground_point(origin, dir).map(Spot::Ground);
    }
    let wall = ray_hit(origin, dir, PICK_RANGE).unwrap_or(PICK_RANGE);
    let t = air.min(wall - AIR_CLEAR).max(0.0);
    let at = origin + dir * t;
    let below = Vec3::new(at.x, floor_y(at.x, at.z, at.y + AIR_MIN_HEIGHT, world::Body::Character), at.z);
    Some(if at.y - below.y < AIR_MIN_HEIGHT { Spot::Ground(below) } else { Spot::Air { at, below } })
}

/// Puts entry `i` at `spot` turned `yaw` (see the module's notes for each kind), and lists it in
/// the editor's `Placements` (its root marked with its number). In the air, a loose one drops
/// from there (`DropIn`, or `Thrown` from rest: play_pickups.rs's physics) and scenery hangs. A
/// pickup is also put on the `shelf`, so Home can put it back where it was if it's taken. A turret
/// (#538) takes the team `turret_team` (`Tools::turret_team`) and is made one by play_placed_turrets.rs
/// in the same frame (`LateTurret`; the first one on the flat floor a frame later); the listing keeps
/// its team. A hummer (#662) is drawn and made drivable by play_placed_vehicles.rs (`LateVehicle`), as a
/// level's is. `id`: the number it's listed under (a new one's from `Placements::reserve`; #187: one the
/// selection makes again keeps its own, play_editor_select.rs; #188: a map file's its own).
#[allow(clippy::too_many_arguments)]
fn place(commands: &mut Commands, game: &mut Game, assets: &mut ModelAssets, placements: &mut super::editor::Placements,
         shelf: &mut super::testpickups::Shelf, list: &[Entry], i: usize, spot: Spot, yaw: f32, turret_team: u8, id: u32) {
    let e = &list[i];
    let (pose, name) = (placed_at(e, spot.at(), yaw), format!("placed {}", e.label));
    let root = commands.spawn((pose, Visibility::default(), Name::new(name.clone()))).id();
    let team = e.kind.is_turret().then_some(turret_team);
    placements.add_as(id, super::editor::Thing::Object { label: e.label.clone(), kind: e.kind, team, light: super::editor_indoor::LightUse::Level }, spot.at(),
                      yaw, matches!(spot, Spot::Air { .. }), Some(root));
    commands.entity(root).insert(super::editor::PlacedId(id));
    let air = matches!(spot, Spot::Air { .. });
    let fall = || super::pickups::Thrown { velocity: Vec3::ZERO, spin: Vec3::ZERO };
    match e.kind {
        Kind::Pickup(kind) => {
            commands.entity(root).insert((Placed { tag: h("inventory-object"), kind, name: 0 }, super::pickups::LatePickup));
            if air {
                commands.entity(root).insert(super::pickups::DropIn);
            }
            shelf.put(kind, pose, air, &name, root, Some(id));
        }
        Kind::Weapon(key) => {
            // (a lying gun with a full clip, #17's: the prompt offers it, X swaps it in)
            let clip = game.weapons.get(&key).map_or(0, |d| d.ammo);
            commands.entity(root).insert(super::weapon_pickups::LyingGun { kind: key, clip, name: 0 });
            if air {
                commands.entity(root).insert(fall());
            }
        }
        Kind::Grenade(k) => {
            commands.entity(root).insert(GroundGrenade(k));
            if air {
                commands.entity(root).insert(fall());
            }
        }
        Kind::Breakable(kind) => {
            commands.entity(root).insert(super::scenery::LateBreakable(kind));
        }
        Kind::Turret(kind) => {
            commands.entity(root).insert(super::placed_turrets::LateTurret { kind, team: turret_team as i64, stand_drop: 0.0 });
        }
        Kind::Stand(kind) => {
            commands.entity(root).insert(super::placed_turrets::LateStand { kind });
        }
        // (the pair, #614: this root is the turret, which has the placement's id; the stand is a root of
        // its own at the same pose, made a stand, and `StandUnder` names the turret it stands under)
        Kind::OnStand(kind) => {
            commands.entity(root).insert(super::placed_turrets::LateTurret { kind, team: turret_team as i64, stand_drop: e.lift });
            let stand = list.iter().find(|s| matches!(s.kind, Kind::Stand(_)));
            let turret = list.iter().find(|t| matches!(t.kind, Kind::Turret(k) if k == kind));
            if let (Some(stand), Some(turret)) = (stand, turret) {
                let Kind::Stand(base) = stand.kind else { unreachable!() };
                let under = commands.spawn((pose, Visibility::default(), Name::new(format!("placed {} (stand)", e.label)),
                                            super::placed_turrets::LateStand { kind: base }, super::placed_turrets::StandUnder(root))).id();
                spawn_parts(commands, game, assets, &stand.model.parts, false, under, false);
                spawn_parts(commands, game, assets, &turret.model.parts, true, root, false);
            }
            return;
        }
        // (#662: play_placed_vehicles.rs draws it as a level draws its hummer, lit by the level, and makes
        // it drivable; in the air it falls under the car physics)
        Kind::Vehicle(kind) => {
            commands.entity(root).insert(super::placed_vehicles::LateVehicle { kind, air });
            return;
        }
        // (an effect isn't put as an object: `object_tool` asks play_effects.rs for it, or with Stays
        // play_editor_effects.rs, #691; nor is a ship: play_placed_ships.rs makes it, #1016)
        Kind::Body(_) | Kind::Ale(_) | Kind::Effect(_) | Kind::Ship(_) => {}
    }
    spawn_parts(commands, game, assets, &e.model.parts, matches!(e.kind, Kind::Turret(_)), root, false);
}

/// An object entry's key: its type's, weapon's, effect's, ALE effect's, turret's or vehicle's hash, a ship's name's
/// (`Model::key`), or a grenade's place in `GrenadeKits`.
fn kind_key(k: Kind) -> u32 {
    match k {
        Kind::Pickup(k) | Kind::Weapon(k) | Kind::Breakable(k) | Kind::Body(k) | Kind::Ale(k) | Kind::Effect(k) | Kind::Turret(k)
        | Kind::Stand(k) | Kind::Vehicle(k) => k,
        // (the pair's key is its base's, which no other entry of the turrets group has)
        Kind::OnStand(_) => STAND.1,
        Kind::Grenade(k) => k as u32,
        Kind::Ship(m) => m.key(),
    }
}

/// The copy's options as the editor's screen's buttons (play_editor_screen.rs `ToolButton`): its
/// turn a wheel's notch either way (TURN_STEP) and its distance along the pointer a Shift + wheel's
/// notch nearer or further (AIR_STEP). The scenery menu's too (play_testscenery.rs).
pub(super) fn copy_buttons() -> Vec<super::editor_screen::ToolButton> {
    let deg = TURN_STEP.to_degrees();
    ["Turn -", "Turn +"].iter().map(|t| format!("{t}{deg:.0} (wheel)")).chain(["Nearer".to_string(), "Further".to_string()])
        .map(|text| super::editor_screen::ToolButton { text, on: false }).collect()
}

/// A press of one of `copy_buttons` (0 and 1 turn it, 2 and 3 move it along the pointer) on a copy
/// turned `yaw`, `air` m along the pointer.
pub(super) fn copy_button(press: usize, yaw: &mut f32, air: &mut f32) {
    match press {
        0 => *yaw = wrap_angle(*yaw - TURN_STEP),
        1 => *yaw = wrap_angle(*yaw + TURN_STEP),
        2 => *air = (*air - AIR_STEP).clamp(AIR_RANGE.0, AIR_RANGE.1),
        3 => *air = (*air + AIR_STEP).clamp(AIR_RANGE.0, AIR_RANGE.1),
        _ => {}
    }
}

/// The object menu (O: its key is the tool registry's, `editor::open_tools`): picking, the
/// see-through copy at the crosshair, the wheel's turn, a click placing; and the placing hooks.
/// In edit mode its list, pick and the copy's options are the editor's screen's too
/// (play_editor_screen.rs `ToolLists`): a row clicked there is the pick, whose copy follows the
/// pointer, and a click in the world places it. An effect put with Stays (#691, `Tools::effect_stays`)
/// is asked of play_editor_effects.rs (`Requests`), which makes it, and the selection's asks for one too; a ship
/// (#1016) and its copy of play_placed_ships.rs (`Orders`), and the selection's asks for one.
#[allow(clippy::too_many_arguments)]
fn object_tool(mut commands: Commands, keys: Res<ButtonInput<KeyCode>>,
               scroll: Res<AccumulatedMouseScroll>, mut tools: ResMut<Tools>, player: Res<Player>, mut game: ResMut<GameData>,
               kits: Option<Res<grenade::GrenadeKits>>, mut list: ResMut<Catalogue>, script: Res<Script>, mut status: ResMut<UsePanel>,
               (mut ghosts, mut gizmos): (Query<(&mut Transform, &mut Visibility), With<Ghost>>, Gizmos),
               mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>,
               mut bindposes: ResMut<Assets<SkinnedMeshInverseBindposes>>,
               (mut placements, mut shelf, mut bodies, mut effects, mut seam, mut asks, mut stays, mut ships): (ResMut<super::editor::Placements>,
                                                                                                    ResMut<super::testpickups::Shelf>,
                                                                                                    ResMut<super::effects::BodyRequests>,
                                                                                                    ResMut<super::effects::EffectSpawns>,
                                                                                                    ResMut<super::editor_screen::ToolLists>,
                                                                                                    ResMut<super::editor_select::Asks>,
                                                                                                    ResMut<super::editor_effects::Requests>,
                                                                                                    ResMut<super::placed_ships::Orders>)) {
    if list.0.is_empty() {
        let Some(kits) = kits else { return };
        list.0 = catalogue(&game.0, &kits);
        println!("test tools: {} objects to place", list.0.len());
    }
    let n = list.0.len();
    // the editor's screen's requests: a row is the pick, a button turns or moves the copy
    let (want, press) = seam.of(Panel::Objects).take();
    if let Some(i) = want.map(|a| a.row()).filter(|&i| i < n) {
        tools.object = i;
    }
    let log = std::env::var("BF_TOOLS_LOG").is_ok();
    if let Some(k) = press {
        // (a turret pick has a fifth button, its team: #538; an effect's, Once / Stays: #691)
        let picked = list.0.get(tools.object).map(|e| e.kind);
        if k == FIFTH_BUTTON && picked.is_some_and(Kind::is_turret) {
            tools.turret_team = other_side(tools.turret_team);
        } else if k == FIFTH_BUTTON && picked.is_some_and(Kind::is_effect) {
            set_stays(&mut tools, None, player.sim_time, log);
        } else {
            let (mut yaw, mut air) = (tools.yaw, tools.air);
            copy_button(k, &mut yaw, &mut air);
            (tools.yaw, tools.air) = (yaw, air);
        }
    }
    let mut assets = ModelAssets { meshes: &mut meshes, materials: &mut materials, images: &mut images, bindposes: &mut bindposes };
    let mut click = false;
    // (what to put: the entry, where, turned how, the team a turret takes, and the number the selection
    // gave it, #187)
    let mut direct: Vec<(usize, Spot, f32, u8, Option<u32>)> = vec![];
    // (#705: the light each one made again had, its listing's once it's placed)
    let mut relit: Vec<(u32, super::editor_indoor::LightUse)> = vec![];
    // the selection's asks (#187, play_editor_select.rs): objects to make again (an undo, a redo) or
    // anew (a paste), each the entry of its kind put as it was listed (a staying effect's are
    // play_editor_effects.rs's, #691, a ship's play_placed_ships.rs's, #1016)
    for r in asks.take(|t| matches!(t, super::editor::Thing::Object { kind, .. } if !kind.is_effect() && kind.ship().is_none())) {
        let super::editor::Thing::Object { kind, team, label, light } = &r.thing else { continue };
        match list.0.iter().position(|e| e.kind == *kind) {
            Some(i) => {
                let below = Vec3::new(r.at.x, floor_y(r.at.x, r.at.z, r.at.y + AIR_MIN_HEIGHT, world::Body::Character), r.at.z);
                let spot = if r.air && r.at.y - below.y >= AIR_MIN_HEIGHT { Spot::Air { at: r.at, below } } else { Spot::Ground(r.at) };
                direct.push((i, spot, r.yaw, team.unwrap_or(ENEMY_TEAM), Some(r.id)));
                relit.push((r.id, *light));
            }
            None => println!("test tools: no object {label} to make again"),
        }
    }
    for hook in &script.now {
        match hook {
            Hook::Air(m) => tools.air = m.clamp(AIR_RANGE.0, AIR_RANGE.1),
            Hook::Stays(to) => set_stays(&mut tools, *to, player.sim_time, log),
            Hook::Placer { object, yaw } => match find_entry(&list.0, object) {
                Some(i) => {
                    tools.panel = Panel::Objects;
                    tools.object = i;
                    tools.yaw = *yaw;
                }
                None => println!("test tools: no object {object}"),
            },
            Hook::Place { object: None, team, .. } => {
                click = true;
                tools.turret_team = team.unwrap_or(tools.turret_team);
            }
            Hook::Place { object: Some(o), at, team } => {
                tools.turret_team = team.unwrap_or(tools.turret_team);
                match (find_entry(&list.0, o), at) {
                    (Some(i), Some((p, yaw, up))) => {
                        let below = Vec3::new(p.x, floor_y(p.x, p.y, player.position.y + GROUND + 50.0, world::Body::Character), p.y);
                        let spot = if *up > AIR_MIN_HEIGHT { Spot::Air { at: below + Vec3::Y * *up, below } } else { Spot::Ground(below) };
                        direct.push((i, spot, *yaw, tools.turret_team, None));
                    }
                    (Some(i), None) => {
                        tools.object = i;
                        click = true;
                    }
                    (None, _) => println!("test tools: no object {o}"),
                }
            }
            _ => {}
        }
    }
    let open = tools.panel == Panel::Objects;
    if open && n > 0 {
        let step = |k: KeyCode| keys.just_pressed(k) as i32;
        let d = step(KeyCode::ArrowDown) - step(KeyCode::ArrowUp);
        tools.object = (tools.object as i32 + d).rem_euclid(n as i32) as usize;
        // Page Up / Down: the first entry of the previous / next group
        let group = list.0[tools.object].group;
        if keys.just_pressed(KeyCode::PageDown) {
            tools.object = (tools.object..n).find(|&i| list.0[i].group != group).unwrap_or(0);
        }
        if keys.just_pressed(KeyCode::PageUp) {
            let start = (0..=tools.object).rev().find(|&i| list.0[i].group != group).map_or(0, |i| i + 1);
            let prev = if start == 0 { n - 1 } else { start - 1 };
            let g = list.0[prev].group;
            tools.object = (0..=prev).rev().find(|&i| list.0[i].group != g).map_or(0, |i| i + 1);
        }
        // the wheel turns it; with Shift, in the free camera, it moves it along the crosshair
        let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
        let wheel = if scroll.delta.y != 0.0 { scroll.delta.y } else { scroll.delta.x };
        if wheel != 0.0 && shift && tools.freecam.is_some() {
            tools.air = (tools.air + AIR_STEP * wheel.signum()).clamp(AIR_RANGE.0, AIR_RANGE.1);
        } else if scroll.delta.y != 0.0 {
            tools.yaw = wrap_angle(tools.yaw + TURN_STEP * scroll.delta.y.signum());
        }
        // J: the next turret's team, while a turret is picked (#538), or Once / Stays while an effect is
        // (#691; `npc_tool` leaves the NPC under the crosshair alone then)
        if keys.just_pressed(KeyCode::KeyJ) && list.0[tools.object].kind.is_turret() {
            tools.turret_team = other_side(tools.turret_team);
        } else if keys.just_pressed(KeyCode::KeyJ) && list.0[tools.object].kind.is_effect() {
            set_stays(&mut tools, None, player.sim_time, log);
        }
        click |= keys.just_pressed(KeyCode::Enter) || tools.click;
    }
    tools.j_pick = open && list.0.get(tools.object).is_some_and(|e| e.kind.is_turret() || e.kind.is_effect());
    let (origin, dir) = crosshair(&player, &tools);
    // (a ship goes on the ground that the pointer is at, in the free camera too: it never hangs, and it's seen whole from
    // farther off than a thing's few metres along the ray)
    let ship = list.0.get(tools.object).and_then(|e| e.kind.ship());
    let spot = if ship.is_some() { ground_point(origin, dir).map(Spot::Ground) } else { spot_at(origin, dir, tools.freecam.is_some(), tools.air) };
    if click && n > 0 {
        // (an effect for a body goes on the controlled character wherever the crosshair is, Once; with
        // Stays it's placed where it's put, #691)
        let on_body = matches!(list.0[tools.object].kind, Kind::Body(_)) && !tools.effect_stays;
        match spot.or(on_body.then_some(Spot::Ground(Vec3::ZERO))) {
            Some(at) => direct.push((tools.object, at, tools.yaw, tools.turret_team, None)),
            None => status.message = Some(("Nothing under the crosshair".into(), MESSAGE_TIME)),
        }
    }
    for (i, at, yaw, team, id) in direct {
        let kind = list.0[i].kind;
        // an effect with Stays (#691): a placement that runs on where it's put, made by
        // play_editor_effects.rs this frame (an effect for a body too: at the spot, not on the character)
        if kind.is_effect() && tools.effect_stays {
            stays.0.push(super::editor_effects::Request { label: list.0[i].label.clone(), kind, spot: at, yaw });
            continue;
        }
        // a ship (#1016): play_placed_ships.rs puts it there, on the ground, this frame if it's been made ready
        if let Kind::Ship(model) = kind {
            let (Spot::Ground(at) | Spot::Air { below: at, .. }) = at;
            ships.place.push(super::placed_ships::Order { model, at, yaw, id });
            continue;
        }
        // an effect for a body: on the controlled character (play_effects.rs says what it did: on, or
        // off if it was on already)
        if let Kind::Body(kind) = kind {
            bodies.0.push(super::effects::BodyRequest { kind, who: player.who(), once: false });
            if log {
                println!("t {:.2}: effect {} (h_{kind:08x}) asked for on {}", player.sim_time, list.0[i].label, unit_name(&player));
            }
            continue;
        }
        // an ALE effect nothing in the game starts, or an effect type with damage areas (#691): started
        // once where it's put, turned as the copy is (play_effects.rs `start_effects` plays an effect that
        // isn't an effect type as an ALE effect, and starts a type with all it has, as BF_TEST_EFFECT does)
        if let Kind::Ale(hash) | Kind::Effect(hash) = kind {
            effects.0.push(super::effects::EffectSpawn { rotation: Quat::from_rotation_y(yaw), ..super::effects::EffectSpawn::new(hash, at.at()) });
            status.message = Some((format!("Started {}", list.0[i].label), MESSAGE_TIME));
            if log {
                let what = if matches!(kind, Kind::Ale(_)) { "ALE effect" } else { "effect" };
                println!("t {:.2}: {what} {} (h_{hash:08x}) started at {:.2} turned {:.0} deg", player.sim_time, list.0[i].label, at.at(), yaw.to_degrees());
            }
            continue;
        }
        // (a new one takes the next number, where the selection's and a map file's have theirs; with
        // none left, MAX_ID given, it isn't placed, saying so: #188's review)
        let Some(number) = id.or_else(|| placements.reserve()) else {
            let why = no_number("place", &list.0[i].label);
            println!("test tools: {why}");
            status.message = Some((why, MESSAGE_TIME));
            continue;
        };
        place(&mut commands, &mut game.0, &mut assets, &mut placements, &mut shelf, &list.0, i, at, yaw, team, number);
        if let Some(&(_, light)) = relit.iter().find(|r| Some(r.0) == id) {
            placements.set_light(number, light);
        }
        // (the selection says what its undo or paste did: play_editor_select.rs)
        if id.is_none() {
            status.message = Some((format!("Placed {}", list.0[i].label), MESSAGE_TIME));
        }
        if log {
            let how = match at {
                Spot::Ground(_) => "on the ground".to_string(),
                Spot::Air { at, below } => format!("{:.2} m up ({})", at.y - below.y, if drops(list.0[i].kind) { "drops" } else { "hangs" }),
            };
            // (a turret's team: what it is on, as a level's turret's is)
            let on = if list.0[i].kind.is_turret() { format!(", {} team ({team})", side(team)) } else { String::new() };
            println!("t {:.2}: placed {} ({:?}) at {:.2} {how} turned {:.0} deg{on}", player.sim_time, list.0[i].label, list.0[i].kind, at.at(), yaw.to_degrees());
        }
    }
    // the see-through copy: the picked entry, at the crosshair (a ship's is play_placed_ships.rs's, #1016: this one has no
    // parts)
    ships.pick = ship.filter(|_| open).map(|m| (m, spot.map(Spot::at), tools.yaw));
    let want = (open && n > 0).then_some(tools.object);
    if tools.ghost.map(|g| g.1) != want {
        if let Some((e, _)) = tools.ghost.take() {
            commands.entity(e).despawn();
        }
        if let Some(i) = want {
            let root = commands.spawn((Transform::default(), Visibility::Hidden, Ghost, Name::new("ghost"))).id();
            spawn_parts(&mut commands, &mut game.0, &mut assets, &list.0[i].model.parts, false, root, true);
            tools.ghost = Some((root, i));
        }
    }
    if let Some((e, i)) = tools.ghost {
        if let Ok((mut t, mut v)) = ghosts.get_mut(e) {
            match spot {
                Some(at) => {
                    *t = placed_at(&list.0[i], at.at(), tools.yaw);
                    *v = Visibility::Inherited;
                }
                None => *v = Visibility::Hidden,
            }
        }
        // in the air: where it will land (a line down, a ring), or a ring at its foot where it
        // will hang
        let flat = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
        // (an effect for a body goes on the character, Once: nothing is marked at the crosshair; with
        // Stays it's placed there, #691)
        let on_body = matches!(list.0[i].kind, Kind::Body(_)) && !tools.effect_stays;
        if let (Some(Spot::Air { at, below }), false) = (spot, on_body) {
            if drops(list.0[i].kind) {
                gizmos.line(at, below, DROP_MARK);
                gizmos.circle(Isometry3d::new(below + Vec3::Y * 0.02, flat), MARK_RING, DROP_MARK);
            } else {
                gizmos.circle(Isometry3d::new(at, flat), MARK_RING, HANG_MARK);
            }
        }
        // an effect has no model: a ring on the ground where it will play, or stay (#691)
        if let (Some(Spot::Ground(p)), true) = (spot, list.0[i].kind.is_effect() && !on_body) {
            gizmos.circle(Isometry3d::new(p + Vec3::Y * 0.02, flat), MARK_RING, DROP_MARK);
        }
    }
    // the editor's screen: the list by group, the pick, the copy's options and where it goes
    if tools.edit && open && n > 0 {
        let tool = seam.of(Panel::Objects);
        // (a pickup with no name is labelled by its hash after a space: `catalogue`)
        // (an effect type with damage areas has its first area's time as its detail, #691; a ship its length, #1016)
        let detail = |k: Kind| match k {
            Kind::Effect(t) => game.0.effect_type_defs.get(&t).map(damage_detail).unwrap_or_default(),
            Kind::Ship(m) => format!("{:.0} m", m.long()),
            _ => String::new(),
        };
        tool.rows_of("objects", n, || list.0.iter().map(|e| super::editor_screen::ListRow {
            label: e.label.trim().to_string(), category: e.group.to_string(), detail: detail(e.kind), keys: format!("h_{:08x}", kind_key(e.kind)),
            thumb: object_thumb(e),
        }).collect());
        tool.pick = Some(tools.object);
        let at = aim_word(&tools);
        let how = match list.0[tools.object].kind {
            // (an effect with Stays, #691: a placement, hung in the air in the free camera)
            k if k.is_effect() && tools.effect_stays => stays_how(matches!(spot, Some(Spot::Air { .. })).then_some(tools.air), at),
            Kind::Body(_) => "a click: on the controlled character, again off".to_string(),
            Kind::Ale(_) => format!("a click: played once at {at}"),
            Kind::Effect(_) => format!("a click: started once at {at}"),
            Kind::Ship(_) => format!("a click: stood on the ground at {at}"),
            k if tools.freecam.is_some() => format!("a click: placed {:.1} m along {at} ({})", tools.air, if drops(k) { "drops" } else { "hangs" }),
            _ => format!("a click: placed on the ground at {at}"),
        };
        // (a turret has a fifth button, its team: #538; an effect too, Once / Stays: #691)
        let (mut buttons, mut team) = (copy_buttons(), String::new());
        if list.0[tools.object].kind.is_turret() {
            buttons.push(super::editor_screen::ToolButton { text: format!("Team: {} (J)", side(tools.turret_team)), on: false });
            team = format!("\nteam: {}", team_note(tools.turret_team));
        } else if list.0[tools.object].kind.is_effect() {
            buttons.push(stays_button(tools.effect_stays));
            team = format!("\n{}", stays_note(tools.effect_stays));
        } else if ship.is_some() && !ships.note.is_empty() {
            // (what is wrong with the ground there, #1016)
            team = format!("\n{}", ships.note);
        }
        // (#614: the pair is the demo's own pairing, said on the first line: the note keeps three lines)
        let note = if matches!(list.0[tools.object].kind, Kind::OnStand(_)) { " - the demo's own pairing" } else { "" };
        tool.show(buttons, format!("turned {:.0} deg{note}\n{how}{team}", tools.yaw.to_degrees()));
    }
}

/// The fifth button's place among the object tool's buttons, after `copy_buttons`' four: a turret's team
/// (#538), an effect's Once / Stays (#691).
const FIFTH_BUTTON: usize = 4;

/// The object tool's fifth button with an effect picked (#691): "Once (J)", or "Stays (J)" lit.
fn stays_button(stays: bool) -> super::editor_screen::ToolButton {
    super::editor_screen::ToolButton { text: format!("{} (J)", if stays { "Stays" } else { "Once" }), on: stays }
}

/// What Once and Stays mean, for the object tool's note (#691): its last line, kept to one.
fn stays_note(stays: bool) -> &'static str {
    if stays { "stays: starts again as it ends (J: once)" } else { "once: as it always was (J: stays)" }
}

/// The object tool's note's second line for an effect put with Stays (#691): a click places it `air` m
/// along the ray `at` names, where it hangs (the free camera's spot in the air), else on the ground
/// there: a breakable's words. That it stays is the third line's (`stays_note`), so this one fits the
/// panel at the most air and the longer word ("a click: placed 40.0 m along the crosshair (hangs)").
fn stays_how(air: Option<f32>, at: &str) -> String {
    match air {
        Some(m) => format!("a click: placed {m:.1} m along {at} (hangs)"),
        None => format!("a click: placed on the ground at {at}"),
    }
}

/// Sets how the object tool's effects are put (`Tools::effect_stays`, #691: J, the fifth button,
/// BF_TEST_STAYS): to `to`, or the other of the two (None). BF_TOOLS_LOG says so.
fn set_stays(tools: &mut Tools, to: Option<bool>, now: f32, log: bool) {
    tools.effect_stays = to.unwrap_or(!tools.effect_stays);
    if log {
        println!("t {now:.2}: object tool: effects {}", if tools.effect_stays { "stay" } else { "play once" });
    }
}

/// The other side for a turret's team (#538): the squad's own (0) for ENEMY_TEAM, ENEMY_TEAM for any other,
/// as J switches the NPC menu's.
fn other_side(team: u8) -> u8 {
    if team == 0 { ENEMY_TEAM } else { 0 }
}

/// What a turret's team means to the squad, for the object tool's note (#538): the level placements'
/// ENEMY_TEAM fires at the squad (play_turret_ai.rs), the squad's own 0 at its enemies.
fn team_note(team: u8) -> String {
    match team {
        0 => "friend (the squad's side: it fires at its enemies)".to_string(),
        ENEMY_TEAM => "enemy (hostile to the squad: it fires at it)".to_string(),
        n => side(n),
    }
}

/// Walking over a grenade put on the ground takes it: one more of its type, up to the type's
/// stack-limit ("Took <type>"; full, it stays and "<type>: full" shows once). It is within reach
/// as any pickup is, by the game's walk-over (FUN_0011c170: `powerups::in_reach` of the
/// character's position, 1.34 m across and -1.8..+1.0 m up).
fn take_grenades(mut commands: Commands, mut player: ResMut<Player>, kits: Option<Res<grenade::GrenadeKits>>, mut status: ResMut<UsePanel>,
                 lying: Query<(Entity, &GroundGrenade, &Transform)>, mut told: Local<Option<Entity>>) {
    let Some(kits) = kits else { return };
    if player.dead {
        return;
    }
    let near = lying.iter().find(|(_, _, t)| super::powerups::in_reach(player.position, t.translation));
    let Some((e, g, _)) = near else {
        *told = None;
        return;
    };
    let Some(kit) = kits.0.get(g.0) else { return };
    let limit = kit.def.stack_limit.max(1);
    let label = kit.def.label.clone();
    match player.grenades.get_mut(g.0) {
        Some(n) if *n < limit => {
            *n += 1;
            commands.entity(e).despawn();
            status.message = Some((format!("Took {label}"), MESSAGE_TIME));
        }
        _ if *told != Some(e) => {
            *told = Some(e);
            status.message = Some((format!("{label}: full"), MESSAGE_TIME));
        }
        _ => {}
    }
}

/// How long Ctrl is held alone (s) before the edit camera flies down on it (#187): in edit mode Ctrl
/// is also the selection's shortcuts' key (Ctrl+Z, Ctrl+C, ...), which a short press with a letter
/// is, so the camera doesn't drop while one is typed (the demo's).
const CTRL_ALONE: f32 = 0.25;

/// The free camera: the mouse turns it (once captured; in edit mode while the right button is
/// held, play_editor.rs), WASD fly it, Space / E up and Ctrl / Q down (E / Q as the level
/// viewer's, bf_level), Shift faster (BF_TEST_FLY), at `Tools::speed`; and it's the view (after
/// the follow and death cameras have put theirs). In edit mode either Ctrl is the selection's
/// shortcuts' key too (#187, play_editor_select.rs `keys_ops`), and flies down too: once held
/// CTRL_ALONE s with no shortcut's key pressed with it in that hold (`editor_select::CHORD_KEYS`); D
/// (Ctrl+D duplicates) and S (Ctrl+S saves the map, #188) don't fly while it's held. Out of edit mode the left Ctrl alone flies down,
/// as before. `ctrl`: how long Ctrl has been held, and whether a shortcut went with it in this hold.
#[allow(clippy::too_many_arguments)]
fn fly(time: Res<Time>, keys: Res<ButtonInput<KeyCode>>, motion: Res<AccumulatedMouseMotion>, mut tools: ResMut<Tools>, player: Res<Player>,
       windows: Query<&Window, With<PrimaryWindow>>, mut cam: Query<(&mut Transform, &mut Projection), With<MainCamera>>,
       mut ctrl: Local<(f32, bool)>) {
    let Some(mut c) = tools.freecam else { return };
    // (on the editor's clock: the camera flies while the map editor's freeze holds the world, #192)
    let dt = editor_dt(&time);
    if windows.single().is_ok_and(|w| w.cursor_options.grab_mode != CursorGrabMode::None) {
        c.yaw = wrap_angle(c.yaw - motion.delta.x * LOOK);
        c.pitch = (c.pitch - motion.delta.y * LOOK).clamp(-FLY_PITCH, FLY_PITCH);
    }
    let key = |k: KeyCode| keys.pressed(k) as i32 as f32;
    // (Ctrl: down, but in edit mode only alone and held a moment; a chord's letter is the selection's)
    let held = keys.pressed(KeyCode::ControlLeft) || (tools.edit && keys.pressed(KeyCode::ControlRight));
    *ctrl = match (held, tools.edit) {
        (false, _) => (0.0, false),
        (true, false) => (ctrl.0 + dt, false),
        (true, true) => (ctrl.0 + dt, ctrl.1 || keys.any_just_pressed(super::editor_select::CHORD_KEYS)),
    };
    let ctrl_down = held && (!tools.edit || (ctrl.0 >= CTRL_ALONE && !ctrl.1));
    let right = if tools.edit && held { 0.0 } else { key(KeyCode::KeyD) };
    // (nor S, back, while it's held: Ctrl+S saves the map, #188, play_editor_maps.rs)
    let back = if tools.edit && held { 0.0 } else { key(KeyCode::KeyS) };
    let up = key(KeyCode::Space).max(key(KeyCode::KeyE)) - (ctrl_down as i32 as f32).max(key(KeyCode::KeyQ));
    let mut v = Vec3::new(right - key(KeyCode::KeyA), up, key(KeyCode::KeyW) - back);
    let mut fast = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    if let Some((until, hv, hf)) = tools.fly {
        if super::editor_freeze::hooks_clock(&player) < until {
            v = hv;
            fast = hf;
        } else {
            tools.fly = None;
        }
    }
    let r = c.rotation();
    let speed = tools.speed * if fast { FLY_FAST } else { 1.0 };
    c.pos += (r * Vec3::X * v.x + Vec3::Y * v.y + r * Vec3::NEG_Z * v.z) * speed * dt;
    tools.freecam = Some(c);
    if let Ok((mut t, mut p)) = cam.single_mut() {
        *t = Transform::from_translation(c.pos).with_rotation(r);
        if let Projection::Perspective(pp) = p.as_mut() {
            if (pp.fov - FOV_Y).abs() > 1e-4 {
                pp.fov = FOV_Y;
            }
        }
    }
}

/// The tools' panel, right of the middle (hidden with nothing open). It knows where the mouse
/// is over it, so a click on it isn't one in the world (edit mode, `before_input`).
fn spawn_panel(mut commands: Commands) {
    commands.spawn((
        ToolPanel,
        bevy::ui::RelativeCursorPosition::default(),
        Text::new(""),
        TextFont { font_size: 13.0, ..default() },
        TextColor(Color::srgba(1.0, 1.0, 1.0, 0.92)),
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)),
        Node { position_type: PositionType::Absolute, right: Val::Px(12.0), top: Val::Percent(18.0), padding: UiRect::all(Val::Px(8.0)),
               max_width: Val::Percent(36.0), display: Display::None, ..default() },
    ));
}

/// The NPC menu's panel in play (`show_panel`): a window of the list round the row picked (the
/// predefined squads first, then the character types, a heading each, as the squad menu's panel),
/// who a squad picked spawns and in which place (`member_lines`) or the type's count and place,
/// the next NPCs' settings, and the count spawned with the keys that act on one. `short` names a
/// type; `spawned` is how many NPCs are out. With the free camera's lines above it (5 lines and
/// the blank between) it stays within the panel's budget (26 lines, play_testsquad.rs
/// `PANEL_LINES`: `the_npc_menus_panel_in_play_ends_above_the_item_box` in the tests).
fn npc_panel_text(tools: &Tools, npcs: &[(String, u32)], squads: &[super::testsquad::Preset], short: &dyn Fn(u32) -> String,
                  spawned: usize) -> String {
    let mut s = String::from("SPAWN NPC   (N / Esc: close)\n");
    let n = squads.len() + npcs.len();
    let at = super::testsquad::position(tools.npc_pick, squads.len());
    let first = at.saturating_sub(LIST_LINES / 2).min(n.saturating_sub(LIST_LINES));
    let mut group = "";
    for i in first..(first + LIST_LINES).min(n) {
        let (heading, label) = match super::testsquad::row(i, squads.len()) {
            super::testsquad::Row::Squad(k) => ("predefined squads", format!("{} ({} NPCs)", squads[k].name, squads[k].members().len())),
            super::testsquad::Row::Type(k) => ("character types", npcs[k].0.clone()),
        };
        if heading != group {
            group = heading;
            s += &format!("  [{heading}]\n");
        }
        s += &format!("{} {label}\n", if i == at { ">" } else { " " });
    }
    let at_word = aim_word(tools);
    let click = match tools.npc_picked(squads.len(), npcs.len()) {
        Some(super::testsquad::Row::Squad(k)) => {
            let p = &squads[k];
            s += &format!("  {} ({} NPCs):\n", p.name, p.members().len());
            for line in super::testsquad::member_lines(p, short, None) {
                s += &format!("  {line}\n");
            }
            format!("spawn {} ({} NPCs) at {at_word}", p.name, p.members().len())
        }
        Some(super::testsquad::Row::Type(k)) => {
            s += &format!("  ({} of {} character types)\n", k + 1, npcs.len());
            format!("spawn at {at_word}")
        }
        None => format!("spawn at {at_word}"),
    };
    s += &format!("J team: {}   ;: {}   ': {}\nclick / Enter: {click}\n", side(tools.npc_team).to_uppercase(),
                  if tools.npc_fight { "FIGHT" } else { "DUMMY" }, if tools.npc_follow { "FOLLOW YOU" } else { "STAY" });
    s += &format!("{spawned} spawned   J / ; / ' / Del on the one under {at_word}, Shift+Del all");
    s
}

/// What the panel shows in play: the free camera's keys, or the open menu (the sky, music and level
/// menus' text from play_testworld.rs, the scenery menu's from play_testscenery.rs, the squad
/// menu's and the NPC menu's predefined squads from play_testsquad.rs, the gallery's from
/// play_testgallery.rs). Hidden in edit mode, where
/// the editor's screen shows the tools and the help (play_editor_screen.rs).
#[allow(clippy::too_many_arguments)]
pub(super) fn show_panel(tools: Res<Tools>, list: Res<Catalogue>, npcs: Res<NpcList>, squad: Res<Squad>, world: Res<super::testworld::WorldText>,
              scenery: Res<super::testscenery::SceneryText>, slots: Res<super::testsquad::SquadText>,
              pictures: Res<super::testgallery::GalleryText>, presets: Res<super::testsquad::Presets>, game: Res<GameData>,
              mut panel: Query<(&mut Text, &mut Node), With<ToolPanel>>) {
    let Ok((mut text, mut node)) = panel.single_mut() else { return };
    let mut s = String::new();
    if tools.freecam.is_some() && !tools.edit {
        s += "FREE CAMERA   (F: back)\nmouse: look   WASD: fly\nSpace / Ctrl (E / Q): up / down   Shift: faster\nleft click: teleport to the crosshair\nright click: teleport under the camera\n";
    }
    // (edit mode's: the editor's screen)
    let shown = if tools.edit { Panel::None } else { tools.panel };
    match shown {
        Panel::Npcs => {
            if !s.is_empty() {
                s += "\n";
            }
            let spawned = squad.0.iter().filter(|m| m.npc.is_some()).count();
            let short = |kind| super::testsquad::short_name(kind, &game.0);
            s += &npc_panel_text(&tools, &npcs.0, &presets.0, &short, spawned);
        }
        Panel::Objects => {
            if !s.is_empty() {
                s += "\n";
            }
            s += "PLACE OBJECT   (O / Esc: close)\n";
            let n = list.0.len();
            let first = tools.object.saturating_sub(LIST_LINES / 2).min(n.saturating_sub(LIST_LINES));
            let mut group = "";
            for i in first..(first + LIST_LINES).min(n) {
                let e = &list.0[i];
                if e.group != group {
                    group = e.group;
                    s += &format!("  [{group}]\n");
                }
                s += &format!("{} {}\n", if i == tools.object { ">" } else { " " }, e.label);
            }
            s += &format!("Up / Down pick   Page Up / Down group   wheel turn ({:.0} deg)\n", tools.yaw.to_degrees());
            let at = aim_word(&tools);
            let picked = list.0.get(tools.object).map(|e| e.kind);
            s += &if picked.is_some_and(Kind::is_effect) && tools.effect_stays {
                // (an effect with Stays, #691: a placement where the ring is, in the air in the free camera)
                format!("click / Enter: place it at {at}: it STAYS,\nstarting again as it ends{}", if tools.freecam.is_some() { " (hangs in the air)" } else { "" })
            } else if matches!(picked, Some(Kind::Body(_))) {
                // (an effect for a body: on the controlled character, wherever the crosshair is)
                "click / Enter: put it ON THE CONTROLLED CHARACTER;\nagain: take it off (types nothing spawns: the demo's use)".to_string()
            } else if matches!(picked, Some(Kind::Ale(_))) {
                // (an ALE effect: played once where the ring is, turned as the wheel turns it)
                format!("click / Enter: play it once at {at} (unused in the game)")
            } else if matches!(picked, Some(Kind::Effect(_))) {
                // (an effect type with damage areas, #691: started once where the ring is, hurting there)
                format!("click / Enter: start it once at {at} (its damage areas hurt)")
            } else if tools.freecam.is_some() {
                format!("click / Enter: place IN THE AIR, {:.1} m along {at}\n(Shift + wheel); loose ones drop, scenery hangs", tools.air)
            } else {
                format!("click / Enter: place on the ground at {at}")
            };
            // (a turret's team: J, #538; an effect's Once / Stays, #691)
            if picked.is_some_and(Kind::is_turret) {
                s += &format!("\nJ team: {}", team_note(tools.turret_team));
            } else if picked.is_some_and(Kind::is_effect) {
                s += &format!("\nJ: {}", if tools.effect_stays { "STAYS (J again: once)" } else { "ONCE (J: stays, a placement)" });
            }
        }
        Panel::Sky | Panel::Music | Panel::Levels => {
            if !s.is_empty() {
                s += "\n";
            }
            s += &world.0;
        }
        Panel::Scenery => {
            if !s.is_empty() {
                s += "\n";
            }
            s += &scenery.0;
        }
        Panel::Squad => {
            if !s.is_empty() {
                s += "\n";
            }
            s += &slots.0;
        }
        Panel::Gallery => {
            if !s.is_empty() {
                s += "\n";
            }
            s += &pictures.0;
        }
        // (the selection and the ground tool are edit mode's alone: their panels are the editor's
        // screen's, #187, #194; the lights' and the map lighting's too, #189, #704)
        Panel::Select | Panel::Ground | Panel::Lights | Panel::Lighting | Panel::None => {}
    }
    let display = if s.is_empty() { Display::None } else { Display::Flex };
    if node.display != display {
        node.display = display;
    }
    let s = s.trim_end().to_string();
    if text.0 != s {
        text.0 = s;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The NPC menu's list leaves out an old key's copy of a member type (#843: `mp_vsquad_marine`,
    /// the V-Squad's Confed Marine's old key) and keeps the member type it copies and the data's types
    /// (the dm Confed Marine h_048b8580).
    #[test]
    fn the_npc_list_leaves_out_an_old_keys_copy() {
        use bf_viewer::bf::hash::h;
        assert!(!npc_listed(h("mp_vsquad_marine")));
        assert!(npc_listed(h("mp_vsquad_marine@v_squad")));
        assert!(npc_listed(0x048B_8580));
    }

    /// BF_TEST_NPC_HP's value (#204): a plain number sets both, as before; `<hp>/<max>` gives the
    /// maximum its own; anything else is no value.
    #[test]
    fn the_npc_hp_takes_a_maximum() {
        assert_eq!(parse_hp("999"), Some((999.0, None)));
        assert_eq!(parse_hp(" 5/75 "), Some((5.0, Some(75.0))));
        assert_eq!(parse_hp("30 / 70"), Some((30.0, Some(70.0))));
        assert_eq!(parse_hp("x"), None);
        assert_eq!(parse_hp("5/"), None);
        assert_eq!(parse_hp("5/0"), None);
        assert_eq!(parse_hp("/75"), None);
    }

    /// BF_TEST_NPC's behaviour word (#364): the old three as they were, in any case, and the follow
    /// flag after a `+` (`follow` alone is a dummy that follows).
    #[test]
    fn the_behaviour_word_takes_a_follow_flag() {
        let how = |fight, frozen, follow| How { fight, frozen, follow };
        assert_eq!(behaviour("dummy"), how(false, false, false));
        assert_eq!(behaviour("fight"), how(true, false, false));
        assert_eq!(behaviour("Frozen"), how(false, true, false));
        assert_eq!(behaviour("fight+follow"), how(true, false, true));
        assert_eq!(behaviour("dummy+FOLLOW"), how(false, false, true));
        assert_eq!(behaviour("follow"), how(false, false, true));
        assert_eq!(behaviour("frozen+follow"), how(false, true, true));
        // (a word it doesn't know is a dummy, as before)
        assert_eq!(behaviour("stand"), how(false, false, false));
        // (and named in a warning, the known ones in any case aren't)
        assert_eq!(unknown_words("dummy+bogus"), ["bogus"]);
        assert_eq!(unknown_words("Fight+FOLLOW+frozen+dummy"), Vec::<String>::new());
    }

    /// The follow key (#364) is the apostrophe, beside ; and J: outside the menu it switches the
    /// follow of the NPC under the crosshair, next to J's team and ;'s fight, and none of the three
    /// does another's; in the menu it sets whether the next NPC follows, as J and ; set its team
    /// and behaviour.
    #[test]
    fn the_follow_key_beside_the_fight_key() {
        assert_eq!(FOLLOW_KEY, KeyCode::Quote);
        let press = |k: &[KeyCode]| {
            let mut keys = ButtonInput::<KeyCode>::default();
            k.iter().for_each(|&k| keys.press(k));
            keys
        };
        let acts = |k: &[KeyCode]| npc_keys(&press(k)).iter().map(|h| format!("{h:?}")).collect::<Vec<_>>();
        assert_eq!(acts(&[]), Vec::<String>::new());
        assert_eq!(acts(&[KeyCode::KeyJ]), ["Team(Aim, None)"]);
        assert_eq!(acts(&[KeyCode::Semicolon]), ["Fight(Aim)"]);
        assert_eq!(acts(&[FOLLOW_KEY]), ["Follow(Aim, None)"]);
        assert_eq!(acts(&[KeyCode::KeyJ, FOLLOW_KEY]), ["Team(Aim, None)", "Follow(Aim, None)"]);
        // the menu: the next NPC's team, behaviour and follow, each its own key
        let mut tools = Tools { npc_team: ENEMY_TEAM, ..default() };
        menu_keys(&press(&[FOLLOW_KEY]), &mut tools);
        assert_eq!((tools.npc_team, tools.npc_fight, tools.npc_follow), (ENEMY_TEAM, false, true));
        menu_keys(&press(&[KeyCode::KeyJ, KeyCode::Semicolon]), &mut tools);
        assert_eq!((tools.npc_team, tools.npc_fight, tools.npc_follow), (0, true, true));
        menu_keys(&press(&[FOLLOW_KEY]), &mut tools);
        assert!(!tools.npc_follow, "the key again: stay");
    }

    /// BF_TEST_KEYS names the tools' keys (#364): letters in any case, the two punctuation keys by
    /// name (`;` separates the hooks' entries), the others the NPC menu reads.
    #[test]
    fn keys_by_name() {
        assert_eq!(key_named("N"), Some(KeyCode::KeyN));
        assert_eq!(key_named(" j "), Some(KeyCode::KeyJ));
        assert_eq!(key_named("semicolon"), Some(KeyCode::Semicolon));
        assert_eq!(key_named("quote"), Some(FOLLOW_KEY));
        assert_eq!(key_named("'"), Some(FOLLOW_KEY));
        assert_eq!(key_named("Enter"), Some(KeyCode::Enter));
        assert_eq!(key_named("del"), Some(KeyCode::Delete));
        assert_eq!(key_named("Down"), Some(KeyCode::ArrowDown));
        // (the gallery's key and the page keys, #397)
        assert_eq!(key_named("["), Some(KeyCode::BracketLeft));
        assert_eq!(key_named("BracketLeft"), Some(crate::testgallery::KEY));
        assert_eq!(key_named("PageDown"), Some(KeyCode::PageDown));
        assert_eq!(key_named("pageup"), Some(KeyCode::PageUp));
        // (the music menu's track list, #398: Shift+Enter opens it, Backspace and Esc go back)
        assert_eq!(key_named("Shift"), Some(KeyCode::ShiftLeft));
        assert_eq!(key_named("backspace"), Some(KeyCode::Backspace));
        assert_eq!(key_named("esc"), Some(KeyCode::Escape));
        // (the map editor's way under the ground and back onto it, #769)
        assert_eq!((key_named("Alt"), key_named("end")), (Some(KeyCode::AltLeft), Some(KeyCode::End)));
        assert_eq!(key_named("5"), None);
        assert_eq!(key_named(";"), None);
        assert_eq!(key_named("nn"), None);
    }

    /// A key a hook presses is pressed for the frame it's due and let go the next, like a tap: the
    /// systems that read it see it once, and a second press of the same key is a press again.
    #[test]
    fn a_hook_presses_a_key_for_one_frame() {
        let mut app = App::new();
        app.insert_resource(ButtonInput::<KeyCode>::default()).insert_resource(Script::default()).add_systems(Update, press_keys);
        app.world_mut().resource_mut::<Script>().now = vec![Hook::Key(FOLLOW_KEY, None), Hook::Help];
        app.update();
        let keys = app.world().resource::<ButtonInput<KeyCode>>();
        assert!(keys.just_pressed(FOLLOW_KEY) && keys.pressed(FOLLOW_KEY));
        // (the next frame: the input systems have cleared the frame's presses; nothing due)
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
        app.world_mut().resource_mut::<Script>().now.clear();
        app.update();
        let keys = app.world().resource::<ButtonInput<KeyCode>>();
        assert!(!keys.pressed(FOLLOW_KEY) && !keys.just_pressed(FOLLOW_KEY));
        // (the same key again, later: a press once more)
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
        app.world_mut().resource_mut::<Script>().now = vec![Hook::Key(FOLLOW_KEY, None)];
        app.update();
        assert!(app.world().resource::<ButtonInput<KeyCode>>().just_pressed(FOLLOW_KEY));
    }

    /// A key a hook holds (#826) is pressed at its first frame, stays down, not pressed again, until the hooks' clock passes its
    /// hold, and is let go then; a tap of another key meanwhile is let go the next frame as ever.
    #[test]
    fn a_hook_holds_a_key_for_its_time() {
        let mut app = App::new();
        app.insert_resource(ButtonInput::<KeyCode>::default()).insert_resource(Script::default()).add_systems(Update, press_keys);
        // (the frame's step: the input systems' clear, the clock, what is due)
        let step = |app: &mut App, clock: f32, now: Vec<Hook>| {
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
            let mut s = app.world_mut().resource_mut::<Script>();
            (s.clock, s.now) = (clock, now);
            app.update();
        };
        step(&mut app, 1.0, vec![Hook::Key(KeyCode::KeyE, Some(0.5)), Hook::Key(KeyCode::KeyQ, None)]);
        let keys = app.world().resource::<ButtonInput<KeyCode>>();
        assert!(keys.just_pressed(KeyCode::KeyE) && keys.pressed(KeyCode::KeyE) && keys.just_pressed(KeyCode::KeyQ));
        step(&mut app, 1.2, vec![]);
        let keys = app.world().resource::<ButtonInput<KeyCode>>();
        assert!(keys.pressed(KeyCode::KeyE) && !keys.just_pressed(KeyCode::KeyE), "held, not pressed again");
        assert!(!keys.pressed(KeyCode::KeyQ), "the tap let go");
        step(&mut app, 1.45, vec![]);
        assert!(app.world().resource::<ButtonInput<KeyCode>>().pressed(KeyCode::KeyE));
        step(&mut app, 1.5, vec![]);
        let keys = app.world().resource::<ButtonInput<KeyCode>>();
        assert!(!keys.pressed(KeyCode::KeyE) && keys.just_released(KeyCode::KeyE), "the hold over");
        // (due again while down: let go and pressed in the frame, a press again)
        step(&mut app, 2.0, vec![Hook::Key(KeyCode::KeyE, Some(1.0))]);
        step(&mut app, 2.5, vec![Hook::Key(KeyCode::KeyE, None)]);
        let keys = app.world().resource::<ButtonInput<KeyCode>>();
        assert!(keys.just_pressed(KeyCode::KeyE) && keys.pressed(KeyCode::KeyE));
        step(&mut app, 2.6, vec![]);
        assert!(!app.world().resource::<ButtonInput<KeyCode>>().pressed(KeyCode::KeyE), "the tap's own: let go the next frame");
    }

    /// The messages say how an NPC is set: the old words, then "follow", and for one that isn't a
    /// friend of the controlled character that it does nothing yet.
    #[test]
    fn the_message_names_the_follow() {
        let npc = |fight, follow| Npc { id: 1, fight, face: 0.0, follow };
        assert_eq!(how_word(&npc(false, false), false, 0, 0), "dummy");
        assert_eq!(how_word(&npc(true, false), false, 1, 0), "fight");
        assert_eq!(how_word(&npc(false, false), true, 0, 0), "frozen");
        assert_eq!(how_word(&npc(true, true), false, 0, 0), "fight, follow");
        assert_eq!(how_word(&npc(false, true), false, 0, 0), "dummy, follow");
        assert_eq!(how_word(&npc(false, true), false, ENEMY_TEAM, 0), "dummy, follow (idle: only a friend follows)");
    }

    /// The object menu's turrets (#538) are the four turret types the levels define, each its own
    /// type and name, and a name no hook splits: BF_TEST_PLACE and BF_TEST_PLACER cut their entries
    /// at `,` and `;`, so a label with one could not be asked for.
    #[test]
    fn the_object_menu_has_the_four_turret_types_by_names_a_hook_can_say() {
        let types: Vec<u32> = TURRETS.iter().map(|t| t.1).collect();
        assert_eq!(types, [0x13E0_90B2, 0xFB6E_2A46, 0xE2BB_CBC5, 0xF35E_1E0E]);
        for (i, (label, _)) in TURRETS.iter().enumerate() {
            assert!(!label.contains(',') && !label.contains(';'), "{label}");
            assert!(TURRETS.iter().enumerate().all(|(j, (other, _))| i == j || other != label), "{label} twice");
        }
        // (the words the docs name a turret by pick each its own: `find_entry` takes the first label with the word)
        let by_word = |w: &str| TURRETS.iter().position(|(l, _)| l.to_ascii_lowercase().contains(w));
        assert_eq!([by_word("e05"), by_word("m03_b"), by_word("m09"), by_word("m14")], [Some(0), Some(1), Some(2), Some(3)]);
        assert_eq!((by_word("human"), by_word("shrike")), (Some(0), Some(2)));
        assert_eq!(kind_key(Kind::Turret(0xE2BB_CBC5)), 0xE2BB_CBC5);
    }

    /// #614: the stand and the turret on its stand are entries a hook can ask for (no `,` or `;`, and
    /// neither takes `human` or `e05`, which find the turrets), the pair is a turret as far as the team
    /// goes and the stand is not, and the pair's key (the stand's) is not one of the turrets group's.
    #[test]
    fn the_stand_and_the_pair_are_entries_of_their_own() {
        for label in [STAND.0, ON_STAND] {
            assert!(!label.contains(',') && !label.contains(';'), "{label}");
        }
        assert!(!STAND.0.to_ascii_lowercase().contains("human") && !STAND.0.contains("e05"));
        assert!(Kind::OnStand(TURRETS[0].1).is_turret() && Kind::Turret(TURRETS[0].1).is_turret() && !Kind::Stand(STAND.1).is_turret());
        assert_eq!((kind_key(Kind::Stand(STAND.1)), kind_key(Kind::OnStand(TURRETS[0].1))), (STAND.1, STAND.1));
        assert!(TURRETS.iter().all(|t| t.1 != STAND.1));
        // (they hang where they are put, as a level's turret and base are fixed where placed)
        assert!(!drops(Kind::Stand(STAND.1)) && !drops(Kind::OnStand(TURRETS[0].1)));
        // (and the pair's turret is the first of the group, e05's)
        assert_eq!(TURRETS[0].1, 0x13E0_90B2);
        assert_eq!(STAND.1, 0x1B0B_40EC);
    }

    /// #662: the hummer is an entry a hook can ask for by its whole label (`find_entry` takes an exact
    /// label first, so the ALE effects named `exp-hummer-*` don't take the word), in a group of its own;
    /// it drops when put in the air (the PO's choice) and its key is its type's.
    #[test]
    fn the_hummer_is_an_entry_of_its_own_that_drops() {
        let (label, kind) = VEHICLES[0];
        assert!(!label.contains(',') && !label.contains(';'));
        assert_eq!(kind, super::super::vehicles::HUMMER);
        assert!(drops(Kind::Vehicle(kind)) && !Kind::Vehicle(kind).is_turret());
        assert_eq!(kind_key(Kind::Vehicle(kind)), kind);
        assert!(![TURRETS_GROUP, ALE_GROUP].contains(&VEHICLES_GROUP));
        let model = || WeaponModel { parts: vec![], hardpoints: Default::default() };
        let entry = |label: &str, kind| Entry { label: label.into(), group: VEHICLES_GROUP, kind, lift: 0.0, rest: Quat::IDENTITY, model: model() };
        let list = [entry("exp-hummer-add", Kind::Ale(1)), entry(label, Kind::Vehicle(kind))];
        assert_eq!(find_entry(&list, "hummer"), Some(1));
    }

    /// #824: the attack chopper (`fv_chopper`) and the makeshift transport chopper (`xv_transport`) are rows of the same group, each
    /// with its own type and a label a hook can ask for (`attack` and `transport` name them); a chopper hangs when put in the air, a
    /// hummer drops.
    #[test]
    fn the_aircraft_are_entries_of_the_vehicles_group() {
        use super::super::chopper::{CHOPPER, TRANSPORT};
        use super::super::placed_vehicles::{DROPSHIP, SHIP_X};
        assert_eq!(VEHICLES.map(|v| v.1), [super::super::vehicles::HUMMER, CHOPPER, TRANSPORT, DROPSHIP, SHIP_X]);
        for key in [DROPSHIP, SHIP_X] {
            assert!(!drops(Kind::Vehicle(key)));
            assert!(!super::super::placed_vehicles::is_chopper(key));
        }
        assert_eq!(VEHICLES.map(|v| v.0), ["Hummer", "Attack chopper", "Transport chopper", "Shrike Dropship", "Shrike Ship-X"]);
        for (label, kind) in VEHICLES {
            assert!(!label.contains(',') && !label.contains(';'));
            assert_eq!(kind_key(Kind::Vehicle(kind)), kind);
            assert!(!Kind::Vehicle(kind).is_turret());
        }
        assert!(drops(Kind::Vehicle(VEHICLES[0].1)) && !drops(Kind::Vehicle(CHOPPER)) && !drops(Kind::Vehicle(TRANSPORT)));
        let model = || WeaponModel { parts: vec![], hardpoints: Default::default() };
        let entry = |label: &str, kind| Entry { label: label.into(), group: VEHICLES_GROUP, kind, lift: 0.0, rest: Quat::IDENTITY, model: model() };
        let list = [entry("Attack chopper", Kind::Vehicle(CHOPPER)), entry("Transport chopper", Kind::Vehicle(TRANSPORT)),
                    entry("exp-chopper-add", Kind::Ale(1))];
        assert_eq!(find_entry(&list, "attack"), Some(0));
        assert_eq!(find_entry(&list, "transport"), Some(1));
        assert_eq!(find_entry(&list, "attack chopper"), Some(0));
        assert_eq!(find_entry(&list, "transport chopper"), Some(1));
    }

    /// A turret's team button is the fifth, after the copy's four; the other side of the level
    /// placements' (hostile) team is the squad's own and back, and the note says what each means.
    #[test]
    fn a_turret_has_a_team_button_and_two_sides() {
        assert_eq!(copy_buttons().len(), FIFTH_BUTTON);
        assert_eq!((other_side(ENEMY_TEAM), other_side(0)), (0, ENEMY_TEAM));
        assert_eq!(other_side(other_side(ENEMY_TEAM)), ENEMY_TEAM);
        assert!(team_note(ENEMY_TEAM).starts_with("enemy") && team_note(0).starts_with("friend"));
        assert_eq!(team_note(3), "team 3");
        // (BF_TEST_PLACE's seventh value is read as BF_TEST_NPC's team word is)
        assert_eq!((team_of("friend"), team_of("Enemy"), team_of("1"), team_of("10"), team_of("foe")), (Some(0), Some(ENEMY_TEAM), Some(1), None, None));
    }

    /// An effect is put Once or Stays (#691): the three effect kinds have the fifth button, which says
    /// which (lit for Stays); a map file's effect type is the effects group's if it has it; and each line
    /// of the note at its longest (the most air, the crosshair's word) keeps to the panel's width, so the
    /// note stays three lines.
    #[test]
    fn an_effect_is_put_once_or_stays() {
        assert!(Kind::Effect(1).is_effect() && Kind::Body(1).is_effect() && Kind::Ale(1).is_effect());
        assert!(!Kind::Breakable(1).is_effect() && !Kind::Turret(1).is_effect() && !Kind::Effect(1).is_turret());
        assert_eq!((stays_button(false).text, stays_button(true).text), ("Once (J)".to_string(), "Stays (J)".to_string()));
        assert!(stays_button(true).on && !stays_button(false).on);
        assert_eq!(effect_type_kind(EFFECTS[1].1), Kind::Body(EFFECTS[1].1));
        assert_eq!(effect_type_kind(0x1a25_6542), Kind::Effect(0x1a25_6542));
        assert!(!drops(Kind::Effect(1)));
        for l in [stays_note(true).to_string(), stays_note(false).to_string(), stays_how(Some(AIR_RANGE.1), "the crosshair"),
                  stays_how(None, "the crosshair"), "a click: started once at the crosshair".to_string()] {
            assert_eq!(super::super::editor_screen::note_line(&l), l);
        }
    }

    /// J is the next turret's team while the object menu has one picked (#538): the NPC keys leave
    /// it out then, and keep ; and ' (and J itself with no turret picked).
    #[test]
    fn j_is_the_turrets_team_while_one_is_picked() {
        let mut keys = ButtonInput::<KeyCode>::default();
        [KeyCode::KeyJ, KeyCode::Semicolon, FOLLOW_KEY].iter().for_each(|&k| keys.press(k));
        let names = |pick| npc_keys_outside_menu(&keys, pick).iter().map(|h| format!("{h:?}")).collect::<Vec<_>>();
        assert_eq!(names(false), ["Team(Aim, None)", "Fight(Aim)", "Follow(Aim, None)"]);
        assert_eq!(names(true), ["Fight(Aim)", "Follow(Aim, None)"]);
    }

    /// The NPC menu's pick: the predefined squads before the types, as the squad menu's list has
    /// them (`testsquad.rs`), in play and in the map editor; a pick past the list is none.
    #[test]
    fn the_npc_menus_squads_stand_before_the_types() {
        use super::super::testsquad::{row, Row};
        let mut tools = Tools { npc_pick: Row::Type(1), ..Tools::default() };
        // (the type's row, after six squads)
        assert_eq!(tools.npc_row(6, 3), Some(7));
        assert_eq!(tools.npc_picked(6, 3), Some(Row::Type(1)));
        tools.npc_pick = Row::Squad(2);
        assert_eq!(tools.npc_row(6, 3), Some(2));
        assert_eq!(tools.npc_picked(6, 3), Some(Row::Squad(2)));
        assert_eq!(row(8, 6), Row::Type(2));
        // (a pick past the list: none, as when a map has fewer types than the pick's own)
        tools.npc_pick = Row::Type(3);
        assert_eq!(tools.npc_row(6, 3), None);
        assert_eq!(tools.npc_picked(6, 3), None);
        tools.npc_pick = Row::Squad(6);
        assert_eq!(tools.npc_picked(6, 3), None);
    }

    /// The lines `text` takes in the tool panel: a greedy word wrap at 58 columns (36% of a
    /// 1280-wide window less the padding, at the 13-point font: play_testsquad.rs tests'
    /// PANEL_LINES and PANEL_COLUMNS).
    fn panel_lines(text: &str) -> usize {
        const COLUMNS: usize = 58;
        text.trim_end().split('\n').map(|line| {
            let (mut rows, mut width) = (1, 0);
            for (i, word) in line.split(' ').enumerate() {
                let (len, gap) = (word.chars().count(), usize::from(i > 0));
                if width > 0 && width + gap + len > COLUMNS {
                    rows += 1;
                    width = len;
                } else {
                    width += gap + len;
                }
            }
            rows
        }).sum()
    }

    /// The NPC menu's panel in play ends above the HUD's item box in its worst state: nineteen squads
    /// with long names and long type labels (the window of nine rows with both headings, a label
    /// at 58 columns), the longest squad's name picked (its members on two lines, the click line
    /// wrapped) and the free camera's block above it (5 lines and the blank between): the panel's
    /// budget is 26 lines (play_testsquad.rs PANEL_LINES), so the NPC menu's own text may take 20.
    #[test]
    fn the_npc_menus_panel_in_play_ends_above_the_item_box() {
        use super::super::testsquad::{Preset, Row};
        let names = ["Feral Hunting Pack", "Ferguson Platoon"];
        let squads: Vec<Preset> = (0..19).map(|i| Preset {
            name: names[i % 2].into(), place: "mp_common/sdm_feral".into(), library: "sdm_feral".into(), aliases: vec![],
            slots: [Some(1), Some(1), Some(1), Some(1)], guns: [None; SQUAD], picture: 0,
        }).collect();
        // (the longest labels the test map's list can have: a name, its place, its HP and a key)
        let types: Vec<(String, u32)> = (0..128).map(|i| (format!("Shrike Soldier (mp_common/sdm_shrike, 50 hp) h_0571d3{i:02}"), i)).collect();
        let short = |_: u32| "Outcast Shaman".to_string();
        let picks = (0..squads.len()).map(Row::Squad).chain([Row::Type(0), Row::Type(5), Row::Type(127)]);
        let (mut worst, mut states) = (0, 0);
        for pick in picks {
            let tools = Tools { npc_pick: pick, ..Tools::default() };
            let text = npc_panel_text(&tools, &types, &squads, &short, 4);
            let lines = panel_lines(&text);
            assert!(lines <= 20, "{lines} lines with {pick:?} (20 + the free camera's 6 = 26 at most):\n{text}");
            (worst, states) = (worst.max(lines), states + 1);
        }
        // (the fixture reaches the budget: the worst case is a squad picked at the end of the list)
        println!("the worst of {states} NPC menu states takes {worst} of 20 lines");
        assert_eq!(worst, 20, "the worst of {states} states takes {worst} lines");
    }
}
