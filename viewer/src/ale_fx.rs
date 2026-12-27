//! A runtime for the game's ALE particle effects (`Game::effects`, common/effects-common.ale),
//! driven by the nodes' own parameters: the power-ups' spinning icons, the slide puff.
//!
//! Each effect pairs emitters with appearances (see `bf::ale`):
//!  emitter     lifespan (s; huge = forever), transform (offset and turn of its frame), initial
//!              particles, rate (/s), particle life (s), speed (m/s); its shape by class:
//!              cube (width / height / depth, spread about +y), cone (radius and spread about
//!              +y), sphere (radius, outward)
//!  appearance  colour, alpha, size, width factor, aspect and rotation over a particle's life;
//!              a texture, its blend (D3DBLEND src, dest: a dest of ONE added to the picture,
//!              5,2 by its alpha, 2,2 and 3,2 whatever their alpha, 3,2 by its own colour; the
//!              rest blended by their alpha, 5,6), and how its quad is turned, as the game's
//!              particle vertex shader 0x3b8bf8 builds it (#286): by its facing type (FACING: its
//!              particle space, the camera, square to its motion or along it), faded near
//!              edge-on where it's flagged AngleFadeOut (ANGLE_FADE_GONE) and stretched back by a
//!              game frame's move where it's motion-blurred (MOTION_BLUR).
//! Curves with keys run on the emitter's time in seconds (flagged ones repeat); per-particle
//! floats run over the particle's life (0-1). An emitter flagged "attached" (h_e2999ffd: the
//! projectiles' bolts) keeps its particles in its own frame, so they travel with it; one with no
//! rate and no initial count fires a single particle when it starts (the guns' tracer).
//! Two appearances are drawn: the basic one (class h_111035aa, a quad per particle)
//! and the beam (class h_1f55f13e: a ribbon through the emitter's live particles in the order
//! they were born, facing the camera; its own colour h_048767e8, alpha h_04fc9016 and width
//! h_fba203b8 over a particle's life, texture h_1ba23359, blend h_1506eb6c): the cutter's
//! trail, the sniper's beam.
//!
//! A "light_" effect (an effect type's light-effect: light_explosion, light_phosphor ...) lights
//! the scene instead of drawing, as ONE point light for the whole effect (`EffectLamps`,
//! `effect_lights`): the game's light effect drives a single light-object per effect object (a
//! level's light linked to the effect object by `<parent Type="1">` binds to it as it's made,
//! 0x14f370 -> FUN_0021c1c0 -> FUN_0021d040; an effect type that lists a light object type in
//! h_f8c6a8b4 makes its own, FUN_00219d00: h_09020c30, a point light of range 10, for the Therm
//! Sweeper's muzzle and explosion), and each update (FUN_0021d270) asks the effect's first
//! appearance for its value (the appearance's vtable +0xd0, 0x2a1220): the place of its NEWEST
//! particle (new ones are linked at the tail of the list, 0x2a2710, and the value is read from
//! the tail), its Size curve there as the light's range and its Color curve as its colour, both
//! at that particle's age / life. Not its alpha, and not the size again as a strength: the colour
//! (0-1 a channel) is all the lamp has, and it adds at most that to a surface at the lamp itself
//! (`level_scene::lamp_attenuation`). The lamp is lit only above range 0.1 and a colour of
//! squared length 0.000361 (`lamp_lit`); with no particle alive it's out. Before #272 each
//! particle was a point light of its own, 1 / d^2, at colour x alpha x size x 30000 lumens (a fit
//! to the old DNA effect's light), several overlapping ones for a fire: whatever stood near
//! them burnt to a flat disc. The light goes as its effect object does, as the particles do
//! here: `TakenAway`, `AleEffect::active`, #308.
//!
//! The level's placed effect objects (`spawn_placed_effects`, #258: the tutorial's flies,
//! butterflies and lava embers, other levels' fires, torches and dust storms) run from the
//! level's start, compiled with the game's particle rules plus two read from its code for them
//! (`Compiled::placed`): particles start across their emitter's box (CUBE_REACH) and their
//! turbulence fields push them about (CLASS_TURBULENCE). A camera-attached one is kept at the
//! camera (`FollowCamera`).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use bevy::{
    asset::RenderAssetUsages,
    math::{Affine2, Affine3A},
    pbr::NotShadowCaster,
    prelude::*,
    render::{render_resource::TextureFormat, view::VisibilitySystems},
};

use crate::bf::ale::Node;
use crate::bf::character::{Address, Game};
use crate::bf::hash::h;
use crate::level_scene::{lamp_light, lamp_lit};
use crate::scene::mip_image;

// emitter parameters
const LIFESPAN: u32 = 0xF27F_DE7D;
/// A lifespan over this many seconds is an emitter that never finishes, as far as a play session
/// goes (`Compiled::endless`). The demo's own threshold, the one `Compiled::duration` has always
/// used; the libraries' emitters (816 by name, counted over every level's) fall well either side
/// of it: 613 run 20 s or less and 14 run 30-100 s, while 189 run 120 s or more (one at 120 s,
/// 19 from 3000 s to 1e6 s, the rest 1e6 to 1e13 s: the ambient and fire emitters' 1e10, the
/// farcast pad's 1e13). The demo's one-shot runs stop an emitter at its lifespan
/// (`AleEffect::once`, `emit`), which for these is never.
const ENDLESS_LIFESPAN: f32 = 100.0;
const TRANSFORM: u32 = 0xE13A_59A1;
const INITIAL: u32 = 0x0F9A_9D52;
/// For an emitter with no rate and no initial count, read at its start as a burst:
/// exp-lrg-flash's 4.1 (the recording's first flash frame is a wide haze, not one flare). Only
/// for the grenades' effects (`Compiled::recorded`): elsewhere it's a curve over the emitter's
/// time on ~40 emitters (laser hit rings, tracers ...), more likely an emit count; those keep
/// one particle. (It is Freelancer's Emitter_EmitCount: its hash is the game's hash of that
/// name. Keyed over the emitter's time on smoke-grenade-flsh - 9 keys of 10.6-13.7 over
/// 0.09-0.98 s - where the Gas recording's flash flickers for ~1 s; the demo's is the one
/// burst. The game emits each key once, when its emitter's time passes it (FUN_00065800,
/// `game_count`): so the effects compiled with `Compiled::counted` read it, the Sonic's
/// sonic_grenade.emt among them (GAME_BLASTS); exp-lrg-flash and smoke-grenade-flsh keep the
/// burst they were checked with.)
const BURST: u32 = 0xE722_1F95;
/// The grenades' blast effects drawn under the game's particle rules (`Compiled::blast`): their
/// count (FUN_00065800, `game_count`), shapes (SHAPE), spawn (the cone 0x2aa190, FxCubeEmitter
/// 0x2b17c0, `Compiled::game_spawn`) and air fields (0x2aa800 / 0x2aa8f0, AIR_RATE), all read
/// from the code (#109). Not their distance LOD: play_grenade.rs spawns a blast with no LOD
/// sphere (`AleEffect::lod_sphere`), so its LOD stays 1, near, at any distance and the LOD
/// curves take nothing off; passing the effect type's bounds is a follow-up.
/// The Sonic's grenade_sonic, checked against its recording (todo/reference/Sonic Grenade.mp4,
/// T2 from frame 449; grenades/sonic-grenade.md): sonic_grenade.emt's two emit-count keys make
/// 27 particles in the first
/// game frame (the dome, thrown 0.7-76 degrees off the vertical) and 38 at 0.30 s, when the
/// spread has opened to 90: the ring, a band of quads standing round the blast, square to their
/// way out (facing 2), as the recording's thin band sweeping over the ground with a dark middle;
/// sonic_grenade_flash.emt one godray a game frame for its 0.5 s (15), thrown 26-83 degrees off
/// the vertical, each standing on its particle along its way out (facing 3, shape 3): the
/// recording's shafts leaning out of the blast, several at once (T1, T3; T2 shows two or three
/// clearly). Before, the demo read the emit-count keys as a burst and then a rate (28 and ~11
/// more: the ring a haze of the dome's last quads) and stood the godrays up about the world's up
/// (~22 of them, a row of broad pale columns), two fits to this recording; and left the air
/// field off. The other grenades keep the rules they were checked with (`Compiled::recorded`).
const GAME_BLASTS: [&str; 1] = ["grenade_sonic"];
/// The effects whose particles start where the game's spawn for their emitter's shape puts them
/// (`Compiled::spawned`, `game_spawn`), under the rules of the effect object as the code makes it
/// (`load_recorded_facing`: the game's count and shapes; the skills' spawns, play_effects.rs
/// `Rules::Game`): the Phase's `seerez` (#206, effect type h_e6c5afd7), whose cone seerez_Cone.emt
/// starts its particles 4.26-4.90 m out at its start (the cone's spawn 0x2aa190: MinRadius + r x
/// (MaxRadius - MinRadius), r in [-1, 1), with 4.58 and 4.90) and flies them in at 11.9 m/s, slower
/// and from nearer over its 0.5 s, so they gather on the Seer in a white-blue flare and turn into a
/// purple haze through him, as #206 take01 shows it from both views. Started at the emitter, as
/// Reloaded's own reading starts an unattached cone's, they flew out from his root along the ground.
/// The match is by the effect's name, so every `seerez` compiled under these rules takes the spawn,
/// not the Phase's alone: the campaign's spawn-trigger copies of a `seerez` object (play_triggers.rs
/// `spawn_copy`: 97 on m02_a, m02_b, m02_c, m04_a, m04_c, m05_d, m07_a, m07_b and m07_c, m02_a's
/// h_097939ae copying h_f6f2edf5 among them) and BF_TEST_EFFECT's and the editor's. Probably more
/// faithful there too, as 0x2aa190 is the game's spawn for every cone, but not compared with a
/// campaign take. A level's placed `seerez` (`load_placed`) had the game's spawn already, and every
/// other effect keeps the rules it was checked with.
const GAME_SPAWNS: [&str; 1] = ["seerez"];
/// Emitter_Frequency (the emitter node's +0x30): particles per second.
const RATE: u32 = 0x023C_350C;
/// Emitter_LODCurve (the emitter node's +0x48): a float animation over the effect's distance
/// LOD (0-1) that scales each batch's count before it's cut to a whole number (FUN_00065800 at
/// 0x659ed-0x65a12). Read for the effects compiled with `Compiled::counted`.
const EMIT_LOD: u32 = 0xFE07_7E05;
/// Appearance_LODCurve (the appearance's +0x3c): the particle's size is Scale x this at the
/// effect's LOD (the appearance's bounds code at 0x2a12f0 reads both). 1 on the Therm Sweeper's
/// effects. Read for the effects compiled with `Compiled::counted`.
const APP_LOD: u32 = 0x0C53_B008;
/// An effect object's distance LOD (the render cull FUN_000e7850 -> FUN_00156050): d = tan(FOV
/// / 2) x the camera's distance past the effect type's bounding sphere (FUN_00219ed0: centre
/// h_e99750a9 in the effect's frame, radius h_1ab09530); LOD 1 up to LOD_NEAR, falling to 0 at
/// LOD_FAR. This is tan(35 degrees): the game camera's 70-degree field of view (its +0xc8, set
/// at 0x6bc09), whatever the demo's view is.
const LOD_TAN: f32 = 0.700_207_5;
/// The effect LOD's near distance (m): 10.0 at 0x3a4fdc (0x2194d0), x (2 - w) / 2 for the
/// world's load w (0x3bc720, which FUN_000d9090 writes: 0 in multiplayer, varying in the
/// campaign) and x 1 for one view (world+0xc74). The demo takes w = 0 everywhere, its
/// assumption: the factor is 1.
const LOD_NEAR: f32 = 10.0;
/// The far one (m): 60.0 at 0x3a2220 (0x2194e0), x the same.
const LOD_FAR: f32 = 60.0;
/// The game's frame (s): it runs at 30 a second (#73 spec: each game frame shows on two video
/// frames; play_shots' TICK). A counted effect's emitters update once a game frame, whatever
/// the demo's frame rate (`game_count`): FUN_00065800 cuts each update's count to a whole
/// number, so stepped once a render frame the count changed with the frame rate (exp-rocket-fire
/// made 1 particle at 15 and 60 fps where 30 gives 2, the shrapnel 47 to 29 from 15 to 144 fps).
const GAME_FRAME: f32 = 1.0 / 30.0;
const LIFE: u32 = 0x0A63_5880;
const SPEED: u32 = 0x0AB1_80C5;
/// CubeEmitter_Width / Height / Depth (the case-kept hashes of Freelancer's names; both cube
/// classes' updates read them, 0x64d60 and 0x2b16f0).
const CUBE: [u32; 3] = [0xFD22_A11C, 0xEFB0_F8CF, 0x14B7_4EB2];
/// CubeEmitter_MinSpread / MaxSpread, degrees from the emitter's +y (0x64d60, 0x2b16f0).
const CUBE_SPREAD: [u32; 2] = [0xE282_006B, 0x08C7_217F];
/// ConeEmitter_MinRadius / MaxRadius (the cone node's +0x4c / +0x50 by its getter 0x2a9ea0).
const CONE_RADIUS: [u32; 2] = [0x1C73_D16B, 0xF636_F07F];
/// ConeEmitter_MinSpread / MaxSpread, degrees from the emitter's +y (its +0x54 / +0x58).
const CONE_SPREAD: [u32; 2] = [0x100E_7F55, 0xFA4B_5E41];
/// SphereEmitter_MinRadius / MaxRadius (the sphere node's +0x4c / +0x50 by its getter 0x2a8860).
const SPHERE_RADIUS: [u32; 2] = [0xF231_FF60, 0x1874_DE74];
/// The cone emitter class (update 0x2aa0d0, spawn 0x2aa190).
const CLASS_CONE: u32 = 0xE1F4_0411;
/// The sphere emitter class (update 0x2a8a20, spawn 0x2a8a90).
const CLASS_SPHERE: u32 = 0xF940_F7F3;
/// Freelancer's FxCubeEmitter (the game's hash of the name: xfly_cube.emt, xbfly.emt; 223 of the
/// library's emitters; its spawn 0x2b17c0). The demo draws it and the game's own cube class
/// (CLASS_CUBE) alike, except under the placed rules (see CUBE_REACH).
const CLASS_FX_CUBE: u32 = 0xE5D4_59DE;
/// The game's own cube emitter class (169 of the library's emitters, slava-fuzz.emt among them;
/// its spawn 0x64e30): its ATTACHED parameter is the box's OffsetHeight (see CUBE_REACH).
const CLASS_CUBE: u32 = 0xE0CA_2222;
/// h_e2999ffd: on the game's own cube emitters (CLASS_CUBE, the only class that has it: 31 of
/// 169 true) the parameter table at 0x40e394 names it CubeEmitter_OffsetHeight, and the spawn
/// (0x64ee2) runs the box's height from the emitter up when it's set. The demo reads it as
/// "attached" everywhere but under the placed rules, where no particle is attached (#168 is the
/// rest); where it's absent a bolt's flight effect goes by where the emitter hangs
/// (`Compiled::ride`).
const ATTACHED: u32 = 0xE299_9FFD;
/// How far a cube emitter's box reaches to either side of the emitter, in its Width, Height and
/// Depth (h_fd22a11c x, h_efb0f8cf y, h_14b74eb2 z), under the placed rules
/// (`Compiled::placed`) and a beam's (`Compiled::beam`; both `Compiled::game_spawn`), where every
/// particle starts in it: the spawn of each cube class draws
/// x, y and z from [-1, 1) times them (FxCubeEmitter 0x2b18a7-0x2b18ed, the node's +0x4c / +0x50
/// / +0x54 into the emitter's +0xf4 / +0xf8 / +0xfc at 0x2b16f0; the game's cube
/// 0x64f1a-0x6500f), [0, 2) for the height of a game cube with OffsetHeight (ATTACHED). So
/// xfly_cube.emt's flies start anywhere in 39 x 18 x 39 m. Elsewhere the demo's box reaches half
/// as far ([-0.5, 0.5) of the sizes) and only attached particles start in it (#164). The spread
/// under the placed rules is the game's too: the polar angle from the emitter's +y is MinSpread
/// + r x (MaxSpread - MinSpread), r in [0, 1) for the game's cube (0x64e5c-0x64e9a) and [-1, 1)
/// for FxCubeEmitter (0x2b17c3-0x2b1832, the node's +0x58 / +0x5c), so xfly's 55.6-90 degrees
/// open to 21.2-90.
const CUBE_REACH: f32 = 1.0;
/// Freelancer's FxTurbulenceField (the game's hash of the name; 98 of the library's nodes: the
/// flies' xfly_turb.fld, the butterflies' xbfly_turb.fld, the Energy's stun_beam_s.turb). Run
/// for the placed effects (`Compiled::placed`), as the game's code does it: once an update with
/// that update's dt (0x2a9440), each of the field's particles pulls its velocity toward a new
/// random one, a random direction (three draws in [-1, 1) normalised, 0x2a8ce0) times a random
/// r in [-1, 1) times TURB_MAGNITUDE (m/s), by dt x TURB_APPROACH x TURB_RATE of the way, at most
/// all of it (0x2a9590). xfly's 96.8 and 0.73 pull ~10% of the way each 30th of a second, which
/// keeps the flies darting about at ~13 m/s (the root mean square, measured in the demo) and
/// changing their way within a few tenths of a second. take03's and take08's flies change their
/// way as often but cross the picture about half as fast (3-6 m/s at the distances their size
/// on screen gives): not settled. Every other effect leaves them off (#101).
const CLASS_TURBULENCE: u32 = 0x0B72_EA10;
/// TurbulenceField_Magnitude (the node's +0x34; the game's hash of Freelancer's name).
const TURB_MAGNITUDE: u32 = 0x1CEA_C6D1;
/// TurbulenceField_Approach (the node's +0x30).
const TURB_APPROACH: u32 = 0x1B97_0B9A;
/// The turbulence's pull per second for an Approach of 1: 4.0 (0x3a4fd0, read at 0x2a94a4).
const TURB_RATE: f32 = 4.0;
/// A node ref's flag (ALEffectLib's first word of a ref) for the builtin node h_ee223b51, the one
/// node the library doesn't hold: every trail's emitter hangs under it with its appearance at
/// the root (grenade_trail, mtrail, the exp-*-trail, plasma_bullet_trail, bio_bullet_*_trail,
/// cuttertrail_ribbon, the MIRV grenade's ribbon), while the bolts' heads hang at the root
/// (sonic_proj_can_bullet, plasma_bullet, bio_bullet_rifle) or under it with their appearance
/// (sonic_proj_rifle_bullet; the Seer fireball's ball and the MIRV and gravrider grenades'
/// flares beside their trails), as do the static hits (sonic_proj_can_hit). An emitter under it
/// whose appearance hangs at the root is read as the world: see `Compiled::ride`.
const WORLD_NODE_FLAG: u32 = 1;
/// A ref's parent when it has none (ALEffectLib).
const ROOT_PARENT: u32 = 0x8000;
/// GeneralApp_MotionBlur (the case-kept hash of the name at 0x403bc0; the appearance's +0x40 bit
/// 0): FUN_002a1a50 hands the particle vertex shader 0x3b8bf8 the flag and the update's step
/// (c144.x and .y, 0x2a1cc7-0x2a1cf9; the step is the appearance update's dt, +0xe4, set at
/// 0x2a17bf), and the shader moves each of the quad's corners that lies behind the particle's
/// axis (its offset . the axis < 0, instructions 64-69) back by the particle's velocity x that
/// step: the quad's trailing edge drawn where the particle was a game frame before. The quad
/// isn't turned for it (`Pair::blur`, `blur_edge`).
const MOTION_BLUR: u32 = 0xFE7C_2071;
/// The basic particle appearance (FxBasicAppearance: a quad per particle, turned by its facing
/// type, see FACING).
const CLASS_APPEARANCE: u32 = 0x1110_35AA;
/// The beam appearance (a ribbon through the particles) and its parameters.
const CLASS_BEAM: u32 = 0x1F55_F13E;
const BEAM_COLOR: u32 = 0x0487_67E8;
const BEAM_ALPHA: u32 = 0x04FC_9016;
const BEAM_WIDTH: u32 = 0xFBA2_03B8;
const BEAM_TEXTURE: u32 = 0x1BA2_3359;
const BEAM_BLEND: u32 = 0x1506_EB6C;
// appearance parameters
const COLOR: u32 = 0xF89C_93A4;
const ALPHA: u32 = 0xF8E7_645A;
const SIZE: u32 = 0x00FA_C601;
const WIDTH: u32 = 0x04B5_FC1B;
const ASPECT: u32 = 0x0DB2_CC8D;
const ROTATE: u32 = 0xF24D_7541;
/// GeneralApp_AngleFadeOut (the case-kept hash of the name at 0x403ba8; its setter 0x2a09f0, the
/// appearance's +0x40 bit 1): the quad fades out seen near edge-on (see ANGLE_FADE_GONE). The
/// demo read it as "perp" before #286, a quad lying flat in its emitter's frame: the game's draw
/// doesn't turn a quad by it (0x2a1de6 picks the shader's facing by FACING alone).
const ANGLE_FADE_OUT: u32 = 0x0D64_5074;
/// GeneralApp_ApplyParticleTransform (the case-kept hash of the name at 0x403ab8; the appearance's
/// +0x40 bit 3): a facing-0 quad is turned by its PARTICLE_TRANSFORM (FUN_002a1a50 tests the bit
/// at 0x2a1eb5: without it the shader's facing-0 axes are its particle space's own, FUN_002a2820
/// setting v8-v10 to x, y and z, 0x2a1f13).
const APPLY_PARTICLE_TRANSFORM: u32 = 0x0D36_E978;
/// GeneralApp_ParticleTransform (the case-kept hash of the name at 0x403a98; the appearance's
/// +0x50): a transform read at the user parameter and the particle's age over its life (0-1),
/// whose 3 x 3's columns FUN_002a2850 hands the shader as a facing-0 quad's x, y and normal (v8,
/// v9, v10): once for the appearance when its nine curves are all constant (0x2a1ec5-0x2a1efe),
/// else per particle (read at 0x2a2024-0x2a203f, `call 0x2a2850` at 0x2a204d). The liquids'
/// rings (env_xl_*_rip, env_xl_wadering) are turned 90 degrees about x by it, so they lie on the
/// surface.
const PARTICLE_TRANSFORM: u32 = 0x1F2C_B4D7;
const TEXTURE: u32 = 0xF736_F94E;
/// The texture the liquids' rings draw (env_xl_projectile_ripple.app, env_xl_mdsplash_rip.app, env_xl_smsplash_rip.app, env_xl_wadering.app and
/// their env_il_*, splash_* and splash_acid_* siblings: common.tgz's ALE library). **It is not the liquids' alone**: 26 of that library's effects
/// have an appearance that draws it (`tools/ale_tool.py effects`), among them the bubbles of env_il_bubbles and env_il_raybubbles and the
/// appearances of powerup_spawn, teleport and tracer_snipe. A pair whose appearance draws it is flagged `Pair::ring`, which an effect run
/// `AleEffect::without_rings` leaves out (#650), so the flag means "draws white-ring.tga" and no more: use `without_rings` only on an effect
/// whose pairs with it are the rings to lose (the liquids' jet and clouds).
const RING_TEXTURE: &str = "white-ring.tga";
const BLEND: u32 = 0x1DAE_A8C0;
/// An animated texture's frame over a particle's life (0-1 of its frames). Read from the data's
/// values: a ramp (Exp5 on exp-lrg-add 0.61 -> 1.0, the fire puffs 0.21 -> 0.98, campfires 0 ->
/// 1) runs the flipbook over the particle's life; a constant above 0 (the muzzle flashes'
/// 0.60, exp-lrg-fire's 0.70) holds that one frame; a constant 0 (the shield icon's arcb)
/// leaves the texture playing at its own rate. An inference (Freelancer's TexFrame reads the
/// same way), applied to the grenades' effects only (`Compiled::recorded`): played at 30 fps
/// and wrapped, exp-lrg-add went back to its bright first frames half a second into the Frag's
/// blast, which the recording doesn't show. Other effects keep the 30 fps loop.
const TEX_FRAME: u32 = 0x1865_7E4A;
/// The pair an appearance without one (h_1daea8c0) is drawn with: SRCALPHA, ONE, the most common
/// (the demo's default; the appearance constructor's isn't read).
const BLEND_ADD: (u32, u32) = (5, 2);
/// The blend pair's numbers are the PC's D3DBLEND (src, dest): 2 ONE, 3 SRCCOLOR, 5 SRCALPHA, 6
/// INVSRCALPHA (0x2a6f00 turns them into the console's through the table at 0x4036b4: 1, 0x300,
/// 0x302, 0x303). 5,2 is on 518 appearances, 5,6 on 207. A dest of ONE adds the particle to the
/// picture whatever its source factor: 3,2 on 33 (the lava's eruptions slava-erupt*, its wading
/// rings and splashes env_sl_*, the teleport and ion beams) and 2,2 on 13 (slava-fuzz, the laser
/// hits). Drawn as alpha blends before #228, they were dark smudges (the tutorial's lava bursts,
/// slava-erupt-jet, came out as brown balls where take08 shows a bright fire column).
const D3DBLEND_ONE: u32 = 2;
/// D3DBLEND_SRCCOLOR: the particle's colour is its own factor (see `Source`).
const D3DBLEND_SRCCOLOR: u32 = 3;

/// Whether an appearance's blend pair adds it to the picture (its dest factor is ONE).
fn adds(blend: (u32, u32)) -> bool {
    blend.1 == D3DBLEND_ONE
}

/// What an added appearance's source factor weighs its colour by. The console draws a particle as
/// the texel x its vertex colour, with the texel's alpha x the vertex alpha beside it (pixel shader
/// 0x3b89e0, which FUN_0029f5d0 sets for any pair whose dest isn't INVSRCALPHA, then the pair as
/// it's stored); the vertex colour is the appearance's colour and the vertex alpha its alpha curve
/// (x the angle fade), never one folded into the other (FUN_002a1a50 packs them side by side, the
/// particle vertex shader 0x3b8bf8 passes the colour through). So the alpha curve fades a SRCALPHA
/// particle only: with ONE the particle adds texel x colour whatever its alpha, with SRCCOLOR
/// (texel x colour) squared. take08's lava bursts (slava-erupt-jet, 3,2, alpha 0 at birth and at
/// most 0.59) show a bright fire column from their first frames, as that reading gives.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Source {
    /// SRCALPHA (5): weighed by its alpha (the alpha curve x the texel's); the blended pairs too
    Alpha,
    /// ONE (2): its colour as it is
    One,
    /// SRCCOLOR (3): its colour by itself
    Colour,
}

impl Source {
    /// The source factor of an added appearance's blend pair (`adds`); any other than ONE and
    /// SRCCOLOR is drawn by its alpha.
    fn of(blend: (u32, u32)) -> Source {
        match blend.0 {
            D3DBLEND_ONE => Source::One,
            D3DBLEND_SRCCOLOR => Source::Colour,
            _ => Source::Alpha,
        }
    }
}
/// The effect appearance (class h_0ec77ea0): each particle of its emitter carries an effect of
/// its own, named by h_0ec7a290 (stun_grenade_master's node "stun_grenade_master" -> the
/// effect "stun_grenade": the Energy grenade's bolts). Only for the grenades' effects
/// (`Compiled::recorded`); the library has other effect appearances, unchecked.
const CLASS_SPAWNER: u32 = 0x0EC7_7EA0;
const SPAWN_EFFECT: u32 = 0x0EC7_A290;
/// The missing emitters given a stand-in (`missing_emitter`): stun_grenade_master's
/// h_ed10c55f (stun_grenade_init.app) and h_f48dc74d (stun_grenade_init#1.app).
const STAND_IN_EMITTERS: [u32; 2] = [0xED10_C55F, 0xF48D_C74D];

/// GeneralApp_FacingType (the case-kept hash of the name at 0x403b54; the appearance's +0x44):
/// how the game turns a particle's quad, for every effect (#286). The appearance's draw
/// FUN_002a1a50 hands the particle vertex shader 0x3b8bf8 a one-hot selector for it (0x2a1de6:
/// the table at 0x390ce8, hardware constant 141), whatever its AngleFadeOut says, and the shader
/// (read with xemu's field layout) builds the quad's width axis x, height axis y and normal n by
/// it, in the particle's space (`Facing`). That space is the game's appearance frame (the draw
/// works the eye and the camera into it from the appearance's +0x48, 0x2a1aa3-0x2a1b1a); the
/// demo's stand-in for it, the effect's turn when the particle is born times the appearance
/// transform's turn then (`AleParticle::space`), is a guess, as where +0x48 is written isn't
/// traced:
///  0  its particle space's own axes, turned by GeneralApp_ParticleTransform over its life where
///     ApplyParticleTransform is set (v8-v10, see PARTICLE_TRANSFORM): the liquids' rings and the
///     rain's (env_xl_*_rip, xwater_ring), the L-Shots' tracer_snipe_orient;
///  1  the camera: x its right, y its up, n along its view (c146, c147: a billboard);
///  2  square to the particle's motion: n its axis (`axis`), y its side (`side`), x = side x axis:
///     the dome of the Sonic, the power-ups' flares, the Rails' and L-Shots' rings, the teleport
///     rings;
///  3  along the motion and turned about it to face the eye (Freelancer's "rect"): y the axis, x
///     = axis x (eye - particle) normalised, n = axis x x: the Frag's and the Therm Sweeper's
///     fireballs (exp-lrg-add, exp-rocket-add), every .rect spark, the tracer's streak.
/// Then turned in that plane by the appearance's Rotate r (radians: the shader wraps r / 2 pi +
/// 0.5 to [0, 1), c137 = (pi, 0.5, 2 pi, 1 / 2 pi), and takes sine and cosine by c138 / c139's
/// series): x' = x cos r - y sin r, y' = x sin r + y cos r, so a growing Rotate turns a
/// billboard clockwise on the screen. And sized: a shape vertex (vx, vy) lands at the particle +
/// vx Scale ScaleX x' + vy Scale ScaleY y' (instructions 46-62). No other turn: the particle
/// has no roll of its own (its record holds place, velocity, age, life and the two axes, 0x2a27b0),
/// so the demo's random roll on its billboards is gone. The axis is the velocity normalised, set
/// as the particle is made (0x2a155f-0x2a1606) and, for facings 2 and 3, again each update while
/// it moves (0x2a1934-0x2a1990; 0 and 1 keep the first); +z of its particle space for one born
/// still (0x2a1768). Before #286 the demo drew AngleFadeOut quads flat across their emitter's y
/// ("perp"), with exceptions fitted to single recordings (outward-facing ones from fast sphere
/// emitters and the Sonic's cone, streaked sparks, upright godrays - the last kept until #109),
/// and facing 3 only in some effects.
const FACING: u32 = 0xE354_2300;
/// The squared speed (m2/s2) above which a particle's axis follows its velocity: 1.42e-14
/// (0x3a5150, read at 0x2a1586 and 0x2a1953); at or below it the axis stays as it was (+z of the
/// particle space for one born so).
const MOVING: f32 = 1.421_085_5e-14;
/// A new particle's side (`side`, facing 2's height axis) starts as its particle space's x when
/// its axis's y in that space is above this (0.95, 0x3a51d0, compared at 0x2a160c), else its y;
/// then it's made square to the axis.
const SIDE_UP: f32 = 0.95;
/// The side is made square to the axis (minus its share along it, normalised) only when that
/// share's size is above this: 0.01745 (0x3a51cc, about sin 1 degree; at 0x2a1676 for a new
/// particle, 0x2a19ae each update of a facing-2 or -3 one), so a side already square is left be.
const SIDE_SQUARE: f32 = 0.01745;
/// GeneralApp_AngleFadeOut's fade (#287, every effect since #286), as the particle vertex shader
/// 0x3b8bf8 draws it (instructions 64-91): its alpha x clamp((|cos| - ANGLE_FADE_GONE) x
/// ANGLE_FADE_SCALE, 0, 1) squared, for the cosine between the facing's normal (`Facing::n`, not
/// turned by Rotate) and the way from the particle to the eye. FUN_002a1a50 sets the two
/// constants at 0x2a1c9d when the appearance's flag (its node +0x40 bit 1) is set: 0.0872
/// (0x3db27eb6, cos 85 degrees) and 3.9237 (0x407b1d2a, 1 / (cos 70 - cos 85)); otherwise -1 and
/// 1, which never fade. So a quad is whole seen more than 20 degrees off edge-on and gone within
/// 5: the Rails' rings (rgun_perp_s.app) from the side, as #287 take05 shows them (a few short
/// ticks near the beam's ends, where the view isn't square to it); a facing-3 quad seen along its
/// motion. It's the vertex alpha's, which only a source factor of SRCALPHA reads (`Source`): an
/// added ONE or SRCCOLOR quad doesn't fade (`Pair::fade`). Drawn per particle in FADE_STEPS
/// (`AleAssets::quads`).
const ANGLE_FADE_GONE: f32 = 0.0872;
/// The angle fade's scale (see ANGLE_FADE_GONE).
const ANGLE_FADE_SCALE: f32 = 3.9237;
/// The beams emitted by the game's count and clock (`Compiled::counted`, #287): the Rails' rings
/// and side arcs (rgun_perp_s, which holds both emitters; the RVR's and the CLVR's flight
/// effect), checked against #287 take05 (the side view: the arcs start 3.3 m out in their first
/// game frame, the rings strewn over the cube's 14.2 m) and #67 take06 f019 (the rings' first
/// frame: a few spread from the gun to the reticle). Not the Rails' ribbon, rgun_beam: under the
/// game's count its first batch, three points spread back 2/3 of its emitter's first 13.9 m move
/// at most, would start it 4.6 m out, where take05 f011 shows the blue ribbon from the muzzle (how
/// the beam appearance h_1f55f13e joins its ribbon, and from where, isn't traced). Nor the other
/// guns' tracers and trails (tracer, tracer_snipe): the game's count gives the MK's tracer.emt
/// eight streaks in its first update (its four emit-count keys) where the demo's draws one, and
/// none was checked against a take with it.
const GAME_COUNT_BEAMS: [&str; 1] = ["rgun_perp_s"];
/// The steps the angle fade is drawn in (the demo's): a faded quad takes the quad mesh whose
/// vertices' alpha is its fade rounded to 1 / FADE_STEPS (`AleAssets::quads`), which the
/// particle materials multiply in (bevy's vertex colours), so the materials stay shared per life
/// step; under half a step it isn't drawn. The shader's fade is per particle too (it's taken
/// from the particle's middle, not each corner: c145 - v1, instruction 65).
const FADE_STEPS: usize = 32;
/// GeneralApp_ShapeType (the appearance's +0x48): which of the game's particle shapes the quad
/// is. The table at 0x402a4c lists them (FUN_002b1bb0 registers each with FUN_002b1bf0, into
/// 0x443658; the appearance's draw picks its own at 0x2a1a7e), each a vertex list scaled by the
/// particle's Scale x ScaleX / ScaleY: 1, a triangle round a circle of radius 1; 2, a quad from -1
/// to +1 (twice its Scale across: 411 of the library's appearances); 3, a quad standing on the
/// particle, x -0.5..0.5 and y 0..1 (89); 4, a 12-point shape; 5, a quad from -0.5 to 0.5 (its
/// Scale across: 284, the muzzle flashes and the hit dust among them). The demo draws every quad
/// as a 5; the effects compiled with `Compiled::shapes` draw 2 twice as big and 3 standing on its
/// particle (1 and 4 stay quads).
const SHAPE: u32 = 0x17D4_5550;
/// Air fields, linked to an appearance by the effect's pair list (appearance -> field, as
/// Freelancer's ALE links them; FxAirField, AirField_Magnitude and AirField_Approach are the
/// game's hashes of Freelancer's names). One pulls its particles' velocity toward a wind of
/// Magnitude m/s along the field's +y (turned by its transform's rotation over the effect's
/// time), Approach of the way once each 1/APPROACH_FPS s.
///
/// Run only for the fields in AIR_FIELDS, the ones checked against a recording, and those of the
/// effects compiled with `Compiled::blast`, which run as the game's code does (AIR_RATE: the
/// Sonic's sonic_grenade_air.fld); every other field (the Frag's exp-lrg-air, the gravity fields
/// FxGravityField h_e644c021 of the shrapnels and exp-lrg-dirt, turbulence fields
/// FxTurbulenceField h_0b72ea10) is left off until checked against its own capture (#101).
/// Not done: a field node's own life (h_f27fde7d: gas-grenade.fld's 12 s) is ignored, the field
/// runs as long as its particles do; the wind is in the world's frame (the blasts are placed
/// upright, and a trail's spinning grenade would spin it), while an attached particle's
/// velocity is in its effect's frame - no attached particle has an allowed field yet.
const CLASS_AIR_FIELD: u32 = 0xE625_323F;
/// The game's kill field (class h_027b6cd9: its constructor 0x661e0, its parameters h_09df410d and
/// h_1bf425dd at +0x30 / +0x34, 10 m each, the table's KillField_Width and KillField_Height, which
/// its test doesn't read). Its update (0x664c0) takes its plane from its place: the point its
/// translation, the normal its frame's +y; its test (0x66650) kills a particle on the plane's far
/// side (behind the normal) and one that crosses the plane within the step, where it crosses.
/// Its transform is read at the effect's user parameter and time (`Node::transform_at`): the
/// beams' fields are turned 90 degrees about x, their normal back along the ray, and carried out
/// along it by the user parameter (tracer.fld: 0 m at 0, 200 m at 1). Run only for the effects
/// compiled with `Compiled::beam`.
const CLASS_KILL_FIELD: u32 = 0x027B_6CD9;
const AIR_MAGNITUDE: u32 = 0xE5E3_524C;
const AIR_APPROACH: u32 = 0x1042_3CEB;
/// The air fields that run (node names): the Gas cloud's two (gas-grenade.fld: a wind of about
/// +-1 m/s swinging round; gas-grenade2.fld: 0.26 m/s up; checked against the Gas recording)
/// and grenade_trail_rise (0.8 m/s up: the tester saw the trail rise the right way, thinner and
/// more vertical than the recordings' - left on, a partial match); the Therm Sweeper's trail's
/// mtrail-rise (0.3 m/s up, Approach 1) and mtrail-rise#1 (1.0 m/s up, Approach 1.66, taken as
/// 1): they hold the puffs where they're born, slowly rising, instead of their cones' 0.9 and
/// 14.5 m/s back along the missile's way, as take21's side view shows them (a cloud round the
/// missile from 0.1 s, then a line of puffs it leaves behind; flying back they passed the holder).
const AIR_FIELDS: [&str; 5] = ["gas-grenade.fld#1.fld", "gas-grenade2.fld#1.fld", "grenade_trail_rise", "mtrail-rise", "mtrail-rise#1"];
/// How often an air field's Approach is applied (per second): once per 30 fps game frame. Not
/// in the data: fitted to the Gas recording, whose cloud is ~6 m wide and ~4 m tall and swallows
/// Tex although gas-grenade_Cone.emt#1.emt throws its puffs out at 4-6.5 m/s for 2.3-4.4 s.
/// Captured from 12 m (scratchpad gas76/fps*): at 60 every puff stopped within ~0.3 m, a
/// 6.5 x 4 m cloud of billboards all centred in Tex, who stood out in front of it; at 30 it's
/// ~6.5 x 5 m and veils him as the recording does; at 15, ~9 x 6 m; at 8, ~13 m. An inference.
/// (The game's own rule, AIR_RATE, is run for `Compiled::blast` only: these fields keep the fit
/// they were checked with.)
const APPROACH_FPS: f32 = 30.0;
/// An air field's pull, as the game's code runs it (FxAirField, class h_e625323f): its update
/// (0x2aa800) reads Approach (the node's +0x30 curve) and Magnitude (+0x34) at the field's time
/// and user parameter and keeps k = dt x Approach x AIR_RATE, at most 1 (4.0 at 0x3a4fd0, read at
/// 0x2aa864, the turbulence's TURB_RATE); the wind is Magnitude along the field's frame
/// (0x2aa890); each of its particles' velocity then goes k of the way to the wind (0x2aa8f0,
/// which the appearance's update runs on each live particle after the wind, 0x2a3c00-0x2a3c77;
/// 0x2aa940 the same on a list). Once a game frame, dt 1/30 s: sonic_grenade_air.fld's Approach
/// 0.80 -> 0.15 over 0.43 s takes 10.7% of the velocity a frame at the start, 2% from 0.43 s (a
/// drag: its wind is 0.004 m/s).
/// For the effects compiled with `Compiled::blast`.
const AIR_RATE: f32 = 4.0;
/// An upright streak: an appearance without AngleFadeOut or motion blur whose width factor
/// (WIDTH) stays under this part of its smallest height factor (ASPECT, counted as 1.0 at most)
/// all its life, with a constant Rotate: it rides its appearance transform's offset over its
/// life (`Pair::rise`). The one grenade appearance it picks out is
/// phosphor_grenade_init_spike.app (a camera billboard, facing 1, width 0.05 -> 0.30 of a size
/// that peaks at 5.9 m): the Light recording's tall thin vertical beam (lg 0413-0487,
/// 1181-1289). (It also kept that streak from the demo's random roll, which drew a fan of rays;
/// the game has no such roll, FACING, and since #286 no quad has it.) The threshold is the
/// demo's (the data has no flag for it); only for the grenades' effects (`Compiled::recorded`).
const UPRIGHT_WIDTH: f32 = 0.5;
/// Materials per appearance: its colour and alpha at this many points of a particle's life.
const STEPS: usize = 12;
/// Particles alive at once, over all effects but the level's placed ones and the map editor's
/// staying ones.
const MAX_PARTICLES: usize = 3000;
/// Particles alive at once, over the level's placed effects (`Compiled::placed`) and the map
/// editor's effects that stay (`AleEffect::stays`, #691), a budget of their own so they never
/// crowd out a fight's: m01_a's 65 (its torches, sconces and braziers) keep about 2000 alive, the
/// tutorial's 29 about 300 (bf_play, BF_MUTE / BF_BACKGROUND, 40 s). A map's staying fires and its
/// level's own placed effects share it, so many of them thin each other.
const MAX_PLACED_PARTICLES: usize = 4000;

/// One emitter and the appearance its particles take.
pub struct Pair {
    emitter: Node,
    app: Node,
    /// materials by life step, then by flipbook frame (one frame for a still texture)
    steps: Vec<Vec<Handle<StandardMaterial>>>,
    /// an animated texture's frames per second
    fps: f32,
    /// how the flipbook's frame is picked (see TEX_FRAME)
    frame: FrameMode,
    /// its GeneralApp_FacingType, 0-3 (see FACING; 1, the camera, where it has none)
    facing: u32,
    /// faded near edge-on (GeneralApp_AngleFadeOut, see ANGLE_FADE_GONE): flagged so and drawn by
    /// a source factor that reads the alpha (`Source::Alpha`)
    fade: bool,
    /// GeneralApp_MotionBlur (see MOTION_BLUR): its trailing edge drawn a game frame's move back
    blur: bool,
    /// a facing-0 quad turned by its GeneralApp_ParticleTransform over its life
    /// (APPLY_PARTICLE_TRANSFORM, PARTICLE_TRANSFORM)
    turned: bool,
    /// alpha-blended (its blend's dest isn't ONE: 5,6, the smoke cards), not added (see `adds`)
    blended: bool,
    /// the game's shape of its quad (see SHAPE): 2 or 3 where the effect is compiled with
    /// `Compiled::shapes`, else 5 (the demo's quad)
    shape: u32,
    /// particles stay in the emitter's frame (move with it)
    attached: bool,
    /// an upright streak (see UPRIGHT_WIDTH): it rises by its appearance
    /// transform's offset over its age in seconds, up to this time (the offset's last key: the
    /// spike's 0 -> 2.26 m up over 0.92 s). The offset read over the particle's age rather than
    /// the effect's time is an inference: over the effect's time (repeating every 0.92 s) the
    /// whole beam would rise and drop back once every 0.92 s, while the recording's beam top
    /// flickers by ~25% about every 0.3 s with no slow cycle (the Light recording, frames
    /// 1181-1289: the second flare's beam top under a still camera)
    rise: Option<f32>,
    /// a beam appearance: the ribbon's material (vertex colours carry colour x alpha)
    beam: Option<Handle<StandardMaterial>>,
    /// a "light_" effect's pair: its newest particle is the effect's point light (`EffectLamps`)
    light: bool,
    /// the fields its appearance is linked to (see CLASS_AIR_FIELD, CLASS_TURBULENCE)
    fields: Vec<Node>,
    /// an effect appearance's pair (CLASS_SPAWNER): the effect each particle carries
    child: Option<Arc<Compiled>>,
    /// the appearance draws RING_TEXTURE (white-ring.tga): the liquids' rings, but also other effects' pairs that draw it (env_il_bubbles's
    /// bubbles, say), so it is not "a liquid's ring". An effect run `AleEffect::without_rings` makes no particles of it
    ring: bool,
}

impl Pair {
    /// A pair of `emitter` and `app` that draws nothing of its own yet: a camera-facing quad of
    /// the demo's shape, no materials, fields or child (each kind of pair fills in its own).
    fn bare(emitter: Node, app: Node, attached: bool) -> Pair {
        Pair { emitter, app, steps: vec![], fps: 0.0, frame: FrameMode::Play, facing: 1, fade: false, blur: false, turned: false, blended: false,
               shape: 5, attached, rise: None, beam: None, light: false, fields: vec![], child: None, ring: false }
    }

    /// The emitter's time (s) by which a run made with `AleEffect::once` has made every particle of this pair it will: its
    /// lifespan (LIFESPAN), or sooner the time its Frequency curve (RATE) is down to 0 for good, when every variant of it
    /// ends on keys at 0 and doesn't repeat (flags 0x30, `Curve::at`; each variant's own time, so the user parameter's blend
    /// of two can't outlast it), with no EmitCount key (BURST) after it. The initial count comes at the start alone. Read off
    /// the data: the gas main's jet and smoke (exp_gasmain.emt, exp-gasmain-smoke.emt) stop at 10.17 s and 10.22 s of their
    /// 11 s, exp-gascan's at 0.39 s of 1.2 s, the Molotov's at 0.21-0.44 s of 0.3-0.5 s; fire_short's rates repeat, so it
    /// makes particles to its 10 s end.
    fn last_emit(&self) -> f32 {
        use crate::bf::ale::Value;
        let lifespan = self.emitter.float(LIFESPAN).unwrap_or(1.0).max(0.01);
        // (a curve's variants: (sparam, its value without keys, flags, keys (t, v)))
        let variants = |p: u32| match self.emitter.params.get(&p) {
            Some(Value::Curve(c)) => c.0.as_slice(),
            _ => &[],
        };
        let repeats = |flags: u16, keys: &[(f32, f32)]| flags & 0x30 != 0 && keys.last().is_some_and(|k| k.0 > 1e-4);
        // the rate: down to 0 at the key after its last one above 0, if no key after that is above 0 again
        let rate = variants(RATE).iter().map(|(_, value, flags, keys)| match keys.iter().rposition(|k| k.1 > 0.0) {
            _ if keys.is_empty() => if *value > 0.0 { f32::INFINITY } else { 0.0 },
            _ if repeats(*flags, keys) => f32::INFINITY,
            Some(i) => keys.get(i + 1).map_or(f32::INFINITY, |k| k.0),
            None => 0.0,
        }).fold(0.0, f32::max);
        // the emit-count keys, each added as the emitter's time passes it (`game_count`)
        let counts = variants(BURST).iter().map(|(_, _, flags, keys)| {
            if repeats(*flags, keys) { f32::INFINITY } else { keys.iter().filter(|k| k.1 > 0.0).map(|k| k.0).fold(0.0, f32::max) }
        }).fold(0.0, f32::max);
        lifespan.min(rate.max(counts))
    }
}

/// How a pair's flipbook frame is picked (see TEX_FRAME).
#[derive(Clone, Copy, PartialEq)]
enum FrameMode {
    /// at the texture's own rate, round and round
    Play,
    /// this part of the frames (0-1), all its life
    Hold(f32),
    /// along the appearance's TEX_FRAME curve over the particle's life
    Life,
}

impl FrameMode {
    fn of(app: &Node) -> Self {
        match app.params.get(&TEX_FRAME) {
            Some(crate::bf::ale::Value::Floats(items)) => match items.first() {
                Some((_, _, keys)) if keys.len() > 1 => FrameMode::Life,
                Some((_, _, keys)) => match keys.first() {
                    Some(&(_, v)) if v > 0.0 => FrameMode::Hold(v),
                    _ => FrameMode::Play,
                },
                None => FrameMode::Play,
            },
            _ => FrameMode::Play,
        }
    }
}

/// An effect ready to run.
pub struct Compiled {
    pub name: String,
    pairs: Vec<Pair>,
    /// Compiled with the rules first checked against the Frag recording (the grenades' blast and
    /// trail effects, `load_recorded`; and, with `facing`, the Therm Sweeper's trail,
    /// explosion and launch dust and the effects triggers make, `load_recorded_facing`, the
    /// latter checked against the tutorial's lava bursts, take08 of #228): the flipbook frame curve
    /// (TEX_FRAME) and the opening burst (BURST). Every other effect plays as before them; they
    /// may hold for those too, once checked against their own captures.
    pub recorded: bool,
    /// Compiled in a rule set named for #73's game facing 3 (`load_facing`,
    /// `load_recorded_facing`, `load_flight`, `load_placed`): the muzzle effects, the Therm
    /// Sweeper's trail, explosion and launch dust, the effects triggers make, the hits, the bolts'
    /// flights, the placed effects. Since #286 every effect is turned by its facing type (FACING),
    /// so with `recorded` this says only that the game's count and shapes are drawn (`counted`,
    /// `shapes`).
    pub facing: bool,
    /// Drawn with the game's particle shapes (see SHAPE): the effects compiled with both the
    /// recorded rules and `facing`, the Therm Sweeper's trail, explosion and launch
    /// dust and the effects triggers make (`load_recorded_facing`), checked against their takes
    /// (the triggers' with the tutorial's lava bursts, #228), the beams (`beam`: the Rails'
    /// side arcs stand on their particles, shape 3) and the blasts drawn by the game's rules
    /// (`blast`: the Sonic's godrays stand on theirs). Every other effect keeps the demo's quad,
    /// half the size of the game's for its shape-2 appearances.
    pub shapes: bool,
    /// Emitted by the game's count, once a game frame (FUN_00065800, `game_count`,
    /// GAME_FRAME), and drawn at the effect's distance LOD (see LOD_TAN, EMIT_LOD, APP_LOD):
    /// the same effects, the Therm Sweeper's trail, explosion and launch dust and the triggers'
    /// effects, the Rails' beam (GAME_COUNT_BEAMS, #287) and the Sonic's blast (`blast`, at LOD 1).
    /// Every other effect keeps the demo's count (a rate's fraction carried over each render frame,
    /// an emit count's burst at the start) and no LOD, until checked against its own captures; the
    /// other beams carry it over each game frame instead, read at the frame's start (#287).
    pub counted: bool,
    /// Its emitters keep their particles in the effect's frame, so they travel with it, except
    /// an emitter under the builtin node (WORLD_NODE_FLAG) whose appearance hangs at the root,
    /// which leaves them in the world (a trail), unless the emitter's own h_e2999ffd (ATTACHED)
    /// says either way: the bolts' flight effects (`load_flight`). Read from the data's structure
    /// (every trail is such an emitter; the heads hang at the root, or under the node with their
    /// appearance) and the takes, not from the runtime's code (not traced): the Jax-iC's ball
    /// (sonic_proj_can_bullet, a root emitter throwing its particles back at 3.6 m/s for 0.72 s)
    /// is a ball at the bolt with nothing left along its path, its glow gone with the bolt at
    /// 25 m (todo/57 take05 +0.30 s); the Saryl-45's head (plasma_bullet: 8 at its start, growing
    /// to 1.8 m) leaves no blob at the muzzle (todo/70 take01); the A10's head (bio_bullet_rifle,
    /// 0.4 s lives) no 0.4 s line along its way, its streak (bio_bullet_rifle_trail, a trail,
    /// 0.175 s) gone at +0.167 s (todo/47 take01); the Jax-iR's (sonic_proj_rifle_bullet, its
    /// emitter and appearance both under the node, 0.28-0.72 s lives growing to 1.4 m) leaves
    /// nothing between the gun and the wall 10 m out, the ball gone into the wall from +0.117 to
    /// +0.183 s before the burst (todo/59 take01; read as a trail it lay a violet band along the
    /// whole way). Left in the world, the heads' particles piled up and grew along the path: the
    /// demo's Jax-iC bolt was a purple haze metres wide. Not reproduced: the Jax-iR's glow at
    /// 65 m lasting 0.4 s past the bolt's 1.125 s life (todo/59 take07), where the demo's ends
    /// with it. Every other effect keeps ATTACHED alone (absent: in the world), as checked before,
    /// but the placed ones, none of whose particles is attached (`Compiled::placed`).
    pub ride: bool,
    /// Compiled for the level's placed effect objects (`load_placed`, `spawn_placed_effects`):
    /// the game's particle rules above, and more read from its code for these: each particle
    /// starts where the game's spawn for its emitter's shape puts it (the box, CUBE_REACH; the
    /// sphere's 0x2a8a90 and the cone's 0x2aa190, `emit`) and none is attached, and the turbulence
    /// fields run (CLASS_TURBULENCE).
    /// Checked against the tutorial's flies (take03) and lava embers (take08); the other
    /// effects, the triggers' among them, keep their own checked rules until they're checked
    /// with these (#164, #101)
    pub placed: bool,
    /// Compiled for an instant ray's flight effect (`load_beam`, #237): its appearances' kill
    /// fields run (CLASS_KILL_FIELD), placed by the effect's user parameter, which FUN_002312e0
    /// sets to the ray's length over 200 m: tracer.fld and rgun_s_kill.fld sit 200 m x it out
    /// along the ray, tracer_snipe_kill.fld 179.4 m x it, so the tracer, the L-Shots' trail and
    /// the Rails' beam die where the ray ended. Every other effect leaves its kill fields off
    /// (stun_beam_s's, the placed effects' xleaves_rustle_kill and slava-cavern-kill.fld), until
    /// checked against their own captures. A beam's appearances are drawn with the game's shapes
    /// (`shapes`; turned by their facing type as every effect's are since #286, FACING, which #287
    /// drew for the beams first), and its particles start where the game's spawn puts them
    /// (`game_spawn`). Since #287 the Rails' (GAME_COUNT_BEAMS) is emitted as FUN_00065800 does
    /// it (`counted`, `game_count`): once a 30 Hz game frame, its emitters' curves (the cube's
    /// height among them, 0x64d60) read at their time after that frame's step (0x2a5b10 runs
    /// first), and each batch's particles aged and placed back along the emitter's move since its
    /// last batch, the newest at the emitter (0x65ca2-0x65ce5, `Batch::ages`). With the demo's
    /// count (a render frame's batch at the frame's start) its first rings were all strewn over the
    /// cube's 6.4 m at time 0, 32 of them in a 15 fps capture, a bulb of rings round the gun; the
    /// game's first 16 go over its 14.2 m one game frame in, and its side arcs start 3.3 m out,
    /// where the side emitter is then, as #287 take05 shows them. The other beams keep the demo's
    /// count.
    pub beam: bool,
    /// A grenade's blast effect drawn under the game's particle rules (GAME_BLASTS, #109: the
    /// Sonic's grenade_sonic, loaded with `load_recorded`): its count and shapes (`counted`,
    /// `shapes`; its LOD stays 1, spawned with no LOD sphere: GAME_BLASTS), its particles started
    /// where the game's spawn for their emitter's shape puts them, none attached (`game_spawn`: the
    /// cone 0x2aa190, FxCubeEmitter 0x2b17c0), and its air
    /// fields run as the game runs them (AIR_RATE). The other grenades' blasts keep the demo's
    /// rules they were checked with (`recorded`).
    pub blast: bool,
    /// One of GAME_SPAWNS (the Phase's `seerez`, #206): its particles started where the game's
    /// spawn for their emitter's shape puts them, none attached (`game_spawn`)
    pub spawned: bool,
}

impl Compiled {
    /// Whether its particles start where the game's spawn for their emitter's shape puts them
    /// (the box, CUBE_REACH, with a game cube's OffsetHeight; the sphere 0x2a8a90; the cone
    /// 0x2aa190) and none rides its effect: the placed effects (`placed`) and the beams (`beam`:
    /// the Rails' rings, rgun_perp_s.emt, a game cube whose height grows 116 m a second with
    /// OffsetHeight set, so they're strewn along the ray ahead of the muzzle, as #67's takes show
    /// them; the L-Shots' rings likewise, their smoke within 2.25 m of the cone's emitter) and
    /// the blasts drawn by the game's rules (`blast`: the Sonic's dome and ring thrown 2 MinSpread
    /// - MaxSpread to MaxSpread off the vertical, its godrays 26-83 degrees), and GAME_SPAWNS
    /// (`spawned`: `seerez`'s cone, its particles 4.26-4.90 m out flying in).
    pub fn game_spawn(&self) -> bool {
        self.placed || self.beam || self.blast || self.spawned
    }

    /// Where its first emitter is in the effect's own frame as the effect starts, and how it is turned: what a cone or a box throws goes along
    /// this place's y. For whoever wants an effect to come out of a given place a given way, wherever its data has it (`engines`: 1.06 m off,
    /// toward its -z; play_ship_jets.rs).
    pub fn mouth(&self) -> Transform {
        let [offset, turn, _] = self.pairs.first().map_or_else(Default::default, |pair| pair.emitter.transform(TRANSFORM, 0.0));
        Transform::from_translation(offset.into()).with_rotation(euler(turn))
    }

    /// Whether any of its nodes has a parameter with variants by the user parameter (items at
    /// several sparams, `varies_with_user`): s-lavalight's size is 0.49 m at 0 and 4.9 m at 1,
    /// its box 0.23 m and 11.5 m, its rate 2.7 and 14 a second.
    pub fn varies_with_user(&self) -> bool {
        self.pairs.iter().any(|p| varies_with_user(&p.emitter) || varies_with_user(&p.app) || p.fields.iter().any(varies_with_user))
    }

    /// The materials its particles draw with (the first of each pair's), for `warm_up`.
    pub fn materials(&self) -> Vec<Handle<StandardMaterial>> {
        self.pairs.iter().flat_map(|p| {
            let own = p.beam.clone().or_else(|| p.steps.first().and_then(|s| s.first()).cloned());
            own.into_iter().chain(p.child.iter().flat_map(|c| c.materials()))
        }).collect()
    }

    /// The effects its particles carry (its effect appearances' effects, CLASS_SPAWNER).
    pub fn children(&self) -> Vec<Arc<Compiled>> {
        self.pairs.iter().filter_map(|p| p.child.clone()).collect()
    }

    /// How long a one-shot run of the effect lasts: its longest emitter plus its longest-lived
    /// particles (finite emitters only; a few seconds otherwise).
    pub fn duration(&self) -> f32 {
        self.pairs.iter().map(|p| {
            let span = p.emitter.float(LIFESPAN).unwrap_or(1.0);
            let span = if span > ENDLESS_LIFESPAN { 3.0 } else { span };
            span + p.emitter.curve(LIFE, 0.0, 0.0).unwrap_or(1.0).max(0.0)
        }).fold(0.0, f32::max)
    }

    /// Whether one of its emitters never finishes (`ENDLESS_LIFESPAN`): the farcast pad's
    /// `teleport_base` (#631: 1e13 s), the fires', campfires' and ambient clouds' (1e10 s and
    /// more). The effect object that holds it is kept by the game until its life ends or
    /// something takes it away (its tick ends it only when every ALE slot has finished,
    /// 0x21b7a0, #373: a slot with an emitter that never finishes never does), so a trigger's
    /// copy of it runs on, where `duration` counts such an emitter as 3 s.
    pub fn endless(&self) -> bool {
        self.pairs.iter().any(|p| p.emitter.float(LIFESPAN).unwrap_or(1.0) > ENDLESS_LIFESPAN)
    }

    /// Whether a run of it never ends by itself: one of its emitters never finishes (`endless`), or
    /// one of its particles that carries an effect (an effect appearance's, `Pair::child`) lives past
    /// ENDLESS_LIFESPAN (its emitter's LIFE at the start of its run or at its end, for the user
    /// parameter 0 or 1). The effect object's slot that holds it never empties then: a slot is
    /// emptied when its effect's appearances have finished, their particles out (FUN_0021a850 at
    /// 0x21aafd, 0x2abcd0's mask 4), so its tick never finds every slot empty (0x21bc34). The
    /// particle lives over every effect library (779 emitters, by the threshold emitters are read by)
    /// fall well either side of it: 763 at 20 s or less, 12 from 21.6 s to 30.2 s (fsmoke, xbirds,
    /// the godrays), and past it shrike_engines_ribbon's 234 s, light_firehound's 1e6 s and the
    /// tornado_master pair's 1e9 s (its one particle, which carries a tornado for good:
    /// `AleEffect::staying`). A map editor's staying effect whose run lives on never starts again
    /// (play_editor_effects.rs, #691): it isn't waited on, as an endless emitter isn't. A long life
    /// that carries nothing (shrike_engines_ribbon's) isn't counted (#691's review): such a run starts
    /// again as its emitters end, as the others do, rather than never and going dark once those
    /// particles have died.
    pub fn lives_on(&self) -> bool {
        self.endless() || self.pairs.iter().filter(|p| p.child.is_some()).any(|p| {
            let end = p.emitter.float(LIFESPAN).unwrap_or(1.0).min(ENDLESS_LIFESPAN);
            [(0.0, 0.0), (0.0, end), (1.0, 0.0), (1.0, end)].iter()
                .any(|&(sp, t)| p.emitter.curve(LIFE, sp, t).unwrap_or(1.0) > ENDLESS_LIFESPAN)
        })
    }
}

/// Factors on what an effect's data says of its cards (`AleEffect::factors`), each 1 for the data's own (`default`): one effect at sizes the
/// game doesn't have it at. A particle keeps those it was born with. The game's `engines` is a jet 3 m wide, and small jets have it as their
/// flame so (ship_rooms/jets.rs, #982); a beam's width has a factor of its own (`AleEffect::beam_width`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Factors {
    /// how wide a card is, across the way it goes for one that lies along that (Scale x ScaleX)
    pub wide: f32,
    /// how long, or high, it is (Scale x ScaleY)
    pub long: f32,
    /// how fast it goes as it is born
    pub fast: f32,
    /// how strong its alpha is; over 1 only as far as there are quads for it (`AleAssets::brighten`)
    pub strong: f32,
}

impl Default for Factors {
    fn default() -> Self {
        Factors { wide: 1.0, long: 1.0, fast: 1.0, strong: 1.0 }
    }
}

/// The quads and the effects compiled so far (by name hash).
#[derive(Resource)]
pub struct AleAssets {
    /// the unit quad (x and y -0.5..0.5, facing +z), its vertices' colour white with the alpha of
    /// each step of the angle fade, k / FADE_STEPS for k = 0..=FADE_STEPS (see ANGLE_FADE_GONE):
    /// the particle materials take it in as bevy's vertex colours, so a faded quad is drawn by
    /// its life step's material with the mesh of its fade (`quad` is the whole one). Past the whole one there are
    /// some with more alpha than that where an effect is to be drawn stronger than its data says (`brighten`)
    quads: Vec<Handle<Mesh>>,
    /// the same standing on its middle-bottom (y 0..1): the game's shape 3 (see SHAPE)
    quads_base: Vec<Handle<Mesh>>,
    /// by (name hash, `recorded`, `facing`, `ride`, `placed`, `beam`)
    effects: HashMap<(u32, bool, bool, bool, bool, bool), Option<Arc<Compiled>>>,
    /// by (texture name hash, linear, the source factor: see `texture`)
    textures: HashMap<(u32, bool, Source), Option<Handle<Image>>>,
}

/// Seconds the effects advance this frame, if the app steps time itself (fixed-step captures);
/// otherwise real time.
#[derive(Resource)]
pub struct AleClock(pub f32);

/// A running effect at its entity's place. Inactive, it makes no new particles (those out
/// finish their lives).
#[derive(Component)]
pub struct AleEffect {
    pub fx: Arc<Compiled>,
    pub active: bool,
    /// the user parameter (0-1) that picks between a curve's variants
    pub sp: f32,
    /// run each emitter once (its lifespan), not over and over
    pub once: bool,
    placed: bool,
    /// where the effect was last frame (new particles spread from there)
    prev: Option<(Vec3, Quat)>,
    /// per pair: the beam ribbon drawing this effect's particles (beam pairs)
    strips: Vec<Option<Entity>>,
    t: f32,
    acc: Vec<f32>,
    started: bool,
    rng: u32,
    /// a muzzle flash seen down its own barrel from the holder's scope (play_shots.rs; the demo's
    /// rule): leave out the quads lying along the effect's axis, its -z (those of facings 0 and 2
    /// whose normal is more than 60 degrees off it when they're born), and its alpha-blended smoke
    /// cards (`Pair::blended`): drawn 3.8 m out along the sight, the L-Shot-75's sniper_asmoke
    /// cards (0.23 -> 0.64 m, thrown down the barrel) hung over the whole zoomed view as a grey
    /// veil, where #62 take12 (f192-f230) shows no smoke at the muzzle, only along the beam, and
    /// #63 take01's flash is gone in ~0.1 s with no smoke after it (#286)
    pub hide_flat: bool,
    /// its effect type's bounding sphere (centre in the effect's frame, radius), from which its
    /// distance LOD is worked out each frame (see LOD_TAN); None: LOD 1
    pub lod_sphere: Option<(Vec3, f32)>,
    /// its distance LOD now (1 near, 0 far)
    lod: f32,
    /// per pair: the emitter's time of its last batch (`game_count`)
    last: Vec<f32>,
    /// the game frames its counted emitters have run (GAME_FRAME), or a beam's on the demo's
    /// count (stepped a game frame at a time since #287)
    ticks: u32,
    /// factors on its cards' size, speed and strength; those of the moment a particle is born are that one's
    pub factors: Factors,
    /// a factor on its beams' width (`beams`; 1 the data's): set by the effects the demo narrows by a
    /// fit of its own (`with_beam_width`: the Power Blade's ribbons, play_power_blade.rs RIBBON_WIDTH)
    pub beam_width: f32,
    /// leave out its pairs that draw white-ring.tga (`Pair::ring`): `without_rings`
    pub no_rings: bool,
    /// keep every pair's particles in the effect's frame, as an attached emitter's are (`Pair::attached`), whatever its
    /// emitters' h_e2999ffd says: `carried`
    pub carried: bool,
    /// a run of one of the map editor's staying effects, or an effect one of its particles carries (`staying`)
    pub stays: bool,
    /// for an effect a particle carries (an effect appearance's), the effect at the top of the chain of carriers it came from,
    /// handed down to its particles (`AleParticle::root`); None for an effect nothing carries
    root: Option<Entity>,
}

/// One batch of an emitter's new particles in a frame (`emit`): the demo's one a render frame,
/// or a counted effect's one a game frame (GAME_FRAME).
struct Batch {
    /// how many
    n: usize,
    /// the emitter's time they're born at, where its curves are read
    t: f32,
    /// how far back over the emitter's time (its animated offset) they spread, the newest at `t`
    span: f32,
    /// the shares of the effect's move this render frame (from its last place to this one) the
    /// oldest is born before and the newest at
    from: f32,
    to: f32,
    /// their age at the render frame's start (`animate` adds the frame's time)
    age: f32,
    /// the effect's time they're born at
    born: f32,
    /// the demo's count: the rate's fraction carried in (a steady light spaces its particles by
    /// it, `steady_rate`)
    carried: Option<f32>,
    /// the emitter's time since its last batch, over which a beam's batch is aged (#287): in
    /// FUN_00065800's spawn loop (0x65ca2-0x65ce5) particle k of n is born that x (1 - k / n) old,
    /// the newest new, and the spawn (0x64e30) moves it on along its way by its speed x that age.
    /// 0 for the other effects, whose batches are born together, as they were checked
    ages: f32,
}

/// One particle an effect made (`emit`), drawn and moved by `animate` until its life is over. Public for
/// `root` only: the map editor's staying effects keep a run's effects until its last particle has gone
/// (play_editor_effects.rs, #691).
#[derive(Component)]
pub struct AleParticle {
    fx: Arc<Compiled>,
    pair: usize,
    /// its effect's distance LOD when it was born (APP_LOD)
    lod: f32,
    /// its effect's factors when it was born (that on the speed is in `vel`)
    factors: Factors,
    age: f32,
    life: f32,
    vel: Vec3,
    sp: f32,
    /// the effect's time when it was born (fields' curves run on the effect's time)
    born: f32,
    /// the life step and flipbook frame its material is of (`animate`)
    step: usize,
    /// the step of the angle fade its quad mesh is of (FADE_STEPS: whole)
    level: usize,
    /// its particle space's turn (FACING's facing 0, the axis of one born still, the side's start):
    /// the game's is its appearance's frame (FUN_002a1a50 builds the shader's view of it from the
    /// appearance's +0x48, 0x2a1aa3-0x2a1b1a). A guess stands in for it: the effect's turn when the
    /// particle was born times the appearance transform's turn at the effect's time then (so the
    /// power-ups' particles, born over their appearance's spin, fan out round it), as where the
    /// game writes +0x48, and whether it holds the effect's placement, isn't traced (the liquids'
    /// and the rain's rings lie flat with it, the splash and rain emitters' flat boxes fit it); for
    /// attached particles, in the effect's frame
    space: Quat,
    /// the axis its quad is built about (see FACING), in the frame of `vel`: its velocity
    /// normalised while it moves (MOVING), else as it was, +z of its space for one born still
    axis: Vec3,
    /// its side (facing 2's height axis, see FACING), square to `axis`, in the same frame
    side: Vec3,
    /// where its quad is drawn: its corners' frame (x and y the quad's sized and turned axes,
    /// with a motion blur's shear, z its normal; scale 0 when it isn't drawn), set by `animate`
    /// and given its GlobalTransform by `place_quads`
    pose: Affine3A,
    /// attached particles: the effect they move with, and their place and motion in its frame
    owner: Option<Entity>,
    local: Vec3,
    /// the effect's turn last seen
    turn: Quat,
    /// the effect that made it, and the order it was born in (beam ribbons join particles so)
    source: Entity,
    seq: u64,
    /// the effect at the top of the chain of carriers it came from (`AleEffect::root`): `source` for a particle of an
    /// effect nothing carries. It outlives the carrier, whose effect goes with it (its child): a carried fire's last
    /// flames live out their lives after the particle that carried it has died, and `take_away` finds them by this
    root: Entity,
    /// counted in the placed effects' budget (MAX_PLACED_PARTICLES), not the fight's (MAX_PARTICLES): its effect
    /// compiled so (`Compiled::placed`) or one of the map editor's staying runs (`AleEffect::stays`)
    placed: bool,
    /// its own random numbers, for its turbulence fields (CLASS_TURBULENCE)
    rng: u32,
    /// the time since its turbulence fields last pulled it: they pull once a game frame
    /// (GAME_FRAME), as the game updates its effects
    since: f32,
}

impl AleParticle {
    /// The effect at the top of the chain of carriers it came from (`root`): the effect that made it, unless a
    /// particle carried that effect. A particle is alive while it's there: `animate` despawns it the frame its
    /// age reaches its life.
    pub fn root(&self) -> Entity {
        self.root
    }
}

/// A beam ribbon: the live particles of one beam pair of one effect, joined.
#[derive(Component)]
struct BeamStrip {
    source: Entity,
    /// its effect's carrying chain's top (`AleParticle::root`), by which `take_away` finds it too
    root: Entity,
    pair: usize,
    fx: Arc<Compiled>,
    mesh: Handle<Mesh>,
    age: f32,
    /// its effect's `AleEffect::beam_width`, kept for the particles it draws after the effect has gone
    width: f32,
}

#[derive(Resource, Default)]
struct Seq(u64);

/// Particles alive now: the level's placed effects' with the map editor's staying ones
/// (`AleParticle::placed`), and every other effect's, each under its own cap
/// (MAX_PLACED_PARTICLES, MAX_PARTICLES). Counted afresh each frame from the particles that
/// are there (`emit`): a map's end despawns them all at once, which a running tally kept by
/// `animate` didn't see, so the next map started with the last one's count (m01_a played a
/// second time drew half its torches, a third time none).
#[derive(Default)]
struct Count {
    others: usize,
    placed: usize,
}

impl Count {
    /// Whether the placed effects' budget (`placed`: an effect compiled so, `Compiled::placed`, or
    /// staying, `AleEffect::stays`), or else the fight's, has room for one more.
    fn room(&self, placed: bool) -> bool {
        if placed { self.placed < MAX_PLACED_PARTICLES } else { self.others < MAX_PARTICLES }
    }

    /// One more alive, in the placed effects' budget or the fight's (`placed`, as in `room`).
    fn add(&mut self, placed: bool) {
        if placed { self.placed += 1 } else { self.others += 1 }
    }
}

/// A light effect's lamp for this frame: where its newest particle is, and the Size and Color
/// curves' values at that particle's age (the game's light effect, FUN_0021d270 with the
/// appearance's vtable +0xd0, 0x2a1220).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EffectLamp {
    /// the order the particle was born in (`AleParticle::seq`): the greatest is the newest
    pub seq: u64,
    pub at: Vec3,
    /// its reach (m): the appearance's Size curve
    pub range: f32,
    /// its colour (0-1 a channel): the appearance's Color curve
    pub colour: [f32; 3],
}

/// The lamps the light effects give this frame, by their effect (`animate` offers each light
/// particle, the newest of an effect's is kept; `effect_lights` turns them into point lights).
/// Cleared at the start of every `animate`.
#[derive(Resource, Default, Debug)]
pub struct EffectLamps(pub HashMap<Entity, EffectLamp>);

impl EffectLamps {
    /// A light particle of effect `source`: it's the effect's lamp unless a newer one has been
    /// offered already (the game reads the particle at the tail of its appearance's list, where
    /// new ones are linked, 0x2a2710).
    pub fn offer(&mut self, source: Entity, lamp: EffectLamp) {
        let kept = self.0.entry(source).or_insert(lamp);
        if lamp.seq >= kept.seq {
            *kept = lamp;
        }
    }
}

/// The bevy point light of one light effect's lamp (`effect_lights`): it follows the lamp of its
/// `source` effect each frame, and goes when the effect does.
#[derive(Component)]
struct EffectLight {
    source: Entity,
}

/// Test hook (an environment variable): set, no light effect lights anything (its lamp stays out,
/// `effect_lights`), to compare a scene with and without them. (The demo's other lamps are
/// BF_NO_LAMPS's, the level's own.)
pub const NO_EFFECT_LIGHTS: &str = "BF_NO_EFFECT_LIGHTS";

/// Turns each light effect's lamp (`EffectLamps`) into a bevy point light, as `level_scene::
/// lamp_light` makes one: made when the effect first has a lamp that's lit, kept while the effect
/// is, put out (intensity 0) while its lamp is out (no particle, or not `lamp_lit`) and removed
/// with its effect (`take_away` runs before this); the particles of an effect that's gone give no
/// lamp. `NO_EFFECT_LIGHTS` keeps them all out. `made` is the effects that have a light, kept
/// between frames (cleared each one) so that none is allocated.
fn effect_lights(mut commands: Commands, lamps: Res<EffectLamps>, effects: Query<(), With<AleEffect>>,
                 mut lights: Query<(Entity, &EffectLight, &mut PointLight, &mut Transform)>, mut off: Local<Option<bool>>,
                 mut made: Local<HashSet<Entity>>) {
    if *off.get_or_insert_with(|| std::env::var(NO_EFFECT_LIGHTS).is_ok()) {
        return;
    }
    made.clear();
    for (e, link, mut light, mut at) in &mut lights {
        made.insert(link.source);
        if !effects.contains(link.source) {
            commands.entity(e).despawn();
            continue;
        }
        match lamps.0.get(&link.source).filter(|l| lamp_lit(l.range, l.colour)) {
            Some(lamp) => {
                *light = lamp_light(lamp.colour, lamp.range);
                at.translation = lamp.at;
            }
            None => light.intensity = 0.0,
        }
    }
    // (only for an effect that's still there: the particles of one that's gone live out their
    // lives, and give no light, as the game's light goes with its effect object, #308)
    let mut new: Vec<(Entity, &EffectLamp)> = lamps.0.iter().map(|(&source, lamp)| (source, lamp))
        .filter(|(source, lamp)| !made.contains(source) && effects.contains(*source) && lamp_lit(lamp.range, lamp.colour)).collect();
    // (made in the order their particles were born, not the map's: its order is another in every
    // process, std's hasher being seeded at random, and bevy sorts the lights by entity before the
    // shader adds them up, so the order they're made in is the order of the sum: #240)
    new.sort_by_key(|(_, lamp)| lamp.seq);
    for (source, lamp) in new {
        commands.spawn((lamp_light(lamp.colour, lamp.range), Transform::from_translation(lamp.at), EffectLight { source }));
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Seq>()
        .init_resource::<EffectLamps>()
        .add_systems(PostUpdate, (take_away, follow_camera, start_late, emit, animate, effect_lights, beams).chain().before(TransformSystem::TransformPropagate))
        .add_systems(PostUpdate, place_quads.after(TransformSystem::TransformPropagate).before(VisibilitySystems::CheckVisibility))
        .init_resource::<AleDigest>()
        .add_systems(PostUpdate, ale_digest.after(place_quads).run_if(crate::digest::enabled))
        .add_systems(Update, end_warm_up);
}

/// What the effects hold, as `BF_STATE_LOG` digests it each frame (`ale_digest`, #240): how many
/// particles are alive and a hash of their state (summed, so the order they're in doesn't count:
/// each one's birth number, age, velocity, random state, drawn step and where its quad is drawn),
/// and the same for the effects (their clock, random state, counters and place).
#[derive(Resource, Default, Clone, Copy, Debug)]
pub struct AleDigest {
    pub particles: usize,
    pub particle_hash: u64,
    pub effects: usize,
    pub effect_hash: u64,
}

/// Fills `AleDigest` (BF_STATE_LOG only; runs after the quads are placed).
fn ale_digest(mut out: ResMut<AleDigest>, particles: Query<(&AleParticle, &GlobalTransform)>, effects: Query<(&AleEffect, &GlobalTransform)>) {
    use crate::digest::Fnv;
    let mut d = AleDigest::default();
    for (p, g) in &particles {
        let mut f = Fnv::new();
        f.text(&p.fx.name).u32(p.pair as u32).u64(p.seq).f32(p.age).f32(p.life).floats(&p.vel.to_array()).u32(p.rng).u32(p.step as u32).u32(p.level as u32)
            .f32(p.since).floats(&p.local.to_array()).floats(&g.affine().to_cols_array());
        d.particles += 1;
        d.particle_hash = d.particle_hash.wrapping_add(f.done());
    }
    for (e, g) in &effects {
        let mut f = Fnv::new();
        f.text(&e.fx.name).f32(e.t).u32(e.rng).u32(e.ticks).u32(e.active as u32).u32(e.started as u32).u32(e.placed as u32).f32(e.lod).floats(&e.acc)
            .floats(&e.last).floats(&g.affine().to_cols_array());
        d.effects += 1;
        d.effect_hash = d.effect_hash.wrapping_add(f.done());
    }
    *out = d;
}

/// A camera-attached effect object (its type's h_1e40fd68, `EffectType::camera`): kept this many
/// metres in front of the camera, placed there each frame before its particles are made, which
/// stay where they're born (FUN_0021a700 sets the object's position from the camera's and the
/// object's +0xac through its position setter; its turn stays its own). The levels place eight,
/// all at 0 m, at the camera, so the sign of the way (in front, as code-map/effects-ale.md reads
/// it) isn't seen: six start with their level (e01's dust storm, m03_a/b/c's, m14_a/b's meteor
/// rain) and m09_b/c's two are spawn-trigger templates, which the demo doesn't spawn yet.
#[derive(Component)]
pub struct FollowCamera(pub f32);

/// Keeps the camera-attached effects at the camera (`FollowCamera`): the 3D camera that has no
/// parent (bf_play's heat camera rides on the main one) and draws on screen (not an
/// `OffscreenView`: the editor's thumbnails, #521), its transform as this frame's Update left it.
fn follow_camera(camera: Query<&Transform, (With<Camera3d>, Without<ChildOf>, Without<FollowCamera>, Without<crate::scene::OffscreenView>)>,
                 mut effects: Query<(&FollowCamera, &mut Transform, &mut GlobalTransform)>) {
    let Some(eye) = camera.iter().next() else { return };
    for (follow, mut at, mut global) in &mut effects {
        at.translation = eye.translation + eye.forward() * follow.0;
        // (an effect without a parent is placed from its transform once only, `emit`: so this
        // frame's particles are born where it is now, not where it was last frame)
        *global = GlobalTransform::from(*at);
    }
}

/// An effect made this many seconds before it starts: a placed effect object's ALE effect whose
/// alchemy entry has a creation-time (`EffectType::starts`): the object makes an entry's effect
/// at once only when its creation-time is 0 (FUN_00219fc0, 0x21a093-0x21a0a1), the others when
/// its age reaches theirs. It waits inactive (`AleEffect::active`). m14_c's meteor strike (its
/// seven effects at 2 s) is the one placed so.
#[derive(Component)]
pub struct StartAfter(pub f32);

/// Marks the effect entities of a placed effect object the game destroys (#308): its destructor
/// (FUN_0021a4d0) runs FUN_0021c700 with AL 0, which has each of its slots' ALE effects, and its
/// light effect, take every node out of the ALE manager at once (the effect instance's 0x2abcd0
/// with the mask 7: emitters, fields and appearances), so the particles it had made and the
/// lights its light effect drove are gone on that frame, none left to live out (the effect
/// object's tick returns 0 once its parent is gone, FUN_0021a700; a destroyer-trigger's object
/// is taken the same way). `take_away` despawns the entities with everything they made. An
/// effect that's only stopped (FUN_0021c700 with AL 1, a torch's when its holder goes: its
/// emitters are taken out, its appearances kept) is `AleEffect::active` false instead.
#[derive(Component)]
pub struct TakenAway;

/// Despawns the effects marked `TakenAway` and every particle and ribbon they made, and the
/// effects carried by those particles (an effect appearance's) with theirs, the particles a carried
/// effect left when its carrier died among them (found by their `AleParticle::root`: a Molotov's
/// carried fire_short flames, 2 s lives, outlive their carriers, so a staying Molotov deleted just
/// after it started again left the last run's low flames for 0.6 s, #691). Runs first, so a taken
/// effect makes no more particles this frame.
fn take_away(mut commands: Commands, taken: Query<Entity, With<TakenAway>>, particles: Query<(Entity, &AleParticle)>,
             strips: Query<(Entity, &BeamStrip)>, children: Query<&Children>) {
    if taken.is_empty() {
        return;
    }
    let mut gone: HashSet<Entity> = taken.iter().collect();
    // (a particle that carries an effect of its own: that effect goes with it, and so does what
    // it made, by its carrier while it lives and by its root once it has died)
    for (e, p) in &particles {
        if gone.contains(&p.source) || gone.contains(&p.root) {
            gone.extend(children.iter_descendants(e));
        }
    }
    for (e, p) in &particles {
        if gone.contains(&p.source) || gone.contains(&p.root) {
            commands.entity(e).try_despawn();
        }
    }
    for (e, s) in &strips {
        if gone.contains(&s.source) || gone.contains(&s.root) {
            commands.entity(e).try_despawn();
        }
    }
    for e in taken.iter() {
        commands.entity(e).try_despawn();
    }
}

/// Starts the effects whose wait (`StartAfter`) is over.
fn start_late(mut commands: Commands, time: Res<Time>, fixed: Option<Res<AleClock>>, mut late: Query<(Entity, &mut StartAfter, &mut AleEffect)>) {
    let dt = clock(&time, fixed);
    for (e, mut wait, mut fx) in &mut late {
        wait.0 -= dt;
        if wait.0 <= 0.0 {
            fx.active = true;
            commands.entity(e).remove::<StartAfter>();
        }
    }
}

/// A quad drawn (out of sight) for its material's render pipeline to be built before an effect
/// first needs it; gone after this many frames.
#[derive(Component)]
struct WarmUp(u32);
/// Steps of the effects' clock (`AleClock`) the warm-up quads stay for: 90, which in a capture are
/// its first 90 captured frames (6 s at 15 fps). The count is of steps, not frames (#240): the
/// frames a capture waits through before its simulation starts (the LOADING cover, its 60 warm-up
/// frames, a menu, a held simulation) have no step, so the quads go at the same simulation time on
/// every run; counting every frame, their number (which differs from run to run, as pipelines
/// compile on other threads) moved the time they went at, and with it the ids of the entities made
/// after. Live play counts the frames it draws while the game's clock runs. The 90 is a choice (it
/// began as the captures' 60 warm-up frames and some), long enough for the pipelines to be built,
/// not a game value.
const WARM_UP_FRAMES: u32 = 90;

/// Draw each of an effect's materials once, far below the ground and never culled, so their
/// render pipelines are built while the map loads. Bevy builds a pipeline the first time
/// something needs it, on other threads, and draws nothing with it until it's ready: a blast's
/// first additive layers could go missing for its first half second when the machine was
/// busy (the reference agent's run beside two other instances).
pub fn warm_up(commands: &mut Commands, assets: &AleAssets, fx: &Compiled) {
    for m in fx.materials() {
        commands.spawn((Mesh3d(assets.quad()), MeshMaterial3d(m), NotShadowCaster, bevy::render::view::NoFrustumCulling,
                        Transform::from_xyz(0.0, -500.0, 0.0).with_scale(Vec3::splat(0.01)), Visibility::default(), WarmUp(WARM_UP_FRAMES)));
    }
}

fn end_warm_up(mut commands: Commands, fixed: Option<Res<AleClock>>, mut quads: Query<(Entity, &mut WarmUp)>) {
    // (no step of the clock, no frame: while the LOADING cover holds the clock, or a menu)
    if fixed.is_some_and(|c| c.0 <= 0.0) {
        return;
    }
    for (e, mut w) in &mut quads {
        w.0 = w.0.saturating_sub(1);
        if w.0 == 0 {
            commands.entity(e).despawn();
        }
    }
}

impl AleAssets {
    pub fn new(meshes: &mut Assets<Mesh>) -> Self {
        AleAssets { quads: (0..=FADE_STEPS).map(|k| meshes.add(Self::faded(0.0, k))).collect(),
                    quads_base: (0..=FADE_STEPS).map(|k| meshes.add(Self::faded(0.5, k))).collect(),
                    effects: HashMap::new(), textures: HashMap::new() }
    }

    /// The unit quad with its middle `base` over the origin, at fade step `k`: white, so a material's colour is its
    /// own, with the alpha of that step (see `quads`; a beam's ribbon carries its own vertex colours).
    fn faded(base: f32, k: usize) -> Mesh {
        let alpha = k as f32 / FADE_STEPS as f32;
        Mesh::from(Rectangle::new(1.0, 1.0)).translated_by(Vec3::Y * base).with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0, 1.0, 1.0, alpha]; 4])
    }

    /// Makes the quads for effects as much stronger than their data's alpha as `strong` (`Factors::strong`), if they aren't there yet. What
    /// draws such an effect asks for them, so without one nothing is made.
    pub fn brighten(&mut self, meshes: &mut Assets<Mesh>, strong: f32) {
        for k in self.quads.len()..=(strong * FADE_STEPS as f32).ceil() as usize {
            self.quads.push(meshes.add(Self::faded(0.0, k)));
            self.quads_base.push(meshes.add(Self::faded(0.5, k)));
        }
    }

    /// The whole quad (no fade).
    fn quad(&self) -> Handle<Mesh> {
        self.quads[FADE_STEPS].clone()
    }

    /// An effect compiled already (`load`).
    pub fn cached(&mut self, effect: u32) -> Option<Arc<Compiled>> {
        self.effects.get(&(effect, false, false, false, false, false)).cloned().flatten()
    }

    /// An effect compiled already with the recorded rules (`load_recorded`).
    pub fn cached_recorded(&mut self, effect: u32) -> Option<Arc<Compiled>> {
        self.effects.get(&(effect, true, false, false, false, false)).cloned().flatten()
    }

    /// An effect compiled already with the recorded rules and `Compiled::facing`
    /// (`load_recorded_facing`).
    pub fn cached_recorded_facing(&mut self, effect: u32) -> Option<Arc<Compiled>> {
        self.effects.get(&(effect, true, true, false, false, false)).cloned().flatten()
    }

    /// Compile an effect of the library by name hash (cached); None if the library lacks it.
    pub fn load(&mut self, game: &mut Game, images: &mut Assets<Image>, materials: &mut Assets<StandardMaterial>,
                effect: u32) -> Option<Arc<Compiled>> {
        self.load_as(game, images, materials, effect, false, false, false, false, false)
    }

    /// `load`, with the rules checked against the Frag recording only (see `Compiled::recorded`):
    /// for the grenades' blast and trail effects.
    pub fn load_recorded(&mut self, game: &mut Game, images: &mut Assets<Image>, materials: &mut Assets<StandardMaterial>,
                         effect: u32) -> Option<Arc<Compiled>> {
        self.load_as(game, images, materials, effect, true, false, false, false, false)
    }

    /// `load` for the muzzle effects, in the rule set #73 made for the game's facing 3 (see
    /// `Compiled::facing`): since #286, when every effect took the facing types, it draws as `load`.
    pub fn load_facing(&mut self, game: &mut Game, images: &mut Assets<Image>, materials: &mut Assets<StandardMaterial>,
                       effect: u32) -> Option<Arc<Compiled>> {
        self.load_as(game, images, materials, effect, false, true, false, false, false)
    }

    /// `load_recorded`, with the game's count and shapes (`Compiled::facing`, `counted`,
    /// `shapes`): for the Therm Sweeper's trail, explosion and launch dust (its muzzle effect,
    /// play_shots.rs), the effects triggers make (play_triggers.rs), and a shot's hit: its hit
    /// effect, the struck material's debris and their lights (play.rs `projectiles`, play_fx.rs,
    /// #57).
    pub fn load_recorded_facing(&mut self, game: &mut Game, images: &mut Assets<Image>, materials: &mut Assets<StandardMaterial>,
                                effect: u32) -> Option<Arc<Compiled>> {
        self.load_as(game, images, materials, effect, true, true, false, false, false)
    }

    /// `load_recorded_facing`, with the root emitters' particles riding on the effect (see
    /// `Compiled::ride`): for the flame of a bottle held in a hand (play_molotov_mutant.rs, #211),
    /// whose particles travel with the bottle and go with it, as a bolt's head does.
    pub fn load_recorded_riding(&mut self, game: &mut Game, images: &mut Assets<Image>, materials: &mut Assets<StandardMaterial>,
                                effect: u32) -> Option<Arc<Compiled>> {
        self.load_as(game, images, materials, effect, true, true, true, false, false)
    }

    /// `load_recorded_facing`, with the placed rules (see `Compiled::placed`): for the level's
    /// placed effect objects (`spawn_placed_effects`).
    pub fn load_placed(&mut self, game: &mut Game, images: &mut Assets<Image>, materials: &mut Assets<StandardMaterial>,
                       effect: u32) -> Option<Arc<Compiled>> {
        self.load_as(game, images, materials, effect, true, true, false, true, false)
    }

    /// `load_facing`, with the root emitters' particles riding on the effect (see
    /// `Compiled::ride`): for a bolt's flight effect (play.rs `projectiles`, #57). Without the
    /// recorded rules (the game's count, shapes, flipbook beams), which would change the LZRs'
    /// bolts (their side streaks are shape 3) and the cutters' ribbon, not checked against their
    /// takes; the heads this is for (sonic, plasma, bio) are shape 5 with no emit-count keys.
    pub fn load_flight(&mut self, game: &mut Game, images: &mut Assets<Image>, materials: &mut Assets<StandardMaterial>,
                       effect: u32) -> Option<Arc<Compiled>> {
        self.load_as(game, images, materials, effect, false, true, true, false, false)
    }

    /// `load`, with the game's kill fields (see `Compiled::beam`): for an instant ray's flight
    /// effect, the beam or tracer FUN_002312e0 places along the ray (play.rs `projectiles`, #237).
    /// The demo's other rules as `load`'s, as the tracers were drawn before.
    pub fn load_beam(&mut self, game: &mut Game, images: &mut Assets<Image>, materials: &mut Assets<StandardMaterial>,
                     effect: u32) -> Option<Arc<Compiled>> {
        self.load_as(game, images, materials, effect, false, false, false, false, true)
    }

    #[allow(clippy::too_many_arguments)]
    fn load_as(&mut self, game: &mut Game, images: &mut Assets<Image>, materials: &mut Assets<StandardMaterial>,
               effect: u32, recorded: bool, facing: bool, ride: bool, placed: bool, beam: bool) -> Option<Arc<Compiled>> {
        let key = (effect, recorded, facing, ride, placed, beam);
        if let Some(c) = self.effects.get(&key) {
            return c.clone();
        }
        // (an effect that carries itself, through its effect appearances, carries nothing)
        self.effects.insert(key, None);
        let compiled = self.compile(game, images, materials, effect, recorded, facing, ride, placed, beam).map(Arc::new);
        if compiled.is_none() {
            warn!("ALE effect h_{effect:08x}: not in the library, or nothing it draws is supported");
        }
        self.effects.insert(key, compiled.clone());
        compiled
    }

    #[allow(clippy::too_many_arguments)]
    fn compile(&mut self, game: &mut Game, images: &mut Assets<Image>, materials: &mut Assets<StandardMaterial>,
               effect: u32, recorded: bool, facing: bool, ride: bool, placed: bool, beam: bool) -> Option<Compiled> {
        let e = game.effects.effects.get(&effect)?.clone();
        // a grenade's blast drawn under the game's particle rules (GAME_BLASTS, `Compiled::blast`)
        let blast = recorded && GAME_BLASTS.contains(&e.name.as_str());
        // one whose particles start where the game's spawn puts them (GAME_SPAWNS, `Compiled::spawned`)
        let spawned = recorded && facing && GAME_SPAWNS.contains(&e.name.as_str());
        // the game's particle shapes (see SHAPE, `Compiled::shapes`), and its count
        // (`Compiled::counted`: the Rails' beam's too, GAME_COUNT_BEAMS, #287; the blasts')
        let counted = (recorded && facing) || blast || (beam && GAME_COUNT_BEAMS.contains(&e.name.as_str()));
        let shapes = counted || beam;
        let node = |game: &Game, i: u32| e.refs.iter().find(|r| r.3 == i).and_then(|r| game.effects.nodes.get(&r.1)).cloned();
        let node_name = |i: u32| e.refs.iter().find(|r| r.3 == i).map_or(0, |r| r.1);
        let mut pairs = vec![];
        for &(em, ap) in &e.pairs {
            let Some(app) = node(game, ap) else { continue };
            let emitter = match node(game, em) {
                Some(n) => n,
                None if recorded && STAND_IN_EMITTERS.contains(&node_name(em)) => missing_emitter(&app),
                None => continue,
            };
            // its particles kept in the effect's frame: its h_e2999ffd where it has one, else
            // (with `ride`) any but a trail, an emitter under the world node with its appearance
            // at the root (see `Compiled::ride`); under the placed rules, a beam's and a blast's
            // by the game's rules none (ATTACHED is a game cube's OffsetHeight there, see
            // CUBE_REACH, `game_spawn`)
            let attached = !(placed || beam || blast || spawned) && match emitter.params.get(&ATTACHED) {
                Some(crate::bf::ale::Value::Bool(b)) => *b,
                _ => ride && !(under_world_node(&e, em) && !under_world_node(&e, ap)),
            };
            if app.class == CLASS_SPAWNER {
                if !recorded {
                    continue;
                }
                let child = app.string(SPAWN_EFFECT).filter(|n| !n.is_empty())
                    .and_then(|n| self.load_as(game, images, materials, h(n), recorded, facing, ride, placed, beam));
                if let Some(child) = child {
                    pairs.push(Pair { child: Some(child), ..Pair::bare(emitter, app, attached) });
                }
                continue;
            }
            // the fields linked to this appearance (pairs appearance -> field) that run: the air
            // fields (see AIR_FIELDS; the effects compiled with the recorded rules: the grenades'
            // and the Therm Sweeper's trail; every one of a blast drawn by the game's rules, as
            // the game runs them: AIR_RATE), under the placed rules its turbulence fields (see
            // CLASS_TURBULENCE: xfly-basic.app -> xfly_turb.fld), and an instant ray's flight
            // effect's kill fields (see CLASS_KILL_FIELD, `Compiled::beam`)
            let fields: Vec<Node> = e.pairs.iter().filter(|p| p.0 == ap).filter_map(|p| node(game, p.1))
                .filter(|n| (recorded && n.class == CLASS_AIR_FIELD && (blast || AIR_FIELDS.contains(&n.name.as_str())))
                    || (placed && n.class == CLASS_TURBULENCE) || (beam && n.class == CLASS_KILL_FIELD)).collect();
            if app.class == CLASS_BEAM {
                let additive = adds(app.pair(BEAM_BLEND).unwrap_or(BLEND_ADD));
                let name = app.string(BEAM_TEXTURE).map(h).unwrap_or(0);
                // an animated texture (the Energy's bolts: "ARCb", a 4 x 4 sheet of arcs running
                // down its cells at 30 fps): one material per frame, the ribbon stepping through
                // them over its life (`beams`). Grenade effects only; elsewhere a beam's
                // flipbook name finds no texture, as before
                let book = if recorded { game.flipbooks.get(&name).cloned().filter(|b| !b.frames.is_empty()) } else { None };
                // (a ribbon's colour carries its alpha whatever its pair: the beam's own draw
                // isn't read, so `Source` isn't applied to it)
                let texture = self.texture(game, images, book.as_ref().map_or(name, |b| b.texture), additive, Source::Alpha);
                let frames: Vec<Affine2> = match &book {
                    Some(b) => b.frames.iter()
                        .map(|&[u0, v0, u1, v1]| Affine2::from_scale_angle_translation(Vec2::new(u1 - u0, v1 - v0), 0.0, Vec2::new(u0, v0))).collect(),
                    None => vec![Affine2::IDENTITY],
                };
                let mats: Vec<Handle<StandardMaterial>> = frames.into_iter().map(|uv| materials.add(StandardMaterial {
                    base_color: Color::WHITE, base_color_texture: texture.clone(), uv_transform: uv, unlit: true, double_sided: true, cull_mode: None,
                    fog_enabled: false, alpha_mode: if additive { AlphaMode::Add } else { AlphaMode::Blend }, ..default()
                })).collect();
                let material = mats[0].clone();
                let fps = book.map_or(0.0, |b| b.fps);
                pairs.push(Pair { steps: vec![mats], fps, beam: Some(material), fields, ..Pair::bare(emitter, app, attached) });
                continue;
            }
            if app.class != CLASS_APPEARANCE {
                continue;
            }
            if e.name.to_ascii_lowercase().starts_with("light_") {
                pairs.push(Pair { light: true, ..Pair::bare(emitter, app, attached) });
                continue;
            }
            let blend = app.pair(BLEND).unwrap_or(BLEND_ADD);
            let additive = adds(blend);
            // an added particle's source factor (a blended one is drawn by its alpha)
            let source = if additive { Source::of(blend) } else { Source::Alpha };
            // a texture, or an animated one ("arcb": a 4 x 4 sheet at 30 fps)
            let name = app.string(TEXTURE).map(h).unwrap_or(0);
            let book = game.flipbooks.get(&name).cloned();
            let texture = self.texture(game, images, book.as_ref().map_or(name, |b| b.texture), additive, source);
            if texture.is_none() {
                warn!("{}: texture {:?} missing", e.name, app.string(TEXTURE));
            }
            let frames: Vec<Affine2> = match &book {
                Some(b) if !b.frames.is_empty() => b.frames.iter()
                    .map(|&[u0, v0, u1, v1]| Affine2::from_scale_angle_translation(Vec2::new(u1 - u0, v1 - v0), 0.0, Vec2::new(u0, v0))).collect(),
                _ => vec![Affine2::IDENTITY],
            };
            // The Xbox adds sprites to the picture's stored (gamma) values; taking an added
            // sprite's texels and colour as linear amounts adds about what the console did
            // (see play_fx.rs).
            let steps: Vec<Vec<Handle<StandardMaterial>>> = (0..STEPS).map(|i| {
                let k = (i as f32 + 0.5) / STEPS as f32;
                // (SRCCOLOR: the colour squared, the texture's texels too; ONE and SRCCOLOR don't
                // read the alpha)
                let [r, g, b] = app.color(COLOR, 0.0, k).unwrap_or([1.0; 3]).map(|c| if source == Source::Colour { c * c } else { c });
                let a = if source == Source::Alpha { app.floats(ALPHA, 0.0, k).unwrap_or(1.0).clamp(0.0, 1.0) } else { 1.0 };
                frames.iter().map(|&uv| materials.add(StandardMaterial {
                    base_color: if additive { Color::linear_rgba(r, g, b, a) } else { Color::srgba(r, g, b, a) },
                    base_color_texture: texture.clone(), uv_transform: uv, unlit: true, double_sided: true, cull_mode: None,
                    fog_enabled: false, alpha_mode: if additive { AlphaMode::Add } else { AlphaMode::Blend }, ..default()
                })).collect()
            }).collect();
            let blur = app.flag(MOTION_BLUR);
            let frame = if recorded { FrameMode::of(&app) } else { FrameMode::Play };
            let rise = (recorded && !app.flag(ANGLE_FADE_OUT) && !blur && upright(&app)).then(|| offset_end(&app));
            let shape = match app.params.get(&SHAPE) {
                Some(crate::bf::ale::Value::U32(k @ (2 | 3))) if shapes => *k,
                _ => 5,
            };
            pairs.push(Pair {
                steps, fps: book.map_or(0.0, |b| b.fps), frame, shape, rise, fields,
                // its facing type (FACING; a u32, parameter type 4) and the edge-on fade, which is
                // the vertex alpha's: a ONE or SRCCOLOR source doesn't read it (`Source`)
                facing: facing_type_of(&app).unwrap_or(1).min(3),
                fade: app.flag(ANGLE_FADE_OUT) && source == Source::Alpha,
                blur,
                turned: app.flag(APPLY_PARTICLE_TRANSFORM),
                blended: !additive,
                ring: app.string(TEXTURE).is_some_and(|n| n.eq_ignore_ascii_case(RING_TEXTURE)),
                ..Pair::bare(emitter, app, attached)
            });
        }
        (!pairs.is_empty()).then_some(Compiled { name: e.name, pairs, recorded, facing, shapes, counted, ride, placed, beam, blast, spawned })
    }

    /// A particle texture: as sRGB for a blended appearance, as linear amounts for an added one
    /// (`linear`). For one added by ONE or SRCCOLOR (`source`) its alpha is made opaque, as the
    /// blend doesn't read it, and for SRCCOLOR its colour squared. Cached by all three. With the
    /// mip levels its archive ships (most particle textures in common.tgz have one), clamped at
    /// its edges as before.
    fn texture(&mut self, game: &mut Game, images: &mut Assets<Image>, id: u32, linear: bool, source: Source) -> Option<Handle<Image>> {
        self.textures.entry((id, linear, source)).or_insert_with(|| {
            let mut mips = game.texture_mips(id)?;
            if source != Source::Alpha {
                mips.map_texels(|p| {
                    if source == Source::Colour {
                        for c in &mut p[..3] {
                            *c = ((*c as u32 * *c as u32 + 127) / 255) as u8;
                        }
                    }
                    p[3] = 255;
                });
            }
            let format = if linear { TextureFormat::Rgba8Unorm } else { TextureFormat::Rgba8UnormSrgb };
            Some(images.add(mip_image(&mips, format, [Address::Clamp; 2])))
        }).clone()
    }
}

impl AleEffect {
    pub fn new(fx: Arc<Compiled>, sp: f32, seed: u32) -> Self {
        let n = fx.pairs.len();
        AleEffect { fx, active: true, sp, once: false, placed: false, prev: None, strips: vec![None; n], t: 0.0, acc: vec![0.0; n], started: false, rng: seed | 1,
                    hide_flat: false, lod_sphere: None, lod: 1.0, last: vec![0.0; n], ticks: 0, factors: Factors::default(), beam_width: 1.0, no_rings: false, carried: false,
                    stays: false, root: None }
    }

    /// As a run of one of the map editor's staying effects (`stays`, play_editor_effects.rs, #691), which hands it down to
    /// the effects its particles carry. Two things follow:
    ///  - its particles count in the placed effects' budget (MAX_PLACED_PARTICLES), not the fight's (MAX_PARTICLES), so a map's
    ///    fires never crowd out gunfire and hits: an effect type's run has the rules of a Once start of it (`load_recorded_facing`,
    ///    checked against the triggers' and the hits' takes), which loading it as a level's placed effect (`load_placed`: the
    ///    game's spawn shapes, the turbulence) would change for effects no capture has shown so;
    ///  - a particle of it that lives past ENDLESS_LIFESPAN carries its effect all its life, not only for that effect's
    ///    `Compiled::duration`: tornado_master's one particle (1e9 s) carries its tornado, whose emitters never end, for good,
    ///    as the game's effect object keeps it (its slot never empties, `Compiled::lives_on`). Cut at the tornado's 5.8 s, its
    ///    staying copy went out and started again every 5.8 s.
    pub fn staying(mut self) -> Self {
        self.stays = true;
        self
    }

    /// The effect at the top of the chain of carriers it came from, for an effect a particle carries (`root`); None for one
    /// nothing carries, which is its own particles' root.
    pub fn root(&self) -> Option<Entity> {
        self.root
    }

    /// With every pair's particles carried in the effect's frame (`carried`): born where an attached emitter's are and moving with the
    /// effect as it moves and turns, left in the world from its last place if it goes (`animate`), whatever the emitters' h_e2999ffd
    /// (ATTACHED) says. For an effect that rides on something that moves and is meant to stay on it, which its data doesn't say: a
    /// damaged hummer's fire on its bonnet (`trashfire_outside`, whose emitter says false, and its light; play_vehicle_damage.rs, #663),
    /// whose flames, 0.8-1.6 s lives, would otherwise trail 12-24 m behind a hummer at its top speed.
    pub fn with_carried(mut self) -> Self {
        self.carried = true;
        self
    }

    /// Without its rings (`no_rings`): the pairs whose appearance draws white-ring.tga (`Pair::ring`) make nothing, so the effect's other
    /// emitters, a spray, run as they are. An effect's ring is born where the effect starts, flat in its frame, so a spray started
    /// above a liquid's surface (the bow wave of a hummer plowing in: play_vehicle_liquid.rs, #650) would hang its ring in the air.
    /// The flag is the texture's, not the liquids': another effect's pair that draws it (env_il_bubbles's bubbles) is lost too, so call
    /// this only on an effect whose pairs with it are its rings (see `RING_TEXTURE`).
    pub fn without_rings(mut self) -> Self {
        self.no_rings = true;
        self
    }

    /// With its beams drawn `k` times as wide as the data's (`beam_width`).
    pub fn with_beam_width(mut self, k: f32) -> Self {
        self.beam_width = k;
        self
    }

    /// With its effect type's bounding sphere (`EffectType::bounds`), so its distance LOD is
    /// worked out from the camera (see LOD_TAN): it matters to the effects compiled with
    /// `Compiled::counted`.
    pub fn with_lod_sphere(mut self, sphere: Option<(Vec3, f32)>) -> Self {
        self.lod_sphere = sphere;
        self
    }

    /// Run the effect once (a hit, a shot's tracer): each emitter for its lifespan.
    pub fn once(fx: Arc<Compiled>, sp: f32, seed: u32) -> Self {
        AleEffect { once: true, ..Self::new(fx, sp, seed) }
    }

    /// Whether a run made with `once` has made every particle it will: each emitter's time is past the
    /// last it makes one, its lifespan, where `emit` stops it, or sooner the end of its rate
    /// (`Pair::last_emit`; a counted or beam emitter's last batch comes in the game frame that reaches
    /// it: a GAME_FRAME more for every emitter). Its particles may still be alive. False for a run that
    /// loops (`new`), for one waiting to start (`StartAfter`: its time doesn't run while it's inactive)
    /// and, in practice, for one with an emitter that never finishes and whose rate doesn't end
    /// (`ENDLESS_LIFESPAN` and more). The map editor's staying effects start again once every effect
    /// of their run, and every effect its particles carry, is done so, their particles left to live out
    /// their lives (play_editor_effects.rs, #691: the PO's continuous loop, where the game's effect
    /// object waits for all its ALE slots to be empty, 0x21bc34, a slot emptied when its effect answers
    /// "finished", its particles out: FUN_0021a850 at 0x21aafd).
    pub fn emitting_done(&self) -> bool {
        self.once && self.fx.pairs.iter().all(|p| self.t >= p.last_emit() + GAME_FRAME)
    }

    fn random(&mut self) -> f32 {
        xorshift(&mut self.rng)
    }
}

/// A random number in [0, 1) from a xorshift state (the demo's: the game's own generator is the
/// one LCG at 0x46cfdc that every system draws from).
pub(crate) fn xorshift(rng: &mut u32) -> f32 {
    *rng ^= *rng << 13;
    *rng ^= *rng >> 17;
    *rng ^= *rng << 5;
    (*rng >> 8) as f32 / (1u32 << 24) as f32
}

/// A stand-in for an emitter the node library doesn't have (stun_grenade_master's h_ed10c55f
/// and h_f48dc74d, the emitters of stun_grenade_init.app and stun_grenade_init#1.app): one
/// particle at the effect's middle when it starts, living the appearance's own lifespan
/// (0.6 s, 0.45 s). A guess: the recording's cyan flash and ground wash, at the middle,
/// strongest at +0.17-0.28 s and gone by ~0.45 s, fit it. Only those two (STAND_IN_EMITTERS):
/// other grenade effects miss emitters too (exp-lrg-dirt's h_f6c66e90 in the Frag's and the
/// Roller's blast, exp-mine-dirt's h_ecb22a58 in the Sentry's), and drew nothing before; a
/// stand-in there would add a layer the Frag recording wasn't checked with.
fn missing_emitter(app: &Node) -> Node {
    use crate::bf::ale::{Curve, Value};
    let life = app.float(LIFESPAN).unwrap_or(1.0);
    Node { class: 0, name: format!("{} (its emitter is missing)", app.name), params: HashMap::from([
        (LIFESPAN, Value::Float(life)),
        (LIFE, Value::Curve(Curve(vec![(0.0, life, 0, vec![])]))),
    ]) }
}

/// Whether a node has a parameter with variants by the user parameter: a float or colour
/// animation, a curve or a transform's curve with items at more than one sparam.
fn varies_with_user(node: &Node) -> bool {
    use crate::bf::ale::Value;
    let several = |sps: Vec<f32>| sps.iter().any(|&s| s != sps[0]);
    node.params.values().any(|v| match v {
        Value::Floats(items) => several(items.iter().map(|i| i.0).collect()),
        Value::Colors(items) => several(items.iter().map(|i| i.0).collect()),
        Value::Curve(c) => several(c.0.iter().map(|i| i.0).collect()),
        Value::Transform(cs) => cs.iter().any(|c| several(c.0.iter().map(|i| i.0).collect())),
        _ => false,
    })
}

/// Whether node ref `index` of effect `e` hangs under the builtin node (a ref flagged
/// WORLD_NODE_FLAG) somewhere up its parents, rather than at the root (see `Compiled::ride`).
fn under_world_node(e: &crate::bf::ale::Effect, index: u32) -> bool {
    let parent_of = |i: u32| e.refs.iter().find(|r| r.3 == i).map(|r| r.2);
    let mut at = parent_of(index);
    // (a few steps: the library's trees are two deep; a loop in bad data ends here too)
    for _ in 0..8 {
        match at {
            None | Some(ROOT_PARENT) => return false,
            Some(p) => match e.refs.iter().find(|r| r.3 == p) {
                Some(r) if r.0 & WORLD_NODE_FLAG != 0 => return true,
                Some(r) => at = Some(r.2),
                None => return false,
            },
        }
    }
    false
}

/// GeneralApp_AngleFadeOut's share of a quad's alpha (see ANGLE_FADE_GONE) for the cosine between
/// its plane's normal and the way to the eye (either side).
pub(crate) fn angle_fade(cos: f32) -> f32 {
    ((cos.abs() - ANGLE_FADE_GONE) * ANGLE_FADE_SCALE).clamp(0.0, 1.0).powi(2)
}

/// A quad's axes by its facing type, as the particle vertex shader 0x3b8bf8 sums them under its
/// one-hot selector (instructions 2-30; see FACING), in the world: before its Rotate.
#[derive(Clone, Copy, Debug)]
struct Facing {
    /// the width axis (ScaleX's)
    x: Vec3,
    /// the height axis (ScaleY's)
    y: Vec3,
    /// the normal the angle fade is measured by (ANGLE_FADE_GONE; the shader's R8, which Rotate
    /// doesn't turn)
    n: Vec3,
}

impl Facing {
    /// The axes of a quad of facing type `facing` (FACING): its particle space's 3 x 3 (`space`:
    /// its turn, by the particle transform at its age where one applies) for 0, the camera's
    /// turn (`view`) for 1, its axis and side for 2, its axis and the way from it to the eye for 3.
    fn of(facing: u32, space: Mat3, view: Quat, axis: Vec3, side: Vec3, to_eye: Vec3) -> Facing {
        match facing {
            // v8, v9, v10: the particle transform's columns, or x, y and z (FUN_002a2850,
            // FUN_002a2820)
            0 => Facing { x: space.x_axis, y: space.y_axis, n: space.z_axis },
            // the plane square to the motion: n the axis (v5), y the side (v7), x = side x axis
            // (instructions 6, 21-24)
            2 => Facing { x: side.cross(axis), y: side, n: axis },
            // along the motion, turned about it to the eye: x = axis x (eye - particle), its
            // length divided out (instructions 0-3, 5, 7, 9: RSQ), y the axis, n = axis x x
            // (10-11); seen right along its motion the shader's x is a zero vector, which this
            // stands in for with any square to the axis (the angle fade has it gone there anyway)
            3 => {
                let s = axis.cross(to_eye).try_normalize().unwrap_or_else(|| axis.any_orthonormal_vector());
                Facing { x: s, y: axis, n: axis.cross(s) }
            }
            // the camera (c146, c147): x its right (forward x up), y its up, n its forward
            _ => Facing { x: view * Vec3::X, y: view * Vec3::Y, n: view * Vec3::NEG_Z },
        }
    }

    /// The frame a unit quad's corners are drawn in, for a particle at `at`: x and y turned in
    /// their plane by `rotate` (radians; x' = x cos r - y sin r, y' = x sin r + y cos r, the
    /// shader's instructions 31-62) and sized `size` (Scale x ScaleX, Scale x ScaleY, already
    /// times the shape's span), z the quad's normal as x' x y'. That's the facing's `n` up to its
    /// sign: for facing 3, x x y = s x axis = -n (and the camera's back, -n, for facing 1). The
    /// quad is drawn from both sides and the angle fade reads `n` itself, so the sign is harmless.
    fn pose(&self, rotate: f32, size: Vec2, at: Vec3) -> Affine3A {
        let (s, c) = rotate.sin_cos();
        let (x, y) = (self.x * c - self.y * s, self.x * s + self.y * c);
        let z = x.cross(y).normalize_or(self.n);
        Affine3A::from_cols((x * size.x).into(), (y * size.y).into(), z.into(), at.into())
    }
}

/// A facing-0 quad's particle transform (see PARTICLE_TRANSFORM) at its age `k` (0-1) and user
/// parameter `sp`, as FUN_002a2850 hands it to the shader: its turn and scale, where its
/// appearance applies one (`Pair::turned`); none otherwise (FUN_002a2820's x, y and z).
fn particle_turn(pair: &Pair, sp: f32, k: f32) -> Mat3 {
    if !pair.turned {
        return Mat3::IDENTITY;
    }
    let [_, turn, scale] = pair.app.transform_at(PARTICLE_TRANSFORM, sp, k);
    Mat3::from_quat(euler(turn)) * Mat3::from_diagonal(Vec3::from(scale))
}

/// A new particle's axis and side (FUN_002a14b0's particle init, 0x2a155f-0x2a1795): the axis its
/// velocity normalised, or +z of its particle space (`space`, its turn) when it's born still
/// (MOVING; 0x2a1768); the side that space's x when the axis's y in it is above SIDE_UP, else its
/// y (0x2a1609-0x2a1665; y for one born still), made square to the axis (`square_to`). Both in
/// the frame of `vel` and `space` (the world, or the effect's for an attached particle).
fn axes(vel: Vec3, space: Quat) -> (Vec3, Vec3) {
    if vel.length_squared() <= MOVING {
        return (space * Vec3::Z, space * Vec3::Y);
    }
    let axis = vel.normalize();
    let side = space * if (space.inverse() * axis).y > SIDE_UP { Vec3::X } else { Vec3::Y };
    (axis, square_to(side, axis))
}

/// `side` made square to `axis` (a unit vector), as the game keeps it: its share along the axis
/// taken out and the rest normalised, only when that share is more than SIDE_SQUARE
/// (0x2a1672-0x2a1730 for a new particle, 0x2a1992-0x2a1a29 each update of a facing-2 or -3
/// one, after the axis follows the velocity).
fn square_to(side: Vec3, axis: Vec3) -> Vec3 {
    let d = side.dot(axis);
    if d.abs() > SIDE_SQUARE { (side - axis * d).normalize_or(side) } else { side }
}

/// A motion-blurred quad's pose (MOTION_BLUR) for a particle whose axis is `axis` (in the
/// world), moved `step` in a game frame: the shader moves each corner whose offset from the
/// particle runs against the axis (offset . axis < 0) back by `step` (instructions 64-69). A
/// rectangle round its particle is symmetric about it, so those are the two corners of one edge
/// (the edge the axis points away from), and moving an edge keeps it a parallelogram: the pose's
/// side axis across that edge gains +-`step` and its middle goes back half of it. None where no
/// corner trails (the axis square to the quad: facing 2's) or for a quad standing on its particle
/// (shape 3, `standing`), whose trailing corners aren't one edge (left unstretched, the demo's).
fn blur_edge(pose: Affine3A, axis: Vec3, step: Vec3, standing: bool) -> Affine3A {
    let (ax, ay) = (Vec3::from(pose.x_axis).dot(axis), Vec3::from(pose.y_axis).dot(axis));
    if standing || ax.abs().max(ay.abs()) < 1e-6 {
        return pose;
    }
    let mut out = pose;
    // (the corners at -0.5 along the axis that leads lie behind the particle: offset by
    // (k sign - 0.5) x step for the corner's k = +-0.5 on it, -step behind, 0 in front)
    if ay.abs() >= ax.abs() {
        out.y_axis += Vec3A::from(step * ay.signum());
    } else {
        out.x_axis += Vec3A::from(step * ax.signum());
    }
    out.translation -= Vec3A::from(step * 0.5);
    out
}

/// An appearance's GeneralApp_FacingType (see FACING; stored as a u32, parameter type 4), if it
/// has one.
fn facing_type_of(app: &Node) -> Option<u32> {
    match app.params.get(&FACING) {
        Some(crate::bf::ale::Value::U32(k)) => Some(*k),
        _ => None,
    }
}

/// Every key value of a float animation (all its sparam items).
fn float_keys(app: &Node, p: u32) -> Vec<f32> {
    match app.params.get(&p) {
        Some(crate::bf::ale::Value::Floats(items)) => items.iter().flat_map(|(_, _, keys)| keys.iter().map(|k| k.1)).collect(),
        _ => vec![],
    }
}

/// An upright streak (see UPRIGHT_WIDTH): its width factor under UPRIGHT_WIDTH of its smallest
/// height factor, that capped at 1.0, all its life, and a constant Rotate.
fn upright(app: &Node) -> bool {
    let (width, height, rotate) = (float_keys(app, WIDTH), float_keys(app, ASPECT), float_keys(app, ROTATE));
    let tall = height.iter().copied().fold(f32::MAX, f32::min).min(1.0);
    !width.is_empty() && width.iter().all(|&w| w < UPRIGHT_WIDTH * tall) && rotate.windows(2).all(|r| r[0] == r[1])
}

/// When an appearance transform's offset stops (the last key of its three translation curves,
/// s); read no later, so the curves' repeat flag doesn't take it back to the start.
fn offset_end(app: &Node) -> f32 {
    match app.params.get(&TRANSFORM) {
        Some(crate::bf::ale::Value::Transform(c)) => c.iter().take(3).flat_map(|c| c.0.iter().filter_map(|i| i.3.last().map(|k| k.0)))
            .fold(0.0, f32::max),
        _ => 0.0,
    }
}

/// A steady light: a "light_" effect's pair (grenade effects only, `Compiled::recorded`) whose
/// emitter has a constant rate (no keys) at which its particles overlap two deep or more: its
/// rate (/s). Its particles are born at the moments within the frame the rate says they're due,
/// evenly spaced. The one it picks out is light_phosphor (5.99/s, 0.514 s: ~3 at once). Until
/// #272 each particle's light also rose over its first 1/rate s and fell over its last, so that
/// the sum of the overlapping lights stayed constant: as plain particles the number lit stepped
/// between 3 and 4 and the Light's ground light pulsed by 3-11% about three times a second,
/// where the recording's is steady within 1/255 (the tester's measurement). That ramp is gone:
/// the game never summed them. It has one lamp for the effect, the newest particle's (see
/// `EffectLamps`), whose colour and range change by a few per cent over the 1/rate s it's the
/// newest (light_phosphor's colour (0.655, 0.725, 0.847) -> (0.333, 0.620, 0.776) and range
/// 18.8 -> 24.3 m over a whole life, so over the first third 0.655 -> 0.55 in red, 0.725 -> 0.69
/// in green, 0.847 -> 0.82 in blue): a ground light steady to a few levels, as the recording's.
/// The Frag's and the Sentry's light_explosion (one particle) and the Sonic's
/// light_sonic_grenade (a keyed rate) aren't steady.
fn steady_rate(fx: &Compiled, pair: &Pair) -> Option<f32> {
    if !fx.recorded || !pair.light {
        return None;
    }
    let constant = match pair.emitter.params.get(&RATE) {
        Some(crate::bf::ale::Value::Curve(c)) => c.0.len() == 1 && c.0[0].3.is_empty(),
        _ => false,
    };
    let rate = pair.emitter.curve(RATE, 0.0, 0.0).unwrap_or(0.0);
    let life = pair.emitter.curve(LIFE, 0.0, 0.0).unwrap_or(0.0);
    (constant && rate > 0.0 && rate * life >= 2.0).then_some(rate)
}

fn euler(deg: [f32; 3]) -> Quat {
    Quat::from_euler(EulerRot::XYZ, deg[0].to_radians(), deg[1].to_radians(), deg[2].to_radians())
}

/// A direction within `lo`..`hi` degrees of +y.
fn spread(fx: &mut AleEffect, lo: f32, hi: f32) -> Vec3 {
    let (lo, hi) = (lo.min(hi), lo.max(hi));
    let theta = (lo + (hi - lo) * fx.random()).to_radians();
    let phi = fx.random() * std::f32::consts::TAU;
    Vec3::new(theta.sin() * phi.cos(), theta.cos(), theta.sin() * phi.sin())
}

/// FUN_00065800, the game's count of an emitter's new particles for the game frame that ends at
/// the effect's time `at` (GAME_FRAME; the emitter's time from its last batch to then): the
/// whole number of its frequency's particles over that time (the frequency read at its end),
/// its initial particles on its first update (the flag the emitter's constructor FUN_00065640
/// sets), plus each emit count key that falls in it (cut to a whole number each time), then x
/// its LOD curve at the effect's LOD (EMIT_LOD), cut again. The fractions are thrown away: the
/// time keeps piling up only while nothing comes and the frequency isn't 0. So a low-rate
/// emitter makes far fewer particles than its rate (the launch dust's 18 a second for 0.43 s
/// give one card), and exp-rocket-flash's keys 3.59 at 0.076 s and 2.26 at 0.16 s give 2 and
/// 1. For the effects compiled with `Compiled::counted`. Returns the count, the emitter's
/// time it's born at, and the time since the emitter's last batch (the span its particles are
/// aged over, 0x65a87-0x65a99 and 0x65c1a-0x65c33: elapsed / count a particle).
fn game_count(fx: &mut AleEffect, i: usize, em: &Node, lifespan: f32, at: f32, fresh: bool) -> (usize, f32, f32) {
    // the emitter's own time: once, up to its lifespan; else it starts its lifespan again, its
    // last batch's time going back to 0. The demo's choice: the game's loop of an emitter's time
    // isn't traced (it may stop it at its lifespan instead). The trail's 4 s emitters are the
    // only counted ones that loop, on a child's flight past 4 s: their rates start over at 0 for
    // 0.07-0.09 s, so the trail has a ~0.2 s gap there (nothing comes in the game frame of the
    // restart either, its rate being read at the new time)
    let t1 = if fx.once { at.min(lifespan) } else { at % lifespan };
    if t1 < fx.last[i] {
        fx.last[i] = 0.0;
    }
    let t0 = fx.last[i];
    let sp = fx.sp;
    let freq = em.curve(RATE, sp, t1).unwrap_or(0.0).max(0.0);
    let mut n = ((t1 - t0) * freq).max(0.0).trunc();
    if fresh {
        n += em.int(INITIAL).unwrap_or(0).max(0) as f32;
    }
    for (kt, kv) in em.curve_keys(BURST, sp) {
        if kt >= t0 && kt <= t1 {
            n = (n + kv).trunc();
        }
    }
    let n = (em.floats(EMIT_LOD, sp, fx.lod).unwrap_or(1.0) * n).trunc().max(0.0);
    if n > 0.0 || freq == 0.0 {
        fx.last[i] = t1;
    }
    (n as usize, t1, t1 - t0)
}

fn clock(time: &Time, fixed: Option<Res<AleClock>>) -> f32 {
    fixed.map_or(time.delta_secs().min(0.1), |c| c.0)
}

/// Test hook (an environment variable): `BF_ALE_DUMP=<effect name>` prints every particle the
/// effects of that name make as it's born (`emit`): where, how far above its effect's place, its
/// velocity and life. For a placed effect that's where the game's spawn for its emitter's shape
/// puts it (the cube's 0x64e30, through the emitter's frame by FUN_000621c0): sdm_e13's embers,
/// slava-fuzz, are born 1.5-36.5 m above their objects (#290).
const ALE_DUMP: &str = "BF_ALE_DUMP";

/// The effect name `ALE_DUMP` asks for, read once.
fn ale_dump() -> Option<&'static str> {
    static NAME: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    NAME.get_or_init(|| std::env::var(ALE_DUMP).ok().filter(|n| !n.is_empty())).as_deref()
}

#[allow(clippy::too_many_arguments)]
fn emit(mut commands: Commands, time: Res<Time>, fixed: Option<Res<AleClock>>, assets: Option<Res<AleAssets>>,
        mut seq: ResMut<Seq>, mut meshes: ResMut<Assets<Mesh>>,
        mut effects: Query<(Entity, &mut AleEffect, &mut GlobalTransform, &Transform, Option<&ChildOf>)>,
        parents: Query<(Ref<GlobalTransform>, &Transform, Has<ChildOf>), Without<AleEffect>>,
        camera: Query<&GlobalTransform, (With<Camera3d>, Without<AleEffect>, Without<crate::scene::OffscreenView>)>, alive: Query<&AleParticle>) {
    let Some(assets) = assets else { return };
    let dt = clock(&time, fixed);
    let eye = camera.iter().next().map(|c| c.translation());
    // the particles there now, by budget (see Count)
    let mut count = Count::default();
    for p in &alive {
        count.add(p.placed);
    }
    for (fx_entity, mut fx, mut at, local, parent) in &mut effects {
        let owner = fx_entity;
        // (the top of its carrying chain, handed to its particles and to the effects they carry)
        let root = fx.root.unwrap_or(fx_entity);
        // a new effect's world placement, set now (transforms propagate after this runs): one
        // without a parent is where its own transform says (a blast starts on the frame it goes
        // off), one with a parent at its own transform from the parent's last placement (a
        // muzzle effect and its light start on the shot's frame, a frame late before; the
        // parent's moved by a frame at most), so its attached particles and beam ribbons
        // (placed from it in `animate`) aren't drawn at the origin for that frame. A parent not
        // placed yet (made since this last ran: a missile and its trail, an effect particle's
        // carrier) makes it wait a frame, as every parented effect did before: a missile moves
        // from the frame after it's made, so its trail's time keeps with its flight
        if !fx.placed {
            match parent.map(|p| parents.get(p.parent())) {
                None => *at = GlobalTransform::from(*local),
                Some(Ok((g, _, _))) if !g.is_added() => *at = g.mul_transform(*local),
                // a bolt's flight effect (`Compiled::ride`) on its new shot at the top: from the
                // shot's own transform, emitting from its first frame as the bolt moves from its
                // first (play.rs `projectiles`); waiting a frame, its 0.1 s alpha ramp left the
                // Jax-iC's ball a faint smudge 2 frames out where the take's is bright
                Some(Ok((_, t, false))) if fx.fx.ride => *at = GlobalTransform::from(*t).mul_transform(*local),
                Some(_) => {
                    fx.placed = true;
                    continue;
                }
            }
        }
        // a counted effect on a parent at the top (a missile's trail): from the parent's own
        // transform this frame, not its placement from the last frame's propagation, so the
        // particles of each game frame (GAME_FRAME) are born along the missile's move up to
        // where it is then; they were born a frame behind it (2 m at 15 fps). The game's world
        // update runs the physics step, which moves the missile (FUN_00169e20 at 0xd9ad4),
        // before the objects' ticks (FUN_000d9840 at 0xd9d0b), where the trail's (0x21b7a0)
        // follows the missile (FUN_0021a700) and births along its move since the last frame
        // (and a bolt's flight effect, `Compiled::ride`: its head where the bolt is this frame,
        // not where it was the last, 2.7 m behind at 80 m/s and 30 fps)
        if let Some(Ok((_, t, false))) = parent.map(|p| parents.get(p.parent())) {
            if fx.fx.counted || fx.fx.ride {
                *at = GlobalTransform::from(*t).mul_transform(*local);
            }
        }
        let place = at.compute_transform();
        fx.placed = true;
        // its distance LOD (see LOD_TAN)
        if let (Some((centre, radius)), Some(eye)) = (fx.lod_sphere, eye) {
            let d = LOD_TAN * ((eye - place.transform_point(centre)).length() - radius).max(0.0);
            fx.lod = ((LOD_FAR - d) / (LOD_FAR - LOD_NEAR)).clamp(0.0, 1.0);
        }
        if !fx.active {
            fx.started = false;
            continue;
        }
        let fresh = !fx.started;
        fx.started = true;
        let compiled = fx.fx.clone();
        // the budget its particles count in (see Count, `AleEffect::staying`)
        let budget = compiled.placed || fx.stays;
        // a counted effect's game frames this render frame: those its time reaches (GAME_FRAME)
        let mut ticks = vec![];
        if compiled.counted {
            // (1e-5 s of slack: the effect's time is a float sum of frame times, which can land
            // a hair short of a game frame due at this frame's end and put it off a frame)
            while (fx.ticks + 1) as f32 * GAME_FRAME <= fx.t + dt + 1e-5 {
                fx.ticks += 1;
                ticks.push(fx.ticks);
            }
        } else if compiled.beam {
            // a beam on the demo's count steps a game frame at a time too (FUN_00065800 runs
            // once a game frame), each frame read at its start: those starting in this render
            // frame (the slack keeps the next frame's start, which this frame's end can land a
            // hair past, for the next)
            while fx.ticks as f32 * GAME_FRAME < fx.t + dt - 1e-5 {
                fx.ticks += 1;
                ticks.push(fx.ticks);
            }
        }
        let (from, from_turn) = fx.prev.unwrap_or((place.translation, place.rotation));
        let start = fx.t;
        // the share of this render frame's move (from the last place to this one) at the
        // effect's time `s`
        let share = |s: f32| ((s - start) / dt.max(1e-6)).clamp(0.0, 1.0);
        for (i, pair) in compiled.pairs.iter().enumerate() {
            // (an effect run without its rings, `AleEffect::without_rings`: those pairs make nothing)
            if fx.no_rings && pair.ring {
                continue;
            }
            let em = &pair.emitter;
            let lifespan = em.float(LIFESPAN).unwrap_or(1.0).max(0.01);
            let sp = fx.sp;
            let mut batches = vec![];
            if compiled.counted {
                // the game's count, a batch a game frame, born at its end and spread over its
                // part of the move
                for &k in &ticks {
                    let at = k as f32 * GAME_FRAME;
                    // (run once: nothing after the update that reached its lifespan)
                    if fx.once && at - GAME_FRAME >= lifespan {
                        break;
                    }
                    let (n, t, elapsed) = game_count(&mut fx, i, em, lifespan, at, k == 1);
                    // (a beam's batch spreads over the emitter's time since its last batch, in
                    // place and age, as FUN_00065800 spreads every batch, `Batch::ages`; the
                    // other counted effects keep the game frame they were checked with)
                    let (span, ages) = if compiled.beam { (elapsed, elapsed) } else { (GAME_FRAME, 0.0) };
                    batches.push(Batch { n, t, span, from: share(at - GAME_FRAME), to: share(at), age: start - at, born: at, carried: None, ages });
                }
            } else if compiled.beam {
                // the demo's count a game frame at a time, read at the frame's start (#287):
                // whatever the render rate, the Rails' ribbon (rgun_beam) puts its first point
                // at the muzzle in the shot's first game frame and the next ones out along the
                // emitter's first game frame's move, as at 30 frames a second, where at 60 the
                // first render frame's 0.9 of a point carried over and the ribbon started 7 m
                // out (#287 take05 f190 has it from the muzzle)
                for &k in &ticks {
                    let at = (k - 1) as f32 * GAME_FRAME;
                    if fx.once && at >= lifespan {
                        break;
                    }
                    let t = at % lifespan;
                    let rate = em.curve(RATE, sp, t).unwrap_or(0.0).max(0.0);
                    let initial = em.int(INITIAL).unwrap_or(0).max(0) as usize;
                    // (no rate and no initial count: one particle when it starts, a gun's tracer)
                    let mut n = if k == 1 { if initial == 0 && rate == 0.0 { 1 } else { initial } } else { 0 };
                    fx.acc[i] += rate * GAME_FRAME;
                    n += fx.acc[i] as usize;
                    fx.acc[i] = fx.acc[i].fract();
                    // born at the game frame's start, within this render frame: placed back by
                    // its age at the render frame's start, as a counted batch is (`carried` None)
                    batches.push(Batch { n, t, span: GAME_FRAME, from: share(at), to: share(at + GAME_FRAME), age: start - at, born: at, carried: None, ages: 0.0 });
                }
            } else {
                if fx.once && fx.t >= lifespan {
                    continue;
                }
                // a finite emitter starts over while the effect stays on
                let t = fx.t % lifespan;
                let rate = em.curve(RATE, sp, t).unwrap_or(0.0).max(0.0);
                let initial = em.int(INITIAL).unwrap_or(0).max(0) as usize;
                // no rate and no initial count: its burst when it starts (exp-lrg-flash's 4),
                // else one particle (a gun's tracer)
                let burst = if compiled.recorded { em.curve(BURST, sp, 0.0).unwrap_or(0.0).round().max(1.0) as usize } else { 1 };
                let mut n = if fresh { if initial == 0 && rate == 0.0 { burst } else { initial } } else { 0 };
                let carried = fx.acc[i];
                fx.acc[i] += rate * dt;
                n += fx.acc[i] as usize;
                fx.acc[i] = fx.acc[i].fract();
                batches.push(Batch { n, t, span: dt, from: 0.0, to: 1.0, age: 0.0, born: fx.t, carried: Some(carried), ages: 0.0 });
            }
            for b in batches {
                let n = b.n;
                // a beam pair's ribbon, made with its first particles
                if let (true, Some(material), None) = (n > 0, &pair.beam, fx.strips[i]) {
                    let mesh = meshes.add(Mesh::new(bevy::render::mesh::PrimitiveTopology::TriangleList, RenderAssetUsages::default()));
                    // (never culled: its bounds would be those of its first few points, its mesh
                    // being rebuilt in the world every frame)
                    fx.strips[i] = Some(commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), NotShadowCaster,
                        bevy::render::view::NoFrustumCulling, Transform::default(), Visibility::default(),
                        BeamStrip { source: owner, root, pair: i, fx: compiled.clone(), mesh, age: 0.0, width: fx.beam_width })).id());
                }
                if n > 0 && std::env::var("BF_ALE_LOG").is_ok() {
                    println!("{} pair {i}: t {:.3} dt {dt:.4} emits {n} (alive {}) at {:.2}", compiled.name, b.born, count.others + count.placed, place.translation);
                }
                for j in 0..n {
                    if !count.room(budget) {
                        break;
                    }
                    // spread over the batch: the emitter's own animated offset and the effect's
                    // movement over it (a fast trail or a beam drawn down the line)
                    let g = (j + 1) as f32 / n as f32;
                    let f = b.from + (b.to - b.from) * g;
                    let tj = (b.t - b.span * (1.0 - g)).max(0.0);
                    let t = b.t;
                    let (at, rot) = (from.lerp(place.translation, f), from_turn.slerp(place.rotation, f));
                    let [offset, turn, _] = em.transform(TRANSFORM, tj);
                    let frame = rot * euler(turn);
                    // (a grenade effect's offsets are scaled by its entity's scale: play_energy.rs
                    // fits a bolt's reach to the body it strikes so)
                    let offset = if compiled.recorded { Vec3::from(offset) * place.scale } else { Vec3::from(offset) };
                    let origin = at + rot * offset;
                    let speed = em.curve(SPEED, sp, t).unwrap_or(0.0) * fx.factors.fast;
                    let c = |p: u32| em.curve(p, sp, t).unwrap_or(0.0);
                    let (local, dir) = match em.class {
                        CLASS_SPHERE if compiled.game_spawn() => {
                            // the game's sphere spawn (0x2a8a90): a direction of three draws in
                            // [-1, 1) normalised (0x2a8ce0), out MinRadius + r x (MaxRadius -
                            // MinRadius) along it, r in [-1, 1) (the node's +0x4c and +0x50,
                            // read each update into +0xec and +0xf0 at 0x2a8a20)
                            let d = (Vec3::new(fx.random(), fx.random(), fx.random()) * 2.0 - Vec3::ONE).normalize_or(Vec3::Y);
                            let (r0, r1) = (c(SPHERE_RADIUS[0]), c(SPHERE_RADIUS[1]));
                            (d * (r0 + (r1 - r0) * (fx.random() * 2.0 - 1.0)), d)
                        }
                        CLASS_CONE if compiled.game_spawn() => {
                            // the game's cone spawn (0x2aa190): the polar angle from +y MinSpread
                            // + r x (MaxSpread - MinSpread) and out MinRadius + r x (MaxRadius -
                            // MinRadius) along that way, each r in [-1, 1) (the node's +0x54 /
                            // +0x58 and +0x4c / +0x50, read each update at 0x2aa0d0)
                            let (lo, hi) = (c(CONE_SPREAD[0]), c(CONE_SPREAD[1]));
                            let d = spread(&mut fx, lo - (hi - lo), hi);
                            let (r0, r1) = (c(CONE_RADIUS[0]), c(CONE_RADIUS[1]));
                            (d * (r0 + (r1 - r0) * (fx.random() * 2.0 - 1.0)), d)
                        }
                        // (elsewhere the demo's own reading, which only attached particles start
                        // at: a sphere's radius [MinRadius, MaxRadius), a cone's out flat from its
                        // axis; #164)
                        CLASS_SPHERE => {
                            let d = spread(&mut fx, 0.0, 180.0);
                            let (r0, r1) = (c(SPHERE_RADIUS[0]), c(SPHERE_RADIUS[1]));
                            (d * (r0 + (r1 - r0) * fx.random()), d)
                        }
                        CLASS_CONE => {
                            let d = spread(&mut fx, c(CONE_SPREAD[0]), c(CONE_SPREAD[1]));
                            let (r0, r1) = (c(CONE_RADIUS[0]), c(CONE_RADIUS[1]));
                            let flat = Vec3::new(d.x, 0.0, d.z).normalize_or_zero();
                            (flat * (r0 + (r1 - r0) * fx.random()), d)
                        }
                        _ if compiled.game_spawn() => {
                            // the game's box and spread (see CUBE_REACH): [-1, 1) of the sizes
                            // to either side, a game cube's OffsetHeight [0, 2) of its height
                            let size = Vec3::new(c(CUBE[0]), c(CUBE[1]), c(CUBE[2])) * CUBE_REACH;
                            let mut r = Vec3::new(fx.random(), fx.random(), fx.random()) * 2.0 - Vec3::ONE;
                            if em.class == CLASS_CUBE && em.flag(ATTACHED) {
                                r.y += 1.0;
                            }
                            let (lo, hi) = (c(CUBE_SPREAD[0]), c(CUBE_SPREAD[1]));
                            let lo = if em.class == CLASS_FX_CUBE { lo - (hi - lo) } else { lo };
                            (r * size, spread(&mut fx, lo, hi))
                        }
                        _ => {
                            let size = Vec3::new(c(CUBE[0]), c(CUBE[1]), c(CUBE[2]));
                            let p = Vec3::new(fx.random() - 0.5, fx.random() - 0.5, fx.random() - 0.5) * size;
                            (p, spread(&mut fx, c(CUBE_SPREAD[0]), c(CUBE_SPREAD[1])))
                        }
                    };
                    let life = em.curve(LIFE, sp, t).unwrap_or(1.0).max(0.02);
                    // a particle carrying an effect lives no longer than that effect runs once
                    // (stun_grenade_master's 7.49 s particles carry 0.8 s bolts): it would carry an
                    // effect with nothing left to draw. But a staying run's that lives past
                    // ENDLESS_LIFESPAN, which carries its effect for good (`AleEffect::staying`)
                    let life = match &pair.child {
                        Some(c) if !(fx.stays && life > ENDLESS_LIFESPAN) => life.min(c.duration()),
                        _ => life,
                    };
                    // its particle space (`AleParticle::space`): the effect's turn as it's born
                    // and its appearance transform's turn at the effect's time then
                    let space = rot * euler(pair.app.transform(TRANSFORM, b.born)[1]);
                    let vel = frame * dir * speed;
                    // (in the holder's scope the smoke cards and a quad whose facing lies it along
                    // the effect's axis are left out, `AleEffect::hide_flat`: those of facings 0 and
                    // 2, whose normal is their space's or their motion's; 1 and 3 turn to the eye)
                    if fx.hide_flat && pair.blended {
                        continue;
                    }
                    if fx.hide_flat && (pair.facing == 0 || pair.facing == 2) {
                        let n = if pair.facing == 0 { space * (particle_turn(pair, sp, 0.0) * Vec3::Z) } else { axes(vel, space).0 };
                        if n.normalize_or_zero().dot(rot * Vec3::NEG_Z).abs() < 0.5 {
                            continue;
                        }
                    }
                    count.add(budget);
                    // attached (or the whole effect carried, `AleEffect::carried`): kept in the
                    // effect's frame (offset and turn without the effect's own)
                    let (owner, local, vel, space) = if pair.attached || fx.carried {
                        let inv = place.rotation.inverse();
                        (Some(owner), inv * (origin - place.translation) + inv * frame * local, inv * vel, inv * space)
                    } else {
                        // (it starts at the emitter, or under the placed rules and a beam's
                        // where the game's spawn for the emitter's shape puts it: the box
                        // (CUBE_REACH), the sphere 0x2a8a90 or the cone 0x2aa190 above,
                        // `Compiled::game_spawn`)
                        (None, if compiled.game_spawn() { local } else { Vec3::ZERO }, vel, space)
                    };
                    // the axis its quad is built about and its side (see FACING), from its
                    // velocity as it's born
                    let (axis, side) = axes(vel, space);
                    seq.0 += 1;
                    // a steady light's particles start at the moment within the frame the rate says
                    // they're due, so they come at even spacing (see `steady_rate`); a game frame's
                    // batch is born at its end
                    // (a beam's batch is aged over the emitter's time since its last batch, the
                    // newest new: `Batch::ages`)
                    let age = match (steady_rate(&compiled, pair), b.carried) {
                        (Some(rate), Some(carried)) => -((j + 1) as f32 - carried) / rate,
                        _ => b.age + b.ages * (1.0 - g),
                    };
                    // a game frame's batch, born before this render frame's end, starts back by
                    // its age (negative) along its way: `animate` moves every particle by the
                    // whole frame, so it stands where its age since its birth puts it
                    let back = if b.carried.is_none() { vel * age } else { Vec3::ZERO };
                    let (local, spawn) = match owner {
                        Some(_) => (local + back, origin + frame * local),
                        None => (local, origin + frame * local + back),
                    };
                    if ale_dump() == Some(compiled.name.as_str()) {
                        println!("{} pair {i}: born at {spawn:.2}, {:.2} m above its effect at {:.2}, velocity {vel:.2}, life {life:.2} s",
                                 compiled.name, spawn.y - place.translation.y, place.translation);
                    }
                    let particle = AleParticle { fx: compiled.clone(), pair: i, lod: fx.lod, factors: fx.factors, age, life, vel, sp, born: b.born, step: usize::MAX, level: FADE_STEPS,
                                                 space, axis, side, pose: Affine3A::ZERO, owner, local, turn: place.rotation, source: owner.unwrap_or(fx_entity),
                                                 seq: seq.0, root, placed: budget, rng: (fx.rng ^ (seq.0 as u32).wrapping_mul(0x85EB_CA6B)) | 1, since: 0.0 };
                    let at = Transform::from_translation(spawn).with_scale(Vec3::splat(0.001));
                    if let Some(child) = &pair.child {
                        // an effect appearance: the particle carries its effect, turned to face
                        // (+z) the way the particle goes along the ground and kept upright. The
                        // turn is an inference: the Energy recording's bolts run out every way
                        // from the middle, and the bolt's own reach runs along its +z
                        // (stun_grenade.emt's offset sweeps 0 -> 5.8 m along z)
                        let going = particle.vel;
                        let flat = Vec3::new(going.x, 0.0, going.z).normalize_or(Vec3::Z);
                        let carrier = commands.spawn((Transform::from_translation(at.translation).with_rotation(Quat::from_rotation_arc(Vec3::Z, flat)),
                                                      Visibility::default(), particle)).id();
                        let seed = fx.rng ^ (seq.0 as u32).wrapping_mul(0x9E37_79B9);
                        // (its particles answer to the top of the chain, and a staying run's carry on its budget)
                        let ridden = AleEffect { stays: fx.stays, root: Some(root), ..AleEffect::once(child.clone(), sp, seed) };
                        commands.spawn((Transform::default(), Visibility::default(), ridden, ChildOf(carrier)));
                    } else if pair.beam.is_some() {
                        // drawn by the ribbon, not as a quad
                        commands.spawn((at, particle));
                    } else if pair.light {
                        // (no light of its own: the effect's newest light particle is its lamp, `effect_lights`)
                        commands.spawn((at.with_scale(Vec3::ONE), particle));
                    } else {
                        // (its quad drawn where `animate` poses it, `place_quads`)
                        let quad = if pair.shape == 3 { assets.quads_base[FADE_STEPS].clone() } else { assets.quad() };
                        commands.spawn((Mesh3d(quad), MeshMaterial3d(pair.steps[0][0].clone()), NotShadowCaster, at, particle));
                    }
                }
            }
        }
        fx.t += dt;
        fx.prev = Some((place.translation, place.rotation));
    }
}

#[allow(clippy::type_complexity)]
fn animate(mut commands: Commands, time: Res<Time>, fixed: Option<Res<AleClock>>, assets: Option<Res<AleAssets>>,
           camera: Query<&GlobalTransform, (With<Camera3d>, Without<crate::scene::OffscreenView>)>,
           owners: Query<&GlobalTransform, (With<AleEffect>, Without<AleParticle>)>,
           mut lamps: ResMut<EffectLamps>,
           mut particles: Query<(Entity, &mut AleParticle, &mut Transform, Option<&mut MeshMaterial3d<StandardMaterial>>, Option<&mut Mesh3d>)>) {
    let dt = clock(&time, fixed);
    let view = camera.iter().next().map(|c| c.compute_transform()).unwrap_or_default();
    let (view_turn, eye) = (view.rotation, view.translation);
    lamps.0.clear();
    for (e, mut p, mut tr, mat, mesh) in &mut particles {
        p.age += dt;
        if p.age >= p.life {
            commands.entity(e).despawn();
            continue;
        }
        let k = p.age / p.life;
        let fx = p.fx.clone();
        let pair = &fx.pairs[p.pair];
        let app = &pair.app;
        // its turbulence fields pull it once a game frame (CLASS_TURBULENCE), and a blast's air
        // fields drawn by the game's rules (AIR_RATE): how many game frames have ended since they
        // last did
        let pulls = if pair.fields.iter().any(|f| f.class == CLASS_TURBULENCE || (fx.blast && f.class == CLASS_AIR_FIELD)) {
            p.since += dt;
            let n = (p.since / GAME_FRAME).floor();
            p.since -= n * GAME_FRAME;
            n as u32
        } else {
            0
        };
        // its air fields: toward each one's wind (in the world's frame, see CLASS_AIR_FIELD)
        for field in &pair.fields {
            let t = p.born + p.age;
            // (a kill field moves nothing: it's tested once the particle has moved, below)
            if field.class == CLASS_KILL_FIELD {
                continue;
            }
            if field.class == CLASS_TURBULENCE {
                // toward a new random velocity each game frame (0x2a9590)
                let magnitude = field.curve(TURB_MAGNITUDE, p.sp, t).unwrap_or(0.0);
                let k = (GAME_FRAME * field.curve(TURB_APPROACH, p.sp, t).unwrap_or(0.0) * TURB_RATE).min(1.0);
                for _ in 0..pulls {
                    let d = Vec3::new(xorshift(&mut p.rng), xorshift(&mut p.rng), xorshift(&mut p.rng)) * 2.0 - Vec3::ONE;
                    let target = d.normalize_or_zero() * (xorshift(&mut p.rng) * 2.0 - 1.0) * magnitude;
                    let v = p.vel;
                    p.vel = v + (target - v) * k;
                }
                continue;
            }
            let wind = euler(field.transform(TRANSFORM, t)[1]) * Vec3::Y * field.curve(AIR_MAGNITUDE, p.sp, t).unwrap_or(0.0);
            if fx.blast {
                // the game's: dt x Approach x AIR_RATE of the way a game frame (0x2aa800,
                // 0x2aa8f0), Approach read at the field's time (the effect's) after the frame
                let k = (GAME_FRAME * field.curve(AIR_APPROACH, p.sp, t).unwrap_or(0.0) * AIR_RATE).clamp(0.0, 1.0);
                for _ in 0..pulls {
                    let v = p.vel;
                    p.vel = v + (wind - v) * k;
                }
                continue;
            }
            let approach = field.curve(AIR_APPROACH, p.sp, t).unwrap_or(0.0).clamp(0.0, 1.0);
            let k = 1.0 - (1.0 - approach).powf(dt * APPROACH_FPS);
            let v = p.vel;
            p.vel = v + (wind - v) * k;
        }
        // attached particles ride on their effect (left where they are if it's gone)
        let mut turn = Quat::IDENTITY;
        match p.owner.map(|o| owners.get(o)) {
            Some(Ok(o)) => {
                let o = o.compute_transform();
                let v = p.vel;
                p.local += v * dt;
                tr.translation = o.translation + o.rotation * p.local;
                turn = o.rotation;
                p.turn = turn;
            }
            // a bolt's head (`Compiled::ride`): gone with its bolt. Left in the world, the
            // Jax-iC's (thrown out at 3.6 m/s, growing to 1.4 x 3.8 m) flew apart over the hit as
            // lavender sheets metres wide; the takes show none after a hit, the head's glow ending
            // with the bolt (todo/57 take05 +0.30 s)
            Some(Err(_)) if p.fx.ride => {
                commands.entity(e).despawn();
                continue;
            }
            Some(Err(_)) => {
                // the effect is gone: go on in the world from its last frame
                p.owner = None;
                let last = p.turn;
                p.vel = last * p.vel;
                p.space = last * p.space;
                p.axis = last * p.axis;
                p.side = last * p.side;
                p.turn = Quat::IDENTITY;
            }
            None => tr.translation += p.vel * dt,
        }
        // its kill fields (see CLASS_KILL_FIELD): each one's plane where its effect is, its
        // transform read at the effect's user parameter and time; past it, the particle dies
        if pair.fields.iter().any(|f| f.class == CLASS_KILL_FIELD) {
            if let Ok(o) = owners.get(p.source) {
                let place = o.compute_transform();
                let t = p.born + p.age;
                let killed = pair.fields.iter().filter(|f| f.class == CLASS_KILL_FIELD).any(|f| {
                    let [offset, turn, _] = f.transform_at(TRANSFORM, p.sp, t);
                    let point = place.translation + place.rotation * Vec3::from(offset);
                    let normal = place.rotation * euler(turn) * Vec3::Y;
                    (tr.translation - point).dot(normal) < 0.0
                });
                if killed {
                    commands.entity(e).despawn();
                    continue;
                }
            }
        }
        // an upright streak rises by its appearance's offset over its age (see `Pair::rise`; in
        // the world's frame: the blasts are placed upright)
        if let Some(end) = pair.rise {
            let at = |t: f32| Vec3::from(app.transform(TRANSFORM, t.clamp(0.0, end * 0.9999))[0]);
            tr.translation += at(p.age) - at(p.age - dt);
        }
        // a facing-2 or -3 quad's axis follows its velocity while it moves, its side kept square
        // to it (the appearance update, 0x2a1934-0x2a1a29; facings 0 and 1 keep the first)
        if pair.facing >= 2 && p.vel.length_squared() > MOVING {
            p.axis = p.vel.normalize();
            p.side = square_to(p.side, p.axis);
        }
        // the appearance's LOD curve at its effect's LOD (APP_LOD), on its size
        let lod_scale = if p.fx.counted { app.floats(APP_LOD, p.sp, p.lod).unwrap_or(1.0) } else { 1.0 };
        // a light's: the effect's lamp is its newest particle's place, Size curve (its reach, in
        // m, with no LOD factor: the appearance's +0xd0 method reads the Size curve alone, where
        // its bounds method 0x2a12f0 multiplies the LOD curve in) and Color curve (its colour),
        // at its age / life (`EffectLamps`); the alpha counts for nothing
        if pair.light {
            let range = app.floats(SIZE, p.sp, k).unwrap_or(1.0).max(0.0);
            let colour = app.color(COLOR, p.sp, k).unwrap_or([1.0; 3]);
            lamps.offer(p.source, EffectLamp { seq: p.seq, at: tr.translation, range, colour });
            continue;
        }
        // a quad (a beam's particle has none: its ribbon draws it)
        let (Some(mut mat), Some(mut mesh), Some(assets)) = (mat, mesh, assets.as_deref()) else { continue };
        let size = app.floats(SIZE, p.sp, k).unwrap_or(1.0).max(0.0) * lod_scale;
        let width = (size * app.floats(WIDTH, p.sp, k).unwrap_or(1.0)).max(0.001) * p.factors.wide;
        let height = (size * app.floats(ASPECT, p.sp, k).unwrap_or(1.0)).max(0.001) * p.factors.long;
        // its axes by its facing type (see FACING), in the world: its particle space by the
        // particle transform at its age (facing 0), the camera (1), its axis and side (2, 3)
        let at = tr.translation;
        let space = if pair.facing == 0 { Mat3::from_quat(turn * p.space) * particle_turn(pair, p.sp, k) } else { Mat3::IDENTITY };
        let axes = Facing::of(pair.facing, space, view_turn, turn * p.axis, turn * p.side, eye - at);
        // turned by its Rotate and sized (the game's shape 2 spans -1..1 of its Scale, see SHAPE)
        let across = if pair.shape == 2 { 2.0 } else { 1.0 };
        let mut pose = axes.pose(app.floats(ROTATE, p.sp, k).unwrap_or(0.0), Vec2::new(width, height) * across, at);
        // its trailing edge a game frame's move back (MOTION_BLUR: the shader's step is the
        // appearance update's, which runs once a game frame)
        if pair.blur {
            pose = blur_edge(pose, turn * p.axis, turn * p.vel * GAME_FRAME, pair.shape == 3);
        }
        // an AngleFadeOut quad's fade by the angle between its facing's normal and the way from
        // it to the eye (see ANGLE_FADE_GONE), in FADE_STEPS; none left, it isn't drawn. (Times
        // its effect's own factor, `Factors::strong`, as far up as there are quads)
        let whole = FADE_STEPS as f32 * p.factors.strong;
        let level = if pair.fade {
            let cos = axes.n.normalize_or_zero().dot((eye - at).normalize_or_zero());
            (angle_fade(cos) * whole).round() as usize
        } else {
            whole.round() as usize
        }.min(assets.quads.len() - 1);
        p.pose = if level == 0 { Affine3A::ZERO } else { pose };
        if level == 0 {
            continue;
        }
        if level != p.level {
            p.level = level;
            mesh.0 = if pair.shape == 3 { assets.quads_base[level].clone() } else { assets.quads[level].clone() };
        }
        let step = ((k * STEPS as f32) as usize).min(STEPS - 1);
        let frames = pair.steps[step].len();
        let frame = match pair.frame {
            FrameMode::Play => (p.age * pair.fps) as usize % frames,
            FrameMode::Hold(v) => ((v * frames as f32) as usize).min(frames - 1),
            FrameMode::Life => ((app.floats(TEX_FRAME, p.sp, k).unwrap_or(0.0).clamp(0.0, 1.0) * frames as f32) as usize).min(frames - 1),
        };
        if step * 1000 + frame != p.step {
            p.step = step * 1000 + frame;
            mat.0 = pair.steps[step][frame].clone();
        }
    }
}

/// Draws each particle's quad where `animate` posed it (`AleParticle::pose`): its GlobalTransform
/// set once the transforms have propagated (and before visibility is worked out), since a
/// motion-blurred quad's sheared frame (MOTION_BLUR) is no Transform's.
fn place_quads(mut quads: Query<(&AleParticle, &mut GlobalTransform), With<Mesh3d>>) {
    for (p, mut g) in &mut quads {
        *g = GlobalTransform::from(p.pose);
    }
}

/// Beam ribbons: each joins its effect's live particles of its pair, oldest to newest, as a
/// strip facing the camera, with the appearance's width and colour x alpha at each particle's
/// age. A ribbon goes when its particles have.
fn beams(mut commands: Commands, time: Res<Time>, fixed: Option<Res<AleClock>>, mut meshes: ResMut<Assets<Mesh>>,
         camera: Query<&GlobalTransform, (With<Camera3d>, Without<crate::scene::OffscreenView>)>, particles: Query<(&AleParticle, &Transform)>,
         effects: Query<(), With<AleEffect>>, mut strips: Query<(Entity, &mut BeamStrip, &mut MeshMaterial3d<StandardMaterial>)>) {
    let dt = clock(&time, fixed);
    let eye = camera.iter().next().map(|c| c.translation()).unwrap_or_default();
    let mut points: HashMap<(Entity, usize), Vec<(u64, Vec3, f32, f32)>> = HashMap::new();
    for (p, tr) in &particles {
        if p.fx.pairs[p.pair].beam.is_some() {
            points.entry((p.source, p.pair)).or_default().push((p.seq, tr.translation, p.age / p.life, p.sp));
        }
    }
    for (e, mut strip, mut material) in &mut strips {
        strip.age += dt;
        // an animated beam texture steps through its frames at its own rate
        let pair = &strip.fx.pairs[strip.pair];
        if let Some(frames) = pair.steps.first().filter(|f| f.len() > 1) {
            let m = &frames[(strip.age * pair.fps) as usize % frames.len()];
            if material.0 != *m {
                material.0 = m.clone();
            }
        }
        let mut pts = points.remove(&(strip.source, strip.pair)).unwrap_or_default();
        // the ribbon goes when its effect has and its particles have died
        if pts.is_empty() && strip.age > 0.2 && effects.get(strip.source).is_err() {
            commands.entity(e).despawn();
            continue;
        }
        pts.sort_by_key(|p| p.0);
        // particles born together at one spot (several a frame from a still emitter) make one
        // point of the ribbon
        pts.dedup_by(|b, a| a.1.distance_squared(b.1) < 1e-4);
        let app = &strip.fx.pairs[strip.pair].app;
        let (mut pos, mut col, mut uv, mut idx) = (vec![], vec![], vec![], vec![]);
        if std::env::var("BF_ALE_LOG").is_ok() && !pts.is_empty() {
            let (f, l) = (pts[0], pts[pts.len() - 1]);
            println!("  ribbon {} pair {}: {} points {:.1} .. {:.1}, width {:.2} alpha {:.2}", strip.fx.name, strip.pair, pts.len(), f.1, l.1,
                     app.floats(BEAM_WIDTH, f.3, f.2).unwrap_or(-1.0), app.floats(BEAM_ALPHA, f.3, f.2).unwrap_or(-1.0));
        }
        let n = pts.len();
        for (i, &(_, p, k, sp)) in pts.iter().enumerate() {
            let prev = pts[i.saturating_sub(1)].1;
            let next = pts[(i + 1).min(n - 1)].1;
            let along = (next - prev).normalize_or_zero();
            let side = along.cross((eye - p).normalize_or_zero()).normalize_or_zero();
            let w = app.floats(BEAM_WIDTH, sp, k).unwrap_or(0.2).max(0.0) * 0.5 * strip.width;
            let [r, g, b] = app.color(BEAM_COLOR, sp, k).unwrap_or([1.0; 3]);
            let a = app.floats(BEAM_ALPHA, sp, k).unwrap_or(1.0).clamp(0.0, 1.0);
            let u = if n > 1 { i as f32 / (n - 1) as f32 } else { 0.0 };
            // the beam textures run along v (as the `tracer` sprite, stretched in y, shows)
            for (s, across) in [(-1.0, 0.0), (1.0, 1.0)] {
                pos.push((p + side * w * s).to_array());
                col.push([r, g, b, a]);
                uv.push([across, u]);
            }
            if i + 1 < n {
                let j = (i * 2) as u32;
                idx.extend_from_slice(&[j, j + 1, j + 2, j + 1, j + 3, j + 2]);
            }
        }
        if let Some(mesh) = meshes.get_mut(&strip.mesh) {
            mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
            mesh.insert_indices(bevy::render::mesh::Indices::U32(idx));
        }
    }
}

/// Start the idle effects of the level's placed objects (the power-ups' icons: object type ->
/// idle effect type -> its ALE effects). Returns how many started. A spawn-trigger's template's
/// only with `templates`: in the game it isn't in the world, and its copies start their own where
/// the trigger puts them (bf_play's play_pickup_spawns.rs, #278: every power-up of the multiplayer
/// maps), so bf_play leaves them out; the level viewer (bf_level) shows the pickups where they're
/// placed, their icons with them.
pub fn spawn_idle_effects(commands: &mut Commands, game: &mut Game, level: &crate::bf::level::Level, assets: &mut AleAssets,
                          images: &mut Assets<Image>, materials: &mut Assets<StandardMaterial>, templates: bool) -> usize {
    let mut n = 0;
    let template = level.spawn_templates();
    for (i, o) in level.objects.iter().enumerate() {
        if !templates && template.contains(&o.name) {
            continue;
        }
        let Some(list) = game.idle_effects.get(&o.kind).and_then(|t| game.effect_types.get(t)).cloned() else { continue };
        for effect in list {
            if let Some(fx) = assets.load(game, images, materials, effect) {
                n += 1;
                if std::env::var("BF_LEVEL_DUMP").is_ok() {
                    println!("idle effect {} at {:.2}", fx.name, o.transform.w_axis.truncate());
                }
                commands.spawn((Transform::from_matrix(o.transform), Visibility::default(),
                                AleEffect::new(fx, 0.0, 0x9E37_79B9 ^ (i as u32).wrapping_mul(0x85EB_CA6B)),
                                Name::new(format!("idle effect h_{effect:08x}"))));
            }
        }
    }
    n
}

/// Test hook (an environment variable): set, `spawn_placed_effects` starts the placed effects
/// whose curves vary with the user parameter too (`Compiled::varies_with_user`), which it holds
/// out otherwise. Five of the effects levels place do: s-lavalight and s-lavapool (34
/// placements each, the lava pools' glows), slava-cavern-splash (50), duststorm_med (19) and
/// env_fl_mdsplash (2). An object starts with its type's user parameter, 1 on nearly every type,
/// and the game draws them with it: FUN_0021c380 sets the object's +0xbc before FUN_00219fc0
/// makes its slots (0x21a1fc), FUN_0008f5d0 hands it to each ALE effect it makes (the effect's
/// +0x18, 0x2abaa0), which sets each of its nodes' (their +0x60, 0x66a00: the +0x88 their curves
/// are read at). So the tutorial's s-lavalight runs its large variant: 14 a second 4.9 m sheets
/// of sidedistortion2.tga up to 21 m tall over a 23 x 22 m box, added at an alpha of 0.108.
/// The demo draws them far too strongly: an orange curtain over the whole view of the lava yard
/// (its pool at (41.5, -32.3)) that take08 doesn't show at 100-134 s, where the far hills stay
/// clear behind it. A faint added sheet taken as linear light by the demo (`Source`; #165, the
/// effects' brightness) is the likely cause: they're left out until that's drawn as the
/// console does. The same hook runs the held-out effects of a spawn-trigger's copy at the game's
/// user parameter (play_triggers.rs `spawn_copy`, #631), as it does the placed ones.
pub const PLACED_VARIANTS: &str = "BF_PLACED_FX_VARIANTS";

/// A placed effect object started (`spawn_placed_effects`): its name (what a destroyer-trigger
/// names it by), the object it's attached to (`EffectObject::parent`, 0 for none), the object
/// whose hardpoint it sits at (`EffectObject::holder`, 0 for none) and the entities its ALE
/// effects run on.
pub struct PlacedEffect {
    pub name: u32,
    pub parent: u32,
    pub holder: u32,
    pub entities: Vec<Entity>,
}

/// Start the level's placed effect objects (#258; `Level::effect_objects`). The world ticks
/// every effect object it holds from the level's start (0x21b7a0), and the object made its ALE
/// effects as it was made (FUN_00219fc0), so each placement runs its effect type's ALE effects
/// and its light effect where it's placed:
///  * not a spawn-trigger's template: the game takes those out of the world as their
///    spawn-trigger links (FUN_000dfe90), and a trigger makes copies of them (play_triggers.rs
///    `spawn_copy`: the tutorial's lava jet and farcast pads);
///  * not one whose `<parent Type="1">` link finds no object (the level's empty `parent=""`,
///    `Link::effect_gone`): its first tick detaches it, its emitters and light stopped before a
///    particle is made (FUN_0021a700 with the +0x10c bit 1 its constructor sets; #327: e16's
///    h_1f4f877f);
///  * not one whose life (its `lifetime`, else its type's max-life) is 0: its first tick takes
///    it away (0x21b8e0; e01's exp_gasmain);
///  * not a type that shows an idle effect (`spawn_idle_effects` starts those; no effect type
///    has one);
///  * not an ALE effect whose curves vary with the user parameter (held out: PLACED_VARIANTS);
///  * each emitter runs once, for its lifespan: the game's emitter flags itself done once its
///    time passes its lifespan (0x2a5b10) and FUN_00065800 stops it then. The ambient ones run
///    for 1e10 s; the few explosions levels place (e34's exp-oxy) go off once as the level
///    starts;
///  * with the type's user parameter (`EffectType::user`), its bounding sphere for the distance
///    LOD (`EffectType::bounds`), the game's count and the placed rules (`load_placed`);
///  * a camera-attached type's objects follow the camera (`FollowCamera`); an alchemy entry with
///    a creation-time starts that much later (`StartAfter`), one later than the object's life
///    never.
///
/// Not run: their sounds and damage areas (exp-oxy's), a finite life's end (no placement's life
/// is under 90 days) and the restart at its end of a type flagged h_0d5e990b (its +0x24: the
/// tick calls FUN_0021c500 instead of taking it away, 0x21b9bb), and each alchemy entry's own
/// max-life (the slot's +8, which FUN_0021a850 reads: FLT_MAX on nearly every entry, 10 s on
/// h_f90c728a's in m01_a/b and m05_b/y; they run on). An object attached to another
/// (`PlacedEffect::parent`, `holder`) is left to the caller to take away or stop with it
/// (bf_play's play_placed_fx.rs). BF_LEVEL_DUMP lists them.
pub fn spawn_placed_effects(commands: &mut Commands, game: &mut Game, level: &crate::bf::level::Level, assets: &mut AleAssets,
                            images: &mut Assets<Image>, materials: &mut Assets<StandardMaterial>) -> Vec<PlacedEffect> {
    let templates = level.spawn_templates();
    let dump = std::env::var("BF_LEVEL_DUMP").is_ok();
    let variants = std::env::var(PLACED_VARIANTS).is_ok();
    let mut out = vec![];
    for (i, o) in level.effect_objects.iter().enumerate() {
        if templates.contains(&o.name) || game.idle_effects.contains_key(&o.kind) {
            continue;
        }
        // (an object link that finds no object: its first tick detaches the effect, FUN_0021a700; #327)
        if o.link.effect_gone() {
            if dump {
                println!("placed effect object h_{:08x} (type h_{:08x}) detached at its first tick: its parent link finds no object", o.name, o.kind);
            }
            continue;
        }
        let Some(def) = game.effect_type_defs.get(&o.kind).cloned() else { continue };
        let life = o.lifetime.unwrap_or(def.max_life);
        if life <= 0.0 {
            continue;
        }
        let distance = o.distance.unwrap_or(def.distance);
        // its effects with their creation-times, then its light effect (at once)
        let list = def.effects.iter().copied().zip(def.starts.iter().copied().chain(std::iter::repeat(0.0)))
            .chain((def.light != 0).then_some((def.light, 0.0)));
        let mut entities = vec![];
        for (k, (effect, start)) in list.enumerate() {
            if start >= life {
                continue;
            }
            let Some(fx) = assets.load_placed(game, images, materials, effect) else { continue };
            // (held out: the demo draws their variant far too strongly, see PLACED_VARIANTS)
            if fx.varies_with_user() && !variants {
                if dump {
                    println!("placed effect {} (type h_{:08x}, object h_{:08x}) held out: its curves vary with the user parameter", fx.name, o.kind, o.name);
                }
                continue;
            }
            if dump {
                println!("placed effect {} (type h_{:08x}, object h_{:08x}) at {:.2}{}{}", fx.name, o.kind, o.name, o.transform.w_axis.truncate(),
                         if def.camera { format!(", at the camera ({distance} m)") } else { String::new() },
                         if start > 0.0 { format!(", from {start} s") } else { String::new() });
            }
            let seed = 0x2545_F491 ^ (i as u32).wrapping_mul(0x85EB_CA6B) ^ (k as u32).wrapping_mul(0x9E37_79B9);
            let mut run = AleEffect::once(fx, def.user, seed).with_lod_sphere(def.bounds);
            run.active = start <= 0.0;
            let mut e = commands.spawn((Transform::from_matrix(o.transform), Visibility::default(), run, Name::new(format!("placed effect h_{effect:08x}"))));
            if def.camera {
                e.insert(FollowCamera(distance));
            }
            if start > 0.0 {
                e.insert(StartAfter(start));
            }
            entities.push(e.id());
        }
        if !entities.is_empty() {
            out.push(PlacedEffect { name: o.name, parent: o.parent, holder: o.holder, entities });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pair's last particle (#691's continuous loop, `Pair::last_emit`), on the rate curves the data has:
    /// exp_gasmain.emt's falls to 0 at 10.17 s of its 11 s; fire_short.emt's repeats (flags 0x10), so it runs
    /// its 10 s; a rate that ends above 0, or none at all with a value, its lifespan; no rate and an emit-count
    /// key at 0.3 s, then.
    #[test]
    fn an_emitter_is_done_when_its_rate_ends_for_good() {
        use crate::bf::ale::{Curve, Value};
        let pair = |span: f32, rate: Value, counts: Option<Value>| {
            let mut params = HashMap::from([(LIFESPAN, Value::Float(span)), (RATE, rate)]);
            if let Some(c) = counts {
                params.insert(BURST, c);
            }
            Pair::bare(Node { class: 0, name: "test".into(), params }, Node { class: 0, name: "app".into(), params: HashMap::new() }, false)
        };
        let jet = vec![(0.2108, 0.0), (0.4523, 19.19), (9.9786, 19.70), (10.1658, 0.0)];
        assert!((pair(11.0, Value::Curve(Curve(vec![(0.0, 100.0, 205, jet.clone())])), None).last_emit() - 10.1658).abs() < 1e-4);
        let fire = vec![(0.1854, 14.93), (8.9033, 11.82), (9.4434, 0.0)];
        assert_eq!(pair(10.0, Value::Curve(Curve(vec![(0.0, 100.0, 16, fire)])), None).last_emit(), 10.0);
        let on = vec![(0.1, 0.0), (0.2, 5.0)];
        assert_eq!(pair(3.0, Value::Curve(Curve(vec![(0.0, 100.0, 4, on)])), None).last_emit(), 3.0);
        assert_eq!(pair(3.0, Value::Curve(Curve(vec![(0.0, 40.0, 4, vec![])])), None).last_emit(), 3.0);
        // (two variants: the later end holds for the blend of both)
        let two = Value::Curve(Curve(vec![(0.0, 100.0, 4, jet), (1.0, 100.0, 4, vec![(0.1, 3.0), (2.5, 0.0)])]));
        assert!((pair(11.0, two, None).last_emit() - 10.1658).abs() < 1e-4);
        let count = Value::Curve(Curve(vec![(0.0, 0.0, 4, vec![(0.0, 27.0), (0.3, 38.0)])]));
        assert!((pair(1.0, Value::Curve(Curve(vec![(0.0, 0.0, 4, vec![])])), Some(count)).last_emit() - 0.3).abs() < 1e-6);
    }

    /// GeneralApp_AngleFadeOut (#287): whole seen square or up to 20 degrees off edge-on, nothing
    /// within 5, either side of the quad; between, the shader's squared ramp.
    #[test]
    fn angle_fade_runs_from_twenty_degrees_to_five() {
        let at = |deg: f32| angle_fade(deg.to_radians().sin());
        assert_eq!(at(90.0), 1.0);
        assert!((at(20.0) - 1.0).abs() < 1e-3);
        assert_eq!(at(5.0), 0.0);
        assert_eq!(at(0.0), 0.0);
        assert!((angle_fade(-0.2) - angle_fade(0.2)).abs() < 1e-6);
        let mid = at(12.0);
        assert!(mid > 0.1 && mid < 0.5, "{mid}");
    }

    fn near(a: Vec3, b: Vec3) -> bool {
        (a - b).length() < 1e-4
    }

    /// Facing 2 (#286): the quad's plane is square to the particle's axis (its normal the axis),
    /// its height along the side.
    #[test]
    fn facing_two_is_square_to_the_motion() {
        let axis = Vec3::new(1.0, 2.0, -0.5).normalize();
        let side = square_to(Vec3::Y, axis);
        let f = Facing::of(2, Mat3::IDENTITY, Quat::IDENTITY, axis, side, Vec3::Z);
        assert!(near(f.n, axis));
        assert!(f.x.dot(axis).abs() < 1e-5 && f.y.dot(axis).abs() < 1e-5);
        assert!(near(f.y, side));
        let pose = f.pose(0.7, Vec2::new(2.0, 3.0), Vec3::ZERO);
        assert!(Vec3::from(pose.z_axis).cross(axis).length() < 1e-4);
    }

    /// Facing 3 (#286): the height runs along the axis, the width square to it and to the way to
    /// the eye, so the quad faces the eye as far as it can (its normal toward or away from it).
    #[test]
    fn facing_three_runs_along_the_motion_and_faces_the_eye() {
        let f = Facing::of(3, Mat3::IDENTITY, Quat::IDENTITY, Vec3::X, Vec3::Y, Vec3::Z * 10.0);
        assert!(near(f.y, Vec3::X));
        assert!(near(f.x, -Vec3::Y));
        assert!(f.n.cross(Vec3::Z).length() < 1e-5);
        // seen right along its motion: some width square to it, and the fade has it gone
        let along = Facing::of(3, Mat3::IDENTITY, Quat::IDENTITY, Vec3::X, Vec3::Y, Vec3::X * 5.0);
        assert!(along.x.dot(Vec3::X).abs() < 1e-5 && along.x.length() > 0.99);
        assert_eq!(angle_fade(along.n.dot(Vec3::X)), 0.0);
    }

    /// Facings 0 and 1: the particle space's own axes (turned by the particle transform), the
    /// camera's; and Rotate turns the quad's axes x' = x cos r - y sin r, y' = x sin r + y cos r.
    #[test]
    fn facings_zero_and_one_and_the_rotate() {
        let flat = Mat3::from_rotation_x(90f32.to_radians());
        let f = Facing::of(0, flat, Quat::IDENTITY, Vec3::Z, Vec3::Y, Vec3::Z);
        assert!(near(f.n, -Vec3::Y), "{:?}", f.n);
        let view = Quat::from_rotation_y(0.4);
        let f = Facing::of(1, Mat3::IDENTITY, view, Vec3::Z, Vec3::Y, Vec3::Z);
        assert!(near(f.x, view * Vec3::X) && near(f.y, view * Vec3::Y));
        let pose = Facing { x: Vec3::X, y: Vec3::Y, n: Vec3::Z }.pose(std::f32::consts::FRAC_PI_2, Vec2::ONE, Vec3::ZERO);
        assert!(near(pose.x_axis.into(), -Vec3::Y) && near(pose.y_axis.into(), Vec3::X));
    }

    /// A new particle's axis and side (0x2a155f-0x2a1795): born still, +z and y of its particle
    /// space; moving, its velocity, the side from the space's y, or its x when the axis points
    /// up past SIDE_UP, square to the axis either way.
    #[test]
    fn a_new_particles_axis_and_side() {
        let space = Quat::from_rotation_x(-0.5);
        let (a, s) = axes(Vec3::ZERO, space);
        assert!(near(a, space * Vec3::Z) && near(s, space * Vec3::Y));
        let (a, s) = axes(Vec3::new(3.0, 0.0, 4.0), Quat::IDENTITY);
        assert!(near(a, Vec3::new(0.6, 0.0, 0.8)) && near(s, Vec3::Y));
        let (a, s) = axes(Vec3::new(0.0, 10.0, 0.5), Quat::IDENTITY);
        assert!(a.y > SIDE_UP && s.dot(a).abs() < 1e-5 && s.x > 0.99, "{s:?}");
        let (a, s) = axes(Vec3::new(0.0, 1.0, 1.0), Quat::IDENTITY);
        assert!(s.dot(a).abs() < 1e-5 && s.y > 0.7, "{s:?}");
    }

    /// GeneralApp_MotionBlur (MOTION_BLUR): the corners behind the particle along its axis move
    /// back by the step, the ones ahead stay; a quad square to its axis doesn't stretch.
    #[test]
    fn motion_blur_moves_the_trailing_edge() {
        let f = Facing::of(3, Mat3::IDENTITY, Quat::IDENTITY, Vec3::X, Vec3::Y, Vec3::Z);
        let pose = f.pose(0.3, Vec2::new(0.5, 2.0), Vec3::new(1.0, 2.0, 3.0));
        let step = Vec3::new(0.4, 0.1, -0.2);
        let blurred = blur_edge(pose, Vec3::X, step, false);
        for (cx, cy) in [(-0.5, -0.5), (-0.5, 0.5), (0.5, -0.5), (0.5, 0.5)] {
            let corner = Vec3::new(cx, cy, 0.0);
            let (was, now) = (pose.transform_point3(corner), blurred.transform_point3(corner));
            let behind = (was - Vec3::new(1.0, 2.0, 3.0)).dot(Vec3::X) < 0.0;
            assert!(near(now, if behind { was - step } else { was }), "{corner:?}: {was:?} -> {now:?}");
        }
        let square = Facing::of(2, Mat3::IDENTITY, Quat::IDENTITY, Vec3::X, Vec3::Y, Vec3::Z);
        let pose = square.pose(0.0, Vec2::ONE, Vec3::ZERO);
        assert_eq!(blur_edge(pose, Vec3::X, step, false), pose);
    }

    /// #272: a light effect has one lamp, its newest particle's (FUN_0021d270 reads the tail of its
    /// appearance's list, where new particles are linked, 0x2a1220 / 0x2a2710), whatever order the
    /// particles are offered in; two effects keep a lamp each.
    #[test]
    fn a_light_effect_keeps_its_newest_particle_as_its_lamp() {
        let lamp = |seq: u64, x: f32| EffectLamp { seq, at: Vec3::new(x, 0.0, 0.0), range: 4.7, colour: [0.69, 0.6, 0.26] };
        let (a, b) = (Entity::from_raw(1), Entity::from_raw(2));
        let mut lamps = EffectLamps::default();
        for (seq, x) in [(7, 1.0), (9, 2.0), (8, 3.0)] {
            lamps.offer(a, lamp(seq, x));
        }
        lamps.offer(b, lamp(3, 4.0));
        assert_eq!(lamps.0.len(), 2);
        assert_eq!(lamps.0[&a].at.x, 2.0, "the particle born ninth, not the one offered last");
        assert_eq!(lamps.0[&b].seq, 3);
    }
}
