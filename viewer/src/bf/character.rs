//! Characters straight from the level archives. Port of char_render.py.
//!
//!  objecttypes  character: motion-archetype ms_<name> + base mesh-name (compound archetype)
//!  objects      compound: PART list (bones, parent-first), joints (parent-part, parent-point),
//!               per-part inverse bind (local = R v + t, R stored row-major), LOD skin meshes
//!  .ivd         32-byte skinned vertices; indices as raw u16 strips/lists or NV2A push buffers
//!  materials    skin material (type h_eb58ab52) has no textures: the next material does
//!  animations   archetype-set <name> -> animations -> target bone -> channel in .chnl

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use bevy::math::{Mat3, Mat4, Quat, Vec3, Vec4};

use super::ale;
use super::archive::Archive;
use super::audio::{self, SoundBank, Surface};
use super::weapon::{self, Hardpoint, WeaponDef};
use super::bxml::{self, Element, SchemaSet, Value};
use super::character_type::{CharacterType, MotionSet, Placement};
use super::face::{FaceParams, FaceTable, SC_BASE};
use super::personality::{self, Personality};
use super::hash::h;
use super::texture::{self, TexInfo};

const SKIN_WRAPPER: u32 = 0xEB58_AB52;
/// The animated liquid shader (toxic rivers): its colour is "texture-1".
const LIQUID_SHADER: u32 = 0xF124_A774;
/// The self-lit shader's (h_f539fe8c: skies, pickup icons) one texture, "h_e01baa40" (also
/// the name of its colour constant).
const GLOW_TEXTURE: u32 = 0xE01B_AA40;
/// Terrain vertices (h_ef44f398; the game's vertex format table, slot 8: SHORT2 position, packed
/// normal, two float2 uvs, NORMSHORT3, 2 bytes). Its vertex shader (default.xbe 0x3d8bf8) splits
/// the first short into row and column (row * 65 + column) and scales both and the height
/// from shader constants that are set at run time; these values were fitted against the
/// level: the second uv set is exactly the 2 m grid / 10, heights land on 26-54 m (the level's
/// terrain range) and placed objects sit on the ground.
const TERRAIN_VERTEX: u32 = 0xEF44_F398;
const TERRAIN_ROW: u32 = 65;
const TERRAIN_CELL: f32 = 2.0;
const TERRAIN_HEIGHT: f32 = 1.0 / 16.0;
/// Where a terrain vertex keeps its tangent frame (`Geoset::frames`): the vertex declaration at
/// 0x3c9860 (entry 8 of the table at 0x3e2300) puts v11 at +0x18 as NORMSHORT3 (format 0x31: three
/// shorts / 32767) and v12 at +0x1e as PBYTE2 (0x24: two bytes / 255). Vertex program 0x38
/// (0x3d8bf8) reads them as a quaternion: v11 its x, y, z and w = c27.z - v12.x c27.w, and turns
/// the key light (c16) by it, 2 (v . c) v + (2 w^2 - 1) c + 2 w (v x c) (instructions 5-51), into
/// oD1 for the bump map. c27 isn't set for that program anywhere (no code loads it,
/// levels/terrain.md "The bump map"); w = 1 - 2 b / 255 is what the data says: on e40's terrain
/// (3311 vertices sampled) it gives |w| = sqrt(1 - |v|^2) to within 0.011 on average, the frame
/// turns each vertex's normal (v2) to +z (mean z 0.95; within 8 degrees on 58% of them, the rest
/// from a normal of the frame's own), its x axis points the way the colour's u grows (cos 0.98-0.99
/// on the flat vertices of all three layers) and its y the way v falls (cos 0.99). v12.y is the
/// vertex's baked light: the block's cell value (h_e2d79bad) at the vertex, 98.8% of them within
/// their four cells' values (`Level::terrain_light` already gives the demo that light).
const TERRAIN_FRAME: usize = 0x18;
/// The byte of v12 that holds the quaternion's w (see TERRAIN_FRAME).
const TERRAIN_FRAME_W: usize = 0x1E;
const H_WRAP_COUNT: u32 = 0xEDCA_4B16;
/// A wrapper material's opacity, 0-255 (e.g. 50 for a pickup's glow shell).
pub const H_WRAP_ALPHA: u32 = 0xE59D_69A0;

/// How a texture is sampled past its edges, per axis: a material's texture entry carries its
/// `address-u` / `address-v` (`TAM_WRAP`, `TAM_CLAMP` or `TAM_MIRROR`). The gates' leaves run
/// their texture 0..2 across with TAM_MIRROR: each leaf shows its picture and its mirror image.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Address {
    #[default]
    Wrap,
    Clamp,
    Mirror,
}

impl Address {
    fn of(mode: u32) -> Address {
        match mode {
            m if m == h("TAM_CLAMP") => Address::Clamp,
            m if m == h("TAM_MIRROR") => Address::Mirror,
            _ => Address::Wrap,
        }
    }
}
const DT_QUAT: u32 = 0x0667_7BCB;
const DT_VEC: u32 = 0xF36D_8810;
/// A channel's data type: a transform, a translation then a rotation (FUN_00290810 makes its
/// readers; FUN_002340f0 plays it only on a transform joint, weapon.rs `TRANSFORM_JOINT`, or a
/// node with no joint). Every one in the data is compressed (`Game::channel_xform_keys`).
pub const DT_XFORM: u32 = 0x0690_1441;
/// A channel's data type h_fed99c09: an angle, radians, one f32 a frame. FUN_002340f0 plays it
/// only on a hinge joint (weapon.rs `HINGE_JOINT`), and its readers (vtables 0x391490 keyed,
/// 0x3911ec sampled) go between two frames the short way round (0x292230: a step of more than
/// pi wraps by 2 pi), where the float type h_e0b5650b's go straight (0x2920b0). e10's door
/// h_1e50b5e0 turns 0.279 rad over 1.47 s on one; the fans of e05 and e40 run on them.
pub const DT_ANGLE: u32 = 0xFED9_9C09;
const FT_KEYED: u32 = 0x00AD_833C;
const LIST_PRIM: u32 = 0x0E7A_B726;
const H_INVBIND: u32 = 0xE4B8_22AF;
const H_JOINT: u32 = 0x151A_CE78;
const H_PALETTE: u32 = 0xF133_0520;
const H_DRAW: u32 = 0xFDE5_0E9F;
/// A mesh geoset's bounding sphere: its radius attribute and its centre child (the names of an
/// archetype's and an effect type's alike; `Character::bounds`, `bounding_sphere`):
/// `bounding-sphere-radius` and `bounding-sphere-center`, names recovered by hashing.
const H_GEOSET_RADIUS: u32 = 0x1AB0_9530;
const H_GEOSET_CENTRE: u32 = H_ARCHETYPE_CENTRE;
const H_INTERVAL: u32 = 0xF63F_0F49;
/// Face clips shorter than this are held poses, shown at their first key: the viseme clips are
/// two keys over 0.033 s and `Sc_base` one key over no time (`face::SC_BASE`, duration 0).
/// Looping them would flip the mouth between its keys 30 times a second.
const STATIC_FACE: f32 = 0.1;
/// game-options `<difficulty-settings>` (name recovered by hashing): the campaign's difficulty
/// values (`Game::difficulty_settings`)
const H_DIFFICULTY_SETTINGS: u32 = 0xFFC1_BECB;
/// game-options `<radar>`'s h_14be5318 (settings +0x155, 0x19d6a0; name not recovered): see
/// `RadarOptions::by_activity`.
const H_RADAR_BY_ACTIVITY: u32 = 0x14BE_5318;
/// game-options `<radar>`'s h_ee13e943 (settings +0x15c, 0x19d6a0; name not recovered): its sound,
/// see `RadarOptions::sound`.
const H_RADAR_SOUND: u32 = 0xEE13_E943;

/// combat-target's damage-type factor list (h_142be76f; the shield holds an empty one of its own)
/// and an entry's factor (`<h_1d403525 Type=4 h_04653d86=0.05>`: Flint's for the Gas, common
/// objecttypes). Names unknown, read from the layout.
const H_DAMAGE_FACTORS: u32 = 0x142B_E76F;
const H_DAMAGE_FACTOR: u32 = 0x0465_3D86;
/// An object type's debris list and its entries' attributes (see `Debris`), and an effect
/// type's damage list (`<h_fb0a5f1d><Damage>`, see `AreaDamage`). Names unknown.
const H_DEBRIS_LIST: u32 = 0x197C_AF14;
const H_DEBRIS: u32 = 0x19C8_DF19;
const H_DEBRIS_MAIN: u32 = 0x1C1E_17FE;
const H_DEBRIS_DELAY: u32 = 0x1B6A_0EDE;
const H_DEBRIS_LIFE: u32 = 0xF2E4_E1A3;
const H_EFFECT_DAMAGE: u32 = 0xFB0A_5F1D;
/// An effect type's `<shake-effects>` entry, `shake` (name recovered by hashing; the list element
/// `h("shake-effects")` = 0x187484df; see `EffectShake`).
const H_EFFECT_SHAKE: u32 = 0xE669_6898;
/// An effect type's user parameter (`EffectType::user`; the type parser 0x1915b0 -> +0xc4).
const H_EFFECT_USER: u32 = 0x0C88_C46C;
/// An effect type's camera-attached flag (`EffectType::camera`; 0x1915b0 -> +0xc0).
const H_EFFECT_CAMERA: u32 = 0x1E40_FD68;
/// An effect type's distance in front of the camera (`EffectType::distance`; 0x1915b0 -> +0xbc).
const H_EFFECT_DISTANCE: u32 = 0xF639_899A;
/// An archetype's centre point (`<h_e99750a9>x y z</h_e99750a9>`), see `Game::archetype_centre`.
const H_ARCHETYPE_CENTRE: u32 = 0xE997_50A9;
/// An object type's `<events><event>` record (0x1c bytes, its attribute parser FUN_00191ed0):
/// `state` (h_0f8084c9, +0), the event's name field h_05db8834 (+8, a name: FUN_00238370) and its
/// effect h_ed0c9fac (+0x10; state 1's is the idle effect, `Game::idle_effects`). An inventory
/// type keeps the record of state n at its item data's +0x3c + 4n (FUN_00145fa0: type+0x19c for
/// state 0), which a power-up's "on" reads (`ItemType::look`).
const H_EVENT_NAME: u32 = 0x05DB_8834;
/// An `<events><event>` record's sound, h_fa04e025 (name not recovered): the sound its state change
/// plays (`ItemType::sounds`; the Power Blade's extend h_fefd4d04 and retract h_f36998bc, #145).
const H_EVENT_SOUND: u32 = 0xFA04_E025;
/// An inventory type's attached effects, `<base><h_18b6ab72><h_081398d6 effect-name>` x 8 (names not
/// recovered; character_type.rs reads a character's the same way): `ItemType::effects`.
const H_ITEM_ATTACHED: u32 = 0x18B6_AB72;
const H_ITEM_ATTACHED_EFFECT: u32 = 0x0813_98D6;
/// Collision: the objects file's surface table, its entries (name, h_e9e44859 = offset in the
/// .ipn) and the attribute an archetype / terrain block / blocker names its surface with.
pub(crate) const H_PHYSICS_FILE: u32 = 0x104D_B1CD;
pub(crate) const H_PHYSICS: u32 = 0xF3F0_67AD;
const H_PHYSICS_OFFSET: u32 = 0xE9E4_4859;
pub const H_PHYSICS_NAME: u32 = 0x051A_C63E;
/// An archetype's blocker surface, `<h_01fcdabb h_051ac63e=N>` beside its collision surface (the
/// name not recovered): the `<archetype>` element's child handler FUN_0023f960 reads it into the
/// archetype record's +0x28 (0x23f988), next to the collision surface's +0x24. Every level's
/// `<blocker physics-id="4" object-instance=..>` (PID_BLOCKER) names its owner archetype's, at its
/// owner's transform (#662's leads: all 2573 of them).
const H_BLOCKER: u32 = 0x01FC_DABB;

fn hash_of(v: Option<&Value>) -> u32 {
    v.and_then(|v| v.as_hash()).unwrap_or(0)
}
fn int_of(e: &Element, name: u32) -> i64 {
    e.attr(name).and_then(|v| v.as_i64()).unwrap_or(0)
}

/// A path or list attribute's names (`gameflag-path="h_1d604469 characters h_048b8580"`): the
/// attribute repeated, one name per entry, or a List value, or a string of words, each a name or
/// a written hash.
fn name_list(e: &Element, k: u32) -> Vec<u32> {
    fn one(v: &Value) -> Vec<u32> {
        match v {
            Value::List(items) => items.iter().flat_map(one).collect(),
            Value::Str(s) => s.split_whitespace().map(|w| w.strip_prefix("h_").and_then(|x| u32::from_str_radix(x, 16).ok()).unwrap_or_else(|| h(w))).collect(),
            other => other.as_hash().into_iter().collect(),
        }
    }
    e.attrs.iter().filter(|(n, _)| *n == k).flat_map(|(_, v)| one(v)).filter(|&x| x != 0).collect()
}

/// An element's bounding sphere, its h_1ab09530 radius and h_e99750a9 centre (`H_GEOSET_RADIUS`),
/// if it has a radius over 0 (the centre 0 0 0 when it has none). What FUN_00236670 (mode 0)
/// gives a scene node of that archetype, unscaled: the sphere a liquid's surface ray starts from
/// (FUN_00222480) and its splash's size goes by (FUN_00221af0; todo/5-liquid-sounds leads §2.2).
fn bounding_sphere(e: &Element) -> Option<(Vec3, f32)> {
    let radius = e.attr(H_GEOSET_RADIUS).and_then(|v| v.as_f32()).filter(|&r| r > 0.0)?;
    let centre = e.child(H_GEOSET_CENTRE).and_then(|c| c.text.as_ref()).map(|t| t.floats()).filter(|v| v.len() >= 3)
        .map_or(Vec3::ZERO, |v| Vec3::new(v[0], v[1], v[2]));
    Some((centre, radius))
}

/// game-options' character list h_f5a42d61 (`<character h_07f2f670 h_f4db1dd4 archetype-name
/// gameflag-path ..>`; its entries' parser FUN_00198b60) and an entry's name, h_07f2f670.
const H_GAME_CHARACTERS: u32 = 0xF5A4_2D61;
const H_CHARACTER_NAME: u32 = 0x07F2_F670;
/// An entry's h_fa8c572a (name not recovered; FUN_00198b60 puts it at the entry's +0x24): its type's
/// name in the squad deathmatch libraries (`GameCharacter::squad_type`).
const H_CHARACTER_SQUAD_TYPE: u32 = 0xFA8C_572A;
/// h_1b561f3f: the character's portrait texture (the campaign's `<squad-char>` has the same
/// picture for the four main characters).
const H_CHARACTER_PICTURE: u32 = 0x1B56_1F3F;

/// A character of game-options' list h_f5a42d61 (line 63 of the decoded
/// decompiled/xml/common/game-options-en.xml): the deathmatch characters, each unlocked by its
/// global flag. The end screen names the DNA found on a level by it (0x83110: the entry whose
/// gameflag-path is the DNA item's campaign-gameflag, its first field, then " DNA").
#[derive(Clone, Debug, Default)]
pub struct GameCharacter {
    /// h_07f2f670: its name's string (h_0ce3dafe "Confed Marine"); taken as the entry's first
    /// field, the one 0x83110 hands the end screen (take12: "Confed Marine DNA")
    pub name: u32,
    /// `archetype-name` (the entry's +0x20): its character type (h_048b8580)
    pub archetype: u32,
    /// `gameflag-path`: the global flag that unlocks it (h_1d604469/characters/h_048b8580)
    pub gameflag: Vec<u32>,
    /// h_fa8c572a (the entry's +0x24, FUN_00198b60): the name of its character type in the squad
    /// deathmatch libraries (`mp_common/objecttypes-sdm_*.xmb`; the entry's `archetype` names the
    /// deathmatch library's type). `mp_tex` gives h_fa6ca831, sdm_bf's Tex. Checked on all 20
    /// entries against the data (#339): the two types agree in motion set, h_072ab4af (the HUD
    /// slot) and hit points (the portrait texture of the Flint place's McTavish differs), and each
    /// sdm library holds exactly the four types its squad's members name this way. A squad
    /// deathmatch match loads the squad's library (FUN_000d5f60), and FUN_000f2010 hands each
    /// member's +0x24 on where the deathmatch's FUN_000f1fb0 hands the +0x20
    pub squad_type: u32,
    /// h_1b561f3f: its portrait texture (the campaign's `<squad-char>` has the same picture for
    /// the four main characters)
    pub picture: u32,
}

/// h_fed0689a, a `<squad>` entry's member names (once per member: FUN_00198d50 stores each name at
/// the cursor of the squad record's member list, FUN_00198e30 steps the cursor by 4 per attribute)
/// and its `library-name`.
const H_SQUAD_MEMBER: u32 = 0xFED0_689A;

/// A squad deathmatch squad of game-options' list h_f5a42d61 (`<squad name image h_fed0689a
/// library-name>`, line 84 of the decoded decompiled/xml/common/game-options-en.xml: the five
/// squads the front end offers, in this order: Brute Force, Feral Hunting Pack, Shrike Raiders,
/// Seer Coven, Ferguson Platoon). The record is FUN_00198d50's: the name, the image, the four
/// member names (+8 .. +0x17, FUN_000f2010 walks them) and the library names (+0x18, which
/// FUN_000d5f60 loads for a squad deathmatch match). Read by the test map's squad menu (#339).
#[derive(Clone, Debug, Default)]
pub struct GameSquad {
    /// `name`: the squad's name's string (h_1e67edcd "Brute Force")
    pub name: u32,
    /// `image`: the squad's portrait, its four members together (h_1ac9ea02 for Brute Force): the
    /// picture the game's SELECT SQUAD page shows beside the team
    pub image: u32,
    /// `library-name`: the mp_common library its members' types are defined in (`sdm_bf`)
    pub library: String,
    /// h_fed0689a, once per member in the squad's order: the member's game-options character
    /// (`GameCharacter::archetype`, e.g. `mp_tex`, whose `squad_type` is the type the match makes)
    pub members: Vec<u32>,
}

/// A `<team-color>` entry's flag attribute, h_13f4d0d5 (name not recovered): its 128 x 128 texture of
/// the front end's splash_screen library.
const H_TEAM_FLAG: u32 = 0x13F4_D0D5;

/// A deathmatch team colour of game-options' list h_f5a42d61 (`<team-color color-id h_13f4d0d5>
/// <rgb-color>`, lines 99-118 of the decoded decompiled/xml/common/game-options-en.xml: Blue, Red,
/// Green, Yellow and No Allegiance, in this order, the order of the join page's team spinner's text
/// entries in game-options h_fa2e32b7). The list's element handler FUN_00199020 makes each one's
/// record (FUN_001a7dd0, the parser's +0x4c). The join page shows a deathmatch team's flag
/// (FUN_000f00a0, through the session's vtable +0x100; #786, play_multiplayer_menu.rs).
#[derive(Clone, Debug, Default)]
pub struct GameTeamColor {
    /// `color-id`: the team's name's string (h_0685b609 "Blue")
    pub name: u32,
    /// h_13f4d0d5: its flag (h_1ef86276 for Blue)
    pub flag: u32,
    /// `<rgb-color>`: its colour (180 180 225 for Blue; nothing reads it yet)
    pub rgb: [u8; 3],
}

/// The `<team-color>` entries of game-options' list h_f5a42d61, in the file's order (see
/// `GameTeamColor`); a channel the entry lacks is 255.
fn team_colors(list: &Element) -> Vec<GameTeamColor> {
    list.children_named(h("team-color")).map(|t| {
        let rgb = t.child(h("rgb-color")).and_then(|c| c.text.as_ref()).map(|v| v.floats()).unwrap_or_default();
        let channel = |k: usize| rgb.get(k).map_or(255, |&c| c.clamp(0.0, 255.0) as u8);
        GameTeamColor { name: hash_of(t.attr(h("color-id"))), flag: hash_of(t.attr(H_TEAM_FLAG)), rgb: [channel(0), channel(1), channel(2)] }
    }).collect()
}

/// A zone's movie list (`list`: its `pre-movies` or `post-movies` children), each movie with its
/// subtitles (see `Subtitle`). A number stored as text is read as a number.
fn campaign_movies(zone: &Element, list: u32) -> Vec<CampaignMovie> {
    let num = |e: &Element, k: u32| e.attr(k).and_then(|v| v.as_f32().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())));
    zone.children_named(list).map(|m| CampaignMovie {
        file: m.attr(h("bink-file")).and_then(|v| v.as_str()).unwrap_or_default().to_string(),
        subtitles: m.children_named(H_SUBTITLE).map(|s| {
            let style = s.child(h("style"));
            Subtitle {
                text: hash_of(s.attr(h("text-string"))),
                start: num(s, H_SUBTITLE_START).unwrap_or(0.0),
                shown: num(s, h("display-time")).unwrap_or(0.0),
                letter: style.and_then(|st| num(st, H_LETTER_TIME)).unwrap_or(0.0),
                colours: style.map(|st| st.children_named(H_SUBTITLE_COLOUR).filter_map(|c| {
                    let text = c.text.as_ref()?;
                    let mut ints = text.ints();
                    if ints.is_empty() {
                        ints = text.as_str().map(|s| s.split_whitespace().filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
                    }
                    let v: Vec<u8> = ints.into_iter().map(|i| i.clamp(0, 255) as u8).collect();
                    (v.len() >= 4).then(|| [v[0], v[1], v[2], v[3]])
                }).collect()).unwrap_or_default(),
            }
        }).collect(),
    }).collect()
}

pub struct Channel {
    pub data_type: u32,
    pub keyed: bool,
    pub interval: f32,
    pub frames: usize,
    pub offset: usize,
    pub size: usize,
    pub blob: Arc<Vec<u8>>,
}

/// An animation archetype's own ground speed attribute (see `AnimDef::move_speed`).
const H_MOVE_SPEED: u32 = 0xF962_8571;

pub struct AnimDef {
    pub name: u32,
    pub duration: f32,
    /// (bone name hash, channel name hash)
    pub targets: Vec<(u32, u32)>,
    /// timed events (footsteps, drop_weapon, ...), see `Game::events`
    pub event_channel: u32,
    /// its `root-height` (m): how high the root bone sits over the floor in this clip, where
    /// FUN_0023d4f0 puts a character's root node, the point a missile homes on (play_missile's
    /// `root_point`); None for the data's -100000 (the model's own height then)
    pub root_height: Option<f32>,
    /// its own ground speed (m/s), attribute h_f9628571 (name not recovered): the clip record's
    /// +8 (FUN_00286710's attribute handler at 0x286f0f, copied at 0x286a6b), which FUN_0012c6c0
    /// divides a walk's speed by for the clip's play rate. On the squad's walks it is the root
    /// channel's distance over the clip's length (Tex's Sc_w1_rp_walk 1.616: 1.83 m in 1.133 s);
    /// 5.9e-05 on Tex's Sc_w1_rp_f_side_walk_l, whose root doesn't move. None when absent.
    pub move_speed: Option<f32>,
}

/// One texture of `Game::textures`: its index entry, its library's data (the .tex, shared by
/// the library's entries) and the archive whose library it came from ("common", a level's
/// name, "mp_common/<library>", or the archive the search found it in). The archive says
/// whether a library loaded later may replace it: the game loads common's libraries first, then
/// the level's (FUN_000d61a0), so common's entries stay and the rest give way to the level's
/// (`Game::load_level`) and a match's (`Game::load_match_textures`).
#[derive(Clone)]
struct LoadedTexture {
    info: TexInfo,
    blob: Arc<Vec<u8>>,
    archive: Arc<str>,
}

/// The archive name of common's libraries, whose textures no level's library replaces.
const COMMON: &str = "common";

/// FNV-1a (32-bit) of a texture's bytes in its library's .tex (`offset`, `size` of its index
/// entry): equal for byte-equal copies, so the log can tell which of a name's variants a level
/// gave (`Game::texture_origin`). Not a game value: any hash of the bytes would do.
fn texture_fingerprint(t: &LoadedTexture) -> u32 {
    let end = (t.info.offset + t.info.size).min(t.blob.len());
    t.blob.get(t.info.offset..end).unwrap_or(&[]).iter()
        .fold(0x811C_9DC5u32, |a, &b| (a ^ b as u32).wrapping_mul(0x0100_0193))
}

/// The first three entries of the P8 bump maps' normal palette (`normal_palette`) as default.xbe
/// stores them (B G R A): what finds the table in the file (tex_tool.py's PALETTE_SIG), which in
/// the US build is at 0x3ba968 (.data).
const NORMAL_PALETTE_SIG: [u8; 12] = [0xCC, 0x19, 0x7A, 0xFF, 0xCC, 0x19, 0x7E, 0xFF, 0xCC, 0x19, 0x80, 0xFF];

/// The game's fixed 256-entry palette of normals for its P8 bump maps, from the executable
/// (`xbe`, default.xbe): FUN_00285780 copies the table (0x3ba968, 1024 bytes, B G R A each) into a
/// D3D palette. Returned as R G B A, R G B a normal's x, y, z (0-255 for -1 to 1; 249 of the
/// entries cover the hemisphere, the last one straight up). None without the file or the table.
fn normal_palette(xbe: &Path) -> Option<[[u8; 4]; 256]> {
    let data = std::fs::read(xbe).ok()?;
    let at = data.windows(NORMAL_PALETTE_SIG.len()).position(|w| w == NORMAL_PALETTE_SIG)?;
    let table = data.get(at..at + 1024)?;
    let mut out = [[0u8; 4]; 256];
    for (o, e) in out.iter_mut().zip(table.chunks_exact(4)) {
        *o = [e[2], e[1], e[0], e[3]];
    }
    Some(out)
}

/// Everything loaded from data/common.tgz (+ textures found in level archives on demand).
pub struct Game {
    pub schemas: SchemaSet,
    objects: Vec<(Element, Arc<Vec<u8>>)>,
    pub materials: HashMap<u32, HashMap<u32, u32>>,
    /// the shader type (Material Type) that renders each material
    material_types: HashMap<u32, u32>,
    /// constants (param -> values) of the material that renders each material
    pub material_constants: HashMap<u32, HashMap<u32, Vec<f32>>>,
    /// each material's textures' address modes (texture -> [u, v])
    material_address: HashMap<u32, HashMap<u32, [Address; 2]>>,
    /// the textures found so far by name, each with the archive it came from (see
    /// `LoadedTexture`): common's library, the played level's (`load_level`), and what the
    /// name-ordered search of `pending_texture_archives` turned up for the rest
    textures: HashMap<u32, LoadedTexture>,
    /// the archives still to search for a texture no loaded library holds, in name order
    /// (`texture_entry`)
    pending_texture_archives: Vec<PathBuf>,
    /// the archives whose texture libraries are loaded after common's, in order: the played
    /// level's (`load_level`), then mp_common in a match (`load_match_textures`)
    texture_libraries: Vec<Arc<str>>,
    /// BF_TEX_LOG: the names already logged since the libraries last changed (None: no log)
    texture_log: Option<std::collections::HashSet<u32>>,
    /// The P8 bump maps' normal palette (`normal_palette`), None without default.xbe
    normal_palette: Option<Arc<[[u8; 4]; 256]>>,
    pub channels: HashMap<u32, Channel>,
    pub anim_sets: HashMap<u32, Vec<AnimDef>>,
    /// (name, compound archetype hash)
    pub characters: Vec<(String, u32)>,
    /// character name -> (footstep type h_072ab4af, jump sound id)
    pub character_audio: HashMap<String, (i64, u32)>,
    /// character name -> hitpoints (combat-target)
    pub character_hitpoints: HashMap<String, f32>,
    /// character name -> damage-type factors: (damage-type, factor) from its combat-target's
    /// own h_142be76f list (`<h_1d403525 Type h_04653d86>`; not the shield's list). Common
    /// objecttypes: Flint takes type 4 (the Gas) x0.05 and type 6 (the Energy) x2; Brutus, Hawk
    /// and Tex list none (x1)
    pub character_damage_factors: HashMap<String, Vec<(i64, f32)>>,
    pub sounds: SoundBank,
    /// the sounds this bank holds that another level's library supplies (`load_sounds_from`, #639): each
    /// sound id with the level it was read from, in the order they were read. Empty on a map that
    /// needed none.
    pub borrowed_sounds: Vec<(u32, String)>,
    /// world materials (surface sound sets) of the loaded level
    pub surfaces: Vec<Surface>,
    /// English string table (iD hash -> text)
    pub strings: HashMap<u32, String>,
    /// weapon definitions of the loaded objecttypes (common + level)
    pub weapons: HashMap<u32, WeaponDef>,
    /// character name -> starting inventory weapons
    pub character_weapons: HashMap<String, Vec<u32>>,
    /// character name -> chatter line tag -> voice line ids (common/characters/<name>_chatter)
    pub chatter: HashMap<String, HashMap<u32, Vec<u32>>>,
    /// character name -> the AI's squad-leash-dist (m): how far a squadmate strays from the leader
    pub squad_leash: HashMap<String, f32>,
    /// character name -> the breathing heard while it looks through a scope (`<h_12501487
    /// snipe-sound>`, beside its radar-range; a 2D sound of the common bank)
    pub character_snipe_sound: HashMap<String, u32>,
    /// character name -> the scope's two sounds beside it (h_00dd1fe0, h_02c94d34: ~0.3 s each,
    /// taken as going into the scope and coming out; Flint has her own pair)
    pub character_scope_sounds: HashMap<String, (u32, u32)>,
    /// character name -> its camera offsets per mode (`<h_0d41e5f1>`: offset-walk .. offset-dead,
    /// offset-snipe; see `CameraOffsets`)
    pub character_camera: HashMap<String, CameraOffsets>,
    /// character name -> HUD icons: portrait (h_f9d94425) and the skull shown when dead (h_00c51907)
    pub character_icons: HashMap<String, (u32, u32)>,
    /// character name -> blood decals: per hit (h_fb4bfc68) and the pool where the body lies
    /// (h_efc2a874), names into `decals`
    pub character_decals: HashMap<String, (u32, u32)>,
    /// character name -> its special skill and stamina (see `SkillData`): the campaign squad's,
    /// or squad deathmatch's once `load_squad_library` has put them in their place
    pub character_skills: HashMap<String, SkillData>,
    /// motion set -> its skill toggle overlays (see `SkillOverlays`; from the parsed `motion_sets`,
    /// keyed as they are, by the hash of the file's stem: `ms_tex`). The game's command handler
    /// reads a character's overlays from its type's list (type+0x2cc, the motion set's `<overlay>`s,
    /// 0x122500-0x122587), so every type of a motion set has them: the squad's Tex, the deathmatch
    /// library's Tex (h_e00f4e1d) and sdm_bf's (h_fa6ca831) all have `ms_tex`'s. (A motion set's hit
    /// bones are its `MotionSet::hit_bones`, a type's `Game::hit_bones`.)
    pub skill_overlays: HashMap<u32, SkillOverlays>,
    /// character name -> its type's `damage-multiplier` (h_e7e9fcd3, the type's +0x220): a
    /// direct hit's factor with the struck bone's (FUN_00125940). The campaign squad 0.62, the
    /// Shrikes 1; on a squad deathmatch map the sdm_bf squad's 1 (`load_squad_library`)
    pub character_damage_multiplier: HashMap<String, f32>,
    /// the campaign's difficulty values [easy, normal, hard]: common/game-options-en.xmb
    /// `<difficulty-settings>` (h_ffc1becb) `<h_1b8535f0 easy="-4" normal="0" hard="4">`. The
    /// SELECT DIFFICULTY menu (FUN_000f13c0) stores STANDARD's easy, HARD's normal or BRUTAL's
    /// hard in the game flag campaign/difficulty-setting, the n of every hit's step on a
    /// character (0x125600; play_damage.rs). None if the file doesn't have them
    pub difficulty_settings: Option<[i64; 3]>,
    /// game-options `<reticule>`: the crosshair's lock reach and box (see `ReticuleOptions`)
    pub reticule: ReticuleOptions,
    /// game-options `<radar>`: the radar's range and the radar-triggers' cue (see `RadarOptions`)
    pub radar: RadarOptions,
    /// game-options `<character-options>`: the scope's zoom times (see `ScopeOptions`)
    pub scope: ScopeOptions,
    /// The follow cameras' far planes (m) by archetype name: objecttypes `<follow-camera>` entries'
    /// `clip-plane-far` (h_f0ecfd49), the first archive's. Six in the game's data, each name the
    /// same in every level: `follow_camera` (h_0129ad29) and common's h_e5cadbd0 250, h_f727cfb9
    /// 100, h_f4e63ed2 350, h_13de6c98 300, h_eee6499f 800. A level's file names the one its
    /// players' characters get (`level::Level::follow_camera`); its far plane is the view's +0x28,
    /// which the follow camera clamps the scope's focus to (FUN_000702a0) and Flint's scope overlay
    /// sizes by the focus's share of (play_scope_view.rs).
    pub follow_cameras: HashMap<u32, f32>,
    /// The follow cameras' fields of view (degrees across the 4:3 picture) by archetype name: the
    /// same `<follow-camera>` entries' `fov`, the first archive's. Every level's `follow_camera` 70
    /// (play.rs `FOV_Y`); common's `turret_camera` (h_e5cadbd0, the view FUN_00145060 makes for a
    /// turret's controller) 60, which play_turret_control.rs draws the turret's view with (#476)
    pub follow_camera_fovs: HashMap<u32, f32>,
    /// game-options' characters (h_f5a42d61): the names the DNA is found by (see `GameCharacter`)
    pub option_characters: Vec<GameCharacter>,
    /// game-options' squad deathmatch squads (h_f5a42d61's `<squad>` entries, in the file's
    /// order; see `GameSquad`)
    pub option_squads: Vec<GameSquad>,
    /// game-options' deathmatch team colours (h_f5a42d61's `<team-color>` entries, in the file's
    /// order; see `GameTeamColor`)
    pub team_colors: Vec<GameTeamColor>,
    /// game-options `<combat-skills>`: the skills' own tuning (see `CombatSkills`)
    pub combat_skills: CombatSkills,
    /// game-options' HUD `<main h_e72ec57a h_1d9f07c5>`: the screen's safe margins across and
    /// down, 48 and 36 HUD units (7.5% of 640 x 480): the HUD keeps its widgets 3 units inside
    /// them (FUN_000b2770 and its three neighbours; Flint's targeting marker, play_targeting.rs)
    pub hud_safe: [f32; 2],
    /// game-options' HUD `<main h_f6ede62d>`: the switch FUN_000b8b40 tests before it sets the
    /// mission title card (the HUD settings' +0x150, FUN_0019d580 at 0x19d678); true in the
    /// shipped file, and the default when the attribute is missing (#248)
    pub hud_title_card: bool,
    /// game-options' `<game-menus>`: its menus, menu styles and picture sets (#224: the tutorial's
    /// panels, which its menu-triggers open; `menus::GameMenus`)
    pub menus: super::menus::GameMenus,
    /// character name -> chatter line tag -> what the game's chatter gate reads of its block (see
    /// `ChatterBlock`; every line the demo says goes through it, play_chatter.rs)
    pub chatter_blocks: HashMap<String, HashMap<u32, ChatterBlock>>,
    /// ground decals of objecttypes `<decal>`, by name
    pub decals: HashMap<u32, DecalDef>,
    /// object type name -> its mesh archetype (objecttypes `<base mesh-name>` around `<base name>`)
    pub object_meshes: HashMap<u32, u32>,
    /// liquid types (objecttypes `<h_fa2f5452>`): type name -> its settings
    pub liquids: HashMap<u32, LiquidType>,
    /// light types (objecttypes `<light><h_e275fb80 light-type=N ..><base name=T object-type=4>`):
    /// type name -> its `light-type` (`LT_POINT`, `LT_SPOT`, `LT_DIRECTIONAL`), what a level's
    /// light-objects are read by (`level::Level::load`). Ten in the game's data: h_e1cac6f7,
    /// h_f5302dc6 (common), h_157b3160 and h_e8d6efe4 (some levels' own) directional; h_ea460e64,
    /// h_09020c30, h_0b51040f (common), h_e81ba579, h_087ae059, h_f1557cc8, h_ff66877a point
    pub light_types: HashMap<u32, i64>,
    /// the light types whose `enable-specular` (h_e2d53b1e) is true: common's key h_e1cac6f7 and
    /// some levels' h_157b3160 (common's fill h_f5302dc6 and the point types have it false). The
    /// light type copy puts it in the type's +0x50 bit 3 (0x14e3d5, from the parsed +0x6d,
    /// 0x192bb9), the bit FUN_000dcc10 gives a pair's slot 0 by (`level::Level::objects_key`)
    pub light_specular: HashSet<u32>,
    /// inventory item types (objecttypes `<inventory>`): type name -> its settings
    pub items: HashMap<u32, ItemType>,
    /// the played level's level file (levels-<name>.xmb: terrain, placed objects, sky, fog), which
    /// `load_level` adds; a level that only adds its data (`load_level_data`) adds none, so the
    /// last one is the played level's however late the others load (#338)
    pub levels: Vec<Element>,
    /// the game's level list (common campaign-bf.xmb), in its order
    pub campaign: Vec<CampaignLevel>,
    /// the same file's missions: the squad, the extra marines, each mission's zones and
    /// objectives (#221, `campaign::Campaign`)
    pub missions: super::campaign::Campaign,
    /// a new campaign's game flags (the file campaign-bf names, common/default-gameflags.xmb:
    /// #221, `gameflags::GameFlags`); empty if it isn't there
    pub default_flags: super::gameflags::GameFlags,
    /// animated textures (textures-*.xmb <animated-texture>): name -> the sheet texture, frames
    /// per second (h_e6375a47) and each frame's (u0, v0, u1, v1) and texture (`Flipbook`)
    pub flipbooks: HashMap<u32, Flipbook>,
    /// collision surfaces (objects-<lvl>.ipn) by name: the blob and the surface's offset
    physics: HashMap<u32, (Arc<Vec<u8>>, usize)>,
    /// the particle effect library (common/effects-common.ale), effects keyed by name hash
    pub effects: ale::Library,
    /// effect types (objecttypes `<effect>`): type name -> the ALE effects it plays (name hashes,
    /// keys of `effects`)
    pub effect_types: HashMap<u32, Vec<u32>>,
    /// effect types again, with their light effect and sounds (see `EffectType`)
    pub effect_type_defs: HashMap<u32, EffectType>,
    /// object type -> the effect type it shows while idle (`<events><event state="1"
    /// h_ed0c9fac=..>`: the power-ups' spinning icons)
    pub idle_effects: HashMap<u32, u32>,
    /// object types (objecttypes `<h_e275fb80><base name object-type ..>`): type name -> its
    /// object-type, combat target and what it breaks into (see `ObjectType`)
    pub object_types: HashMap<u32, ObjectType>,
    /// turret types (objecttypes `<turret>`, #475): type name -> the turret's own block (its
    /// team, its two hinges' parts and rates: `turret::TurretType`); the first loaded of a name
    pub turret_types: HashMap<u32, super::turret::TurretType>,
    /// character types (#128): every objecttypes `<character>` entry by its `<base name>` hash,
    /// the first loaded archive's (see `character_type::CharacterType`)
    pub character_types: HashMap<u32, CharacterType>,
    /// `character_types`' keys in the order they were loaded (common's squad first)
    pub character_type_order: Vec<u32>,
    /// motion sets (characters/ms_<x>.xmb of every loaded archive) by the hash of the file's
    /// stem, a type's motion-archetype (see `character_type::MotionSet`)
    pub motion_sets: HashMap<u32, MotionSet>,
    /// the loaded levels' placed characters (`<character-object>`, see
    /// `character_type::Placement`)
    pub placements: Vec<Placement>,
    /// the AI personalities (common/ai/personality.xmb, #129) by name hash (see
    /// `personality::Personality`)
    pub personalities: HashMap<u32, Personality>,
    /// names the loaded levels' cutscene scripts give their entities (scripts/*.gscr,
    /// `entity_name = "..."`): the triggers they signal ("trigger_spawn8"), the spawn copies
    /// ("tex_1", "TUTORIAL_terrorist_5"), cameras, by name hash. The level files name everything
    /// by hash; the trigger runtime's log (play_triggers.rs) reads names from here
    pub script_names: HashMap<u32, String>,
    /// the loaded levels' cutscene scripts (scripts/<name>.gscr, `gscr::Script`) by the hash of
    /// their name, what a script-trigger's `script-name` holds (FUN_00174180 registers each so);
    /// the first loaded of a name stays (#222; the played level's, loaded first: #338)
    pub scripts: HashMap<u32, super::gscr::Script>,
}

/// An object type's `<base object-type>`: 0 a compound of loose pieces (archetype-type 9, the
/// debris that flies apart), 2 a game object (scenery, archetype-type 7), 17 an effect object
/// (archetype-type 6: effects, a light, sounds and `<Damage>` areas). The game's OT_ name table
/// (0x3be87c) names them OT_BODY, OT_STATIC_GEOMETRY and OT_EFFECT.
pub const OBJECT_COMPOUND: i64 = 0;
pub const OBJECT_GAME: i64 = 2;
pub const OBJECT_EFFECT: i64 = 17;

/// Whether placed objects of object-type `kind` take damage and break as the scenery does: a game
/// object (OBJECT_GAME), and a turret (`turret::OBJECT_TURRET`, #475): the turret's message
/// handler 0x22a450 hands MSG_DAMAGE to the same take-damage (FUN_00223050 -> FUN_002232d0) and
/// at CBT_DEAD runs the game object's set dead (FUN_00157260: DESTROYED to its listeners, its
/// debris list queued) and the cash (FUN_00157070), as the game object's FUN_00156e50 does.
pub fn breaks_as_object(kind: i64) -> bool {
    kind == OBJECT_GAME || kind == super::turret::OBJECT_TURRET
}

/// A light type's `light-type` (h_f4825987, kept at the type's +0x10 by its attribute parser
/// 0x192970): the LT_ names at 0x3be720 (read through FUN_00185ca0) are LT_POINTLIGHT 1,
/// LT_SPOTLIGHT 2 and LT_DIRECTIONALLIGHT 3. No light type of the game's data is a spot.
pub const LT_POINT: i64 = 1;
pub const LT_SPOT: i64 = 2;
pub const LT_DIRECTIONAL: i64 = 3;

/// The light types an objecttypes file defines (`<light><h_e275fb80 light-type=K ..><base name=T
/// object-type=4/>`): each one's name, `light-type` and whether it has enable-specular
/// (H_ENABLE_SPECULAR), in the file's order. What an archive's load adds to `Game::light_types` and
/// `Game::light_specular`, and what bf_play's map lighting reads of a level it hasn't loaded (#704,
/// with `level::lighting_of`).
pub fn light_types_of(root: &Element) -> Vec<(u32, i64, bool)> {
    root.children_named(h("light")).flat_map(|l| l.children.iter()).filter_map(|t| {
        let name = hash_of(t.child(h("base")).and_then(|b| b.attr(h("name"))));
        let kind = t.attr(h("light-type")).and_then(|v| v.ints().first().copied())?;
        let specular = t.attr(H_ENABLE_SPECULAR).and_then(|v| v.as_i64()).is_some_and(|v| v != 0);
        (name != 0 && name != h("")).then_some((name, kind, specular))
    }).collect()
}

/// An object type (objecttypes `<h_e275fb80>` entries), as far as breaking it goes:
///
///   <h_e275fb80 mesh-name ..><base name=T object-type=2 archetype-type=7/>
///     <combat-target hitpoints=H><h_142be76f><h_1d403525 Type=K h_04653d86=F/>..</h_142be76f>
///     <h_197caf14><h_19c8df19 archetype-name=D h_1c1e17fe=main h_1b6a0ede=delay h_f2e4e1a3=life/>..
///
/// A game object whose h_197caf14 list isn't empty breaks when its hitpoints run out: the game's
/// take-damage (FUN_002232d0, the combat-target's vtable slot 0) takes value x factor[Type] off
/// them and at 0 sends message 0x4e; the object (FUN_00157260) queues its debris list then.
#[derive(Clone, Debug, Default)]
pub struct ObjectType {
    /// `<base object-type>` (OBJECT_COMPOUND, OBJECT_GAME, OBJECT_EFFECT, ...)
    pub object_type: i64,
    /// combat-target hitpoints (40 on most; the radiation barrel and the missile rack 1, the
    /// supply crate 25)
    pub hitpoints: f32,
    /// the combat-target's own h_142be76f list: (damage-type, factor), x1 for types it doesn't
    /// list (the record at type +0x60 + Type x 4 that FUN_002232d0 multiplies by)
    pub factors: Vec<(i64, f32)>,
    /// h_197caf14: what it breaks into, in the list's order
    pub debris: Vec<Debris>,
    /// its radar-contact by default (H_RADAR_CONTACT on the game-archetype record that holds the
    /// `<base name object-type>`; the type's +0x130, set on the object at its set-up, 0x155058):
    /// 0 for the scenery, 7 for the squad's memory chip h_f50f94f9, 6 for the bosses
    pub radar_contact: u8,
    /// `collision-type` on the same record (its parser 0x18f39c, into the record's +0xec through
    /// the enum table 0x3bd79c): CT_NONE 0, CT_CONVEX 1, CT_EXACT 2. The power-ups are CT_NONE (no
    /// body: a spawn-trigger's copy stays where it's put, #278), the other pickups CT_CONVEX
    pub collision: i64,
    /// its display name, a string id (h_1dd3a49d on the type's record, `H_DISPLAY_NAME`); 0 none.
    /// The use prompt names the object it offers by it ("Hold [X] to activate %s.", FUN_000aa600's
    /// case 1, #262): h_1260ce98 "console" on e34's consoles, h_06ac45db "Shrike console" on
    /// m09's and m14's, h_148ec154 "panel" on the wall panels, h_ebc5a40c "control pod",
    /// h_eb71b1aa "Meteor Control Center"
    pub display: u32,
    /// `kill-reward` (h_1edc28b5 on the same record, `character_type::Award`): the cash
    /// FUN_00157070 pays at its death (from the game object's handler FUN_00156e50 and the
    /// turret's 0x22a450). The turrets' 1000 (h_13e090b2) and 1500 (the Shrike ones) to the squad,
    /// m03_b's h_fb6e2a46 0; 0 on most game objects. The demo pays the turrets' (#475,
    /// play_turrets.rs); a game object's isn't paid yet
    pub award: super::character_type::Award,
}

/// A type's display name (h_1dd3a49d on its record, as the weapons' and items' have it: a string
/// id into `Game::strings`).
pub const H_DISPLAY_NAME: u32 = 0x1DD3_A49D;

/// `collision-type` CT_NONE (the enum table 0x3bd79c): an object without a physics body (see
/// `ObjectType::collision`).
pub const CT_NONE: i64 = 0;

/// An object's radar-contact (name recovered by hashing as `radar-contact-type`; byte +0x7a of
/// the object, set by FUN_0015b310): RCONTACT_ (name table 0x3beaac) 0 NONE, 1 ALIGNMENT (every
/// character), 2 OBJECTIVE, 3 OBJECTIVE_NO_CURSOR, 4 OBJECTIVE_SECONDARY, 5 INVISIBLE, 6
/// BOSS_ALIGNMENT, 7 IMPORTANT_PICKUP. On an objecttypes game-archetype record (the type's
/// default) and on a level's placements (the object's own). The crosshair turns yellow over a 2
/// or a 4 (0xc59d7, play_reticle.rs); the radar reads it too (#160).
pub const H_RADAR_CONTACT: u32 = 0x1905_F381;

/// game-options `<reticule>` (common/game-options-en.xmb; line 125 of the decoded
/// decompiled/xml/common/game-options-en.xml; its attribute handler
/// 0x19d7d0 fills the settings the app's vtable +0x48 returns): the crosshair's lock rules
/// (play_reticle.rs). The defaults are the shipped file's.
#[derive(Clone, Copy, Debug)]
pub struct ReticuleOptions {
    /// h_0c3eb4ff (settings +0x18c, 0x19d80d): 0.7, the lock's reach as a share of the gun's
    /// (FUN_000bf7a0 and FUN_00232590 multiply FUN_00232520 by it)
    pub lock_share: f32,
    /// h_f079aebd (settings +0x178, 0x19d8ba): 0.14, the lock box's size as a share of the
    /// screen's height; 0xc50b0 puts it in the target selection's +0x30, and x 0.75 (0x3a510c, the
    /// 4:3 aspect) in its +0x2c for the width
    pub box_share: f32,
}

/// game-options `<radar enable h_14be5318 max-range h_ee13e943>` (line 123 of the decoded
/// decompiled/xml/common/game-options-en.xml; its parser 0x19d6a0 fills the settings the app's
/// vtable +0x48 returns: `enable` +0x154, h_14be5318 +0x155, `max-range` +0x158, h_ee13e943
/// +0x15c). The radar (play_hud.rs) and the radar-triggers (play_radar.rs) read it; the defaults
/// are the shipped file's.
#[derive(Clone, Copy, Debug)]
pub struct RadarOptions {
    /// `enable` (+0x154): true
    pub enable: bool,
    /// h_14be5318 (+0x155; FUN_000adfb0 copies it to the radar's +0x2c bit 2): false, under which
    /// a hostile shows on the radar once the squad knows of it, not while it fires or moves
    pub by_activity: bool,
    /// `max-range` (+0x158): 120 m, the distance across the radar's 39-unit radius (FUN_000adfb0
    /// copies it to the radar's +0x90; FUN_000b0550 scales by 39 / it, FUN_000b0940 tests it)
    pub max_range: f32,
    /// h_ee13e943 (+0x15c): h_f674fc4f, the sound a radar-trigger with h_12b33046 queues on the
    /// world's dialog queue when it sets a 2 or a 3 (0x207347-0x20736a)
    pub sound: u32,
}

impl Default for RadarOptions {
    /// The shipped game-options-en.xml's `<radar>`: on, not by activity, 120 m, h_f674fc4f.
    fn default() -> Self {
        RadarOptions { enable: true, by_activity: false, max_range: 120.0, sound: 0xF674_FC4F }
    }
}

/// game-options `<character-options><h_ebe93276 zoom-level h_1858b846 h_03a75ca9>` (line 194 of
/// the decoded decompiled/xml/common/game-options-en.xml): its attribute handler 0x19f640 stores
/// h_1858b846 at settings +0x4e4 and h_03a75ca9 at +0x4e8 (`zoom-level`, h_0c4b1791 by hashing,
/// "5 15 35", goes elsewhere through +0x54 and isn't read by the scope), the settings the app's
/// vtable +0x48 returns; 0x12e2c7-0x12e2eb copies the two to the globals 0x4699d0 / 0x4699d4,
/// which the character's scope ramp (FUN_0011aa20 at 0x11acc6) reads as the time a level takes
/// to zoom in and out (play.rs `follow_camera`). The defaults are the shipped file's.
#[derive(Clone, Copy, Debug)]
pub struct ScopeOptions {
    /// h_1858b846 (+0x4e4 -> 0x4699d0): 0.3 s, the time from one level's zoom to the next's
    /// (FUN_0011ae80) and the progress into the scope (char+0x7cc)
    pub zoom_in: f32,
    /// h_03a75ca9 (+0x4e8 -> 0x4699d4): 0.3 s, the time the top level's zoom takes to fall to
    /// nothing on the way out (FUN_0011af10) and the progress out
    pub zoom_out: f32,
}

impl Default for ScopeOptions {
    /// The shipped game-options-en.xml's: 0.3 s in, 0.3 s out.
    fn default() -> Self {
        ScopeOptions { zoom_in: 0.3, zoom_out: 0.3 }
    }
}

/// game-options `<character-options>` (h_04a05d81 by hashing) and its zoom element h_ebe93276
/// (`ScopeOptions`), and that element's two times.
const H_CHARACTER_OPTIONS: u32 = 0x04A0_5D81;
const H_ZOOM_OPTIONS: u32 = 0xEBE9_3276;
const H_ZOOM_IN_TIME: u32 = 0x1858_B846;
const H_ZOOM_OUT_TIME: u32 = 0x03A7_5CA9;

/// game-options `<combat-skills>` (h_f7bc2603, name recovered by hashing; line 158 of the decoded
/// decompiled/xml/common/game-options-en.xml): one block per skill, parsed by FUN_0019e1f0 into
/// the settings the app's vtable +0x48 returns, which each skill's constructor copies. What the
/// demo's skills use of it (play_skills.rs); the defaults are the shipped file's.
#[derive(Clone, Copy, Debug)]
pub struct CombatSkills {
    /// Tex's block h_04aa86aa, h_1469a0df: his drain's factor while the gun in hand's clip is
    /// empty, 0.5 (settings +0x25c, which his constructor FUN_0013d440 copies to skill+0x24 at
    /// 0x13d475 and his drain 0x13d720 multiplies by; take05 measured -2.22/s, then -1.12/s)
    pub berserk_empty_drain: f32,
    /// Brutus's block h_f5dc6aac (Spirit of Vengar, see `VengarSkill`)
    pub vengar: VengarSkill,
    /// The Feral Colonist's block h_fec2c7d8 (`spirit-of-vengar`, CSKILL_SPIRIT_OF_VENGAR 14, #202):
    /// Brutus's skill with its own values, FUN_0013dd80 copying the block over his
    pub spirit_of_vengar: VengarSkill,
    /// The Feral Outcast's block h_08c5e089 (`spirit-of-garner`, CSKILL_SPIRIT_OF_GARNER 15, #209),
    /// FUN_0013f000 copying it over the Spirit of Vengar's
    pub spirit_of_garner: VengarSkill,
    /// Hawk's block h_0ec919f1 (her Stealth, `StealthSkill`)
    pub stealth: StealthSkill,
    /// the `<cloak>` block (h_e806e6f2, `CloakSettings`; game-options-en.xml line 173): the Cloak's
    /// (CSKILL_CLOAK 8; Gunthar Ghent's, play_cloak.rs)
    pub cloak: CloakSettings,
    /// Flint's block h_0725cdb1 (her Advanced Targeting, `Tracking`)
    pub tracking: Tracking,
    /// the `<tracking>` block (game-options-en.xml line 188; handler FUN_0019f120, settings
    /// +0x47c..+0x4a0): McTavish's Tracking (CSKILL_TRACKING 12, #207),
    /// Flint's skill with these values (`Tracking::mctavish`)
    pub mctavish_tracking: Tracking,
    /// the `<orbital-beam>` block's `<effect-data>` (`EffectData`; game-options-en.xml lines 179-181):
    /// the Orbital Beam's (CSKILL_ORBITAL_BEAM 9; the Confed Marine's, play_effect_skills.rs)
    pub orbital_beam: EffectData,
    /// the `<air-strike>` block (`AirStrikeSkill`; game-options-en.xml lines 163-165): the Air
    /// Strike's (CSKILL_AIR_STRIKE 6; the Militia's, play_air_strike.rs)
    pub air_strike: AirStrikeSkill,
    /// the Wrath of Garner's block h_085b2f26 (`WrathSkill`; CSKILL_WRATH 13: the Outcast Shaman's,
    /// play_wrath.rs)
    pub wrath: WrathSkill,
    /// the Breath of Vengar's block h_1199cb4a (`BreathSkill`; CSKILL_BREATH_OF_VENGAR 7: the Feral
    /// Shaman's, play_breath.rs, #204)
    pub breath_of_vengar: BreathSkill,
    /// the `<molotov-mutant>` block (`MolotovSkill`; CSKILL_MOLOTOV_MUTANT 20: the Molotov
    /// Mutants', play_molotov_mutant.rs, #211)
    pub molotov_mutant: MolotovSkill,
    /// the `<corpse-eater>` block (`CorpseEaterSkill`; CSKILL_CORPSE_EATER 16: the m03 Filthy
    /// Mutants', and the demo's Filthy Mutant class, play_corpse_eater.rs, #210)
    pub corpse_eater: CorpseEaterSkill,
    /// the `<boss-supermutant>` block (`BossSupermutantSkill`; CSKILL_BOSS_SUPERMUTANT 17: the two
    /// e23 Supermutants' and the demo's class, play_ground_pound.rs, #212)
    pub boss_supermutant: BossSupermutantSkill,
    /// the `<kingman>` block (`KingmanSkill`; CSKILL_KINGMAN 5: m03_c's Edward Kingman's passive
    /// skill, play_kingman.rs): the briefcase in his left hand and its drop at death
    pub kingman: KingmanSkill,
    /// the `<phase>` block (`PhaseSkill`; CSKILL_PHASE 10: the deathmatch Seers' teleport,
    /// play_phase.rs, #206)
    pub phase: PhaseSkill,
}

impl Default for CombatSkills {
    fn default() -> Self {
        CombatSkills { berserk_empty_drain: 0.5, vengar: VengarSkill::default(), spirit_of_vengar: VengarSkill::spirit_of_vengar(),
                       spirit_of_garner: VengarSkill::spirit_of_garner(), stealth: StealthSkill::default(), cloak: CloakSettings::default(),
                       tracking: Tracking::default(), mctavish_tracking: Tracking::mctavish(), orbital_beam: EffectData::orbital_beam(), air_strike: AirStrikeSkill::default(),
                       wrath: WrathSkill::default(), breath_of_vengar: BreathSkill::default(), molotov_mutant: MolotovSkill::default(),
                       corpse_eater: CorpseEaterSkill::default(),
                       boss_supermutant: BossSupermutantSkill::default(), kingman: KingmanSkill::default(), phase: PhaseSkill::default() }
    }
}

/// The corpse eater's `<combat-skills>` block (game-options-en.xml line 174: `<corpse-eater
/// h_e698b665="h_1eeb36f7" h_0e13b0f0="h_f8474385"/>`; `H_CORPSE_EATER_BLOCK`). The parser
/// FUN_0019e940 stores the effect at settings +0x370 and the hardpoint at +0x374; the class's
/// constructor FUN_0013c800 (vtable 0x39d408) copies them into its animation-event handler, which
/// on **e8262ae5** spawns the effect attached to the character at that hardpoint (FUN_0013c850;
/// play_corpse_eater.rs, #210). No other field: the class has no toggle, no drain, no update and no
/// name for the HUD.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CorpseEaterSkill {
    /// h_e698b665 (+0x370): the effect type, h_1eeb36f7 (objecttypes-m03_a.xml 1228: one ALE effect
    /// h_1d563f48, no damage, no light, no sound, max-life FLT_MAX)
    pub effect: u32,
    /// h_0e13b0f0 (+0x374): the hardpoint it is attached at, h_f8474385 (the left hand, the same
    /// hardpoint hash as the Molotov Mutant's holder)
    pub hardpoint: u32,
}

impl Default for CorpseEaterSkill {
    /// The shipped game-options-en.xml's block.
    fn default() -> Self {
        CorpseEaterSkill { effect: 0x1EEB_36F7, hardpoint: 0xF847_4385 }
    }
}

impl CorpseEaterSkill {
    /// The block's element over `base`: a part it lacks keeps base's.
    fn read(e: &Element, base: CorpseEaterSkill) -> CorpseEaterSkill {
        CorpseEaterSkill {
            effect: e.attr(H_CORPSE_EFFECT).and_then(|v| v.as_hash()).unwrap_or(base.effect),
            hardpoint: e.attr(H_SKILL_HARDPOINT).and_then(|v| v.as_hash()).unwrap_or(base.hardpoint),
        }
    }
}

/// Kingman's `<combat-skills>` block (game-options-en.xml line 175: `<kingman
/// h_0e13b0f0="h_f8474385" h_0f9c133e="h_f81fabb7"/>`; `H_KINGMAN_BLOCK` = h("kingman")). The
/// parser FUN_0019e1f0's Kingman handler stores the hardpoint at settings +0x378 and the item at
/// +0x37c; the class FUN_0013da10 (vtable 0x39cea8, CSKILL_KINGMAN 5) copies them into its item
/// holder and its +0x5c fills the holder with the item (play_kingman.rs). No other field: the class
/// has no toggle, no update, no drain and no name.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KingmanSkill {
    /// h_0f9c133e (+0x37c): the item type the holder keeps, h_f81fabb7 (m03_c's "Kingman's
    /// Briefcase", objecttypes-m03_c.xml line 5519)
    pub item: u32,
    /// h_0e13b0f0 (+0x378): the hardpoint the holder is at, h_f8474385 (the left hand, the same
    /// hardpoint hash as the Molotov Mutant's and the corpse eater's)
    pub hardpoint: u32,
}

impl Default for KingmanSkill {
    /// The shipped game-options-en.xml's block.
    fn default() -> Self {
        KingmanSkill { item: 0xF81F_ABB7, hardpoint: 0xF847_4385 }
    }
}

impl KingmanSkill {
    /// The block's element over `base`: a part it lacks keeps base's.
    fn read(e: &Element, base: KingmanSkill) -> KingmanSkill {
        KingmanSkill {
            item: e.attr(H_KINGMAN_ITEM).and_then(|v| v.as_hash()).unwrap_or(base.item),
            hardpoint: e.attr(H_SKILL_HARDPOINT).and_then(|v| v.as_hash()).unwrap_or(base.hardpoint),
        }
    }
}

/// The Phase's `<combat-skills>` block (game-options-en.xml line 182: `<phase h_19b32aab="1"
/// h_14141e05="1" h_e1a1d0fe="1" h_10cafd9e="h_e6c5afd7"/>`; `H_PHASE_BLOCK` = h("phase")). Its
/// attribute handler FUN_0019ec50 stores the four at settings +0x3e4, +0x3e8, +0x3ec and +0x3f0;
/// the class's constructor FUN_0013e980 (vtable 0x39c9a8, CSKILL_PHASE 10: the deathmatch Seers')
/// copies the first three into skill+0x24, +0x2c and +0x28 and adds +0x2c and +0x24 into +0x30,
/// the skill's length (play_phase.rs, #206). The effect type stays in the settings, where FUN_0013ec30
/// reads it at each start. The attributes' names aren't recovered.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhaseSkill {
    /// h_19b32aab (+0x3e4, skill+0x24): when the Seer is moved, s after the press: 1
    pub move_at: f32,
    /// h_14141e05 (+0x3e8, skill+0x2c): the fade-in from the move, s: 1 (the character fade's
    /// length, char+0x73c, set by FUN_0013eb70)
    pub fade_in: f32,
    /// h_e1a1d0fe (+0x3ec, skill+0x28): the fade-out from the press, s: 1 (char+0x73c, set by
    /// FUN_0013eb20)
    pub fade_out: f32,
    /// h_10cafd9e (+0x3f0): the effect type placed at his old place at the press and at the new one
    /// at the move, h_e6c5afd7 (objecttypes-dm.xml line 1536: the ALE effect `seerez`, h_1d19ec0f)
    pub effect: u32,
}

impl Default for PhaseSkill {
    /// The shipped game-options-en.xml's block.
    fn default() -> Self {
        PhaseSkill { move_at: 1.0, fade_in: 1.0, fade_out: 1.0, effect: 0xE6C5_AFD7 }
    }
}

impl PhaseSkill {
    /// The block's element over `base`: a part it lacks keeps base's.
    fn read(e: &Element, base: PhaseSkill) -> PhaseSkill {
        let num = |k: u32, or: f32| e.attr(k).and_then(|v| v.as_f32().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))).unwrap_or(or);
        PhaseSkill {
            move_at: num(H_PHASE_MOVE_AT, base.move_at),
            fade_in: num(H_PHASE_FADE_IN, base.fade_in),
            fade_out: num(H_PHASE_FADE_OUT, base.fade_out),
            effect: e.attr(H_PHASE_EFFECT).and_then(|v| v.as_hash()).unwrap_or(base.effect),
        }
    }

    /// How long the skill is on, s (skill+0x30 = +0x2c + +0x24, FUN_0013e980): the move and then the
    /// fade-in. Its toggle wants the stamina over the cost times this (FUN_0013ea90).
    pub fn length(&self) -> f32 {
        self.fade_in + self.move_at
    }
}

/// game-options' `<air-strike trigger-frequency="0.75">` block (h_1fd2f29f in `<combat-skills>`;
/// game-options-en.xml lines 163-165): the Air Strike's constructor FUN_0013b5e0 copies the block's
/// `<effect-data>` (settings +0x2c4, FUN_0013de50) and reads the attribute from settings +0x2f0 into
/// skill+0x40, which the toggle and the update set the timer to at each call (FUN_0013b660,
/// FUN_0013b6d0). The defaults are the shipped file's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AirStrikeSkill {
    /// `trigger-frequency` (h_1657bd33, settings +0x2f0 -> skill+0x40): the seconds between one
    /// strike's call and the next while the skill is on: 0.75 (take05's skill+0x40 reads 0x3f400000)
    pub frequency: f32,
    /// the `<effect-data>` record: one h_007aa97d at the target point +-2 m on x and z, turned by
    /// `orientation-pitch` 1, the target point's rise 1 (play_air_strike.rs)
    pub effect: EffectData,
}

impl Default for AirStrikeSkill {
    /// The shipped game-options-en.xml's `<air-strike>`: every 0.75 s, `EffectData::air_strike`.
    fn default() -> Self {
        AirStrikeSkill { frequency: 0.75, effect: EffectData::air_strike() }
    }
}

impl AirStrikeSkill {
    /// An `<air-strike>` element over `base` (an attribute or child it lacks keeps base's).
    fn read(e: &Element, base: AirStrikeSkill) -> AirStrikeSkill {
        AirStrikeSkill {
            frequency: e.attr(H_TRIGGER_FREQUENCY).and_then(|v| v.as_f32().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))).unwrap_or(base.frequency),
            effect: e.child(H_EFFECT_DATA).map_or(base.effect, |d| EffectData::read(d, base.effect)),
        }
    }
}

/// The Wrath of Garner's `<combat-skills>` block (game-options-en.xml lines 187-189: `<h_085b2f26
/// attack-duration="3"><effect-data h_17d82c44="h_1e72e858" ../></h_085b2f26>`; the block's name is
/// the hash of `wrath-of-garner`). Its constructor FUN_0013f1c0 copies the `<effect-data>` with
/// FUN_0013de50 (settings +0x4a4, the same record as the Orbital Beam's) and `attack-duration` from
/// the settings' +0x4d0 into skill+0x40, which the toggle FUN_0013f240 multiplies by the stamina
/// cost for its gate and loads the timer with (skill+0x3c).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WrathSkill {
    /// the `<effect-data>`: one h_1e72e858, no scatter, no pitch, reach 50, rise 0
    pub effect: EffectData,
    /// `attack-duration` (h("attack-duration"), skill+0x40): 3 s, how long the skill stays on and
    /// the factor on the cost that the stamina must beat (33 x 3 = 99)
    pub duration: f32,
}

impl Default for WrathSkill {
    /// The shipped game-options-en.xml's block.
    fn default() -> Self {
        WrathSkill { effect: EffectData { count: 1, effect: 0x1E72_E858, scatter: 0.0, pitch: 0.0, reroll: false, reach: 50.0, rise: 0.0 },
                     duration: 3.0 }
    }
}

impl WrathSkill {
    /// The block's element (`<h_085b2f26 attack-duration=..><effect-data ../></h_085b2f26>`) over
    /// `base`: a part it lacks keeps base's.
    fn read(e: &Element, base: WrathSkill) -> WrathSkill {
        WrathSkill {
            effect: e.child(H_EFFECT_DATA).map_or(base.effect, |d| EffectData::read(d, base.effect)),
            duration: e.attr(h("attack-duration")).and_then(|v| v.as_f32().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())))
                .unwrap_or(base.duration),
        }
    }
}

/// The Breath of Vengar's `<combat-skills>` block (game-options-en.xml line 172: `<h_1199cb4a
/// h_0e218ba2="h_1ef8f6ba" duration="3" range="15" h_e711bd57="23" h_142f2413="0"/>`; the block's name
/// is the hash of `breath-of-vengar`, `H_BREATH_BLOCK`). Its handler FUN_0019e830 stores the effect type
/// at settings +0x354, `duration` at +0x358, `range` at +0x35c, h_e711bd57 at +0x360 and h_142f2413 at
/// +0x364; the class's constructor FUN_0013b9b0 (vtable 0x39d7b8) copies duration, heal, harm and range
/// to skill+0x24, +0x28, +0x2c and +0x30, and its effect FUN_0013be10 reads the type from the settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BreathSkill {
    /// h_0e218ba2 (+0x354): the effect type FUN_0013be10 attaches to the character at the on,
    /// h_1ef8f6ba (objecttypes-common.xml line 546: the one ALE effect `vengar_heal`, h_e63f4516; no
    /// sound, no damage, no light, max-life FLT_MAX). 0 for an empty name, which makes none
    /// (FUN_0013be10 tests the name against the empty one's, DAT_0046d064)
    pub effect: u32,
    /// `duration` (h("duration"), +0x358 -> skill+0x24): 3 s, how long the skill stays on and the
    /// factor on the stamina cost that the toggle's gate asks for (22 x 3 = 66)
    pub duration: f32,
    /// `range` (h("range"), +0x35c -> skill+0x30): 15 m, the sphere the heal reaches (FUN_0013bb40's
    /// squared 3D distance at or under its square)
    pub range: f32,
    /// h_e711bd57 (+0x360 -> skill+0x28): 23 HP a second, given to the shaman and to every character in
    /// range that isn't hostile to him (so 46 to him: FUN_0013bb40 heals him first and its pass finds
    /// him too)
    pub heal: f32,
    /// h_142f2413 (+0x364 -> skill+0x2c): the damage a second dealt to a hostile character in range,
    /// FUN_00223160(harm x dt, NORMAL): 0 in the shipped file
    pub harm: f32,
}

impl Default for BreathSkill {
    /// The shipped game-options-en.xml's block.
    fn default() -> Self {
        BreathSkill { effect: 0x1EF8_F6BA, duration: 3.0, range: 15.0, heal: 23.0, harm: 0.0 }
    }
}

impl BreathSkill {
    /// The block's element over `base`: an attribute it lacks keeps base's.
    fn read(e: &Element, base: BreathSkill) -> BreathSkill {
        let num = |k: u32| e.attr(k).and_then(|v| v.as_f32().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())));
        BreathSkill {
            effect: e.attr(H_BREATH_EFFECT).map_or(base.effect, |v| v.as_hash().filter(|&x| x != h("")).unwrap_or(0)),
            duration: num(h("duration")).unwrap_or(base.duration),
            range: num(h("range")).unwrap_or(base.range),
            heal: num(H_BREATH_HEAL).unwrap_or(base.heal),
            harm: num(H_BREATH_HARM).unwrap_or(base.harm),
        }
    }
}

/// The Molotov Mutant's `<combat-skills>` block (game-options-en.xml lines 172-174: `<molotov-mutant
/// animation-duration="3" h_14307754="h_e8eb77f8" h_0e13b0f0="h_f8474385"><effect-data
/// h_17d82c44="h_1a256542" ..></molotov-mutant>`; FUN_0019ea60 and FUN_0019eb10 read it into the
/// settings at +0x380..+0x3b4, `H_MOLOTOV_BLOCK` the hash of its name). Its constructor FUN_0013db80
/// is the boss base's (FUN_0013b770) with the block's `<effect-data>` copied by FUN_0013de50
/// (settings +0x380) and `animation-duration` (+0x3ac) into skill+0x3c, which the toggle
/// 0x13b830 multiplies by the stamina cost for its gate (3 x 3 = 9); the item type and the
/// hardpoint (+0x3b0, +0x3b4) are what its skill item holder is made and filled with (0x13dbc0,
/// 0x13dc10): the bottle in the left hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MolotovSkill {
    /// the `<effect-data>`: one h_1a256542 (the Molotov's cloud, effects.md) at the character's own
    /// place (the boss base's target point, 0x13b7c0), no scatter, no pitch, reach 1, rise 0
    pub effect: EffectData,
    /// `animation-duration` (h_1a55c30b, skill+0x3c): 3, the factor on the cost that the stamina must
    /// reach for the toggle (3 x 3 = 9; the stamina of a character with no stamina update stays
    /// 100, so it never bites in the game)
    pub duration: f32,
    /// h_14307754 (+0x3b0): the item type the holder is filled with, h_e8eb77f8: the bottle (an
    /// `<inventory-grenade>` of object-type 24 whose mesh h_0157c126 and attached flame h_f61f99b7
    /// at h_e9680caa are the throwable Molotov's, h_f42e0faa)
    pub item: u32,
    /// h_0e13b0f0 (+0x3b4): the hardpoint the holder is at, h_f8474385 (`weapon::SUPPORT_HAND`: the
    /// left hand)
    pub hardpoint: u32,
}

impl Default for MolotovSkill {
    /// The shipped game-options-en.xml's block.
    fn default() -> Self {
        MolotovSkill { effect: EffectData { count: 1, effect: 0x1A25_6542, scatter: 0.0, pitch: 0.0, reroll: false, reach: 1.0, rise: 0.0 },
                       duration: 3.0, item: 0xE8EB_77F8, hardpoint: 0xF847_4385 }
    }
}

impl MolotovSkill {
    /// The block's element over `base`: a part it lacks keeps base's.
    fn read(e: &Element, base: MolotovSkill) -> MolotovSkill {
        MolotovSkill {
            effect: e.child(H_EFFECT_DATA).map_or(base.effect, |d| EffectData::read(d, base.effect)),
            duration: e.attr(h("animation-duration")).and_then(|v| v.as_f32().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())))
                .unwrap_or(base.duration),
            item: e.attr(H_MOLOTOV_ITEM).and_then(|v| v.as_hash()).unwrap_or(base.item),
            hardpoint: e.attr(H_SKILL_HARDPOINT).and_then(|v| v.as_hash()).unwrap_or(base.hardpoint),
        }
    }
}

/// The Supermutant's `<combat-skills>` block (game-options-en.xml lines 169-171: `<boss-supermutant
/// animation-duration="3"><effect-data h_1fbc7e1e="1" h_17d82c44="h_ece33110" .. h_f71f4e3f="1"
/// ..></boss-supermutant>`; parsed by FUN_0019e770 / FUN_0019e790). The boss base's constructor
/// FUN_0013b940 copies the block's effect (+0x324) and its animation-duration (+0x350 -> skill+0x3c,
/// the stamina gate's multiplier); the toggle 0x13b830, the clip's event handler 0x13b800 and the
/// own-point target 0x13b7c0 are play_ground_pound.rs's (#212).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BossSupermutantSkill {
    /// `animation-duration` (3 s): the toggle needs the stamina-cost x it (3 x 1)
    pub duration: f32,
    /// its `<effect-data>`: one h_ece33110 at the character's own point, reach 1
    pub effect: EffectData,
}

impl Default for BossSupermutantSkill {
    /// The shipped game-options-en.xml's block.
    fn default() -> Self {
        BossSupermutantSkill { duration: 3.0, effect: EffectData { count: 1, effect: 0xECE3_3110, scatter: 0.0, pitch: 0.0, reroll: false, reach: 1.0, rise: 0.0 } }
    }
}

impl BossSupermutantSkill {
    /// The block's element over `base`: a part it lacks keeps base's.
    fn read(e: &Element, base: BossSupermutantSkill) -> BossSupermutantSkill {
        BossSupermutantSkill {
            duration: e.attr(h("animation-duration")).and_then(|v| v.as_f32().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())))
                .unwrap_or(base.duration),
            effect: e.child(H_EFFECT_DATA).map_or(base.effect, |d| EffectData::read(d, base.effect)),
        }
    }
}

/// The Supermutant's block in `<combat-skills>` (`<boss-supermutant>`, the hash of its name).
const H_BOSS_SUPERMUTANT_BLOCK: u32 = h("boss-supermutant");

/// An effect skill's `<effect-data>` record (h_1fea0b25, parsed by 0x18bbe0 / 0x18bce0 into the
/// settings), which the skill's constructor copies with FUN_0013de50 (the offsets below): what the
/// skill's spawner FUN_0013e410 starts, how many and where (play_effect_skills.rs). The Orbital
/// Beam's, the Air Strike's, the Wrath of Garner's, the two bosses', the Molotov Mutant's and the
/// Shrike thinker's blocks each hold one (game-options-en.xml lines 163-190). Names recovered by
/// hashing: `orientation-pitch` alone; the others are read from the code that takes each field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EffectData {
    /// h_1fbc7e1e (the record's +0, a byte -> skill+0x34): how many effects a call of the spawner
    /// starts
    pub count: u8,
    /// h_17d82c44 (the record's list at +8..+0xc -> skill+0x38): the effect type. FUN_0013de50
    /// copies the list's first name alone (+0x36, the names held, never past 1), so the spawner's
    /// pick of one at random (`% +0x36`) is always it; 0 for none ("", the Shrike thinker's), and
    /// the spawner then starts nothing (FUN_0013e410 tests +0x36 first)
    pub effect: u32,
    /// h_f6bfb82f (+0x14 -> skill+0x20): each effect lands at the point plus a random offset
    /// within +-this (m) on x and on z (FUN_0013e740); the Air Strike's 2
    pub scatter: f32,
    /// `orientation-pitch` (h_11485b3d, +0x18 -> skill+0x24): the effect's turn about x, radians
    /// (FUN_0013e800 takes its cosine and sine); the Air Strike's 1
    pub pitch: f32,
    /// h_05215e19 (+0x1c -> skill+0x35 bit 0, and as 0.0 or 1.0 to skill+0x30): a new random turn
    /// for each effect of a call (FUN_0013e410), and the effect's user parameter 1 - a random share
    /// of 1 for each (FUN_0013e600: 1 - U x skill+0x30); without it, one turn and 1.0
    pub reroll: bool,
    /// h_f71f4e3f (+0x20 -> skill+0x28): how far the aim's ray reaches for the target point with
    /// no lock (0x13df70), m; the second ray, straight down, goes 1.25 times as far
    pub reach: f32,
    /// h_e272cd2c (+0x24 -> skill+0x2c): how far above the ground the target point is put when the
    /// aim's ray meets the terrain, or the second ray anything (0x13df70); the Air Strike's 1
    pub rise: f32,
}

impl EffectData {
    /// The shipped `<orbital-beam>`'s (game-options-en.xml lines 179-181): one h_ff8e79d6, no scatter,
    /// no pitch, no re-roll, reach 50, rise 0. The constructor FUN_0013e8a0's own defaults (count 1,
    /// reach 50, the rest 0) are the same but for the effect.
    pub fn orbital_beam() -> Self {
        EffectData { count: 1, effect: 0xFF8E_79D6, scatter: 0.0, pitch: 0.0, reroll: false, reach: 50.0, rise: 0.0 }
    }

    /// The shipped `<air-strike>`'s `<effect-data>` (game-options-en.xml line 164): one h_007aa97d (the
    /// shell: objecttypes-common.xml line 500), landing at the target point plus up to 2 m either way
    /// on x and z (h_f6bfb82f), turned by `orientation-pitch` 1 rad, no re-roll, reach 50, and
    /// h_e272cd2c 1: the target point's rise over the terrain.
    pub fn air_strike() -> Self {
        EffectData { count: 1, effect: 0x007A_A97D, scatter: 2.0, pitch: 1.0, reroll: false, reach: 50.0, rise: 1.0 }
    }

    /// An `<effect-data>` element's record over `base` (an attribute it lacks keeps base's).
    fn read(e: &Element, base: EffectData) -> EffectData {
        let num = |k: u32| e.attr(k).and_then(|v| v.as_f32().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())));
        let flag = |k: u32| e.attr(k).map(|v| match v {
            Value::Str(s) => s.trim().eq_ignore_ascii_case("true") || s.trim() == "1",
            v => v.as_i64().is_some_and(|n| n != 0),
        });
        EffectData {
            count: e.attr(H_EFFECT_COUNT).and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())))
                .map_or(base.count, |n| n.clamp(0, 255) as u8),
            effect: e.attr(H_EFFECT_NAME).map_or(base.effect, |_| name_list(e, H_EFFECT_NAME).into_iter().find(|&n| n != h("")).unwrap_or(0)),
            scatter: num(H_EFFECT_SCATTER).unwrap_or(base.scatter),
            pitch: num(h("orientation-pitch")).unwrap_or(base.pitch),
            reroll: flag(H_EFFECT_REROLL).unwrap_or(base.reroll),
            reach: num(H_EFFECT_REACH).unwrap_or(base.reach),
            rise: num(H_EFFECT_RISE).unwrap_or(base.rise),
        }
    }
}

/// Hawk's `<combat-skills>` block h_0ec919f1 (line 161 of the decoded game-options-en.xml: `<h_0ec919f1
/// h_00894f2a="1" h_f726177e="4" h_1d194665="0.25" h_1883630e="h_f6b07f87"/>`): her skill's
/// constructor FUN_0013cf10 copies the settings' +0x28c, +0x290 and +0x294 into the skill (the
/// offsets below). Only stealth-level-recovery-rate (h_f726177e) is named, by hashing. The
/// fourth, h_1883630e (settings +0x298, her vtable +0x134), names the Power Blade's item type
/// h_f6b07f87 (`blade`), with which in hand her drain is x5 (0x13d030; #145). The defaults are the
/// shipped file's.
#[derive(Clone, Copy, Debug)]
pub struct StealthSkill {
    /// h_00894f2a, +0x28c -> skill+0x34: her drain's factor while the gun of the second weapon
    /// slot is in hand (the inventory's +0x1cc at 2, 0x13d046; FUN_0014d090 reads 1 there as slot
    /// 1 in hand): 1
    pub second_slot_drain: f32,
    /// stealth-level-recovery-rate, h_f726177e, +0x290 -> skill+0x2c: how fast a second the
    /// stealth factor (skill+0x28) climbs back from the 0 a shot sets it to (FUN_0013d1a0): 4, so
    /// a shot shows her to the AI for a quarter second (#35 takes 12, 13: 0 -> 1 in 0.25-0.3 s)
    pub level_recovery: f32,
    /// h_1d194665, +0x294 -> skill+0x30: the floor of her noise and footsteps' factor, `floor +
    /// (1 - floor) x her visibility` (her +0xe8, 0x13d210): 0.25, a quarter as loud stealthed
    pub noise_floor: f32,
    /// h_1883630e, +0x298 (her vtable +0x134 hands it out): the item type of her skill holder's
    /// item, the Power Blade "PwrBld" h_f6b07f87 (her +0x5c, 0x13d2b0, puts one in every Hawk's
    /// holder; #145, play_power_blade.rs)
    pub blade: u32,
}

impl Default for StealthSkill {
    fn default() -> Self {
        StealthSkill { second_slot_drain: 1.0, level_recovery: 4.0, noise_floor: 0.25, blade: H_POWER_BLADE }
    }
}

/// The Power Blade's item type, "PwrBld" h_f6b07f87 (objecttypes-common.xml: use type 8,
/// IOU_SKILL_MELEE_ATTACK): Hawk's block's h_1883630e in the shipped game-options.
const H_POWER_BLADE: u32 = 0xF6B0_7F87;

/// The `<combat-skills>` block `<cloak h_f726177e="2" h_1d194665="0.25"/>` (line 173 of the decoded
/// game-options-en.xml; the element's name hashes to h_e806e6f2, bound to its handler FUN_0019e900 by
/// the element dispatch at 0x19f50c): the Cloak's constructor FUN_0013c590 copies the settings' +0x368
/// and +0x36c into the skill (the offsets below). Its two attributes are Hawk's block's two, with
/// Hawk's own values changed: stealth-level-recovery-rate (h_f726177e, recovered by hashing) 2 where
/// hers is 4, and the noise floor h_1d194665 0.25 as hers. The defaults are the shipped file's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CloakSettings {
    /// stealth-level-recovery-rate, h_f726177e, +0x368 -> skill+0x28: how fast a second the factor
    /// (skill+0x24) climbs back from the 0 a shot sets it to (FUN_0013c770): 2, so a shot shows him
    /// to the AI for half a second
    pub level_recovery: f32,
    /// h_1d194665, +0x36c -> skill+0x2c: the floor of his noise and footsteps' factor, `floor +
    /// (1 - floor) x his visibility` (his +0xe8, 0x13c7e0): 0.25, a quarter as loud cloaked
    pub noise_floor: f32,
}

impl Default for CloakSettings {
    fn default() -> Self {
        CloakSettings { level_recovery: 2.0, noise_floor: 0.25 }
    }
}

impl CloakSettings {
    /// A `<cloak>` element over `base` (an attribute it lacks keeps base's).
    fn read(e: &Element, base: CloakSettings) -> CloakSettings {
        let num = |k: u32| e.attr(k).and_then(|v| v.as_f32().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())));
        CloakSettings {
            level_recovery: num(H_STEALTH_RECOVERY).unwrap_or(base.level_recovery),
            noise_floor: num(H_STEALTH_NOISE).unwrap_or(base.noise_floor),
        }
    }
}

/// Brutus's `<combat-skills>` block h_f5dc6aac (game-options-en.xml line 160): FUN_0019e210 puts
/// each attribute at its settings offset, and his skill's constructor FUN_0013bef0 copies them to
/// the skill object (the offsets below). The names weren't recovered but `vengar-damage-multiplier`
/// (h_f4f602c6); the uses are read from the code that takes each field (play_skills.rs `Vengar`,
/// play_vengar.rs). The defaults are the shipped file's.
#[derive(Clone, Copy, Debug)]
pub struct VengarSkill {
    /// h_eaa78fdf, settings +0x260, skill+0x20: hit points regenerated a second while on, up to
    /// the max (his update 0x13c0b0): 1 (take07 +1.01/s)
    pub regen: f32,
    /// `vengar-damage-multiplier`, h_f4f602c6, +0x264, skill+0x24: what his skill's +0xd8 (0x13c140)
    /// gives the damage handler 0x125600 (at 0x125747) while on: 0.85 (take27: 0.84 per hit)
    pub damage_taken: f32,
    /// h_0461a627, +0x268, skill+0x28: the stamina a charge hit takes (put in skill+0x2c at
    /// 0x13c474, drained with the next frame's drain 0x13c570): 100
    pub charge_cost: f32,
    /// h_f5dae098, +0x26c, skill+0x30: the upward part of a charge kill's knock-back (the push
    /// vector's y; its x and z are Brutus's velocity, 0x13c4c9-0x13c4fd): 2
    pub knock_up: f32,
    /// h_0e406b26, +0x270, skill+0x34, and h_fa20e794, +0x274, skill+0x38: FUN_000e00b0's third and
    /// fifth arguments on a charge kill (2 and 75; a weapon kill passes twice its damage and the
    /// damage record's +0x54 there, 0x11605b). What they do to the body isn't traced
    pub knock_weight: f32,
    pub knock_force: f32,
    /// h_e26c9e84, +0x278, skill+0x3c: the charge's reach, m (the query's radius and its distance
    /// test, FUN_0013c1c0): 1.5
    pub reach: f32,
    /// h_f3d82857, +0x27c, skill+0x40: the charge's half-angle off his facing, degrees (its cosine,
    /// x pi/180 at 0x3a4fe0): 30
    pub cone: f32,
    /// h_14935eb6, +0x288, skill+0x44: a charge hit's damage, dealt as DTYPE_EXPLOSION (10) through
    /// FUN_00223160: 200 (take08: 280 on an enemy, the difficulty step)
    pub damage: f32,
    /// h_0571f62e, +0x280 (the skill's vtable +0x134): the effect type started on a victim,
    /// h_0dcd4fc7 (the sound h_e6a4d091, and ALE `vengar_hit` at a creation-time of 6.9e28 s, so
    /// never: `EffectType::starts`); 0 none
    pub hit_effect: u32,
    /// h_e5417809, +0x284 (vtable +0x138): the effect type started on a victim killed: none for
    /// Brutus (""), 0
    pub kill_effect: u32,
}

impl Default for VengarSkill {
    fn default() -> Self {
        VengarSkill { regen: 1.0, damage_taken: 0.85, charge_cost: 100.0, knock_up: 2.0, knock_weight: 2.0, knock_force: 75.0, reach: 1.5,
                      cone: 30.0, damage: 200.0, hit_effect: 0x0DCD_4FC7, kill_effect: 0 }
    }
}

impl VengarSkill {
    /// The Feral Colonist's block h_fec2c7d8 as shipped (game-options-en.xml line 187; handler
    /// FUN_0019ef70, settings +0x450..+0x478): Brutus's with a regeneration of 5, a damage-taken
    /// factor of 1.2 and a charge damage of 100, and no kill effect.
    pub fn spirit_of_vengar() -> Self {
        VengarSkill { regen: 5.0, damage_taken: 1.2, damage: 100.0, ..VengarSkill::default() }
    }

    /// The Feral Outcast's block h_08c5e089 as shipped (game-options-en.xml line 186; handler
    /// FUN_0019edc0, settings +0x424..+0x44c): no regeneration, half the damage taken, a charge
    /// damage of 700, and a kill effect h_1e404572 that no objecttypes file defines.
    pub fn spirit_of_garner() -> Self {
        VengarSkill { regen: 0.0, damage_taken: 0.5, damage: 700.0, kill_effect: 0x1E40_4572, ..VengarSkill::default() }
    }

    /// Read a block's attributes over this (the three blocks share the handler layout); a missing
    /// attribute keeps the value, an effect type given as "" is none.
    fn read_block(&mut self, b: &Element) {
        let num = |k: u32| b.attr(k).and_then(|v| v.as_f32().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())));
        let effect = |k: u32| b.attr(k).map(|x| x.as_hash().filter(|&x| x != h("")).unwrap_or(0));
        self.regen = num(H_VENGAR_REGEN).unwrap_or(self.regen);
        self.damage_taken = num(H_VENGAR_DAMAGE_TAKEN).unwrap_or(self.damage_taken);
        self.charge_cost = num(H_VENGAR_CHARGE_COST).unwrap_or(self.charge_cost);
        self.knock_up = num(H_VENGAR_KNOCK_UP).unwrap_or(self.knock_up);
        self.knock_weight = num(H_VENGAR_KNOCK_WEIGHT).unwrap_or(self.knock_weight);
        self.knock_force = num(H_VENGAR_KNOCK_FORCE).unwrap_or(self.knock_force);
        self.reach = num(H_VENGAR_REACH).unwrap_or(self.reach);
        self.cone = num(H_VENGAR_CONE).unwrap_or(self.cone);
        self.damage = num(H_VENGAR_DAMAGE).unwrap_or(self.damage);
        self.hit_effect = effect(H_VENGAR_HIT_EFFECT).unwrap_or(self.hit_effect);
        self.kill_effect = effect(H_VENGAR_KILL_EFFECT).unwrap_or(self.kill_effect);
    }
}

/// Flint's `<combat-skills>` block h_0725cdb1 (line 162 of the decoded game-options-en.xml): its
/// attribute handler 0x19e450 stores each in the settings, and her skill's constructor
/// FUN_0013c9e0 copies them into the skill (0x13ca13-0x13cab9). The defaults are the shipped
/// file's. (Its h_1b947b90, the tracking-reticule-speed 2 at settings +0x2b0 -> skill+0x38, only
/// moves the hidden crosshair, play_skills.rs `Targeting`; h_f192e10e names the marker's HUD
/// widget, h_121cf7bb, settings +0x2b4: both left out.)
#[derive(Clone, Copy, Debug)]
pub struct Tracking {
    /// tracking-weapon-type (h_108b56f9, settings +0x29c -> skill+0x44, parsed as a WTYPE_ name or
    /// number, FUN_00186e80): 1, WTYPE_RIFLE. Switched on with a gun of this class in hand, the
    /// toggle marks skill+0x48 and asks for motion type 45 (0x13cbbc-0x13cbd5)
    pub weapon_type: i64,
    /// h_108f0925 (+0x2a4 -> skill+0x24) and h_081520f0 (+0x2a0 -> skill+0x28): 0.4 and 0.4,
    /// the crosshair's lock box as shares of the screen's width and height while on (0x13cd30
    /// writes them into the target selection's +0x2c / +0x30; the marker's wide box is the same,
    /// 0xb4b14 / 0xb4b49)
    pub box_shares: [f32; 2],
    /// h_18bf34d4 (+0x2a8 -> skill+0x2c): 0.15, the chance of a doubled roll while on (0x13cc70)
    pub double_chance: f32,
    /// h_fe103e1b (+0x2ac -> skill+0x30): 2, that roll's factor
    pub double_factor: f32,
    /// h_191dafb6 (+0x2b8 -> skill+0x34): 1.5, the roll's factor while scoped, on or off
    pub scope_factor: f32,
    /// h_ec0b2194 (+0x2bc -> skill+0x3c): 1, WTYPE_RIFLE, the class whose range the skill
    /// lengthens (0x13ce80)
    pub range_weapon_type: i64,
    /// h_f82a974c (+0x2c0 -> skill+0x40): 1.25, that range's factor
    pub range_factor: f32,
}

impl Default for Tracking {
    fn default() -> Self {
        Tracking { weapon_type: 1, box_shares: [0.4, 0.4], double_chance: 0.15, double_factor: 2.0, scope_factor: 1.5,
                   range_weapon_type: 1, range_factor: 1.25 }
    }
}

impl Tracking {
    /// McTavish's `<tracking>` block as shipped (game-options-en.xml line 188; handler FUN_0019f120,
    /// settings +0x47c..+0x4a0, which his constructor FUN_0013f0e0 copies over Flint's fields after
    /// running hers): the same attributes with a lock box of 0.6 across (h_108f0925) and 0.3 down
    /// (h_081520f0), a double chance of 0.25 and a scoped factor of 0.8 (a penalty). The weapon
    /// class, the double factor and the range are Flint's.
    pub fn mctavish() -> Self {
        Tracking { box_shares: [0.6, 0.3], double_chance: 0.25, scope_factor: 0.8, ..Tracking::default() }
    }

    /// Read a block's attributes over this (both blocks share the handler layout); a missing
    /// attribute keeps the value.
    fn read_block(&mut self, b: &Element) {
        let num = |k: u32| b.attr(k).and_then(|v| v.as_f32().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())));
        let int = |k: u32| b.attr(k).and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())));
        self.weapon_type = int(H_TRACKING_WEAPON_TYPE).unwrap_or(self.weapon_type);
        self.box_shares = [num(H_TRACKING_BOX_X).unwrap_or(self.box_shares[0]), num(H_TRACKING_BOX_Y).unwrap_or(self.box_shares[1])];
        self.double_chance = num(H_DOUBLE_CHANCE).unwrap_or(self.double_chance);
        self.double_factor = num(H_DOUBLE_FACTOR).unwrap_or(self.double_factor);
        self.scope_factor = num(H_SCOPE_FACTOR).unwrap_or(self.scope_factor);
        self.range_weapon_type = int(H_RANGE_WEAPON_TYPE).unwrap_or(self.range_weapon_type);
        self.range_factor = num(H_RANGE_FACTOR).unwrap_or(self.range_factor);
    }
}

/// game-options' `<combat-skills>` element and Tex's block in it, and the block's attribute read
/// as `CombatSkills::berserk_empty_drain` (names not recovered but the first).
const H_COMBAT_SKILLS: u32 = 0xF7BC_2603;
const H_BERSERKER_BLOCK: u32 = 0x04AA_86AA;
const H_BERSERK_EMPTY_DRAIN: u32 = 0x1469_A0DF;
/// Brutus's block in it (`VengarSkill`) and its attributes, by the settings offset FUN_0019e210
/// gives each.
const H_VENGAR_BLOCK: u32 = 0xF5DC_6AAC;
const H_VENGAR_REGEN: u32 = 0xEAA7_8FDF;
const H_VENGAR_DAMAGE_TAKEN: u32 = 0xF4F6_02C6;
const H_VENGAR_CHARGE_COST: u32 = 0x0461_A627;
const H_VENGAR_KNOCK_UP: u32 = 0xF5DA_E098;
const H_VENGAR_KNOCK_WEIGHT: u32 = 0x0E40_6B26;
const H_VENGAR_KNOCK_FORCE: u32 = 0xFA20_E794;
const H_VENGAR_REACH: u32 = 0xE26C_9E84;
const H_VENGAR_CONE: u32 = 0xF3D8_2857;
const H_VENGAR_DAMAGE: u32 = 0x1493_5EB6;
const H_VENGAR_HIT_EFFECT: u32 = 0x0571_F62E;
const H_VENGAR_KILL_EFFECT: u32 = 0xE541_7809;
/// The ferals' blocks in `<combat-skills>` (same attributes as Brutus's): `spirit-of-vengar`
/// h_fec2c7d8 (the Feral Colonist's) and `spirit-of-garner` h_08c5e089 (the Feral Outcast's).
const H_SPIRIT_OF_VENGAR_BLOCK: u32 = 0xFEC2_C7D8;
const H_SPIRIT_OF_GARNER_BLOCK: u32 = 0x08C5_E089;
/// Hawk's block in `<combat-skills>` and its attributes (`StealthSkill`; stealth-level-recovery-rate
/// recovered by hashing, the rest not).
const H_STEALTH_BLOCK: u32 = 0x0EC9_19F1;
const H_STEALTH_SECOND_SLOT: u32 = 0x0089_4F2A;
const H_STEALTH_RECOVERY: u32 = 0xF726_177E;
const H_STEALTH_NOISE: u32 = 0x1D19_4665;
const H_STEALTH_BLADE: u32 = 0x1883_630E;
/// The Cloak's block in `<combat-skills>` (`<cloak>`, h_e806e6f2 = the hash of `cloak`, its handler
/// FUN_0019e900; `CloakSettings`): its two attributes are Hawk's, `H_STEALTH_RECOVERY` and
/// `H_STEALTH_NOISE`.
const H_CLOAK_BLOCK: u32 = h("cloak");
/// Flint's block in `<combat-skills>` and its attributes (`Tracking`; tracking-weapon-type and
/// weapon-range-modifier recovered by hashing, the rest not).
const H_TRACKING_BLOCK: u32 = 0x0725_CDB1;
/// McTavish's block in `<combat-skills>`: `<tracking>` (the hash of the name; same handler layout as
/// Flint's, FUN_0019f120).
const H_TRACKING_MCTAVISH_BLOCK: u32 = h("tracking");
const H_TRACKING_WEAPON_TYPE: u32 = 0x108B_56F9;
const H_TRACKING_BOX_X: u32 = 0x108F_0925;
const H_TRACKING_BOX_Y: u32 = 0x0815_20F0;
const H_DOUBLE_CHANCE: u32 = 0x18BF_34D4;
const H_DOUBLE_FACTOR: u32 = 0xFE10_3E1B;
const H_SCOPE_FACTOR: u32 = 0x191D_AFB6;
const H_RANGE_WEAPON_TYPE: u32 = 0xEC0B_2194;
const H_RANGE_FACTOR: u32 = 0xF82A_974C;
/// The Orbital Beam's block in `<combat-skills>` (`<orbital-beam>`, h_06010d92, its handler
/// FUN_0019ebb0) and the `<effect-data>` record in it (h_1fea0b25), whose attributes are
/// `EffectData`'s (named for what the code does with each: only `orientation-pitch` is recovered).
const H_ORBITAL_BLOCK: u32 = 0x0601_0D92;
/// The Air Strike's block in `<combat-skills>` (`<air-strike>`, h_1fd2f29f; `AirStrikeSkill`) and its
/// attribute `trigger-frequency` (h_1657bd33, settings +0x2f0), both recovered by hashing.
const H_AIR_STRIKE_BLOCK: u32 = 0x1FD2_F29F;
const H_TRIGGER_FREQUENCY: u32 = 0x1657_BD33;
const H_EFFECT_DATA: u32 = 0x1FEA_0B25;
const H_EFFECT_COUNT: u32 = 0x1FBC_7E1E;
const H_EFFECT_NAME: u32 = 0x17D8_2C44;
const H_EFFECT_SCATTER: u32 = 0xF6BF_B82F;
const H_EFFECT_REROLL: u32 = 0x0521_5E19;
const H_EFFECT_REACH: u32 = 0xF71F_4E3F;
const H_EFFECT_RISE: u32 = 0xE272_CD2C;
/// The Wrath of Garner's block in `<combat-skills>` (h_085b2f26, which is the hash of
/// `wrath-of-garner`; `WrathSkill`); its `attack-duration` (settings +0x4d0) is read by its name.
const H_WRATH_BLOCK: u32 = 0x085B_2F26;
/// The Breath of Vengar's block in `<combat-skills>` (h_1199cb4a, the hash of `breath-of-vengar`;
/// `BreathSkill`) and its three unnamed attributes, as its handler FUN_0019e830 tests them: the effect
/// type (h_0e218ba2, settings +0x354), the heal (h_e711bd57, +0x360) and the hostile damage
/// (h_142f2413, +0x364). `duration` (0xe7bcd633, +0x358) and `range` (0x169716c2, +0x35c) are read by
/// their names.
const H_BREATH_BLOCK: u32 = h("breath-of-vengar");
const H_BREATH_EFFECT: u32 = 0x0E21_8BA2;
const H_BREATH_HEAL: u32 = 0xE711_BD57;
const H_BREATH_HARM: u32 = 0x142F_2413;
/// The Molotov Mutant's block in `<combat-skills>` (`<molotov-mutant>`, h_1b917a1d: the hash of the
/// name; `MolotovSkill`), and its two hash attributes: the item type its holder is filled with
/// (h_14307754, settings +0x3b0) and the hardpoint the holder is at (h_0e13b0f0, +0x3b4, the same
/// attribute the corpse-eater's and Kingman's blocks have for their holders).
const H_MOLOTOV_BLOCK: u32 = h("molotov-mutant");
const H_MOLOTOV_ITEM: u32 = 0x1430_7754;
const H_SKILL_HARDPOINT: u32 = 0x0E13_B0F0;
/// The corpse eater's block in `<combat-skills>` (`<corpse-eater>`, the hash of its name;
/// `CorpseEaterSkill`) and its effect type's attribute (h_e698b665, settings +0x370). Its hardpoint is
/// `H_SKILL_HARDPOINT`, the same attribute the Molotov Mutant's block has.
const H_CORPSE_EATER_BLOCK: u32 = h("corpse-eater");
const H_CORPSE_EFFECT: u32 = 0xE698_B665;
/// Kingman's block in `<combat-skills>` (`<kingman>`, the hash of its name; `KingmanSkill`) and the
/// item type its holder keeps (h_0f9c133e, settings +0x37c). Its hardpoint is `H_SKILL_HARDPOINT`,
/// the same attribute the Molotov Mutant's and the corpse eater's blocks have.
const H_KINGMAN_BLOCK: u32 = h("kingman");
const H_KINGMAN_ITEM: u32 = 0x0F9C_133E;
/// The Phase's block in `<combat-skills>` (`<phase>`, the hash of its name; `PhaseSkill`) and its four
/// attributes, by the offsets FUN_0019ec50 stores them at: h_19b32aab (+0x3e4, the move's moment),
/// h_14141e05 (+0x3e8, the fade-in), h_e1a1d0fe (+0x3ec, the fade-out), h_10cafd9e (+0x3f0, the effect
/// type).
const H_PHASE_BLOCK: u32 = h("phase");
const H_PHASE_MOVE_AT: u32 = 0x19B3_2AAB;
const H_PHASE_FADE_IN: u32 = 0x1414_1E05;
const H_PHASE_FADE_OUT: u32 = 0xE1A1_D0FE;
const H_PHASE_EFFECT: u32 = 0x10CA_FD9E;

/// game-options' HUD `<main>` block (line 122 of the decoded game-options-en.xml, in the HUD's
/// h_06c98fbe beside `<reticule>`): its attribute handler (0x19d5ef, 0x19d61e) stores h_1d9f07c5
/// at settings +0x128 and h_e72ec57a at +0x12c, which the HUD copies to its +0x1374 / +0x1378
/// (0xb8b06-0xb8b0f; its constructor's own 30 / 40 at 0xb8aae are overwritten): the screen's
/// safe margins in HUD units, down and across (`Game::hud_safe`).
const H_HUD_SAFE_Y: u32 = 0x1D9F_07C5;
const H_HUD_SAFE_X: u32 = 0xE72E_C57A;
/// The same block's h_f6ede62d (`true`): FUN_0019d580 stores it at the HUD settings' +0x150 (0x19d678),
/// the byte FUN_000b8b40 tests before it gives the mission title card its level (`Game::hud_title_card`).
const H_HUD_TITLE_CARD: u32 = 0xF6ED_E62D;

impl Default for ReticuleOptions {
    fn default() -> Self {
        ReticuleOptions { lock_share: 0.7, box_share: 0.14 }
    }
}

impl ObjectType {
    /// The factor it takes damage of `damage_type` by (1 if its list doesn't name the type).
    pub fn factor(&self, damage_type: i64) -> f32 {
        self.factors.iter().find(|f| f.0 == damage_type).map_or(1.0, |f| f.1)
    }
}

/// One entry of an object type's debris list (`<h_19c8df19>`; its parser FUN_00187fc0 fills a
/// 16-byte record: +0 archetype-name, +4 h_1c1e17fe, +8 h_1b6a0ede, +0xc h_f2e4e1a3).
#[derive(Clone, Copy, Debug, Default)]
pub struct Debris {
    /// the object type it spawns (archetype-name): a compound of pieces, a game object that
    /// stays (the missile rack's stand) or an effect object
    pub kind: u32,
    /// h_1c1e17fe: the first entry has it (true on the compound of pieces). The spawn
    /// (FUN_0015ac90) hands this one the hit's push (the object's +0xe8..+0x100)
    pub main: bool,
    /// h_1b6a0ede (s): read by the debris countdown FUN_0015af20 (see play_scenery.rs: an entry
    /// spawns once the countdown from the list's longest delay is down to its own delay, so the
    /// longest comes first)
    pub delay: f32,
    /// h_f2e4e1a3: 9999 on every entry (a lifetime, not seen used)
    pub life: f32,
}

/// An effect object's `<h_fb0a5f1d><Damage ..>` (the parser FUN_00191170 fills a 0x1c-byte
/// record: +0 `amount` h_e01a523c, +4 `Type` h_f632635b, +8 h_ed582b3c, +0xc h_f724cb8c, +0x10
/// `duration` h_e7bcd633, +0x14 `range` h_169716c2, +0x18 `falloff` h_f879ec8a; the names in
/// quotes recovered by hashing). The radiation barrel's h_1aee9c6b: amount 80, Type 3, duration
/// 0.5, range 3, falloff 0; the missile rack's h_e7d56d93: 200, Type 10, 0.5, 8, falloff 3; the
/// Molotov's cloud h_1a256542: 78, Type 5 (FLAME), push 1, 1 s, 7 m, falloff 1; the Supermutant's
/// pound h_ece33110: 50, Type 11 (POWERBLADE), push 2.5, 1 s, 7.5 m, falloff 0 (#373).
#[derive(Clone, Copy, Debug, Default)]
pub struct AreaDamage {
    pub amount: f32,
    /// the DTYPE_ enum (default.xbe 0x3bd9d0): 1 BALLISTIC .. 3 BIOREACTIVE, 10 EXPLOSION
    pub damage_type: i64,
    /// h_ed582b3c (pfVar9[2], a float): the push the area's damage record carries, scaled by
    /// the world's load, ((1 - w) x 0.4 + 0.6) x this (FUN_0021ade0 at 0x21b165-0x21b186, the
    /// record's +0x54): the factor of a kill's hit request (play_ragdoll.rs `area_push`, #366's
    /// take01). 2 on the barrels and racks, 0 to 10 over the levels' areas (0.5, 0.2 and 2.5 among
    /// them: not whole numbers)
    pub push: f32,
    /// h_f724cb8c (0 on every one; read as a delay, as on the effects' sounds)
    pub delay: f32,
    pub duration: f32,
    pub range: f32,
    /// the DFALL_ enum (default.xbe 0x3bda70): 0 NONE, 1 LINEAR, 2 EXPONENTIAL, 3 HALF_LIFE
    pub falloff: i64,
}

/// An effect object's `<shake-effects><shake ..>`: a camera shake it holds on the camera of every
/// character within range while it runs (#373). The parser FUN_00191470 fills a 0x18-byte record
/// (+0 h_f724cb8c, +4 `duration` h_e7bcd633, +8 `range` h_169716c2, +0xc `falloff` h_f879ec8a,
/// +0x10 h_f944a10f, +0x14 h_f6d585b1) in the type's list at +0x104; FUN_0021b620 plays it each
/// tick: while `start` < the effect's age <= `start` + `duration` the amplitude ramps linearly
/// from h_f944a10f (`from`, +0x10) to h_f6d585b1 (`to`, +0x14) over the duration, times 1 - d /
/// range for falloff 1, or (1 - d / range)^2 x amplitude^2 for falloff 2 (as the Damage areas'
/// falloff 2 squares its amount), and is kicked as the camera's one-frame amplitude (FUN_0006bdd0
/// with no hold and no fall). The attribute roles are read from FUN_0021b620's use, not from
/// names (the two amplitudes' names aren't recovered). The pound's h_ece33110: start 1 s, 2 s, 10
/// m, falloff 2, 0.7 falling to 0; the explosive barrel's h_02b37a16: 0 s, 0.25 s, 1 m, falloff 2,
/// 0.2 to 0.
#[derive(Clone, Copy, Debug, Default)]
pub struct EffectShake {
    /// h_f724cb8c: the effect's age (s) it starts after
    pub start: f32,
    pub duration: f32,
    pub range: f32,
    /// the DFALL_ enum, as `AreaDamage::falloff`
    pub falloff: i64,
    /// h_f944a10f: the amplitude at the start
    pub from: f32,
    /// h_f6d585b1: the amplitude at the end
    pub to: f32,
}

/// A level of the game's list (campaign-bf.xmb): its archive (data/<file>.tgz), name and
/// description (string ids, see `Game::strings`) and its preview picture (a texture).
#[derive(Clone, Debug)]
pub struct CampaignLevel {
    pub file: String,
    /// every archive of the level, in its order (its `<zone file-name>`s, lower case; a
    /// mission's parts, e.g. M01_a and M01_b; `file` is the first)
    pub zones: Vec<String>,
    pub name: u32,
    pub description: u32,
    pub preview: u32,
    /// the planet's name (string id, h_1dff9e2d)
    pub planet: u32,
    /// the kind of level (Type): LEVEL_DEATHMATCH, LEVEL_SQUAD_DEATHMATCH or a mission
    pub kind: u32,
    /// recommended players (dm-data h_0398b8bf min, max; 0 0 on the squad deathmatch maps)
    pub players: (i64, i64),
    /// the level's id (`<level h_046391fd>`: the level parser FUN_001a4000 makes its holder,
    /// FUN_001a3eb0 stores it): a mission's name in the game flags, `h("m00")` for the tutorial
    /// and `h("m01")` for Rescue Brutus, `h("e01")` for Cemetery Gates (the names recovered by
    /// hashing)
    pub id: u32,
    /// each zone's movie lists, in `zones` order (the zone parser FUN_001a3d40)
    pub movies: Vec<ZoneMovies>,
}

/// A zone's movie lists (campaign-bf.xmb `<zone>`, its children read by FUN_001a3d40): the
/// `pre-movies` the game plays before the zone loads and the `post-movies` after it, in order.
#[derive(Clone, Debug, Default)]
pub struct ZoneMovies {
    /// before the zone loads (the zone's +0x40)
    pub pre: Vec<CampaignMovie>,
    /// after it (+0x44)
    pub post: Vec<CampaignMovie>,
}

/// One movie of a zone's list: its Bink file in data/movies (`bink-file`, FUN_0018d750; the
/// names as the list writes them, e.g. "mb01.bik" for data/movies/MB01.bik) and its subtitles in
/// order (`<h_e5d32e85>`, FUN_0018d7b0).
#[derive(Clone, Debug)]
pub struct CampaignMovie {
    pub file: String,
    pub subtitles: Vec<Subtitle>,
}

/// A movie's subtitle: FUN_0018d690 reads its attributes into a 0x20-byte record, FUN_0018d610
/// its `<style>`. The movie shows them one after another (the sequence FUN_0010c060 walks): each
/// takes `start` + `shown` seconds from the end of the one before (the first from the movie's
/// start) and is on screen for the last `shown` of them.
#[derive(Clone, Debug)]
pub struct Subtitle {
    /// the text (`text-string`, a string table id; record +0)
    pub text: u32,
    /// h_f724cb8c (record +4): seconds from the end of the previous subtitle to this one
    pub start: f32,
    /// `display-time` (record +8): seconds on screen
    pub shown: f32,
    /// the style's h_1927c9d0 (record +0xc): seconds a letter takes as the text types out
    pub letter: f32,
    /// the style's h_05387560 colours, RGBA, in order (FUN_001a6e30 appends each): the text's
    /// `^c1` picks the first, `^c2` the second
    pub colours: Vec<[u8; 4]>,
}

/// campaign-bf.xmb's names (no string recovered) for a level's id, a subtitle element, its start
/// and its style's seconds a letter and colour (FUN_001a4000, FUN_0018d7b0, FUN_0018d690,
/// FUN_0018d610); the lists' other names are known strings (`pre-movies`, `bink-file`,
/// `text-string`, `display-time`, `style`).
const H_LEVEL_ID: u32 = 0x0463_91FD;
const H_SUBTITLE: u32 = 0xE5D3_2E85;
const H_SUBTITLE_START: u32 = 0xF724_CB8C;
const H_LETTER_TIME: u32 = 0x1927_C9D0;
const H_SUBTITLE_COLOUR: u32 = 0x0538_7560;

/// Level list kinds (campaign-bf.xmb `Type`): the deathmatch arenas (mp*) and the squad
/// deathmatch maps (sdm_*); missions are h_17506391.
pub const LEVEL_DEATHMATCH: u32 = 0x1207_85EF;
pub const LEVEL_SQUAD_DEATHMATCH: u32 = 0xEFB1_8D28;

/// An animated texture (textures-*.xmb `<animated-texture>`): its first `<frame-texture>`
/// (`texture`), its frames per second (h_e6375a47) and each `<frame>`'s (u0, v0, u1, v1) and
/// texture. Two kinds are in the data (checked over every library's textures-*.xml): common's
/// seven effect sheets, 16 frames all on frame-texture 0 by a 4 x 4 grid of uv rects (what ALE
/// appearances flip through), and the water's shimmer `h_e757ea7c` (11 libraries), 34 frames each
/// its own 128 x 128 frame-texture over the whole uv (the water's `texture-1`, #4).
#[derive(Clone, Debug)]
pub struct Flipbook {
    pub texture: u32,
    pub fps: f32,
    pub frames: Vec<[f32; 4]>,
    /// each frame's texture: the `<frame-texture>` its h_1ef06846 numbers (frame-textures in
    /// file order; 0 or past the list: the first)
    pub frame_textures: Vec<u32>,
}

/// A `<frame>`'s frame-texture number (unnamed, h_1ef06846: 0 on every frame of common's sheets,
/// the frame's own number on the shimmer's 34; `Flipbook::frame_textures`).
const H_FRAME_TEXTURE: u32 = 0x1EF0_6846;

/// A light type's `enable-specular` (h_e2d53b1e, name recovered by hashing; the light archetype
/// parser's case at 0x192b65): `Game::light_specular`.
const H_ENABLE_SPECULAR: u32 = 0xE2D5_3B1E;

/// The objecttypes list of liquid types, and the placed liquids' element (levels-*.xmb).
const H_LIQUIDS: u32 = 0xFA2F_5452;
pub const H_LIQUID_OBJECT: u32 = 0x0436_6A6A;

/// A character type's camera block (objecttypes `<h_0d41e5f1>`): one offset per camera mode,
/// each a 3-float list stored as a child element. The objecttypes field parser `FUN_0018fa80`
/// copies the seven into the character type as 12-byte vectors from +0x1b0, in this order:
/// walk 0x1b0, run 0x1bc, dash 0x1c8, ready 0x1d4, `h_e42d50a5` 0x1e0, dead 0x1ec, snipe 0x1f8.
/// The squad's walk .. `h_e42d50a5` differ per character (Brutus `3.4 7 0`, Flint `3.2 1 0`),
/// dead is `3.5 5 0` for all four and snipe `0.001 0 0`. The type loader (0x12f129-0x12f1c5,
/// FUN_0012eca0) reads each as (distance m, elevation degrees, yaw degrees): a direction (sin yaw
/// cos el, sin el, cos yaw cos el) and a distance; only walk is read alive (0x12834f: the follow
/// camera's boom, play_camera.rs `boom_of`). `dead` is never read: the follow camera asks a
/// character for its offsets only while it lives (FUN_000702a0 at 0x70411), and the death camera
/// is 3.0 m at 5 degrees on constants of its own (play_camera.rs `update_dead`, #249).
#[derive(Clone, Copy, Debug, Default)]
pub struct CameraOffsets {
    pub walk: [f32; 3],
    pub run: [f32; 3],
    pub dash: [f32; 3],
    pub ready: [f32; 3],
    /// h_e42d50a5: the fifth mode (name not recovered; the same as walk for the squad)
    pub h_e42d50a5: [f32; 3],
    /// offset-dead (hash f13fb0c4): parsed, and read by nothing in the game (see above)
    pub dead: [f32; 3],
    pub snipe: [f32; 3],
}

/// The camera block of a character type, and the element names of two of its offsets
/// (`offset-dead` is hash f13fb0c4; `h_e42d50a5` has no recovered name).
const H_CAMERA_BLOCK: u32 = 0x0D41_E5F1;
const H_OFFSET_DEAD: u32 = 0xF13F_B0C4;
const H_OFFSET_5: u32 = 0xE42D_50A5;

/// A character entry's camera block (H_CAMERA_BLOCK, anywhere under the entry), if it has one:
/// `Game::character_camera`'s by name, and each `CharacterType::camera` (#302).
pub(crate) fn camera_offsets(e: &Element) -> Option<CameraOffsets> {
    let c = e.walk().into_iter().find(|x| x.name == H_CAMERA_BLOCK)?;
    let v = |k: u32| c.child(k).and_then(|o| o.text.as_ref()).map(|t| t.floats()).filter(|f| f.len() >= 3)
        .map_or([0.0; 3], |f| [f[0], f[1], f[2]]);
    Some(CameraOffsets {
        walk: v(h("offset-walk")), run: v(h("offset-run")), dash: v(h("offset-dash")),
        ready: v(h("offset-ready")), h_e42d50a5: v(H_OFFSET_5), dead: v(H_OFFSET_DEAD),
        snipe: v(h("offset-snipe")),
    })
}

/// A squad character's special skill and stamina, from its objecttypes character entry
/// (`common/objecttypes-common.xml` for the campaign squad, `mp_common/objecttypes-sdm_bf.xml`
/// for squad deathmatch's, see `Game::load_squad_library`):
///
///   <h_e275fb80 motion-archetype="ms_tex" h_e78efbb2="true" max-stamina="100" ..>
///     <combat-skill skill-set="3" stamina-cost="2.2" stamina-recovery="1.8">
///       <sounds start-skill="h_ed7492f4" end-skill="h_e00d91fa" ../>
///
/// (`stamina-cost` and `stamina-recovery` are hashes 105c13aa / f2a2beb9 in the file, their
/// names recovered by hashing.) default.xbe: the parser FUN_00190330 keeps max-stamina, the
/// type loader 0x12ed40 copies it to the runtime type, the spawn (FUN_0012f440) sets stamina and
/// its max from it and the skill's cost (skill+4); FUN_0011a840 drains and refills.
#[derive(Clone, Debug, Default)]
pub struct SkillData {
    /// the skill (`skill-set`, default.xbe's CSKILL_ name table 0x3bd814): 1 Brutus's Spirit of
    /// Vengar, 2 Flint's Advanced Targeting, 3 Tex's Berserker, 4 Hawk's Stealth
    pub skill_set: i64,
    /// `max-stamina`: the stamina at spawn and its cap (0x12f46e); 100 for the squad
    pub max_stamina: f32,
    /// `stamina-cost`: stamina per second while the skill is on (the base drain, cost x dt)
    pub cost: f32,
    /// `stamina-recovery`: stamina per second while it's off (FUN_0011a840)
    pub recovery: f32,
    /// `start-skill` / `end-skill`: the sounds at the switch on and off (type+0x328 / +0x330); 0
    /// none
    pub start_sound: u32,
    pub end_sound: u32,
    /// h_1629a90a (name not recovered), the fourth sound of `<sounds>` (type+0x334): what Brutus's
    /// charge plays at each hit (FUN_0013c1c0 at 0x13c40c, through FUN_0010e7a0), h_e4c94dfe; 0 for
    /// the other three
    pub hit_sound: u32,
    /// h_e78efbb2: the stamina update runs for the type at all (type+0x1a8 bit 0, tested at
    /// 0x11a8b8); true for the four
    pub stamina_update: bool,
    /// the hazard kinds the type handles: `<combat-skill><h_0c437951 action="..">` (the element's
    /// handler 0x18fd60 hands its `action` values to 0x18fc70, which lists them at the parse
    /// record's +0x320 / +0x324; the type loader sets byte type+0x294 + kind for each kind under 5,
    /// 0x12f049-0x12f078). Tex's "3", Hawk's "1 4", empty on every other type. Kind 3 is the mines:
    /// the Sentry's target filter (0x147430) reads type+0x297 (play_sentry.rs)
    pub hazards: Vec<i64>,
    /// `radar-range` (m; h_1925c008 of the block h_12501487 beside `<combat-skill>`, parse+0x32c ->
    /// type+0x2a0, 0x12eee0): how far round a player's character the radar shows the others
    /// (FUN_000b0670, FUN_000b0770: play_hud.rs). 60 for the four and the marines, 30 for the
    /// tutorial's Red Hand; 0 without the block
    pub radar_range: f32,
    /// its h_f0245e27 (parse+0x330 -> type+0x2a4, 0x12eeec): the reach it eases to as the
    /// character's +0x57c goes from 0 to 1 (0 for Tex and Flint, 50 for Brutus and Hawk)
    pub radar_range_low: f32,
}

/// `<combat-skill>`'s hazard list element h_0c437951 (name not recovered; its handler 0x18fd60).
const H_HAZARDS: u32 = 0x0C43_7951;

/// The skill data on an objecttypes character entry `e` (see `SkillData`), if it has a
/// `<combat-skill>` (every character type has one: `CharacterType::skill`).
pub(crate) fn skill_data(e: &Element) -> Option<SkillData> {
    let c = e.child(h("combat-skill"))?;
    let num = |x: &Element, k: u32| x.attr(k).and_then(|v| v.as_f32()).unwrap_or(0.0);
    let sound = |k: u32| c.child(h("sounds")).and_then(|s| s.attr(k)).and_then(|v| v.as_hash())
        .filter(|&x| x != 0 && x != h("")).unwrap_or(0);
    let hazards = c.children_named(H_HAZARDS).flat_map(|x| x.attr(h("action")).map(|v| v.ints()).unwrap_or_default()).collect();
    let radar = e.child(H_RADAR_BLOCK);
    Some(SkillData {
        hazards,
        radar_range: radar.map_or(0.0, |r| num(r, h("radar-range"))),
        radar_range_low: radar.map_or(0.0, |r| num(r, H_RADAR_RANGE_LOW)),
        skill_set: int_of(c, h("skill-set")),
        max_stamina: num(e, h("max-stamina")),
        cost: num(c, h("stamina-cost")),
        recovery: num(c, h("stamina-recovery")),
        start_sound: sound(h("start-skill")),
        end_sound: sound(h("end-skill")),
        hit_sound: sound(H_SKILL_HIT_SOUND),
        stamina_update: e.attr(H_STAMINA_UPDATE).and_then(|v| v.as_i64()).unwrap_or(0) != 0,
    })
}

/// The character type's flag that turns its stamina update on (name not recovered).
const H_STAMINA_UPDATE: u32 = 0xE78E_FBB2;
/// The character entry's block beside `<combat-skill>` holding `radar-range` (name not
/// recovered; its attribute handler FUN_0018fde0, with the snipe sounds), and its h_f0245e27.
const H_RADAR_BLOCK: u32 = 0x1250_1487;
const H_RADAR_RANGE_LOW: u32 = 0xF024_5E27;
/// `<combat-skill><sounds>`'s fourth sound (name not recovered; `SkillData::hit_sound`).
const H_SKILL_HIT_SOUND: u32 = 0x1629_A90A;

/// What the game's chatter gate (FUN_00140a60) reads of a `<chatter_line>` block (h_f74e6a16,
/// `common/characters/<name>_chatter.xml`), with the defaults the parser sets (FUN_0019cd70; the
/// header's attributes FUN_0019ca10, the children FUN_0019cbc0, the variants FUN_0019c5d0, copied
/// into the runtime record by FUN_00136ab0). For the skill lines: probability 50, replay-delay
/// 10 / 20 / 30 s, priority 1 / 1 / 5 (on, off with stamina left, off at 0).
/// todo/35-special-skills/answer-120-chatter.md, todo/36-squad-voice/leads.md §1; the gate and
/// its queue are play_chatter.rs's (#155).
#[derive(Clone, Debug)]
pub struct ChatterBlock {
    /// `probability` (h_ead503b2, name recovered by hashing): the gate's roll in % (FUN_001374c0:
    /// 100 or more always passes); 100 when not given
    pub probability: i64,
    /// `replay-delay` (h_ea21ae4b, recovered by hashing): seconds the speaker can't say the tag
    /// again once said (char+0x7f4, FUN_00126460); 0 when not given
    pub replay_delay: f32,
    /// `priority` (h_e146dc86, recovered by hashing); 5 when not given
    pub priority: i64,
    /// the condition kind (h_ff361b85, not recovered; the runtime record's +0x58): which value
    /// the variants' ranges test (FUN_00137360); h_1409c600 (its value 0) when not given
    pub condition: u32,
    /// h_f1cb4e63 (not recovered; default true): a step of priority less beyond 15 m of the
    /// player (FUN_001409c0); h_19be8951 (default true): not said beyond 45 m (FUN_001409a0)
    pub far_step: bool,
    pub far_cut: bool,
    /// h_eecb5362 (not recovered; default true; the runtime record's +0x48 bit 0): as it starts
    /// the line cuts off the playing lines of its priority or lower (FUN_00140cd0 ->
    /// FUN_00140f80)
    pub cuts_off: bool,
    /// h_183b88ed (not recovered; default 2.0; record +0x50): the longest the line waits behind
    /// the playing ones (s), else it's refused (FUN_00140a60)
    pub max_wait: f32,
    /// h_1800c848 (not recovered; default false; record +0x48 bit 1, the line's +0xc bit 2):
    /// playing, it makes no new line wait (FUN_00141020 passes it over)
    pub nobody_waits: bool,
    /// h_f4744ab4 (not recovered; default false; record +0x48 bit 2, the line's +0xc bit 3): it
    /// can't be cut off (FUN_00140f80 passes it over)
    pub uncuttable: bool,
    /// the block's `flags` (f1d9afc7, of the `line-flag-type` enum) hold h_eb640008 (record +0x54
    /// bit 1, FUN_00136ab0): its sound is said though the speaker is dead (FUN_0013fab0 reads it
    /// from the event's +0x28), its response fires too (0x13fe50, the event's +0x44 bit 0). The
    /// death cries' (e1213623, ed35ffae) in every file that has them
    pub dead_speaks: bool,
    /// the sound variants: id and the condition value's range (h_0ab96f95 min, 0 when not given;
    /// h_16087610 max, 100), in the file's order
    pub variants: Vec<(u32, i64, i64)>,
    /// its `<expression>` entries (FUN_00136ab0 copies them into the runtime record as 0x14-byte
    /// {min, max, start, duration, type}, 0x136bf1-0x136c1a): FUN_001401e0 makes the line's
    /// expression events from those whose range holds the speaker's condition value (#326)
    pub expressions: Vec<ChatterExpression>,
    /// its `<response>` children (record +0x3c, 0x2c-byte entries; FUN_001406f0 makes the line's
    /// response event from those whose range holds the speaker's condition value)
    pub responses: Vec<ChatterResponse>,
}

/// One `<expression>` entry of a chatter block (`<h_1b8535f0 expression_type=..>` inside
/// `<expression>`; the schema record bfns.txt 2025-2035, parsed by FUN_0019cbc0's case 0xf556d7b6,
/// whose defaults are min 0, max 100, start 0, duration 0): an expression the speaker's face takes
/// while the line is said (#326: see play_chatter.rs `EventKind::Expression`). All 1236 in the
/// game's chatter files give `expression_type` alone, so every one of them starts with its line's
/// part and ends at the next update of the manager (todo/255 take06).
#[derive(Clone, Debug, PartialEq)]
pub struct ChatterExpression {
    /// `expression_type` (the EFE_ enum, the table 0x3be030: 0 ANGRY, 1 BASE, 2 CONFUSED, 3
    /// GREAT_PAIN, 4 HAPPY, 5 SAD, 6 SURPRISED); the entry's last word. The data's values are the
    /// enum's numbers; one outside the table's seven (none is) is left out by the reader
    pub kind: usize,
    /// h_0ab96f95 and h_16087610 (a variant's range names): the condition value range it applies
    /// to (FUN_00137170 keeps the entries whose range holds the value); 0 and 100 when not given
    pub min: i64,
    pub max: i64,
    /// h_03fec574 (+0xc in the parsed entry, +8 in the runtime one): seconds after the part's start the
    /// expression starts; 0 when not given
    pub start: f32,
    /// h_f1162864 (+0x10 in the parsed entry, +0xc in the runtime one): seconds it lasts once started;
    /// 0 when not given
    pub duration: f32,
}

/// One `<response>` of a chatter block (edf673d2): who answers the line and with what, once the
/// speaker's sound ends (FUN_001406f0, FUN_0013fbf0; todo/36-squad-voice/leads.md §1, §2.6).
#[derive(Clone, Debug)]
pub struct ChatterResponse {
    /// `valid_targets` (h_15bde0bd, recovered by hashing): the responders, a row of the table at
    /// 0x3c0488 (h_07b939a0 the speaker's teammates nearest first, the death cries')
    pub targets: u32,
    /// `response_flags`: the hash of its enum value's name, as the file keeps it (not a bit
    /// field), 0 when not given. The one value the files use, h_fcc29cfe (12 entries, all with
    /// `valid_targets` h_fc6e486d: the squad's status asks, dead code), is read as "every
    /// responder answers" (todo/36-squad-voice/leads.md §2.6): the game's entry has flag bits
    /// (FUN_001367e0 tests the entry's +0x14 bits 0 and 1, FUN_0013fbf0 its +0x18 bit 0, the
    /// plain gate), but which value sets which bit isn't traced
    pub flags: u32,
    /// `target_flags`: the hash of its enum value's name, 0 when not given. The one value the
    /// files use, h_f0fa205a (58 entries, all with `valid_targets` h_e38c96ec: the taunt-backs to
    /// the enemies fought, in the squad's and the enemies' files), is read as "the answer's part
    /// doesn't move the line's running total on" (FUN_0013fbf0 passes FUN_001400d0 the inverse of
    /// the responder's flag bit; inferred)
    pub target_flags: u32,
    /// the range of the speaker's condition value it answers (its h_0ab96f95 / h_16087610:
    /// FUN_001370f0); 0..100 when not given, as a variant's (assumed: the response's parse
    /// defaults weren't read)
    pub min: i64,
    pub max: i64,
    /// its `response_tag`s' `response_id`s: one is drawn for each responder (FUN_001367e0: the LCG
    /// mod their count)
    pub tags: Vec<u32>,
}

/// A chatter block's condition kind when it gives none (FUN_0019cd70's default; FUN_00137360
/// gives it the value 0).
pub const CHATTER_CONDITION_NONE: u32 = 0x1409_C600;
/// The block header's and the variants' attributes whose names weren't recovered (see
/// `ChatterBlock`).
const H_CHATTER_CONDITION: u32 = 0xFF36_1B85;
const H_CHATTER_FAR_STEP: u32 = 0xF1CB_4E63;
const H_CHATTER_FAR_CUT: u32 = 0x19BE_8951;
const H_CHATTER_CUTS_OFF: u32 = 0xEECB_5362;
const H_CHATTER_MAX_WAIT: u32 = 0x183B_88ED;
const H_CHATTER_NOBODY_WAITS: u32 = 0x1800_C848;
const H_CHATTER_UNCUTTABLE: u32 = 0xF474_4AB4;
const H_CHATTER_MIN: u32 = 0x0AB9_6F95;
const H_CHATTER_MAX: u32 = 0x1608_7610;
/// An `<expression>` entry's start and duration (seconds; floats, default 0): the schema record's
/// names (bfns.txt 2025-2035). The parser (FUN_0019cbc0's case 0xf556d7b6, its attribute handler
/// 0x19c6f0) keeps an entry as {type, min, max, start, duration}: h_03fec574 at +0xc (0x19c734) and
/// h_f1162864 at +0x10 (0x19c76a), +8 being the max (100 by default). FUN_00136ab0's copy to the
/// runtime record (0x136bf1-0x136c1a) reorders it to {min, max, start, duration, type}, where the pair
/// sits at +8 and +0xc. No entry in the game's files gives either.
const H_EXPRESSION_START: u32 = 0x03FE_C574;
const H_EXPRESSION_DURATION: u32 = 0xF116_2864;
/// The `flags` value that lets a dead speaker say the line (record +0x54 bit 1; FUN_00136ab0
/// maps 0xfa81809a to bit 0 and this to bit 1).
pub const CHATTER_DEAD_SPEAKS: u32 = 0xEB64_0008;

/// A motion set's skill toggle overlays (`ms_<name>.xmb`, `<overlay motion-type=..>`): [on, off],
/// the entries of OMT_SPECIAL_ON (44) and OMT_SPECIAL_OFF (43), each its script and whether the
/// stance's prefix goes before it (`prefix-type` 1: `Sc_w1_` / `Sc_w2_` + script; 0: the script
/// is the clip's whole name). Tex `Sc_w1_bz_start` / `Sc_w1_bz_stop` (prefix 0); Brutus `spirit`
/// on only; Hawk `activate_stealth` both ways; Flint none.
pub type SkillOverlays = [Option<(String, bool)>; 2];
/// The overlays' motion types (OMT_SPECIAL_ON, OMT_SPECIAL_OFF).
const OMT_SPECIAL_ON: i64 = 44;
const OMT_SPECIAL_OFF: i64 = 43;

/// An inventory item type (objecttypes `<inventory>` entries: `<h_e275fb80 class-type=2
/// function-type=..>` around `<base mesh-name><base name=T>`; the guns' magazine props are
/// class-type 0, `class`). `function` is the game's IFSET_ enum (default.xbe name table at
/// 0x3be3cc): 5 IFSET_GENERIC_HEALING (the Medkit: carried,
/// used later), 14 IFSET_AMMO_BOX, 19 IFSET_POWERUP_MEDKIT (Healing Garo Fruit: taken at once),
/// 20-23 the power-ups. `health` (h_0a811e94) and `stamina` (h_11884f2e) are what it restores:
/// Medkit 60, Healing Garo Fruit 40, HEALTH POWER 50 health, STAMINA POWER 50 stamina (and 0
/// health: so not a respawn time, as first guessed). `kind` (h_e5f51266) tells the type-19
/// items apart: fruit 1, medkit 2, health power 3, stamina power 4.
#[derive(Clone, Debug, Default)]
pub struct ItemType {
    /// class-type, the record's own (`<h_e275fb80 class-type>`, the type's +0x160): 2 for every
    /// item the store holds (the ammo, the grenade packs, the medkits, the OrgSen, the power-ups,
    /// the DNA canisters, the mission items: 804 records of the objecttypes), 0 for the guns'
    /// magazine props (582 records of 21 types, each function-type 0, group-type 0 and no
    /// pickup-archetype; 55 placed with reticule-action 2, on m01_a, m01_b, m03_a, m03_b and
    /// m04_a). The walk-over's add (FUN_0014ce90, 0x14cee6-0x14cef4) puts only a class 2 or 3 type
    /// in the store; any other goes to the weapon slot holders (FUN_0014d290), whose check (0x14baa0)
    /// takes only their own class, 1 (set at 0x14c5ef and 0x14c619): so a class 0 prop is never
    /// taken. 0 when the record has none
    pub class: i64,
    pub function: i64,
    pub stack_limit: i64,
    pub amount: i64,
    pub health: f32,
    pub stamina: f32,
    pub kind: i64,
    /// the item it puts in the inventory when picked up (pickup-archetype), 0: itself. The
    /// placed Medkit h_f5123ace (60) gives h_192d5337, a Medkit of 80: what's carried and used.
    pub gives: u32,
    pub sound: u32,
    /// the sound of using it (h_153f90c9 on its <base>: the Medkit's h_eb368082; the fruit's is
    /// its pickup sound), 0 if none
    pub use_sound: u32,
    pub label: String,
    /// its HUD icon (h_e5ec3f1f), 0 if none
    pub icon: u32,
    /// the string shown when it's picked up (h_1dd3a49d on its <base>: the memory chip's
    /// h_091ce603 "Memory Chip Recovered!"), 0 if none
    pub message: u32,
    /// group-type: the IG_ enum (its name table 0x3be594, IG_NO_GROUP 0 on): 9 IG_DNA_CANNISTER
    /// (the 19 DNA canisters, e.g. the tutorial's Confed Marine DNA h_f4933c12), 8 IG_POWERUP, 7
    /// IG_MISC, 6 IG_ENHANCEMENT, 5 IG_HEAL, the lower ones protection, explosives, grenades and
    /// ammo
    pub group: i64,
    /// its `<campaign-gameflag gameflag="..">` path: for a DNA canister the global flag of the
    /// character it unlocks (the tutorial's h_1d604469/characters/h_048b8580, game-options'
    /// "Confed Marine": `GameCharacter`); empty for none
    pub gameflag: Vec<u32>,
    /// `gameflag-database` (the type's +0x1bc): the flag tree `gameflag` is in, the GFLAGDB_ enum
    /// (its name table 0x3be534): 0 CAMPAIGN, the current campaign's (the session's vt+0x210), 1
    /// GLOBAL, the install's unlocks (the session's vt+0x214: FUN_00146370 picks it). 1 for the 16 DNA
    /// canister types (19 placements), 0 for every other (#739)
    pub flag_database: i64,
    /// `gameflag-action` (the type's +0x1c8), the INV_GFA_ enum (its name table 0x3be504): 0
    /// REQUIRE_TO_PURCHASE, 1 SPAWN_ONLY_IF_NONZERO, 2 SPAWN_ONLY_IF_ZERO: what the item's first
    /// update (0x14a2f0) does with its flag. 2 for the DNA canisters and m14's "Tech Upgrade
    /// OrgSen!" h_eb58ff31, 0 for every other (#739, play_unlocks.rs `spawns`)
    pub flag_action: i64,
    /// h_0bd1ac53 (the type's +0x1cc, a float): what its pickup adds to its flag (FUN_0014a490, for a
    /// squad's character): 1 for the DNA canisters (the unlock), m03_c's Kingman's Briefcase
    /// h_f81fabb7 and m08's h_1dcd723f, 0 for every other (#739)
    pub flag_amount: f32,
    /// h_1ee2f4ed, how it's used: the IOU_ enum (its name table 0x3be618; the item type's +0x174,
    /// parser LAB_00185a30): 0 IOU_USE_IN_HAND (the Medkit), 1 IOU_ATTACH_TO_FACE (the OrgSen), 4
    /// IOU_RELOAD (the ammo), 7 IOU_ATTACH_TO_EQUIP_SLOT (the Hat). A character's skill can refuse
    /// a use type (play_skills.rs `uses_item`: Brutus the OrgSen and the Hat)
    pub use_type: i64,
    /// h_1852ab6c (byte +0x71 of the type's item data, type+0x160: type+0x1d1): the item box lists
    /// its stack (FUN_0014d680 takes a stack only with it set, and never one of category 1). True
    /// for the ammo, grenades, medkits, OrgSen and Hat; false for "Alien Technology Acquired!",
    /// the power-ups, the DNA canisters (todo/196 leads §3.2)
    pub selectable: bool,
    /// the h_05db8834 name of its state-0 `<event>` (type+0x19c, `H_EVENT_NAME`), 0 if none: BRUTE
    /// POWER's h_1959b73b and FORCE POWER's h_f5581a7c, the materials (wrappers of the shell
    /// materials h_e2e30593 and h_f3c269d3) their "on" gives the taker's material controllers
    /// (0x15f610 / 0x15f760 -> FUN_002135a0). HEALTH and STAMINA POWER have no state-0 event
    pub look: u32,
    /// its `<events>`' sounds (h_fa04e025), by the event's `state`: what a change of the item's place
    /// state plays (FUN_0014a780: 0->1 event 3, 1->2 event 4, 2->1 event 5, 1->0 event 6). The Power
    /// Blade's: 4 h_fefd4d04 (the extend), 5 h_f36998bc (the retract) (#145)
    pub sounds: Vec<(i64, u32)>,
    /// its `<base><h_18b6ab72>` attached effects (effect types, `<h_081398d6 effect-name>`), the
    /// empty ones left out: the Power Blade's h_e7af0e22 (its glow and light, #145)
    pub effects: Vec<u32>,
}

/// An item's group-type IG_DNA_CANNISTER (the IG_ name table 0x3be594, its last record: 9): a DNA
/// canister, whose pickup unlocks a character (`ItemType::group`; play_pickups.rs).
pub const IG_DNA_CANNISTER: i64 = 9;
/// An inventory type's h_0bd1ac53, its name not recovered: what its pickup adds to its flag
/// (`ItemType::flag_amount`; the type's +0x1cc, which FUN_0014a490 adds, #739).
const H_FLAG_AMOUNT: u32 = 0x0BD1_AC53;

/// A liquid type (objecttypes `<h_fa2f5452>`, `water-lava-flow`, loaded by FUN_00193420): a
/// pool's collision is a volume under its surface, which characters sink through. Of its five
/// factors (h_049350bb .. h_e12e7b9d: 0.1 1 0.4 0.4 0.1 on every liquid but chloride) the game
/// reads four here; h_ee656831 (0.4) isn't placed. todo/146-liquids leads §1-§3, §5;
/// todo/5-liquid-sounds leads §1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LiquidType {
    /// liquid-type, the LT_ names (0x3be754): 0 ocean water (e40), 1 swamp water (sdm_e10's pond,
    /// the e40 pools), 2 lava (sdm_e13, the tutorial), 3 toxic waste (m09, m14), 4 sludge
    /// (sdm_m03's river), 5 chloride (m14_c)
    pub kind: i64,
    /// its three damage values (the copy 0x221170: `ltype`+0x1c8, +0x1c4, +0x1cc):
    /// [LIQUID_OBJECT_HIT] h_06f6a40d, one hit on an object entering it (FUN_00221af0); h_eba69d33,
    /// read by nothing; [LIQUID_CHARACTER_RATE] h_e0489ea0, a character's (play_liquids.rs). Lava 50
    /// 50 30, sludge 50 50 50, toxic waste 0 10 30, the waters and chloride 0 0 0
    pub damage: [f32; 3],
    /// its effects (ALE effect name hashes): a shot striking it (h_08f6cd94, env_<x>l_projectile),
    /// a small splash (h_e4791abc, env_<x>l_smsplash), a big one (h_07ab4143, env_<x>l_mdsplash),
    /// the ring round a wader (h_f458daca, env_<x>l_wadering); <x> is x water, s lava, f toxic,
    /// t type 3, i type 0
    pub effects: [u32; 4],
    /// its four sounds (the copy 0x221170: +0x170, +0x180, +0x190, +0x1a0; #5): h_e259380a an
    /// instant ray through its surface (FUN_0022feb0), h_0ed21145 a small splash and h_0c46dff8 a
    /// big one (FUN_00221af0), h_ed055bce the wading step (FUN_00221ec0 -> FUN_00119020). Every
    /// type of one liquid-type names the same four (todo/5-liquid-sounds leads §1.1)
    pub sounds: [u32; 4],
    /// the splash's size threshold, h_e12e7b9d (`ltype`+0x1b0; 0.1 m, chloride 0.25): an entering
    /// part's or object's bounding radius at least this splashes big (FUN_00221af0, 0x221cec)
    pub big_radius: f32,
    /// h_1f6de6f9 (+0x1bc; 0.4 m/s): an object splashes only entering at least this fast
    /// (0x221bc7); a character's parts at any speed
    pub splash_speed: f32,
    /// h_049350bb (+0x1b4; 0.1 m): a wading part's ring needs its surface point this far from its
    /// last ring's (FUN_00221ec0)
    pub ring_distance: f32,
    /// h_fd22997d (+0x1b8; 1): the ring's user parameter is clamp((moved - ring_distance) / dt x
    /// this, 0, 1) (FUN_00221ec0, 0x2221d1)
    pub ring_scale: f32,
}

/// `LiquidType::damage`'s slots: an object's one hit as it enters (h_06f6a40d, `ltype`+0x1c8)
/// and a character's rate (h_e0489ea0, `ltype`+0x1cc).
pub const LIQUID_OBJECT_HIT: usize = 0;
pub const LIQUID_CHARACTER_RATE: usize = 2;

/// A liquid type's effect and sound slots (`LiquidType::effects` / `sounds`): an instant ray
/// through the surface, a small splash, a big one, and the wading ring (effects) or the wading
/// step (sounds).
pub const LIQUID_SHOT: usize = 0;
pub const LIQUID_SPLASH: usize = 1;
pub const LIQUID_BIG_SPLASH: usize = 2;
pub const LIQUID_WADE: usize = 3;

/// An effect type (objecttypes `<effect>`, object-type 17): what plays where it's started.
///
///   <h_e275fb80 ..><base name=T/>
///     <alchemy-effects><effect effect-name=E ../> x 8</alchemy-effects>
///     <light-effect effect-name=L ../>
///     <sounds><Sound sound-id=S h_f724cb8c=.. play-length=.. enable-looping=../></sounds>
///
/// The light effect is an ALE effect too (light_explosion, light_phosphor: a "light_" effect
/// lights the scene rather than drawing sprites). The Frag's explosion h_1fe9ae17: six ALE
/// effects (exp-lrg-*, exp-fire-add), light_explosion and the blast 145f09e5 (play-length 2).
#[derive(Clone, Debug, Default)]
pub struct EffectType {
    /// ALE effects (name hashes, keys of `Game::effects`)
    pub effects: Vec<u32>,
    /// each effect's `creation-time` (s after the type starts, the alchemy entry's +4 by
    /// FUN_00188a90), by `effects`' order: 0 for 30 of common's 37 entries, 2 for six; the
    /// Vengar hit's (h_0dcd4fc7) is 6.9e28, so its `vengar_hit` never shows (#35 takes 08, 22: no
    /// effect at the hit)
    pub starts: Vec<f32>,
    /// each effect's `alignment-type`, by `effects`' order: the ALIGN_TO_ enum (its table at
    /// 0x3bd298): 0 ALIGN_TO_EFFECT, the frame the effect was placed with; 1 REFLECTED_VECTOR;
    /// 2 NORMAL_VECTOR, a frame built from the struck surface's normal (FUN_0021a850, by
    /// FUN_0001d0c0); 3 WORLD_UP_VECTOR. The hits' are 2 (sonic_proj_can_hit, plasma_hit,
    /// bio-flash_hit, the materials' debris), some flesh hits' 0 (wmat_fleshit_particle, _bio)
    pub aligns: Vec<i64>,
    /// the light effect (an ALE effect name hash), 0 if none
    pub light: u32,
    /// sounds: (sound id, h_f724cb8c, play-length s, enable-looping). h_f724cb8c is read as a
    /// delay in seconds (an inference: 0 on most, 0.2 on the Light grenade's ignition)
    pub sounds: Vec<(u32, f32, f32, bool)>,
    /// `<h_fb0a5f1d><Damage ..>`: the damage areas it sets up where it's started (the
    /// exploding scenery's effects, the Molotov's cloud, the Supermutant's pound: see
    /// `AreaDamage`); empty on most
    pub damage: Vec<AreaDamage>,
    /// `<shake-effects><shake ..>`: the camera shakes it holds while it runs (see `EffectShake`);
    /// empty on most: 9 of the 44 effect types of the levels' and common's objecttypes that have a
    /// Damage block carry one (the explosive barrel's h_02b37a16, e34's h_02c667c7, e23's
    /// h_076ac299, e01's h_13347406, m02 / m04's h_e51fcf57, the pound's h_ece33110 ...), and no
    /// other type does (counted over every objecttypes file; the radiation barrel's h_1aee9c6b,
    /// the rack's h_e7d56d93 and the Molotov's cloud h_1a256542 have none)
    pub shakes: Vec<EffectShake>,
    /// its bounding sphere: the centre `<h_e99750a9>` in the effect's own frame and the radius
    /// h_1ab09530 (FUN_00219ed0 reads them for the effect's distance LOD, ale_fx's LOD_TAN). The
    /// Therm Sweeper's explosion h_173132f0: (-1.99, -3.21, -1.67), 25 m; its trail h_194dc78e
    /// radius 0. None if the type has neither
    pub bounds: Option<(Vec3, f32)>,
    /// its user parameter, h_0c88c46c (the type's +0x20 by its loader 0x219950): an object of the
    /// type starts with it (FUN_0021c380 at 0x21a1fc sets the object's +0xbc), and its ALE
    /// curves pick their variant by it. 1 on 5501 of the 5645 effect types in the levels' and
    /// common's object types, 0 on 139, 1.002869 on 3, 1.1e-05 on 2; 1 on all 85 of
    /// mp_common's. 1 without one is a guess, never used: every type carries it
    pub user: f32,
    /// h_1e40fd68 (the type's +0x128 bit 0, 0x219950): its objects stay in front of the camera,
    /// placed there each tick (the object takes the bit into its +0x10c at 0x21a1d6, which
    /// FUN_0021a700 tests). True on 8 types, one in each of e01, m03_a/b/c, m09_b/c and
    /// m14_a/b's object types, each placed once: 8 placements, all at distance 0. m09_b/c's are
    /// spawn-trigger templates, so 6 start with their level (dust storms, the meteor rain)
    pub camera: bool,
    /// h_f639899a (the type's +0x124, 0x219950): how far in front of the camera a
    /// camera-attached object sits (into the object's +0xac at 0x21a1ea; a placement's
    /// h_0e528ccb replaces it). 0 without one is a guess, never used: every type carries it
    pub distance: f32,
    /// `max-life` (h_1967d1cb, the type's +0xc8): the seconds an object of it runs (into the
    /// object's +0xa4 at 0x21a1ca; a placement's `lifetime` replaces it). 3.402823e+38 (FLT_MAX)
    /// on 5456 of the 5730 types. FLT_MAX without one is a guess, never used: every type
    /// carries it
    pub max_life: f32,
}

/// A ground decal (objecttypes `<decal>`): one of its textures at random (white shapes), tinted
/// `color` (RGBA 0-1), `width` x `height` m, turned at random within +-`rotation` degrees; it stays
/// `life` s, fading out over the last `fade` s. (life / fade / rotation are inferred from the
/// values: footprints 30 / 2 / 0, blood 40 / 20 and 20 / 10 with 180.)
#[derive(Clone, Debug, Default)]
pub struct DecalDef {
    pub textures: Vec<u32>,
    pub width: f32,
    pub height: f32,
    pub color: [f32; 4],
    pub life: f32,
    pub fade: f32,
    pub rotation: f32,
}

impl Game {
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        let common = Archive::open(&data_dir.join("common.tgz"), |_| true)?;
        let mut schemas = SchemaSet::default();
        for n in common.find("", ".xsb") {
            schemas.add(common.get(&n).unwrap()).map_err(|e| format!("{n}: {e}"))?;
        }
        let mut g = Game::empty(schemas);
        // (BF_TEX_LOG=squad is bf_level's squad listing alone)
        g.texture_log = std::env::var("BF_TEX_LOG").is_ok_and(|v| v != "squad").then(Default::default);
        g.load_archive(&common, COMMON, false)?;
        g.pending_texture_archives = Self::texture_archives(data_dir, None)?;
        g.normal_palette = normal_palette(&data_dir.join("..").join("default.xbe")).map(Arc::new);
        Ok(g)
    }

    /// The archives of data/ to search for a texture no loaded library holds, in name order:
    /// every one but common's (loaded whole) and `level`'s (its library is loaded).
    fn texture_archives(data_dir: &Path, level: Option<&str>) -> Result<Vec<PathBuf>, String> {
        let loaded = |p: &Path| p.file_stem().and_then(|s| s.to_str()).is_some_and(|s| s == COMMON || Some(s) == level);
        let mut others: Vec<PathBuf> = std::fs::read_dir(data_dir)
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "tgz") && !loaded(p))
            .collect();
        others.sort();
        Ok(others)
    }

    /// A Game with nothing loaded but `schemas` (common's, to parse the documents with) and no
    /// archives to search for textures: what `Game::load` starts from, and the test map's
    /// scenery (#185, bf/pieces.rs) loads one level archive's pieces into. Public for the demo's
    /// unit tests of what takes a `&Game` (play_scenery.rs, #492), which have no data to load.
    pub fn empty(schemas: SchemaSet) -> Game {
        Game {
            schemas,
            objects: vec![],
            materials: HashMap::new(),
            material_types: HashMap::new(),
            material_constants: HashMap::new(),
            material_address: HashMap::new(),
            textures: HashMap::new(),
            pending_texture_archives: vec![],
            texture_libraries: vec![],
            texture_log: None,
            normal_palette: None,
            channels: HashMap::new(),
            anim_sets: HashMap::new(),
            characters: vec![],
            character_audio: HashMap::new(),
            character_hitpoints: HashMap::new(),
            character_damage_factors: HashMap::new(),
            sounds: SoundBank::default(),
            borrowed_sounds: vec![],
            surfaces: vec![],
            strings: HashMap::new(),
            weapons: HashMap::new(),
            character_weapons: HashMap::new(),
            chatter: HashMap::new(),
            squad_leash: HashMap::new(),
            character_snipe_sound: HashMap::new(),
            character_scope_sounds: HashMap::new(),
            character_camera: HashMap::new(),
            character_icons: HashMap::new(),
            character_decals: HashMap::new(),
            character_skills: HashMap::new(),
            skill_overlays: HashMap::new(),
            chatter_blocks: HashMap::new(),
            decals: HashMap::new(),
            object_meshes: HashMap::new(),
            liquids: HashMap::new(),
            light_types: HashMap::new(),
            light_specular: HashSet::new(),
            items: HashMap::new(),
            levels: vec![],
            flipbooks: HashMap::new(),
            campaign: vec![],
            missions: Default::default(),
            default_flags: Default::default(),
            physics: HashMap::new(),
            effects: ale::Library::default(),
            effect_types: HashMap::new(),
            effect_type_defs: HashMap::new(),
            character_damage_multiplier: HashMap::new(),
            difficulty_settings: None,
            reticule: ReticuleOptions::default(),
            radar: RadarOptions::default(),
            scope: ScopeOptions::default(),
            follow_cameras: HashMap::new(),
            follow_camera_fovs: HashMap::new(),
            option_characters: vec![],
            option_squads: vec![],
            team_colors: vec![],
            combat_skills: CombatSkills::default(),
            hud_safe: [48.0, 36.0],
            hud_title_card: true,
            menus: Default::default(),
            idle_effects: HashMap::new(),
            object_types: HashMap::new(),
            turret_types: HashMap::new(),
            character_types: HashMap::new(),
            character_type_order: vec![],
            motion_sets: HashMap::new(),
            placements: vec![],
            personalities: HashMap::new(),
            script_names: HashMap::new(),
            scripts: HashMap::new(),
        }
    }

    /// Every texture `other` has found so far (its index entries; the data is shared, not
    /// copied), as this one's, for a Game made with `empty`: a level's materials can name one of
    /// common's (the static scenery of m01_a, m05_a and m05_b does 16 times, the rest none).
    pub(crate) fn share_textures(&mut self, other: &Game) {
        for (k, v) in &other.textures {
            self.textures.entry(*k).or_insert_with(|| v.clone());
        }
        self.normal_palette = self.normal_palette.clone().or_else(|| other.normal_palette.clone());
    }

    /// A Game holding only what making the materials `ids` reads (`scene::material`, which
    /// `level_scene::self_lit` goes through): each one's parameters, shader type, constants and
    /// texture address modes, and its colour texture (`material_texture`) as `texture_entry` finds
    /// it, the texture's data shared, not copied. A thread makes a model's materials from it while
    /// this Game stays with the main thread: the editor's thumbnails build a character's and an
    /// object's off it (#522). A texture no loaded library holds is searched for here, in the
    /// pending archives, as the first ask for it would; the subset has none to search, so it never
    /// opens an archive.
    pub fn material_subset(&mut self, ids: &[u32]) -> Game {
        let mut g = Game::empty(SchemaSet::default());
        for &id in ids {
            if let Some(m) = self.materials.get(&id) {
                g.materials.insert(id, m.clone());
            }
            if let Some(t) = self.material_types.get(&id) {
                g.material_types.insert(id, *t);
            }
            if let Some(c) = self.material_constants.get(&id) {
                g.material_constants.insert(id, c.clone());
            }
            if let Some(a) = self.material_address.get(&id) {
                g.material_address.insert(id, a.clone());
            }
            if let Some(t) = g.material_texture(id) {
                if let Some(entry) = self.texture_entry(t).cloned() {
                    g.textures.insert(t, entry);
                }
            }
        }
        g
    }

    /// Copy the materials `ids` into `to`, with everything drawing them reads: each one's parameters, shader type, constants and
    /// address modes, and every texture it names (its colour, a cut-out's alpha, a glow) as this Game's loaded libraries have it. A
    /// texture's own bytes are copied out of its library, not shared as `material_subset` shares them: `to` outlives this Game, a
    /// level's archive opened for a few props (`props::Props::read`, #984), and mustn't keep that level's whole .tex. (A texture that has
    /// been copied out so already is shared: its bytes are its own.) A material or texture `to` has already stays as it is; one this Game
    /// lacks is left out (no archive is searched for it).
    pub(crate) fn lend_materials(&self, ids: &[u32], to: &mut Game) {
        for &id in ids {
            let Some(m) = self.materials.get(&id).filter(|_| !to.materials.contains_key(&id)) else { continue };
            to.materials.insert(id, m.clone());
            if let Some(t) = self.material_types.get(&id) {
                to.material_types.insert(id, *t);
            }
            if let Some(c) = self.material_constants.get(&id) {
                to.material_constants.insert(id, c.clone());
            }
            if let Some(a) = self.material_address.get(&id) {
                to.material_address.insert(id, a.clone());
            }
            for name in m.values().filter(|t| !to.textures.contains_key(t)).copied().collect::<HashSet<u32>>() {
                let Some(t) = self.textures.get(&name) else { continue };
                let Some(bytes) = t.blob.get(t.info.offset..t.info.offset + t.info.size) else { continue };
                let blob = if bytes.len() == t.blob.len() { t.blob.clone() } else { Arc::new(bytes.to_vec()) };
                to.textures.insert(name, LoadedTexture { info: TexInfo { offset: 0, ..t.info.clone() }, blob, archive: t.archive.clone() });
            }
        }
    }

    fn parse(&self, ar: &Archive, name: &str) -> Result<Option<Element>, String> {
        match ar.get(name) {
            Some(d) => bxml::parse(d, &self.schemas).map(Some).map_err(|e| format!("{name}: {e}")),
            None => Ok(None),
        }
    }

    /// Load the voice lines every level shares (data/ml-sounds/<lang>/common-<lang>.tgz: squad
    /// chatter and barks). Returns how many lines were added.
    pub fn load_voices(&mut self, data_dir: &Path, lang: &str) -> Result<usize, String> {
        let path = data_dir.join("ml-sounds").join(lang).join(format!("common-{lang}.tgz"));
        let ar = Archive::open(&path, |n| n.ends_with(".xwb"))?;
        let mut n = 0;
        for name in ar.find("", ".xwb") {
            if let Some(d) = ar.get(&name) {
                n += self.sounds.add_voices(Arc::new(d.to_vec()));
            }
        }
        Ok(n)
    }

    /// Read an archive's data (`archive`: its name, e.g. "common" or "e34", kept with the
    /// character types it defines). Entries already loaded win: so the played level's data is
    /// loaded right after common's, and whatever the demo adds beside it (`load_level_data`)
    /// after it, to fill in what the level lacks and never to take the place of what it has
    /// (#338). `played`: this is the played level (`load_level`), whose level file `Level::load`
    /// reads.
    fn load_archive(&mut self, ar: &Archive, archive: &str, played: bool) -> Result<(), String> {
        self.load_motion_sets(ar, |_| true);
        // the AI personalities (common's ai/personality.xmb: the enemies' hit reactions, #129)
        if self.personalities.is_empty() {
            if let Some(root) = self.parse(ar, "personality.xmb")? {
                self.personalities = personality::parse_personalities(&root);
            }
        }
        self.load_chatter(ar, |_| true)?;
        self.load_archive_rest(ar, archive, played)
    }

    /// An archive's motion sets whose file stem ("ms_lf") passes `keep` (character_type.rs
    /// `add_motion_sets`), and each new one's skill toggle overlays by the hash of its stem, as
    /// `motion_sets` is keyed (`Game::skill_overlays`): its `<overlay motion-type=44|43 prefix-type
    /// script>` (the first archive with the set wins).
    pub(crate) fn load_motion_sets(&mut self, ar: &Archive, keep: impl Fn(&str) -> bool) {
        for stem in self.add_motion_sets(ar, keep) {
            self.note_skill_overlays(&stem);
        }
    }

    /// Keep the skill toggle overlays of the loaded motion set `stem` ("ms_tex") in `skill_overlays`
    /// (the first one noted for a set stays): its `<overlay>`s of OMT_SPECIAL_ON (44) and
    /// OMT_SPECIAL_OFF (43) that name a script, each with whether the stance's prefix goes before it
    /// (`prefix-type` 1).
    fn note_skill_overlays(&mut self, stem: &str) {
        let Some(ms) = self.motion_sets.get(&h(stem)) else { return };
        let mut overlays: SkillOverlays = [None, None];
        for o in &ms.overlays {
            let slot = match o.motion_type { OMT_SPECIAL_ON => 0, OMT_SPECIAL_OFF => 1, _ => continue };
            if !o.script.is_empty() {
                overlays[slot] = Some((o.script.clone(), o.prefix == 1));
            }
        }
        self.skill_overlays.entry(h(stem)).or_insert(overlays);
    }

    /// The skill toggle overlays [on, off] a character of type `t` plays (`skill_overlays`): its
    /// motion set's, where the game's command handler finds them, in the character's type
    /// (0x122500-0x122587). Every type of a motion set has them whatever it is called or which
    /// library it is in: the squad's Tex h_fc310d72, the deathmatch library's h_e00f4e1d and sdm_bf's
    /// h_fa6ca831 all have `ms_tex`'s `Sc_w1_bz_start` / `Sc_w1_bz_stop`; Kingman's `ms_kingman` has
    /// none. None for a set that isn't loaded.
    pub fn type_skill_overlays(&self, t: &CharacterType) -> SkillOverlays {
        self.skill_overlays.get(&t.motion_set).cloned().unwrap_or_default()
    }

    /// An archive's chatter files (characters/<who>_chatter.xmb) whose `who` passes `keep`:
    /// <h_f74e6a16> blocks of a line_tag and its sound_id alternatives (a file already loaded
    /// from another archive is kept: the levels' copies of the enemies' files).
    pub(crate) fn load_chatter(&mut self, ar: &Archive, keep: impl Fn(&str) -> bool) -> Result<(), String> {
        for n in ar.find("", "_chatter.xmb") {
            let who = n.rsplit('/').next().unwrap_or(&n).trim_end_matches("_chatter.xmb").to_string();
            if self.chatter.contains_key(&who) || !keep(&who) {
                continue;
            }
            let Some(root) = self.parse(ar, &n)? else { continue };
            let mut lines: HashMap<u32, Vec<u32>> = HashMap::new();
            let mut blocks: HashMap<u32, ChatterBlock> = HashMap::new();
            for block in root.walk().into_iter().filter(|e| e.name == 0xF74E_6A16) {
                let all = block.walk();
                let Some(tag) = all.iter().find_map(|e| e.attr(h("line_tag"))).and_then(|v| v.as_hash()) else { continue };
                let ids = all.iter().filter_map(|e| e.attr(h("sound_id")).and_then(|v| v.as_hash()));
                lines.entry(tag).or_default().extend(ids);
                // the gate's values: the header beside the line_tag, and each sound_id with its
                // range (a later block with the same tag is dropped, as FUN_001352a0 does)
                let Some(head) = all.iter().find(|e| e.attr(h("line_tag")).is_some()) else { continue };
                let int = |e: &Element, k: u32, or: i64| e.attr(k).and_then(|v| v.as_i64()).unwrap_or(or);
                let variants = all.iter().filter_map(|e| {
                    let id = e.attr(h("sound_id")).and_then(|v| v.as_hash())?;
                    Some((id, int(e, H_CHATTER_MIN, 0), int(e, H_CHATTER_MAX, 100)))
                }).collect();
                // the `flags` list (a list value, or one hash), wherever the block carries it
                let holds = |v: &Value, x: u32| match v {
                    Value::List(l) => l.iter().any(|i| i.as_hash() == Some(x)),
                    v => v.as_hash() == Some(x),
                };
                let dead_speaks = all.iter().filter_map(|e| e.attr(h("flags"))).any(|v| holds(v, CHATTER_DEAD_SPEAKS));
                // the `<response>`s: who answers, with which tags, for which of the speaker's values
                let responses = all.iter().filter(|e| e.name == h("response")).map(|r| {
                    let inner = r.walk();
                    let hash = |k: u32| r.attr(k).and_then(|v| v.as_hash()).unwrap_or(0);
                    ChatterResponse {
                        targets: hash(h("valid_targets")),
                        flags: hash(h("response_flags")),
                        target_flags: hash(h("target_flags")),
                        min: inner.iter().find_map(|e| e.attr(H_CHATTER_MIN)).and_then(|v| v.as_i64()).unwrap_or(0),
                        max: inner.iter().find_map(|e| e.attr(H_CHATTER_MAX)).and_then(|v| v.as_i64()).unwrap_or(100),
                        tags: inner.iter().filter_map(|e| e.attr(h("response_id")).and_then(|v| v.as_hash())).collect(),
                    }
                }).collect();
                // the `<expression>` entries: `expression_type` with its optional range, start and
                // duration; the type is the EFE_ enum's number, 0..=6 (the table 0x3be030)
                let expressions = all.iter().filter_map(|e| {
                    let kind = e.attr(h("expression_type")).and_then(|v| v.as_i64())?;
                    let float = |k: u32| e.attr(k).and_then(|v| v.as_f32()).unwrap_or(0.0);
                    (0..=6).contains(&kind).then(|| ChatterExpression {
                        kind: kind as usize,
                        min: int(e, H_CHATTER_MIN, 0),
                        max: int(e, H_CHATTER_MAX, 100),
                        start: float(H_EXPRESSION_START),
                        duration: float(H_EXPRESSION_DURATION),
                    })
                }).collect();
                blocks.entry(tag).or_insert(ChatterBlock {
                    probability: int(head, h("probability"), 100),
                    replay_delay: head.attr(h("replay-delay")).and_then(|v| v.as_f32()).unwrap_or(0.0),
                    priority: int(head, h("priority"), 5),
                    condition: head.attr(H_CHATTER_CONDITION).and_then(|v| v.as_hash()).unwrap_or(CHATTER_CONDITION_NONE),
                    far_step: int(head, H_CHATTER_FAR_STEP, 1) != 0,
                    far_cut: int(head, H_CHATTER_FAR_CUT, 1) != 0,
                    cuts_off: int(head, H_CHATTER_CUTS_OFF, 1) != 0,
                    max_wait: head.attr(H_CHATTER_MAX_WAIT).and_then(|v| v.as_f32()).unwrap_or(2.0),
                    nobody_waits: int(head, H_CHATTER_NOBODY_WAITS, 0) != 0,
                    uncuttable: int(head, H_CHATTER_UNCUTTABLE, 0) != 0,
                    dead_speaks,
                    variants,
                    expressions,
                    responses,
                });
            }
            self.chatter.insert(who.clone(), lines);
            self.chatter_blocks.insert(who, blocks);
        }
        Ok(())
    }

    /// The rest of `load_archive`, after the motion sets, the personalities and the chatter.
    fn load_archive_rest(&mut self, ar: &Archive, archive: &str, played: bool) -> Result<(), String> {
        // the level list: <level><h_1b8535f0 h_07f2f670=NAME texture-name=PREVIEW ...>
        // <zone file-name=ARCHIVE/><dm-data description=TEXT/>
        if let Some(root) = self.parse(ar, "campaign-bf.xmb")? {
            for l in root.walk().into_iter().filter(|e| e.name == h("level")) {
                let Some(file) = l.child(h("zone")).and_then(|z| z.attr(h("file-name"))).and_then(|v| v.as_str()) else { continue };
                let head = l.children.first();
                let id = |e: Option<&Element>, k: u32| e.and_then(|e| e.attr(k)).and_then(|v| v.as_hash()).unwrap_or(0);
                let movies = l.children_named(h("zone")).map(|z| ZoneMovies {
                    pre: campaign_movies(z, h("pre-movies")),
                    post: campaign_movies(z, h("post-movies")),
                }).collect();
                self.campaign.push(CampaignLevel {
                    id: id(Some(l), H_LEVEL_ID),
                    movies,
                    file: file.to_lowercase(),
                    zones: l.children_named(h("zone")).filter_map(|z| z.attr(h("file-name")).and_then(|v| v.as_str())).map(|f| f.to_lowercase()).collect(),
                    name: id(head, 0x07F2_F670),
                    description: id(l.child(h("dm-data")), h("description")),
                    preview: id(head, h("texture-name")),
                    planet: id(head, 0x1DFF_9E2D),
                    kind: id(head, h("Type")),
                    players: l.child(h("dm-data")).and_then(|d| d.child(0x0398_B8BF)).map_or((0, 0), |p| {
                        let n = |k: &str| p.attr(h(k)).and_then(|v| v.ints().first().copied()).unwrap_or(0);
                        (n("min"), n("max"))
                    }),
                });
            }
            // the missions (#221), and a new campaign's game flags from the file the root names
            // (h_1a468238 "default-gameflags"); a flags file that doesn't decode leaves them
            // empty, not an error
            self.missions = super::campaign::Campaign::from_root(&root);
            let file = format!("{}.xmb", self.missions.flags_file);
            if let Ok(Some(flags)) = self.parse(ar, &file) {
                self.default_flags = super::gameflags::GameFlags::from_root(&flags);
            }
        }
        // the campaign's difficulty values: <difficulty-settings><h_1b8535f0 easy normal hard>
        // (a game options file that doesn't decode leaves them unset, not an error)
        if let Ok(Some(root)) = self.parse(ar, "game-options-en.xmb") {
            let int = |v: &Value| v.as_i64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()));
            let values = root.walk().into_iter().filter(|e| e.name == H_DIFFICULTY_SETTINGS).flat_map(|e| e.children.iter())
                .find_map(|e| Some([int(e.attr(h("easy"))?)?, int(e.attr(h("normal"))?)?, int(e.attr(h("hard"))?)?]));
            if values.is_some() {
                self.difficulty_settings = values;
            }
            // the crosshair's lock options: <reticule h_0c3eb4ff h_f079aebd ..> (ReticuleOptions)
            if let Some(r) = root.walk().into_iter().find(|e| e.name == h("reticule")) {
                let num = |k: u32| r.attr(k).and_then(|v| v.as_f32().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())));
                let d = ReticuleOptions::default();
                self.reticule = ReticuleOptions {
                    lock_share: num(0x0C3E_B4FF).unwrap_or(d.lock_share),
                    box_share: num(0xF079_AEBD).unwrap_or(d.box_share),
                };
            }
            // the radar: <radar enable h_14be5318 max-range h_ee13e943> (RadarOptions)
            if let Some(r) = root.walk().into_iter().find(|e| e.name == h("radar")) {
                let num = |k: u32| r.attr(k).and_then(|v| v.as_f32().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())));
                let flag = |k: u32, or: bool| r.attr(k).and_then(|v| v.as_i64()).map_or(or, |v| v != 0);
                let d = RadarOptions::default();
                self.radar = RadarOptions {
                    enable: flag(h("enable"), d.enable),
                    by_activity: flag(H_RADAR_BY_ACTIVITY, d.by_activity),
                    max_range: num(h("max-range")).filter(|&m| m > 0.0).unwrap_or(d.max_range),
                    sound: r.attr(H_RADAR_SOUND).and_then(|v| v.as_hash()).filter(|&s| s != 0 && s != h("")).unwrap_or(d.sound),
                };
            }
            // the scope's zoom times: <character-options><h_ebe93276 zoom-level h_1858b846
            // h_03a75ca9> (ScopeOptions)
            if let Some(z) = root.walk().into_iter().find(|e| e.name == H_CHARACTER_OPTIONS).and_then(|c| c.child(H_ZOOM_OPTIONS)) {
                let num = |k: u32| z.attr(k).and_then(|v| v.as_f32().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())));
                let d = ScopeOptions::default();
                self.scope = ScopeOptions { zoom_in: num(H_ZOOM_IN_TIME).unwrap_or(d.zoom_in), zoom_out: num(H_ZOOM_OUT_TIME).unwrap_or(d.zoom_out) };
            }
            // the characters: <h_f5a42d61><character h_07f2f670 archetype-name gameflag-path ..> (GameCharacter)
            if let Some(list) = root.walk().into_iter().find(|e| e.name == H_GAME_CHARACTERS) {
                self.option_characters = list.children_named(h("character")).map(|c| GameCharacter {
                    name: hash_of(c.attr(H_CHARACTER_NAME)),
                    archetype: hash_of(c.attr(h("archetype-name"))),
                    gameflag: name_list(c, h("gameflag-path")),
                    squad_type: hash_of(c.attr(H_CHARACTER_SQUAD_TYPE)),
                    picture: hash_of(c.attr(H_CHARACTER_PICTURE)),
                }).collect();
                // the squad deathmatch squads: <squad name image h_fed0689a library-name> (GameSquad)
                self.option_squads = list.children_named(h("squad")).map(|s| GameSquad {
                    name: hash_of(s.attr(h("name"))),
                    image: hash_of(s.attr(h("image"))),
                    library: s.attr(h("library-name")).and_then(|v| v.as_str()).unwrap_or_default().trim().to_string(),
                    members: name_list(s, H_SQUAD_MEMBER),
                }).collect();
                // the deathmatch team colours: <team-color color-id h_13f4d0d5><rgb-color> (GameTeamColor)
                self.team_colors = team_colors(list);
            }
            // the skills' tuning: <h_f7bc2603><h_04aa86aa h_1469a0df="0.5"/>.. (CombatSkills)
            let skills = root.walk().into_iter().find(|e| e.name == H_COMBAT_SKILLS);
            if let Some(tex) = skills.and_then(|c| c.child(H_BERSERKER_BLOCK)) {
                let num = |k: u32| tex.attr(k).and_then(|v| v.as_f32().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())));
                self.combat_skills.berserk_empty_drain = num(H_BERSERK_EMPTY_DRAIN).unwrap_or(self.combat_skills.berserk_empty_drain);
            }
            // Brutus's: <h_f5dc6aac h_eaa78fdf="1" h_f4f602c6="0.85" ..> (VengarSkill); an effect
            // type given as "" is none
            if let Some(b) = skills.and_then(|c| c.child(H_VENGAR_BLOCK)) {
                self.combat_skills.vengar.read_block(b);
            }
            // the ferals': <h_fec2c7d8 h_eaa78fdf="5" h_f4f602c6="1.2" ..> (the Spirit of Vengar, #202)
            // and <h_08c5e089 h_eaa78fdf="0" h_f4f602c6="0.5" .. h_14935eb6="700"> (the Spirit of Garner, #209)
            if let Some(b) = skills.and_then(|c| c.child(H_SPIRIT_OF_VENGAR_BLOCK)) {
                self.combat_skills.spirit_of_vengar.read_block(b);
            }
            if let Some(b) = skills.and_then(|c| c.child(H_SPIRIT_OF_GARNER_BLOCK)) {
                self.combat_skills.spirit_of_garner.read_block(b);
            }
            // Hawk's: <h_0ec919f1 h_00894f2a="1" h_f726177e="4" h_1d194665="0.25" ..> (StealthSkill)
            if let Some(b) = skills.and_then(|c| c.child(H_STEALTH_BLOCK)) {
                let num = |k: u32| b.attr(k).and_then(|v| v.as_f32().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())));
                let s = &mut self.combat_skills.stealth;
                s.second_slot_drain = num(H_STEALTH_SECOND_SLOT).unwrap_or(s.second_slot_drain);
                s.level_recovery = num(H_STEALTH_RECOVERY).unwrap_or(s.level_recovery);
                s.noise_floor = num(H_STEALTH_NOISE).unwrap_or(s.noise_floor);
                s.blade = b.attr(H_STEALTH_BLADE).and_then(|v| v.as_hash()).filter(|&x| x != 0 && x != h("")).unwrap_or(s.blade);
            }
            // Gunthar Ghent's: <cloak h_f726177e="2" h_1d194665="0.25"/> (CloakSettings)
            if let Some(b) = skills.and_then(|c| c.child(H_CLOAK_BLOCK)) {
                self.combat_skills.cloak = CloakSettings::read(b, self.combat_skills.cloak);
            }
            // Flint's: <h_0725cdb1 h_108b56f9="1" .. h_f82a974c="1.25"/> (Tracking)
            if let Some(b) = skills.and_then(|c| c.child(H_TRACKING_BLOCK)) {
                self.combat_skills.tracking.read_block(b);
            }
            // McTavish's: <tracking h_081520f0="0.3" h_108f0925="0.6" h_18bf34d4="0.25" .. h_191dafb6="0.8"/>
            // (Tracking, #207)
            if let Some(b) = skills.and_then(|c| c.child(H_TRACKING_MCTAVISH_BLOCK)) {
                self.combat_skills.mctavish_tracking.read_block(b);
            }
            // the Orbital Beam's: <orbital-beam><effect-data h_1fbc7e1e="1" h_17d82c44="h_ff8e79d6"
            // .. h_f71f4e3f="50" ..> (EffectData)
            if let Some(d) = skills.and_then(|c| c.child(H_ORBITAL_BLOCK)).and_then(|b| b.child(H_EFFECT_DATA)) {
                self.combat_skills.orbital_beam = EffectData::read(d, self.combat_skills.orbital_beam);
            }
            // the Air Strike's: <air-strike trigger-frequency="0.75"><effect-data h_17d82c44=h_007aa97d
            // h_f6bfb82f="2" orientation-pitch="1" .. h_e272cd2c="1" ..> (AirStrikeSkill)
            if let Some(b) = skills.and_then(|c| c.child(H_AIR_STRIKE_BLOCK)) {
                self.combat_skills.air_strike = AirStrikeSkill::read(b, self.combat_skills.air_strike);
            }
            // the Wrath of Garner's: <h_085b2f26 attack-duration="3"><effect-data h_17d82c44="h_1e72e858"
            // ..></h_085b2f26> (WrathSkill)
            if let Some(b) = skills.and_then(|c| c.child(H_WRATH_BLOCK)) {
                self.combat_skills.wrath = WrathSkill::read(b, self.combat_skills.wrath);
            }
            // the Breath of Vengar's: <h_1199cb4a h_0e218ba2="h_1ef8f6ba" duration="3" range="15"
            // h_e711bd57="23" h_142f2413="0"/> (BreathSkill, #204)
            if let Some(b) = skills.and_then(|c| c.child(H_BREATH_BLOCK)) {
                self.combat_skills.breath_of_vengar = BreathSkill::read(b, self.combat_skills.breath_of_vengar);
            }
            // the Molotov Mutant's: <molotov-mutant animation-duration="3" h_14307754="h_e8eb77f8"
            // h_0e13b0f0="h_f8474385"><effect-data h_17d82c44="h_1a256542" ..></molotov-mutant>
            // (MolotovSkill, #211)
            if let Some(b) = skills.and_then(|c| c.child(H_MOLOTOV_BLOCK)) {
                self.combat_skills.molotov_mutant = MolotovSkill::read(b, self.combat_skills.molotov_mutant);
            }
            // the corpse eater's: <corpse-eater h_e698b665="h_1eeb36f7" h_0e13b0f0="h_f8474385"/>
            // (CorpseEaterSkill, #210)
            if let Some(b) = skills.and_then(|c| c.child(H_CORPSE_EATER_BLOCK)) {
                self.combat_skills.corpse_eater = CorpseEaterSkill::read(b, self.combat_skills.corpse_eater);
            }
            // Kingman's: <kingman h_0e13b0f0="h_f8474385" h_0f9c133e="h_f81fabb7"/> (KingmanSkill)
            if let Some(b) = skills.and_then(|c| c.child(H_KINGMAN_BLOCK)) {
                self.combat_skills.kingman = KingmanSkill::read(b, self.combat_skills.kingman);
            }
            // the Phase's: <phase h_19b32aab="1" h_14141e05="1" h_e1a1d0fe="1" h_10cafd9e="h_e6c5afd7"/>
            // (PhaseSkill, #206)
            if let Some(b) = skills.and_then(|c| c.child(H_PHASE_BLOCK)) {
                self.combat_skills.phase = PhaseSkill::read(b, self.combat_skills.phase);
            }
            // the Supermutant's: <boss-supermutant animation-duration="3"><effect-data
            // h_17d82c44="h_ece33110" .. h_f71f4e3f="1" ..></boss-supermutant>
            // (BossSupermutantSkill, #212)
            if let Some(b) = skills.and_then(|c| c.child(H_BOSS_SUPERMUTANT_BLOCK)) {
                self.combat_skills.boss_supermutant = BossSupermutantSkill::read(b, self.combat_skills.boss_supermutant);
            }
            // the HUD's safe margins: <main h_1d9f07c5="36" h_e72ec57a="48"> (Game::hud_safe)
            if let Some(m) = root.walk().into_iter().find(|e| e.name == h("main") && e.attr(H_HUD_SAFE_X).is_some()) {
                let num = |k: u32| m.attr(k).and_then(|v| v.as_f32().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())));
                self.hud_safe = [num(H_HUD_SAFE_X).unwrap_or(self.hud_safe[0]), num(H_HUD_SAFE_Y).unwrap_or(self.hud_safe[1])];
                // (the same block's h_f6ede62d: the mission title card's switch, #248)
                if let Some(v) = m.attr(H_HUD_TITLE_CARD) {
                    self.hud_title_card = match v {
                        super::bxml::Value::Str(s) => s.trim().eq_ignore_ascii_case("true") || s.trim() == "1",
                        v => v.as_i64().is_some_and(|n| n != 0),
                    };
                }
            }
            // the menus, their styles and picture sets: <game-menus> (Game::menus, #224); the
            // first game-options file's
            if self.menus.menus.is_empty() {
                self.menus = super::menus::GameMenus::from_root(&root);
            }
        }
        if let Some(root) = self.parse(ar, "string-table-en.xmb")? {
            for e in root.walk() {
                if let (Some(id), Some(text)) = (e.attr(h("iD")).and_then(|v| v.as_hash()), e.attr(h("value")).and_then(|v| v.as_str())) {
                    self.strings.entry(id).or_insert_with(|| text.to_string());
                }
            }
        }
        for n in ar.find("objects-", ".xmb") {
            if let Some(root) = self.parse(ar, &n)? {
                let ivd = Arc::new(ar.get(&n.replace(".xmb", ".ivd")).unwrap_or(&[]).to_vec());
                let ipn = Arc::new(ar.get(&n.replace(".xmb", ".ipn")).unwrap_or(&[]).to_vec());
                self.add_objects(root, ivd, ipn);
            }
        }
        for n in ar.find("", ".ale") {
            if let (true, Some(d)) = (self.effects.effects.is_empty(), ar.get(&n)) {
                self.effects = ale::Library::parse(d);
            }
        }
        for n in ar.find("levels-", ".xmb") {
            if let Some(root) = self.parse(ar, &n)? {
                self.add_placements(&root, archive);
                // (the level file of a level that only adds its data isn't kept: `Level::load`
                // reads the last one)
                if played {
                    self.levels.push(root);
                }
            }
        }
        for n in ar.find("materials-", ".xmb") {
            let Some(root) = self.parse(ar, &n)? else { continue };
            self.add_materials(&root, |_| true);
        }
        self.load_textures(ar, archive, true)?;
        self.load_sounds(ar)?;
        for n in ar.find("animations-", ".xmb") {
            let Some(root) = self.parse(ar, &n)? else { continue };
            let blob = Arc::new(ar.get(&n.replace(".xmb", ".chnl")).unwrap_or(&[]).to_vec());
            self.add_animations(&root, blob, None);
        }
        for n in ar.find("objecttypes", ".xmb") {
            let Some(root) = self.parse(ar, &n)? else { continue };
            self.add_character_types(&root, archive, n.trim_start_matches("objecttypes-").trim_end_matches(".xmb"));
            for w in weapon::parse_weapons(&root, &self.strings) {
                self.weapons.entry(w.name).or_insert(w);
            }
            self.add_object_meshes(&root, None);
            // inventory items: <inventory><h_e275fb80 function-type=.. ..><base mesh-name><base name=T/>
            for t in root.children_named(h("inventory")).flat_map(|l| l.children.iter()) {
                let name = hash_of(t.child(h("base")).and_then(|b| b.child(h("base"))).and_then(|b| b.attr(h("name"))));
                let int = |k: &str| t.attr(h(k)).and_then(|v| v.ints().first().copied()).unwrap_or(0);
                let id = |k: u32| hash_of(t.attr(k)).ne(&h("")).then(|| hash_of(t.attr(k))).unwrap_or(0);
                if name != 0 {
                    self.items.entry(name).or_insert(ItemType {
                        class: int("class-type"),
                        function: int("function-type"),
                        stack_limit: int("stack-limit"),
                        amount: int("pickup-amount"),
                        health: t.attr(0x0A81_1E94).and_then(|v| v.as_f32()).unwrap_or(0.0),
                        stamina: t.attr(0x1188_4F2E).and_then(|v| v.as_f32()).unwrap_or(0.0),
                        kind: int_of(t, 0xE5F5_1266),
                        gives: id(h("pickup-archetype")),
                        sound: id(h("pickup-sound")),
                        use_sound: t.child(h("base")).map(|b| hash_of(b.attr(0x153F_90C9))).filter(|&x| x != 0 && x != h("")).unwrap_or(0),
                        label: self.strings.get(&hash_of(t.attr(h("stringtable-name")))).cloned().unwrap_or_default(),
                        icon: id(0xE5EC_3F1F),
                        message: t.child(h("base")).map(|b| hash_of(b.attr(0x1DD3_A49D))).filter(|&x| x != 0 && x != h("")).unwrap_or(0),
                        group: int("group-type"),
                        gameflag: t.child(h("campaign-gameflag")).map(|g| name_list(g, h("gameflag"))).unwrap_or_default(),
                        flag_database: int("gameflag-database"),
                        flag_action: int("gameflag-action"),
                        flag_amount: t.attr(H_FLAG_AMOUNT).and_then(|v| v.as_f32()).unwrap_or(0.0),
                        use_type: int_of(t, 0x1EE2_F4ED),
                        selectable: t.attr(0x1852_AB6C).and_then(|v| v.as_i64()).is_none_or(|v| v != 0),
                        look: t.child(h("events")).into_iter().flat_map(|ev| ev.children_named(h("event")))
                            .find(|ev| ev.attr(h("state")).and_then(|v| v.as_i64()) == Some(0))
                            .map(|ev| hash_of(ev.attr(H_EVENT_NAME))).filter(|&x| x != 0 && x != h("")).unwrap_or(0),
                        sounds: t.child(h("events")).into_iter().flat_map(|ev| ev.children_named(h("event")))
                            .filter_map(|ev| Some((ev.attr(h("state")).and_then(|v| v.as_i64())?, hash_of(ev.attr(H_EVENT_SOUND)))))
                            .filter(|&(_, x)| x != 0 && x != h("")).collect(),
                        effects: t.child(h("base")).and_then(|b| b.child(H_ITEM_ATTACHED)).into_iter()
                            .flat_map(|a| a.children_named(H_ITEM_ATTACHED_EFFECT)).map(|e| hash_of(e.attr(h("effect-name"))))
                            .filter(|&x| x != 0 && x != h("")).collect(),
                    });
                }
            }
            // light types (see `light_types`; the first archive's wins, as for the other types)
            for (name, kind, specular) in light_types_of(&root) {
                if let std::collections::hash_map::Entry::Vacant(e) = self.light_types.entry(name) {
                    e.insert(kind);
                    // (`light_specular`)
                    if specular {
                        self.light_specular.insert(name);
                    }
                }
            }
            // follow cameras: <follow-camera><h_e275fb80><base clip-plane-far=F ..><base name=T/>
            // (see `follow_cameras`)
            for t in root.children_named(h("follow-camera")).flat_map(|l| l.children.iter()) {
                let Some(b) = t.child(h("base")) else { continue };
                let name = hash_of(b.child(h("base")).and_then(|n| n.attr(h("name"))));
                let far = b.attr(h("clip-plane-far")).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32)));
                if let (true, Some(far)) = (name != 0 && name != h(""), far) {
                    self.follow_cameras.entry(name).or_insert(far);
                }
                // (`follow_camera_fovs`: the archetype's `fov`)
                let fov = b.attr(h("fov")).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32)));
                if let (true, Some(fov)) = (name != 0 && name != h(""), fov) {
                    self.follow_camera_fovs.entry(name).or_insert(fov);
                }
            }
            self.add_liquid_types(&root);
            self.add_effect_types(&root);
            self.add_object_types(&root, None);
            // turret types: <turret><h_e275fb80 alignment-type ..> (see `turret::TurretType`)
            for t in super::turret::parse_turret_types(&root) {
                self.turret_types.entry(t.name).or_insert(t);
            }
            // idle effects: a type's <events><event state="1" h_ed0c9fac=EFFECT_TYPE/>
            for e in root.walk().into_iter().filter(|e| e.child(h("events")).is_some()) {
                let Some(b) = e.child(h("base")) else { continue };
                let name = hash_of(b.child(h("base")).or(Some(b)).and_then(|b| b.attr(h("name"))));
                let idle = e.child(h("events")).into_iter().flat_map(|ev| ev.children_named(h("event")))
                    .find(|ev| ev.attr(h("state")).and_then(|v| v.as_i64()) == Some(1))
                    .map(|ev| hash_of(ev.attr(0xED0C_9FAC))).filter(|&x| x != 0 && x != h(""));
                if let (true, Some(fx)) = (name != 0, idle) {
                    self.idle_effects.entry(name).or_insert(fx);
                }
            }
            self.add_decals(&root);
            for e in root.walk() {
                let Some(ms) = e.attr(h("motion-archetype")) else { continue };
                let Some(mesh) = e.child(h("base")).map(|b| hash_of(b.attr(h("mesh-name")))) else { continue };
                let name = ms.as_str().map(|s| s.trim_start_matches("ms_").to_string())
                    .unwrap_or_else(|| format!("h_{:08x}", hash_of(Some(ms))));
                // (some levels' copies of a character leave it empty: the first one set wins)
                if let Some(snipe) = e.walk().into_iter().filter_map(|x| x.attr(h("snipe-sound"))).filter_map(|v| v.as_hash())
                    .find(|&x| x != 0 && x != h("")) {
                    self.character_snipe_sound.entry(name.clone()).or_insert(snipe);
                }
                if let Some(x) = e.walk().into_iter().find(|x| x.attr(h("snipe-sound")).is_some_and(|v| v.as_hash().is_some_and(|s| s != 0 && s != h("")))) {
                    let id = |k: u32| x.attr(k).and_then(|v| v.as_hash()).filter(|&s| s != 0 && s != h("")).unwrap_or(0);
                    self.character_scope_sounds.entry(name.clone()).or_insert((id(0x00DD_1FE0), id(0x02C9_4D34)));
                }
                if !self.characters.iter().any(|(n, _)| *n == name) {
                    let footstep = e.attr(0x072A_B4AF).and_then(|v| v.as_i64()).unwrap_or(-1);
                    let jump = e.walk().into_iter().find(|x| x.name == h("movement-sounds"))
                        .and_then(|m| m.attr(h("jump-sound"))).and_then(|v| v.as_hash()).unwrap_or(0);
                    self.character_audio.insert(name.clone(), (footstep, jump));
                    if let Some(hp) = e.walk().into_iter().find(|x| x.name == h("combat-target")).and_then(|c| c.attr(h("hitpoints")))
                        .and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32))) {
                        self.character_hitpoints.insert(name.clone(), hp);
                    }
                    if let Some(c) = e.walk().into_iter().find(|x| x.name == h("combat-target")) {
                        let factors = c.child(H_DAMAGE_FACTORS).map(|l| l.children.iter().filter_map(|f| {
                            let num = |k: u32| f.attr(k).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32)));
                            Some((num(h("Type"))? as i64, num(H_DAMAGE_FACTOR)?))
                        }).collect()).unwrap_or_default();
                        self.character_damage_factors.insert(name.clone(), factors);
                    }
                    if let Some(m) = e.attr(0xE7E9_FCD3).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32))) {
                        self.character_damage_multiplier.insert(name.clone(), m);
                    }
                    let icon = |k: u32| e.attr(k).and_then(|v| v.as_hash()).unwrap_or(0);
                    self.character_icons.insert(name.clone(), (icon(0xF9D9_4425), icon(0x00C5_1907)));
                    let decal = |k: u32| weapon::hashes(e, k).into_iter().find(|&x| x != h("")).unwrap_or(0);
                    self.character_decals.insert(name.clone(), (decal(0xFB4B_FC68), decal(0xEFC2_A874)));
                    if let Some(s) = skill_data(e) {
                        self.character_skills.insert(name.clone(), s);
                    }
                    // <ai ... squad-leash-dist (hash 1d50ffec, recovered from the game's name hash)>
                    if let Some(d) = e.walk().into_iter().find(|x| x.name == h("ai")).and_then(|a| a.attr(0x1D50_FFEC))
                        .and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32))) {
                        self.squad_leash.insert(name.clone(), d);
                    }
                    let inventory = e.walk().into_iter().find(|x| x.name == h("inventory"))
                        .map(|i| weapon::hashes(i, h("weapon-name"))).unwrap_or_default();
                    self.character_weapons.insert(name.clone(), inventory);
                    if let Some(c) = camera_offsets(e) {
                        self.character_camera.insert(name.clone(), c);
                    }
                    self.characters.push((name, mesh));
                }
            }
        }
        Ok(())
    }

    /// An objecttypes file's object types' models (first loaded wins): `object_meshes`, the mesh
    /// each type is drawn as, `<... mesh-name=M ...><base name=T .../>` (the mesh-name sits on a
    /// `<base>` or on the type's own element). `only`: just those types (the turrets' and their
    /// debris's, `Game::add_turret_assets`); None: every type of the file.
    pub(crate) fn add_object_meshes(&mut self, root: &Element, only: Option<&HashSet<u32>>) {
        for b in root.walk().into_iter().filter(|e| e.attr(h("mesh-name")).is_some()) {
            let mesh = hash_of(b.attr(h("mesh-name")));
            if let (true, Some(inner)) = (mesh != 0 && mesh != h(""), b.child(h("base"))) {
                let name = hash_of(inner.attr(h("name")));
                if name != 0 && only.is_none_or(|o| o.contains(&name)) {
                    self.object_meshes.entry(name).or_insert(mesh);
                }
            }
        }
    }

    /// An objecttypes file's object types (first loaded wins): `object_types`, each
    /// `<h_e275fb80><base name=T object-type=K/><combat-target ..> <h_197caf14 debris list>` (see
    /// `ObjectType`). `only`: just those types (the turrets' and their debris's,
    /// `Game::add_turret_assets`); None: every type of the file.
    pub(crate) fn add_object_types(&mut self, root: &Element, only: Option<&HashSet<u32>>) {
        for t in root.walk() {
            let Some(b) = t.child(h("base")).filter(|b| b.attr(h("object-type")).is_some()) else { continue };
            let name = hash_of(b.attr(h("name")));
            if name == 0 || name == h("") || self.object_types.contains_key(&name) || only.is_some_and(|o| !o.contains(&name)) {
                continue;
            }
            let num = |e: &Element, k: u32| e.attr(k).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32)));
            let combat = t.child(h("combat-target"));
            let factors = combat.and_then(|c| c.child(H_DAMAGE_FACTORS)).map(|l| l.children.iter()
                .filter_map(|f| Some((num(f, h("Type"))? as i64, num(f, H_DAMAGE_FACTOR)?))).collect()).unwrap_or_default();
            let debris = t.child(H_DEBRIS_LIST).map(|l| l.children_named(H_DEBRIS).filter_map(|d| {
                let kind = hash_of(d.attr(h("archetype-name")));
                (kind != 0 && kind != h("")).then(|| Debris {
                    kind,
                    main: d.attr(H_DEBRIS_MAIN).and_then(|v| v.as_i64()).unwrap_or(0) != 0,
                    delay: num(d, H_DEBRIS_DELAY).unwrap_or(0.0),
                    life: num(d, H_DEBRIS_LIFE).unwrap_or(0.0),
                })
            }).collect()).unwrap_or_default();
            self.object_types.insert(name, ObjectType {
                object_type: b.attr(h("object-type")).and_then(|v| v.as_i64()).unwrap_or(-1),
                hitpoints: combat.and_then(|c| num(c, h("hitpoints"))).unwrap_or(0.0),
                factors,
                debris,
                radar_contact: t.attr(H_RADAR_CONTACT).and_then(|v| v.as_i64()).map_or(0, |v| v.clamp(0, 255) as u8),
                collision: t.attr(h("collision-type")).and_then(|v| v.as_i64()).unwrap_or(CT_NONE),
                display: hash_of(t.attr(H_DISPLAY_NAME)).ne(&h("")).then(|| hash_of(t.attr(H_DISPLAY_NAME))).unwrap_or(0),
                award: super::character_type::Award::of(t),
            });
        }
    }

    /// An objecttypes file's liquid types (first loaded wins): `liquids`, each
    /// `<h_fa2f5452><.. liquid-type=K h_06f6a40d=D ..><base ..><base name=T/>` (`LiquidType`'s
    /// attributes). Also what the map editor's pools read from each level (liquids.rs, #186).
    pub(crate) fn add_liquid_types(&mut self, root: &Element) {
        for t in root.children_named(H_LIQUIDS).flat_map(|l| l.children.iter()) {
            let name = hash_of(t.child(h("base")).and_then(|b| b.child(h("base"))).and_then(|b| b.attr(h("name"))));
            let f = |k: u32| t.attr(k).and_then(|v| v.as_f32()).unwrap_or(0.0);
            if name != 0 {
                let effect = |k: u32| hash_of(t.attr(k)).ne(&h("")).then(|| hash_of(t.attr(k))).unwrap_or(0);
                let sound = |k: u32| hash_of(t.child(k).and_then(|s| s.attr(h("sound-id"))));
                self.liquids.entry(name).or_insert(LiquidType {
                    kind: t.attr(h("liquid-type")).and_then(|v| v.ints().first().copied()).unwrap_or(0),
                    damage: [f(0x06F6_A40D), f(0xEBA6_9D33), f(0xE048_9EA0)],
                    effects: [effect(0x08F6_CD94), effect(0xE479_1ABC), effect(0x07AB_4143), effect(0xF458_DACA)],
                    sounds: [sound(0xE259_380A), sound(0x0ED2_1145), sound(0x0C46_DFF8), sound(0xED05_5BCE)],
                    big_radius: t.attr(0xE12E_7B9D).and_then(|v| v.as_f32()).unwrap_or(0.1),
                    splash_speed: t.attr(0x1F6D_E6F9).and_then(|v| v.as_f32()).unwrap_or(0.4),
                    ring_distance: t.attr(0x0493_50BB).and_then(|v| v.as_f32()).unwrap_or(0.1),
                    ring_scale: t.attr(0xFD22_997D).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32))).unwrap_or(1.0),
                });
            }
        }
    }

    /// An objecttypes file's effect types (first loaded wins): `effect_types`, their ALE
    /// effects, and `effect_type_defs`, the whole definition.
    pub(crate) fn add_effect_types(&mut self, root: &Element) {
        // effect types: <effect><.. ><base name=T/><alchemy-effects><effect effect-name=E/>..
        for t in root.children_named(h("effect")).flat_map(|l| l.children.iter()) {
            let name = hash_of(t.child(h("base")).and_then(|b| b.attr(h("name"))));
            let list: Vec<u32> = t.child(h("alchemy-effects")).map(|a| a.children_named(h("effect"))
                .map(|e| hash_of(e.attr(h("effect-name")))).filter(|&x| x != 0 && x != h("")).collect()).unwrap_or_default();
            if name != 0 && !list.is_empty() {
                self.effect_types.entry(name).or_insert(list.clone());
            }
            if name != 0 {
                let light = hash_of(t.child(h("light-effect")).and_then(|l| l.attr(h("effect-name"))));
                let sounds = t.child(h("sounds")).map(|s| s.children_named(h("Sound")).filter_map(|e| {
                    let id = hash_of(e.attr(h("sound-id")));
                    let f = |k: u32| e.attr(k).and_then(|v| v.as_f32()).unwrap_or(0.0);
                    let looping = e.attr(h("enable-looping")).and_then(|v| v.as_i64()).unwrap_or(0) != 0;
                    (id != 0 && id != h("")).then_some((id, f(0xF724_CB8C), f(h("play-length")), looping))
                }).collect()).unwrap_or_default();
                let damage = t.child(H_EFFECT_DAMAGE).map(|d| d.children_named(h("Damage")).map(|e| {
                    let f = |k: u32| e.attr(k).and_then(|v| v.as_f32()).unwrap_or(0.0);
                    let i = |k: u32| e.attr(k).and_then(|v| v.as_i64()).unwrap_or(0);
                    AreaDamage { amount: f(h("amount")), damage_type: i(h("Type")), push: f(0xED58_2B3C), delay: f(0xF724_CB8C),
                                 duration: f(h("duration")), range: f(h("range")), falloff: i(h("falloff")) }
                }).collect()).unwrap_or_default();
                let shakes = t.child(h("shake-effects")).map(|d| d.children_named(H_EFFECT_SHAKE).map(|e| {
                    let f = |k: u32| e.attr(k).and_then(|v| v.as_f32()).unwrap_or(0.0);
                    EffectShake { start: f(0xF724_CB8C), duration: f(h("duration")), range: f(h("range")),
                                  falloff: e.attr(h("falloff")).and_then(|v| v.as_i64()).unwrap_or(0), from: f(0xF944_A10F), to: f(0xF6D5_85B1) }
                }).collect()).unwrap_or_default();
                let radius = t.attr(0x1AB0_9530).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32)));
                let centre = t.child(0xE997_50A9).and_then(|c| c.text.as_ref()).map(|x| x.floats()).filter(|f| f.len() >= 3)
                    .map(|f| Vec3::new(f[0], f[1], f[2]));
                let bounds = (radius.is_some() || centre.is_some()).then(|| (centre.unwrap_or(Vec3::ZERO), radius.unwrap_or(0.0).max(0.0)));
                // each listed effect's creation-time (the entry's +4, FUN_00188a90), in the list's
                // order
                let starts: Vec<f32> = t.child(h("alchemy-effects")).map(|a| a.children_named(h("effect"))
                    .filter(|e| { let x = hash_of(e.attr(h("effect-name"))); x != 0 && x != h("") })
                    .map(|e| e.attr(h("creation-time")).and_then(|v| v.as_f32()).unwrap_or(0.0)).collect()).unwrap_or_default();
                // and its alignment-type (`EffectType::aligns`), likewise
                let aligns: Vec<i64> = t.child(h("alchemy-effects")).map(|a| a.children_named(h("effect"))
                    .filter(|e| { let x = hash_of(e.attr(h("effect-name"))); x != 0 && x != h("") })
                    .map(|e| e.attr(h("alignment-type")).and_then(|v| v.as_i64()).unwrap_or(0)).collect()).unwrap_or_default();
                let num = |k: u32| t.attr(k).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32)));
                self.effect_type_defs.entry(name).or_insert(EffectType {
                    effects: list, starts, aligns, light: if light == h("") { 0 } else { light }, sounds, damage, shakes, bounds,
                    // the defaults are guesses that never apply: all 5730 effect types carry
                    // these four attributes (the parser 0x1915b0 only stores what is there)
                    user: num(H_EFFECT_USER).unwrap_or(1.0),
                    camera: t.attr(H_EFFECT_CAMERA).and_then(|v| v.as_i64()).is_some_and(|v| v != 0),
                    distance: num(H_EFFECT_DISTANCE).unwrap_or(0.0),
                    max_life: num(h("max-life")).unwrap_or(f32::MAX),
                });
            }
        }
    }

    /// An objecttypes file's decal types (first loaded wins): `<decal><.. width height
    /// h_e2ab97b1=TEXTURES h_1c2f0cfb=COLOUR ..><base name=T/>`.
    pub(crate) fn add_decals(&mut self, root: &Element) {
        for d in root.children_named(h("decal")).flat_map(|l| l.children.iter()) {
            let name = hash_of(d.child(h("base")).and_then(|b| b.attr(h("name"))));
            let f = |k: u32| d.attr(k).and_then(|v| v.as_f32()).unwrap_or(0.0);
            let color = d.child(0x1C2F_0CFB).and_then(|c| c.text.as_ref()).map(|t| t.floats()).unwrap_or_default();
            let color = if color.len() >= 4 { [0, 1, 2, 3].map(|i| color[i] / 255.0) } else { [1.0; 4] };
            self.decals.entry(name).or_insert(DecalDef {
                textures: weapon::hashes(d, 0xE2AB_97B1).into_iter().filter(|&x| x != h("")).collect(),
                width: f(h("width")), height: f(h("height")), color,
                life: f(0x1998_70EC), fade: f(0xFE4E_1D82), rotation: f(0xF1C6_C7B5),
            });
        }
    }

    /// An objects file (objects-<lvl>.xmb, its vertex data `ivd` and its collision `ipn`): its
    /// archetypes and meshes, looked up in the order the files were added (`archetype`, `mesh`),
    /// and its collision surfaces' table, `<h_104db1cd data-file=..ipn><h_f3f067ad name off>`
    /// (a surface already loaded wins). So the played level's objects file has to come before
    /// any other level's (#338): the blockers' and hinters' surfaces are numbered alike in every
    /// level. Of the 9057 surface names in the 53 level archives' tables, 1967 are defined by
    /// more than one archive and 291 of those have more than one shape; `h_fcc5d473` is in 42
    /// archives with 39 shapes, `h_ee99c575` in 38 with 37, `h_09910e17` 37 with 36, `h_1bcd1f11`
    /// 36 with 35, `h_fee0807e` 32 with 31, and e01's shape of each is no other archive's. Of
    /// e01's 492 surfaces, 34 are shaped otherwise in some other archive, and 46 of the other 52
    /// archives have at least one that e01 shapes otherwise. The other things the levels share by
    /// name (archetypes, meshes, materials, object types, sounds, animations, scripts) hardly
    /// differ: of e01's names, one material (e16's), one effect type (e23's) and five animation
    /// sets (in e23, m03_a, m04_a, m07_b and m09_b) are another's in the other archives
    /// (levels/which-levels-data.md "Which level's data"), so for them the order matters in those
    /// six archives alone.
    pub(crate) fn add_objects(&mut self, root: Element, ivd: Arc<Vec<u8>>, ipn: Arc<Vec<u8>>) {
        for table in root.children_named(H_PHYSICS_FILE) {
            for s in table.children_named(H_PHYSICS) {
                let (name, off) = (hash_of(s.attr(h("name"))), s.attr(H_PHYSICS_OFFSET).and_then(|v| v.as_i64()));
                if let (true, Some(off)) = (name != 0 && !ipn.is_empty(), off) {
                    self.physics.entry(name).or_insert((ipn.clone(), off as usize));
                }
            }
        }
        self.objects.push((root, ivd));
    }

    /// A materials file's materials whose name passes `keep`. A skin wrapper (SKIN_WRAPPER with
    /// no textures) takes the textures, type and constants of the next material of the file
    /// that has some, within its wrapper count, keeping its own opacity.
    pub(crate) fn add_materials(&mut self, root: &Element, keep: impl Fn(u32) -> bool) {
        // (name, type, textures param->texture, constants param->values, wrapper count,
        // address modes texture->[u, v])
        type Consts = HashMap<u32, Vec<f32>>;
        let mut seq: Vec<(u32, u32, HashMap<u32, u32>, Consts, usize, HashMap<u32, [Address; 2]>)> = vec![];
        for m in root.walk().into_iter().filter(|e| e.name == h("Material")) {
            let mut tex = HashMap::new();
            let mut consts = HashMap::new();
            let mut address = HashMap::new();
            for e in m.walk() {
                if e.name == h("texture") {
                    let name = hash_of(e.attr(h("texture-name")));
                    tex.insert(hash_of(e.attr(h("param-id"))), name);
                    address.insert(name, [h("address-u"), h("address-v")].map(|k| Address::of(hash_of(e.attr(k)))));
                }
                if e.name == h("constant") {
                    // vector constants are repeated value attributes
                    let v: Vec<f32> = e.attrs.iter().filter(|(k, _)| *k == h("value")).flat_map(|(_, v)| v.floats()).collect();
                    consts.insert(hash_of(e.attr(h("param-id"))), v);
                }
            }
            let count = consts.get(&H_WRAP_COUNT).and_then(|v| v.first().copied()).unwrap_or(1.0) as usize;
            seq.push((hash_of(m.attr(h("name"))), hash_of(m.attr(h("Type"))), tex, consts, count, address));
        }
        for i in 0..seq.len() {
            if !keep(seq[i].0) {
                continue;
            }
            let (name, mut ty, mut tex, mut consts, count, mut address) = seq[i].clone();
            if ty == SKIN_WRAPPER && tex.is_empty() {
                if let Some(next) = seq[i + 1..].iter().take(count.max(1)).find(|s| !s.2.is_empty()) {
                    ty = next.1;
                    tex = next.2.clone();
                    address = next.5.clone();
                    // the wrapper's own opacity (0-255) stays with the material
                    let alpha = consts.get(&H_WRAP_ALPHA).cloned();
                    consts = next.3.clone();
                    if let Some(a) = alpha {
                        consts.insert(H_WRAP_ALPHA, a);
                    }
                }
            }
            // first loaded wins, unless it found no textures and this one did (a skin
            // wrapper is resolved by the material after it, which differs per archive)
            if self.materials.get(&name).is_none_or(|t| t.is_empty() && !tex.is_empty()) {
                self.material_types.insert(name, ty);
                self.materials.insert(name, tex);
                self.material_constants.insert(name, consts);
                self.material_address.insert(name, address);
            }
        }
    }

    /// An animations file's animation sets (`<archetype-set>`: its clips, each a list of bone
    /// targets and their data channels, an event channel, duration, root-height, move speed) and
    /// its data channels (keyed by name, their data in `blob`, the .chnl beside it); the first
    /// loaded of each wins. `sets`: only those animation sets, and only the channels their clips
    /// use (None: everything).
    pub(crate) fn add_animations(&mut self, root: &Element, blob: Arc<Vec<u8>>, sets: Option<&std::collections::HashSet<u32>>) {
        let mut used = std::collections::HashSet::new();
        for e in root.walk().into_iter().filter(|e| e.name == h("archetype-set")) {
            let set_name = hash_of(e.children.first().and_then(|c| c.attr(h("name"))));
            if sets.is_some_and(|s| !s.contains(&set_name)) {
                continue;
            }
            let mut anims = vec![];
            for a in e.children_named(h("archetype")) {
                let head = a.children.first();
                let targets: Vec<(u32, u32)> = a.children_named(h("target")).filter_map(|t| {
                    let p = t.children.first()?;
                    Some((hash_of(p.attr(h("name"))), hash_of(p.attr(h("data-channel")))))
                }).collect();
                let event_channel = hash_of(head.and_then(|p| p.attr(h("event-channel"))));
                used.extend(targets.iter().map(|t| t.1));
                used.insert(event_channel);
                anims.push(AnimDef {
                    name: hash_of(head.and_then(|p| p.attr(h("name")))),
                    duration: head.and_then(|p| p.attr(h("duration"))).and_then(|v| v.as_f32()).unwrap_or(1.0),
                    targets,
                    event_channel,
                    root_height: head.and_then(|p| p.attr(h("root-height"))).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32))).filter(|&r| r > -1000.0),
                    move_speed: head.and_then(|p| p.attr(H_MOVE_SPEED)).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32))),
                });
            }
            self.anim_sets.entry(set_name).or_insert(anims);
        }
        for e in root.walk() {
            let Some(frames) = e.attr(h("num-frames")).and_then(|v| v.as_i64()) else { continue };
            let name = hash_of(e.attr(h("name")));
            if sets.is_some() && !used.contains(&name) {
                continue;
            }
            self.channels.entry(name).or_insert(Channel {
                data_type: hash_of(e.attr(h("data-type"))),
                keyed: hash_of(e.attr(h("frame-type"))) == FT_KEYED,
                interval: e.attr(H_INTERVAL).and_then(|v| v.as_f32()).unwrap_or(1.0 / 30.0),
                frames: frames as usize,
                offset: int_of(e, h("offset")) as usize,
                size: int_of(e, h("size")) as usize,
                blob: blob.clone(),
            });
        }
    }

    fn load_sounds(&mut self, ar: &Archive) -> Result<(), String> {
        for n in ar.find("sounds-", ".xmb") {
            let Some(root) = self.parse(ar, &n)? else { continue };
            let mem = Arc::new(ar.get(&n.replace(".xmb", ".mem")).unwrap_or(&[]).to_vec());
            self.sounds.add(audio::library_of(&n), &root, mem);
        }
        Ok(())
    }

    /// Put a multiplayer squad library's skill data and damage-multiplier in place of the
    /// campaign squad's: squad deathmatch plays the Brute Force squad of `library` (game-options
    /// `<squad h_fed0689a="mp_tex mp_brutus mp_hawk mp_flint" library-name="sdm_bf">`), whose
    /// types are in `mp_common/objecttypes-<library>.xmb`, keyed here by motion set like the
    /// campaign's. The skill data (#35 take21: on sdm_e34 Tex drains 6.55/s, sdm_bf's 6.5) and
    /// the damage-multiplier h_e7e9fcd3 (sdm_bf's 1 for all four, the campaign's 0.62: a direct
    /// hit's factor, FUN_00125940) are taken; the rest of that squad (hitpoints, chatter) stays
    /// the campaign's in the demo. How many skill entries it read.
    pub fn load_squad_library(&mut self, data_dir: &Path, library: &str) -> Result<usize, String> {
        let file = format!("objecttypes-{library}.xmb");
        let ar = Archive::open_until(&data_dir.join("mp_common.tgz"), |n| n == file, 1)?;
        let Some(root) = self.parse(&ar, &file)? else { return Ok(0) };
        let mut n = 0;
        for e in root.walk() {
            let Some(ms) = e.attr(h("motion-archetype")) else { continue };
            let name = ms.as_str().map(|s| s.trim_start_matches("ms_").to_string())
                .unwrap_or_else(|| format!("h_{:08x}", hash_of(Some(ms))));
            if let Some(m) = e.attr(0xE7E9_FCD3).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32))) {
                self.character_damage_multiplier.insert(name.clone(), m);
            }
            if let Some(s) = skill_data(e) {
                self.character_skills.insert(name, s);
                n += 1;
            }
        }
        Ok(n)
    }

    /// Load the level being played: its data (`load_level_data`) and its texture library
    /// (textures-<level>.xmb and .tex), the second the game loads after common's. Every level
    /// file lists its texture libraries as `common <level>` (`<data-libraries>
    /// <texture-libraries library-name>`), loaded in that order by FUN_000d61a0. common's
    /// textures stay (the game side's lookup FUN_000a7770 takes the first library holding a
    /// name, and the 20 names common shares with the levels are byte-equal in all of them), and
    /// the level's replace every other one found so far (another level's library, or what the
    /// name-ordered search found): among them the squad's eight skins, which common lacks and
    /// every level carries in one of five outfits (#284), and 21 world textures that differ
    /// between levels. What another level's library left is dropped and searched for again
    /// (`texture_entry`). Entries already loaded win for the rest of the data: so this comes
    /// before any `load_level_data` (#338), and a Game made with `Game::load` and this alone
    /// holds the level's own data and common's, as the game does (bf_level).
    pub fn load_level(&mut self, data_dir: &Path, level: &str) -> Result<(), String> {
        self.textures.retain(|_, t| &*t.archive == COMMON);
        self.pending_texture_archives = Self::texture_archives(data_dir, Some(level))?;
        self.texture_libraries = vec![level.into()];
        if let Some(logged) = &mut self.texture_log {
            logged.clear();
        }
        self.load_level_with(data_dir, level, true)
    }

    /// Load another level's objects (weapon models), materials, weapon definitions, sound bank
    /// and world materials (surface footstep / landing sounds), its characters' motion sets and
    /// chatter (characters/ms_*.xmb, *_chatter.xmb: #128) and its placed characters, on top of
    /// what's loaded: entries already loaded win. Not its texture library: that is the played
    /// level's alone (`load_level`), and a texture only this one holds is found by name later
    /// (`texture_entry`); nor its level file (`Game::levels`). What the demo adds beside the
    /// played level (the first mission's sounds, the test map's weapons) loads with this, AFTER
    /// the played level (`load_level`): the game loads common's data and the level's and nothing
    /// of another level (FUN_000d61a0), so where two levels name an entry alike the played
    /// level's has to be the one found (#338: the blockers' and hinters' collision surfaces,
    /// `Game::add_objects`); what it doesn't have is found in the data loaded here.
    pub fn load_level_data(&mut self, data_dir: &Path, level: &str) -> Result<(), String> {
        self.load_level_with(data_dir, level, false)
    }

    /// A multiplayer match's texture library, mp_common's textures-<library> (`dm` for a
    /// deathmatch arena's characters, a squad's own for squad deathmatch: `sdm_bf`), loaded after
    /// the map's as the game loads the libraries the players' character records or squads name
    /// (FUN_000d5f60 fills FUN_000d61a0's second list, after the level's). Its entries replace
    /// the map's but common's: the eight squad skins, mp_common's dark grey and green set 3 in all
    /// six of its libraries, the only names it shares with a map. That a later library wins here
    /// is the footage's, not the code's: FUN_000a7770 (the game side's lookup) takes the first
    /// library holding a name, but the materials bind their textures through the engine's
    /// locator, whose rule isn't read; #35 take20 (sdm_e34, whose own set is 4) and #146 take01 /
    /// take02 (sdm_e13, whose own is 1) both show set 3: Tex's olive sleeves and grey-white boots,
    /// Brutus's white shoulder wraps.
    pub fn load_match_textures(&mut self, data_dir: &Path, library: &str) -> Result<(), String> {
        let (xmb, tex) = (format!("textures-{library}.xmb"), format!("textures-{library}.tex"));
        let ar = Archive::open_until(&data_dir.join("mp_common.tgz"), |n| n == xmb || n == tex, 2)?;
        // (its entries are told from what the search finds in mp_common's other libraries)
        let from = format!("mp_common/{library}");
        self.texture_libraries.push(from.as_str().into());
        if let Some(logged) = &mut self.texture_log {
            logged.clear();
        }
        self.load_textures(&ar, &from, true)?;
        if self.texture_log.is_some() {
            println!("textures: {from}'s library loaded after the map's: {} textures",
                     self.textures.values().filter(|t| *t.archive == *from).count());
        }
        Ok(())
    }

    /// `load_level` (`textures`: with the texture library, and the level file `Level::load` reads)
    /// or `load_level_data`.
    fn load_level_with(&mut self, data_dir: &Path, level: &str, textures: bool) -> Result<(), String> {
        let ar = Archive::open(&data_dir.join(format!("{level}.tgz")), |n| {
            ["objects-", "materials-", "objecttypes-", "sounds-", "world-materials", "levels-", "animations-", "ms_"].iter().any(|p| n.starts_with(p))
                || n.ends_with("_chatter.xmb") || n.ends_with(".gscr") || (textures && n.starts_with("textures-"))
        })?;
        self.load_archive(&ar, level, textures)?;
        if textures && self.texture_log.is_some() {
            let n = self.textures.values().filter(|t| *t.archive == *level).count();
            println!("textures: {level}'s library loaded: {n} textures (common's: {})",
                     self.textures.values().filter(|t| &*t.archive == COMMON).count());
        }
        // the cutscene scripts' entity names (Lua 4 source: `entity_name = "trigger_spawn8",`),
        // and the scripts themselves, by their names (the file's, without .gscr: #222); the
        // first loaded of a name stays (the played level's: only 8 of the 167 names are in more
        // than one archive, and those are byte-equal)
        for f in ar.find("", ".gscr") {
            let text = String::from_utf8_lossy(ar.get(&f).unwrap_or(&[])).into_owned();
            for part in text.split("entity_name").skip(1) {
                let Some(name) = part.split('"').nth(1) else { continue };
                self.script_names.entry(h(name)).or_insert_with(|| name.to_string());
            }
            let stem = f.trim_end_matches(".gscr");
            match super::gscr::Script::parse(stem, &text) {
                Ok(s) => {
                    self.script_names.entry(h(stem)).or_insert_with(|| stem.to_string());
                    self.scripts.entry(h(stem)).or_insert(super::gscr::Script { level: level.to_string(), ..s });
                }
                Err(e) => eprintln!("{level}: script {f}: {e}"),
            }
        }
        // (the first one read stays: every level's file is the same, 54 of 54 byte-equal)
        if self.surfaces.is_empty() {
            if let Some(root) = self.parse(&ar, "world-materials.xmb")? {
                self.surfaces = audio::surfaces(&root);
            }
        }
        Ok(())
    }

    /// Attach a level's streamed sounds (door and gate sounds, ...): the wave bank in
    /// data/ml-sounds/<lang>/<level>-<lang>.tgz. Returns how many sounds it holds.
    pub fn load_level_streams(&mut self, data_dir: &Path, level: &str, lang: &str) -> Result<usize, String> {
        let path = data_dir.join("ml-sounds").join(lang).join(format!("{level}-{lang}.tgz"));
        let ar = Archive::open(&path, |n| n.ends_with(".xwb"))?;
        let mut n = 0;
        for name in ar.find("", ".xwb") {
            if let Some(d) = ar.get(&name) {
                n += self.sounds.add_stream(Arc::new(d.to_vec()));
            }
        }
        Ok(n)
    }

    /// Attach the streamed files (resource-type 1) of every sound bank of an archive to their own
    /// language wave banks: `sounds-<bank>.xmb` streams from data/ml-sounds/<lang>/<bank>-<lang>.tgz
    /// (mp_common's `sounds-dm` from dm-en.tgz, `sounds-sdm_shrike` from sdm_shrike-en.tgz: the
    /// deathmatch types' voice lines, their death lines among them, #129). Each bank is read again
    /// (what's loaded already wins) for its streamed files, which `SoundBank::add` keeps for the
    /// last bank only. Returns how many files were attached.
    pub fn load_bank_streams(&mut self, data_dir: &Path, archive: &str, lang: &str) -> Result<usize, String> {
        let ar = Archive::open(&data_dir.join(format!("{archive}.tgz")), |n| n.starts_with("sounds-"))?;
        let mut n = 0;
        for name in ar.find("sounds-", ".xmb") {
            let Some(root) = self.parse(&ar, &name)? else { continue };
            let mem = Arc::new(ar.get(&name.replace(".xmb", ".mem")).unwrap_or(&[]).to_vec());
            let bank = audio::library_of(&name);
            self.sounds.add(bank, &root, mem);
            let path = data_dir.join("ml-sounds").join(lang).join(format!("{bank}-{lang}.tgz"));
            let Ok(waves) = Archive::open(&path, |x| x.ends_with(".xwb")) else { continue };
            for x in waves.find("", ".xwb") {
                if let Some(d) = waves.get(&x) {
                    n += self.sounds.add_stream(Arc::new(d.to_vec()));
                }
            }
        }
        Ok(n)
    }

    /// A level's music (data/sounds/<level>.xwb, which the game streams by level name; sdm_e34
    /// holds one stereo track, caspian_action20) as WAV bytes: (track name, WAV) per entry.
    pub fn load_music(data_dir: &Path, level: &str) -> Result<Vec<(String, Vec<u8>)>, String> {
        Self::load_xwb(&data_dir.join("sounds").join(format!("{level}.xwb")))
    }

    /// A level's music bank as the mix takes it (play.rs `music_mix`, the test tools' music menu):
    /// every wave decoded, with the Type of the sound entry that plays it. The entry is found by the
    /// wave's place in the bank file (the file record with that offset, `SoundBank::track_kind` on
    /// `sounds`, the level's own sound bank), not by the wave's name, which is not the entry's for
    /// 24 of the game's 187 (#398).
    pub fn load_music_mix(data_dir: &Path, level: &str, sounds: &SoundBank) -> Result<Vec<audio::MixTrack>, String> {
        let path = data_dir.join("sounds").join(format!("{level}.xwb"));
        let d = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(audio::xwb_entries(&d).into_iter().filter_map(|(name, fmt, range)| {
            let kind = sounds.track_kind(level, range.start);
            Some(audio::MixTrack { name, wav: audio::xwb_wav(&d, fmt, range)?, kind })
        }).collect())
    }

    /// Give the sounds of `level`'s music bank their waves' names for the logs
    /// (`SoundBank::add_music_names`), from the first `audio::XWB_HEAD` bytes of
    /// data/sounds/<level>.xwb. How many were named: 0 for a level without a bank.
    pub fn load_music_names(&mut self, data_dir: &Path, level: &str) -> usize {
        use std::io::Read;
        let Ok(file) = std::fs::File::open(data_dir.join("sounds").join(format!("{level}.xwb"))) else { return 0 };
        let mut head = vec![];
        if file.take(audio::XWB_HEAD).read_to_end(&mut head).is_err() {
            return 0;
        }
        self.sounds.add_music_names(level, &head)
    }

    /// Every wave of a wave bank file (e.g. media/Wave.xwb, the menu's sounds), decoded to WAV
    /// files, with their names.
    pub fn load_xwb(path: &Path) -> Result<Vec<(String, Vec<u8>)>, String> {
        let d = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Self::xwb_waves(&d))
    }

    /// The waves of a level's language bank (ml-sounds/<lang>/<level>-<lang>.tgz), decoded to
    /// WAV files with their names: e.g. splash_screen's menu_dub1, the front end's music (its
    /// data/sounds/splash_screen.xwb is an empty stub).
    pub fn load_language_waves(data_dir: &Path, level: &str, lang: &str) -> Result<Vec<(String, Vec<u8>)>, String> {
        let path = data_dir.join("ml-sounds").join(lang).join(format!("{level}-{lang}.tgz"));
        let ar = Archive::open(&path, |n| n.ends_with(".xwb"))?;
        Ok(ar.find("", ".xwb").iter().filter_map(|n| ar.get(n)).flat_map(Self::xwb_waves).collect())
    }

    fn xwb_waves(d: &[u8]) -> Vec<(String, Vec<u8>)> {
        audio::xwb_entries(d).into_iter().filter_map(|(name, fmt, range)| Some((name, audio::xwb_wav(d, fmt, range)?))).collect()
    }

    /// The factor character `name` takes damage of `damage_type` by (its combat-target's list,
    /// see `character_damage_factors`; 1 when it lists none for the type).
    pub fn damage_factor(&self, name: &str, damage_type: i64) -> f32 {
        self.character_damage_factors.get(name).and_then(|l| l.iter().find(|f| f.0 == damage_type)).map_or(1.0, |f| f.1)
    }

    /// The type of a placed object that breaks: a game object (object-type 2) or a turret (29,
    /// `breaks_as_object`) whose debris list (h_197caf14) isn't empty. 467 game types have one;
    /// most of them 40 hp. The four turret types have three entries each, all at delay 0.
    pub fn breakable(&self, kind: u32) -> Option<&ObjectType> {
        self.object_types.get(&kind).filter(|t| breaks_as_object(t.object_type) && !t.debris.is_empty())
    }

    /// The type of a placed object that shots and blasts can damage (#263): a game object
    /// (object-type 2) or a turret (29, #475: `breaks_as_object`) whose combat-target has hit
    /// points, debris list or not. The game object's
    /// message handler (FUN_00156e50) hands every MSG_DAMAGE to its combat target, whose
    /// take-damage (FUN_002232d0) takes it off while the hit points are above 0 and at 0 sends
    /// CBT_DEAD, the object's set dead (FUN_00157260: DESTROYED to its listeners); nothing in
    /// them reads the target-type or h_fefee7df. A type with no hit points (0, or none parsed)
    /// is left whole: FUN_002232d0 changes nothing at 0 or below. Those without a debris list
    /// (`breakable`) stay as they are when they die: FUN_00157260 hides nothing and queues no
    /// debris when the type has none (type+0x14c 0).
    pub fn shootable(&self, kind: u32) -> Option<&ObjectType> {
        self.object_types.get(&kind).filter(|t| breaks_as_object(t.object_type) && t.hitpoints > 0.0)
    }

    /// An archetype's own bounding sphere (`bounding_sphere`), if its element has a radius: a
    /// grenade's mesh 0.081 m, the Sentry's 0.33 m (todo/5-liquid-sounds leads §2.2). A compound's
    /// isn't on its archetype (90 of the 106 bodies read 0.0): None.
    pub fn archetype_sphere(&self, archetype: u32) -> Option<(Vec3, f32)> {
        bounding_sphere(self.archetype(archetype)?.0)
    }

    /// An archetype's `<h_e99750a9>` point (its own frame), or for a compound without one its
    /// first part's (the missile rack h_fbdcd828: its root part h_e3860cda's -0.18 1.16 0). Read
    /// as the physics body's centre, where the game places the object: the radiation barrel's
    /// (0 0.435 0) sits in its middle. Not every archetype has one.
    pub fn archetype_centre(&self, archetype: u32) -> Option<Vec3> {
        let (a, _) = self.archetype(archetype)?;
        let read = |e: &Element| e.child(H_ARCHETYPE_CENTRE).and_then(|c| c.text.as_ref()).map(|t| t.floats()).filter(|f| f.len() >= 3)
            .map(|f| Vec3::new(f[0], f[1], f[2]));
        read(a).or_else(|| {
            let first = a.child(0xE487_418A)?.children_named(h("PART")).next()?.attr(h("archetype-name"))?.as_hash()?;
            read(self.archetype(first)?.0)
        })
    }

    /// A collision surface's triangles (corners in its owner's frame, material), see
    /// `bf::collision`. Empty if the loaded levels lack it.
    pub fn collision(&self, name: u32) -> Vec<([Vec3; 3], u8)> {
        self.physics.get(&name).map(|(d, off)| super::collision::surface(d, *off)).unwrap_or_default()
    }

    /// The mass centre of a collision surface by name (`collision::mass_centre`: the compact
    /// surface's header, in its owner's frame), if it's loaded.
    pub fn collision_mass_centre(&self, name: u32) -> Option<Vec3> {
        self.physics.get(&name).and_then(|(d, off)| super::collision::mass_centre(d, *off))
    }

    /// The collision surface an archetype names (`<h_f3f067ad h_051ac63e=N>`), if any.
    pub fn archetype_physics(&self, archetype: u32) -> Option<u32> {
        let (a, _) = self.archetype(archetype)?;
        a.child(H_PHYSICS).map(|p| hash_of(p.attr(H_PHYSICS_NAME))).filter(|&n| n != 0 && n != h("") && self.physics.contains_key(&n))
    }

    /// The blocker surface an archetype names (`<h_01fcdabb h_051ac63e=N>`, `H_BLOCKER`), if any and
    /// loaded: what a level's blocker for one of its placements is made of (the hummer's h_0dbfdbbc,
    /// #662: bf_play puts it in the arena for a hummer the map editor places, as a level has it).
    pub fn archetype_blocker(&self, archetype: u32) -> Option<u32> {
        let (a, _) = self.archetype(archetype)?;
        a.child(H_BLOCKER).map(|p| hash_of(p.attr(H_PHYSICS_NAME))).filter(|&n| n != 0 && n != h("") && self.physics.contains_key(&n))
    }

    /// A float channel's frames (sampled, one f32 per frame), e.g. a door leaf's travel.
    pub fn channel_floats(&self, channel: u32) -> Option<(f32, Vec<f32>)> {
        let c = self.channels.get(&channel)?;
        let d = c.blob.get(c.offset..c.offset + c.size)?;
        let v: Vec<f32> = d.chunks_exact(4).take(c.frames.max(1)).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect();
        (!c.keyed && !v.is_empty()).then_some((c.interval, v))
    }

    /// A channel's data type (h_e0b5650b float, `DT_XFORM`, `DT_ANGLE` ...), if it's loaded.
    pub fn channel_type(&self, channel: u32) -> Option<u32> {
        self.channels.get(&channel).map(|c| c.data_type)
    }

    /// A channel's frames of `size` bytes each with their times (s from the clip's start): a
    /// sampled channel's are `interval` apart from 0; a keyed one's (frame-type h_00ad833c) carry
    /// theirs, a float before the frame (the keyed readers take frame k at its +4: 0x2915d0 for a
    /// transform). None when the channel's frames aren't that size (its `size` / `num-frames`).
    fn channel_frames(&self, channel: u32, size: usize) -> Option<Vec<(f32, &[u8])>> {
        let c = self.channels.get(&channel)?;
        let d = c.blob.get(c.offset..c.offset + c.size)?;
        let per = if c.keyed { size + 4 } else { size };
        if c.frames == 0 || c.size != per * c.frames {
            return None;
        }
        Some(d.chunks_exact(per).enumerate().map(|(k, f)| if c.keyed {
            (f32::from_le_bytes(f[..4].try_into().unwrap()), &f[4..])
        } else {
            (k as f32 * c.interval, f)
        }).collect())
    }

    /// A transform channel's (`DT_XFORM`) keys: (time s, translation, rotation). Each in the data
    /// is compressed, 18 bytes a frame: the translation's three floats, then the rotation's x y z
    /// as 16-bit fractions of 32767 with w made up to a unit quaternion (FUN_00290690, `sample`
    /// reads skeletons' alike). m09's Shrike doors carry theirs keyed (43 keys over 3.29 s), m08's
    /// 8-part doors sampled (92 frames at 24 a second).
    pub fn channel_xform_keys(&self, channel: u32) -> Option<Vec<(f32, Vec3, Quat)>> {
        if self.channel_type(channel)? != DT_XFORM {
            return None;
        }
        // (normalised: three rounded int16s can make it a hair longer than 1)
        Some(self.channel_frames(channel, 18)?.into_iter().map(|(t, f)| (t, vec_at(f), quat_at(&f[12..]).normalize())).collect())
    }

    /// An angle channel's (`DT_ANGLE`) keys: (time s, radians).
    pub fn channel_angle_keys(&self, channel: u32) -> Option<Vec<(f32, f32)>> {
        if self.channel_type(channel)? != DT_ANGLE {
            return None;
        }
        Some(self.channel_frames(channel, 4)?.into_iter().map(|(t, f)| (t, f32::from_le_bytes(f[..4].try_into().unwrap()))).collect())
    }

    /// Merge another level's sound bank only (sound ids are shared between levels; entries
    /// already loaded win). Missions only carry the squad members they use, so e.g. e01 lacks
    /// Hawk's footsteps; multiplayer levels have all four.
    pub fn load_extra_sounds(&mut self, data_dir: &Path, level: &str) -> Result<(), String> {
        let ar = Archive::open(&data_dir.join(format!("{level}.tgz")), |n| n.starts_with("sounds-"))?;
        self.load_sounds(&ar)
    }

    /// A level's sound bank alone, read with `schemas` (a copy of `Game::schemas`: for a thread
    /// that has no `Game`): its sounds and their Types, e.g. to tell a music bank's track from its
    /// ambience bed (`SoundBank::sound_type`).
    pub fn sound_bank_of(schemas: &SchemaSet, data_dir: &Path, level: &str) -> Result<SoundBank, String> {
        let ar = Archive::open(&data_dir.join(format!("{level}.tgz")), |n| n.starts_with("sounds-"))?;
        let mut bank = SoundBank::default();
        for n in ar.find("sounds-", ".xmb") {
            let Some(d) = ar.get(&n) else { continue };
            let root = bxml::parse(d, schemas).map_err(|e| format!("{n}: {e}"))?;
            bank.add(audio::library_of(&n), &root, Arc::new(ar.get(&n.replace(".xmb", ".mem")).unwrap_or(&[]).to_vec()));
        }
        Ok(bank)
    }

    /// The sounds `ids` of another level's libraries, as playable sounds of a bank of their own (#639; what a
    /// sound the played level's library lacks needs, e.g. the hummer's engine loop h_1f936150, which only
    /// e16, e34 and e40 define, and the escape chopper's, #562). Reads `data_dir`'s `<level>.tgz` for its
    /// `sounds-*.xmb` and `.mem` and, for the streamed sounds (resource-type 1: loops and the door and gate
    /// sounds), the language wave bank of each library it has (`ml-sounds/<lang>/<library>-<lang>.tgz`,
    /// `load_bank_streams`' way); then `SoundBank::subset` keeps only those of `ids` it can play, each with
    /// its library entry (its Type and its falloff, max distance and volume) and a copy of its bytes, so
    /// the language bank (megabytes) isn't kept. Needs no `Game`: `schemas` is a copy of `Game::schemas`,
    /// so it can run on a thread. Err for an archive that isn't there; an `ids` it holds none of is an
    /// empty bank, not an error.
    pub fn sound_bank_from(schemas: &SchemaSet, data_dir: &Path, level: &str, lang: &str, ids: &HashSet<u32>) -> Result<SoundBank, String> {
        let ar = Archive::open(&data_dir.join(format!("{level}.tgz")), |n| n.starts_with("sounds-"))?;
        let mut bank = SoundBank::default();
        for n in ar.find("sounds-", ".xmb") {
            let Some(d) = ar.get(&n) else { continue };
            let root = bxml::parse(d, schemas).map_err(|e| format!("{n}: {e}"))?;
            let library = audio::library_of(&n);
            bank.add(library, &root, Arc::new(ar.get(&n.replace(".xmb", ".mem")).unwrap_or(&[]).to_vec()));
            // (the library's streamed files attach to its own language bank, right after it is added: `SoundBank::add`
            // keeps only the last library's)
            let path = data_dir.join("ml-sounds").join(lang).join(format!("{library}-{lang}.tgz"));
            let Ok(waves) = Archive::open(&path, |x| x.ends_with(".xwb")) else { continue };
            for x in waves.find("", ".xwb") {
                if let Some(w) = waves.get(&x) {
                    bank.add_stream(Arc::new(w.to_vec()));
                }
            }
        }
        Ok(bank.subset(ids))
    }

    /// The sounds `ids` that this game's sound bank can't play yet, taken from the first of `donors` (level
    /// archive names, tried in this order) whose libraries have them (`sound_bank_from`), added to it as
    /// `SoundBank::merge` does and noted in `borrowed_sounds`. The played level's own library always wins:
    /// a sound it holds is left as it is. Ids no donor has stay missing. Returns each id it found with the
    /// level it came from; a donor whose archive can't be read is skipped (the next is tried).
    pub fn load_sounds_from(&mut self, data_dir: &Path, donors: &[&str], lang: &str, ids: &[u32]) -> Vec<(u32, String)> {
        let mut found = vec![];
        let mut missing: HashSet<u32> = ids.iter().copied().filter(|&id| !self.sounds.has(id)).collect();
        for donor in donors {
            if missing.is_empty() {
                break;
            }
            let Ok(bank) = Self::sound_bank_from(&self.schemas, data_dir, donor, lang, &missing) else { continue };
            self.sounds.merge(&bank, &missing);
            for id in ids {
                if missing.contains(id) && self.sounds.has(*id) {
                    missing.remove(id);
                    found.push((*id, donor.to_string()));
                }
            }
        }
        self.borrowed_sounds.extend(found.iter().cloned());
        found
    }

    /// A level's level file (levels-<level>.xmb) alone, read with `schemas` (see
    /// `sound_bank_of`); the rest of its archive isn't unpacked. None if it has none.
    pub fn level_file_of(schemas: &SchemaSet, data_dir: &Path, level: &str) -> Result<Option<Element>, String> {
        let ar = Archive::open_until(&data_dir.join(format!("{level}.tgz")), |n| n.starts_with("levels-") && n.ends_with(".xmb"), 1)?;
        let Some(n) = ar.find("levels-", ".xmb").into_iter().next() else { return Ok(None) };
        let Some(d) = ar.get(&n) else { return Ok(None) };
        bxml::parse(d, schemas).map(Some).map_err(|e| format!("{n}: {e}"))
    }

    /// An archive's texture libraries (textures-*.xmb, each with its .tex kept whole): their index
    /// and animated textures. `archive` is its name ("common", "e34"). As a `library` (common's,
    /// the played level's, a scenery archive's) its entries replace any already found but
    /// common's, which the game looks in first (FUN_000a7770); otherwise (the search for a
    /// missing name) entries already loaded win. The animated textures always keep the first
    /// found: their 8 names are defined alike in every library that has them (checked over
    /// every archive's textures-*.xml).
    pub(crate) fn load_textures(&mut self, ar: &Archive, archive: &str, library: bool) -> Result<(), String> {
        let from: Arc<str> = archive.into();
        for n in ar.find("textures-", ".xmb") {
            let Some(root) = self.parse(ar, &n)? else { continue };
            let blob = Arc::new(ar.get(&n.replace(".xmb", ".tex")).unwrap_or(&[]).to_vec());
            for t in texture::index(&root) {
                let new = LoadedTexture { info: t, blob: blob.clone(), archive: from.clone() };
                match self.textures.entry(new.info.name) {
                    std::collections::hash_map::Entry::Vacant(e) => {
                        e.insert(new);
                    }
                    std::collections::hash_map::Entry::Occupied(mut e) => {
                        if library && &*e.get().archive != COMMON {
                            e.insert(new);
                        }
                    }
                }
            }
            for a in root.walk().into_iter().filter(|e| e.name == h("animated-texture")) {
                let head = a.children.first();
                let name = hash_of(head.and_then(|p| p.attr(h("name"))));
                let fps = head.and_then(|p| p.attr(0xE637_5A47)).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32))).unwrap_or(15.0);
                // the frame-textures in file order, and each frame's rect and its frame-texture's
                // number (h_1ef06846, `Flipbook::frame_textures`)
                let textures: Vec<u32> = a.walk().into_iter().filter(|e| e.name == h("frame-texture"))
                    .map(|f| hash_of(f.children.first().and_then(|p| p.attr(h("name"))))).collect();
                let (frames, frame_textures): (Vec<[f32; 4]>, Vec<u32>) = a.child(h("frames")).map(|f| f.children_named(h("frame")).filter_map(|fr| {
                    let p = fr.children.first()?;
                    let g = |n: &str| p.attr(h(n)).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32)));
                    let k = p.attr(H_FRAME_TEXTURE).and_then(|v| v.as_i64()).unwrap_or(0).max(0) as usize;
                    Some(([g("u0")?, g("v0")?, g("u1")?, g("v1")?], textures.get(k).or(textures.first()).copied().unwrap_or(0)))
                }).unzip()).unwrap_or_default();
                let sheet = textures.first().copied().unwrap_or(0);
                if sheet != 0 {
                    self.flipbooks.entry(name).or_insert(Flipbook { texture: sheet, fps, frames, frame_textures });
                }
            }
        }
        Ok(())
    }

    /// Load one level archive's textures now (e.g. the tutorial's, for a HUD picture only it
    /// holds), instead of waiting for `texture_rgba` to reach it: the pending archives go in name
    /// order, and the tutorial's is last. Nothing if `name` is already known.
    pub fn load_textures_for(&mut self, data_dir: &Path, level: &str, name: u32) {
        if self.textures.contains_key(&name) {
            return;
        }
        let path = data_dir.join(format!("{level}.tgz"));
        if let Ok(ar) = Archive::open(&path, |n| n.starts_with("textures-")) {
            let _ = self.load_textures(&ar, level, false);
            self.pending_texture_archives.retain(|p| *p != path);
        }
    }

    /// RGBA8 of a texture's top level; squad skins live in every level archive rather than
    /// common, so missing textures are searched for in level archives (texture files only) on
    /// demand. Reloaded's own derived portraits (`character_class::DERIVED_FACES`) aren't in the data:
    /// each is made here from its source face, the Red Hand's from the Terrorist's (#400,
    /// `red_hand_face`), the three mutants' from the shared mutant face (#401, `mutant_face`) and
    /// the Feral Meancast's cut from the select picture `feral_meancast.tga` (`feral_meancast_face`):
    /// Reloaded's own images, each `face.size` x `face.size` texels (32 x 32, the portraits' box,
    /// whatever the source's size). And Reloaded's own derived pictures (#795,
    /// `character_class::derived_picture`): the Red Hand's select picture from the cut Terrorist's
    /// (`red_hand_picture`), and each of Reloaded's squads' pictures but the Kingman Posse's from its
    /// members' select pictures (`group_picture`, 128 x 128; a member's picture the data lacks is
    /// left out of it).
    pub fn texture_rgba(&mut self, name: u32) -> Option<(u32, u32, Vec<u8>)> {
        if let Some(face) = super::character_class::derived_face(name) {
            let (w, _, px) = self.texture_rgba(h(face.source))?;
            return Some((face.size, face.size, (face.make)(&px, w as usize)));
        }
        match super::character_class::derived_picture(name) {
            Some(super::character_class::DerivedPicture::RedHand(source)) => {
                let (w, hh, px) = self.texture_rgba(source)?;
                return Some((w, hh, super::character_class::red_hand_picture(&px, w as usize)));
            }
            Some(super::character_class::DerivedPicture::Group(members)) => {
                let pictures: Vec<_> = members.iter().map(|&m| self.texture_rgba(m)).collect();
                if pictures.iter().all(Option::is_none) {
                    return None;
                }
                let n = super::character_class::GROUP_SIZE as u32;
                return Some((n, n, super::character_class::group_picture(&pictures)));
            }
            None => {}
        }
        let t = self.texture_entry(name)?;
        texture::decode(&t.info, &t.blob).map(|px| (t.info.w, t.info.h, px))
    }

    /// A texture's whole mip chain as its archive ships it (`texture::decode_mips`), searched for
    /// as `texture_rgba` does: what the world's textures are drawn with (`scene::mip_image`).
    /// The HUD and the menus keep `texture_rgba`'s top level.
    pub fn texture_mips(&mut self, name: u32) -> Option<texture::Mips> {
        let t = self.texture_entry(name)?;
        texture::decode_mips(&t.info, &t.blob)
    }

    /// A P8 bump map's mip chain with each texel's index looked up in the normal palette
    /// (`normal_palette`): R G B the normal's x, y, z (0-255 for -1 to 1), as the console's texture
    /// unit hands the sampled normal to the combiners (`2 t - 1` in pixel shaders 0x1a / 0x1b).
    /// Each level is the archive's own (the tutorial's bump maps ship 9). None for a texture of
    /// another format, or without the palette (no default.xbe).
    pub fn bump_mips(&mut self, name: u32) -> Option<texture::Mips> {
        let palette = self.normal_palette.clone()?;
        let t = self.texture_entry(name)?;
        if t.info.fmt != texture::P8 {
            return None;
        }
        let mut mips = texture::decode_mips(&t.info, &t.blob)?;
        // (decode_level gives a P8 texel's index as grey)
        mips.map_texels(|p| p.copy_from_slice(&palette[p[0] as usize]));
        Some(mips)
    }

    /// Where a texture comes from, searched for as `texture_rgba` does: the archive whose library
    /// holds it ("common", the level's name, "mp_common/<library>" for a match's, or the archive
    /// the name-ordered search found it in) and a fingerprint of its bytes (FNV-1a over its data
    /// in the .tex), equal for equal copies: what tells the squad's five outfits apart (#284;
    /// BF_TEX_LOG, bf_level).
    pub fn texture_origin(&mut self, name: u32) -> Option<(String, u32)> {
        let t = self.texture_entry(name)?;
        Some((t.archive.to_string(), texture_fingerprint(t)))
    }

    /// A texture's index entry and its library's data: the loaded libraries' (common's, the
    /// played level's, a match's), else the pending archives searched in name order until one
    /// holds it.
    ///
    /// Test hook: BF_TEX_LOG=1 prints each name the first time it is asked for after the
    /// libraries change (`load_level`, `load_match_textures`): `tex h_<name> <- <archive>
    /// (<common | library | search>) bytes <fingerprint>`, or `missing`.
    fn texture_entry(&mut self, name: u32) -> Option<&LoadedTexture> {
        while !self.textures.contains_key(&name) && !self.pending_texture_archives.is_empty() {
            let p = self.pending_texture_archives.remove(0);
            if let Ok(ar) = Archive::open(&p, |n| n.starts_with("textures-")) {
                let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("?").to_string();
                let _ = self.load_textures(&ar, &stem, false);
            }
        }
        if self.texture_log.as_mut().is_some_and(|logged| logged.insert(name)) {
            match self.textures.get(&name) {
                Some(t) => {
                    let how = if &*t.archive == COMMON { "common" }
                        else if self.texture_libraries.contains(&t.archive) { "library" } else { "search" };
                    println!("tex h_{name:08x} <- {} ({how}) bytes {:08x}", t.archive, texture_fingerprint(t));
                }
                None => println!("tex h_{name:08x} missing"),
            }
        }
        self.textures.get(&name)
    }

    /// A material's colour texture: its "color" parameter, or for shaders without one their
    /// numbered textures: the animated liquid (h_f124a774: sdm_m03's toxic river) shows
    /// "texture-1" over a dark reflection map in "texture-0"; the water (h_0f8904b9) and others
    /// "texture-0"; the self-lit shader (skies) its h_e01baa40.
    pub fn material_texture(&self, material: u32) -> Option<u32> {
        let t = self.materials.get(&material)?;
        let numbered = if self.material_type(material) == LIQUID_SHADER { ["texture-1", "texture-0"] } else { ["texture-0", "texture-1"] };
        let named = |k: u32| t.get(&k).copied().filter(|&x| x != 0 && x != h(""));
        named(h("color")).or_else(|| numbered.iter().find_map(|n| named(h(n)))).or_else(|| named(GLOW_TEXTURE))
    }

    /// The shader type that renders a material (e.g. h_02dca948: alpha-tested foliage, fences).
    pub fn material_type(&self, material: u32) -> u32 {
        self.material_types.get(&material).copied().unwrap_or(0)
    }

    /// Whether the loaded levels define a material at all (some placeholder meshes name one
    /// that no level has: the game draws nothing).
    pub fn has_material(&self, material: u32) -> bool {
        self.materials.contains_key(&material)
    }

    /// A material constant's values (e.g. H_WRAP_ALPHA, or a glow colour h_e01baa40).
    pub fn material_constant(&self, material: u32, param: u32) -> Option<&[f32]> {
        self.material_constants.get(&material)?.get(&param).map(|v| v.as_slice())
    }

    /// A material's alpha (cut-out) texture, if it names one.
    pub fn material_alpha_texture(&self, material: u32) -> Option<u32> {
        self.materials.get(&material)?.get(&h("alpha")).copied().filter(|&t| t != 0 && t != h(""))
    }

    /// A material's texture for a parameter (e.g. a terrain layer's "alpha" mask).
    /// How a material samples one of its textures past the texture's edges (see `Address`).
    pub fn texture_address(&self, material: u32, texture: u32) -> [Address; 2] {
        self.material_address.get(&material).and_then(|a| a.get(&texture)).copied().unwrap_or_default()
    }

    pub fn material_param_texture(&self, material: u32, param: u32) -> Option<u32> {
        self.materials.get(&material)?.get(&param).copied().filter(|&t| t != 0 && t != h(""))
    }

    /// Specular settings of a skin material (BF_CS_rt "Color-Specular"). The parameter names are
    /// hashed; from their values they read as specular colour (h_16e7f952), level (h_e1664805,
    /// 0.2-0.5) and glossiness (h_e7604658, 0.1-1.0). None if the material has no specular.
    pub fn material_specular(&self, material: u32) -> Option<Specular> {
        let c = self.material_constants.get(&material)?;
        let level = *c.get(&0xE166_4805)?.first()?;
        let gloss = c.get(&0xE760_4658).and_then(|v| v.first().copied()).unwrap_or(0.3);
        let tint = c.get(&0x16E7_F952).cloned().unwrap_or_default();
        let tint = match tint.len() {
            0 => [1.0; 3],
            1 | 2 => [tint[0]; 3],
            _ => [tint[0], tint[1], tint[2]],
        };
        Some(Specular { tint, level, gloss })
    }

    /// An animation's events: (time, event name hash), e.g. 0xE2A3FFF9 "drop_weapon". Stored as
    /// f32 time + u32 hash per event; every clip starts with 0xFAEA99C9 and ends with 0x03670002.
    pub fn events(&self, channel: u32) -> Vec<(f32, u32)> {
        let Some(c) = self.channels.get(&channel) else { return vec![] };
        let Some(d) = c.blob.get(c.offset..c.offset + c.size) else { return vec![] };
        d.chunks_exact(8).map(|e| (f32::from_le_bytes(e[..4].try_into().unwrap()), u32::from_le_bytes(e[4..].try_into().unwrap()))).collect()
    }

    pub(crate) fn archetype(&self, name: u32) -> Option<(&Element, &Arc<Vec<u8>>)> {
        self.objects.iter().find_map(|(root, ivd)| {
            root.children_named(h("archetype-library"))
                .flat_map(|lib| lib.children_named(h("archetype")))
                .find(|a| hash_of(a.attr(h("name"))) == name)
                .map(|a| (a, ivd))
        })
    }

    pub(crate) fn mesh(&self, name: u32) -> Option<(&Element, &Arc<Vec<u8>>)> {
        self.objects.iter().find_map(|(root, ivd)| {
            root.children_named(h("mesh-library"))
                .flat_map(|lib| lib.children_named(h("mesh")))
                .find(|m| hash_of(m.attr(h("name"))) == name)
                .map(|m| (m, ivd))
        })
    }
}

pub struct Specular {
    pub tint: [f32; 3],
    pub level: f32,
    pub gloss: f32,
}

/// One draw of a mesh: a `<geoset>` record's vertices (position, normal, uv and, for a skinned one, the
/// bones and weights of each: `read_geoset`), its triangles as a list of indices into them, and the
/// material it wears. A character, a gun and a level piece are lists of them. Clone: the editor's
/// thumbnails hand an object's geosets to a thread (#522).
#[derive(Clone)]
pub struct Geoset {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub joints: Vec<[u16; 4]>,
    pub weights: Vec<[f32; 4]>,
    pub indices: Vec<u32>,
    pub material: u32,
    /// its `<geoset h_f89cd77d>` (the geoset's attribute handler 0x23ef60 keeps it at its
    /// record's +0x28): lit by the level's indoor light pair when its object's light-usage is
    /// LU_GEOSET (the wrapper material's draw 0x9f3c0 reads `[[item+0x2c]+0x28]`, 0x9f41c), else by
    /// the outdoor pair. A building's inner faces have it (the tutorial: 59 of its 702 geosets, on
    /// 16 meshes, 11 of them with outdoor geosets too); false for what isn't a level mesh
    pub indoor: bool,
    /// A terrain vertex's tangent frame (TERRAIN_FRAME): the unit quaternion (x, y, z, w) that
    /// turns world directions into the frame its bump map's normals are given in, one per
    /// vertex; empty for every other mesh.
    pub frames: Vec<[f32; 4]>,
}

pub struct Character {
    pub bones: Vec<u32>,
    pub parent: Vec<Option<usize>>,
    /// bind pose: bone -> model, row-vector form (v_model = v_local * rows + pos)
    pub bind_rows: Vec<Mat3>,
    pub bind_pos: Vec<Vec3>,
    pub parent_point: Vec<Vec3>,
    pub child_point: Vec<Vec3>,
    /// inverse bind matrices in column form, exactly as stored (local = R v + t)
    pub inverse_bind: Vec<Mat4>,
    pub geosets: Vec<Geoset>,
    pub anims: Vec<AnimDef>,
    /// '<name>face' set (or the type's `<face viseme-file>`): the face clips, one pose each
    /// (`Sc_<viseme>`) and the blink
    pub face_anims: Vec<AnimDef>,
    /// the face clip a viewer shows by default: `Sc_base`, the game's rest pose (None without a
    /// face set). The demo doesn't layer a face clip: it drives the face bones from `face`
    pub default_face: Option<usize>,
    /// its face table (`face::FaceTable`: the face bones, the base pose, the 22 viseme poses and
    /// the blink), None for a model without a face set (the Shrikes and hounds)
    pub face: Option<super::face::FaceTable>,
    /// hardpoints of the bones' part archetypes: name -> (bone, hardpoint in the bone's frame)
    pub hardpoints: HashMap<u32, (usize, Hardpoint)>,
    /// per bone, its part archetype's collision surface (`<h_f3f067ad h_051ac63e>`, in
    /// objects-*.ipn): triangles in the bone's own frame, empty for a part without one. On the
    /// squad's models exactly the eleven bones of the motion set's `<collision>` list have one
    /// (Bip01, Spine2, Head, thighs, calves, upper arms, forearms): the bodies FUN_00114010
    /// makes a character's hit parts of (FUN_00114d00 builds each from the part's node), which
    /// a shot strikes (FUN_00115000 gives the part's bone). Shared, for the parts held as posed
    /// each frame for the AI's muzzle corridors (play_damage.rs `HeldParts`, #923)
    pub part_collision: Arc<Vec<Vec<[Vec3; 3]>>>,
    /// per bone, its part's collision surface's mass centre in the bone's frame (the .ipn compact
    /// surface's header, `collision::mass_centre`), None for a part without one: a ragdoll's
    /// hit-part body turns about it, as Ipion puts a body's core there (#259)
    pub part_mass_centre: Vec<Option<Vec3>>,
    /// per bone, its part archetype's bounding sphere (`bounding_sphere`: the centre in the bone's
    /// own frame), None for a part without one (radius 0 in the data): what the liquid's splash
    /// takes (FUN_00221af0: its ray from the sphere's top, 2r down; a radius of at least the
    /// liquid's h_e12e7b9d splashes big). The squad's eleven hit parts are 0.14-0.45 m
    /// (todo/146-liquids answer-spec Q5)
    pub part_spheres: Vec<Option<(Vec3, f32)>>,
    /// its bounding sphere in the model's frame (centre, radius): the union (FUN_002364a0, the
    /// smallest sphere round both) of its skin mesh's geosets' spheres, each `<geoset
    /// h_1ab09530>` radius round its `<h_e99750a9>` centre (the e34 Shrike Heavy's 1.24 m). The
    /// game's object sphere (FUN_00022bc0 -> FUN_00236670) is the union of the model's pieces',
    /// the posed bones' parts' too (not added: the skin's dominates). None without them
    pub bounds: Option<(Vec3, f32)>,
}

/// FUN_002364a0: the smallest sphere round sphere `a` and sphere `b` (centre, radius).
pub fn sphere_union(a: (Vec3, f32), b: (Vec3, f32)) -> (Vec3, f32) {
    let d = a.0.distance(b.0);
    if (b.1 - a.1).abs() < d {
        let k = (b.1 - a.1) / d;
        ((a.0 + b.0 + (b.0 - a.0) * k) * 0.5, (d + a.1 + b.1) * 0.5)
    } else if a.1 < b.1 {
        b
    } else {
        a
    }
}

/// Rows-convention rotation (child rows = L * parent rows) -> quaternion of the column matrix L^T.
fn quat_of_rows(l: Mat3) -> Quat {
    Quat::from_mat3(&l.transpose()).normalize()
}

/// glam Mat3 from row-major values interpreted as row vectors.
fn rows(v: &[f32]) -> Mat3 {
    Mat3::from_cols(Vec3::new(v[0], v[3], v[6]), Vec3::new(v[1], v[4], v[7]), Vec3::new(v[2], v[5], v[8]))
}

impl Character {
    /// A character by its motion set's stem (`Game::characters`: "brutus", the first definition
    /// with that motion set): its mesh, the animation set of its name and the face set
    /// `<name>face`, with the face settings of the type of that name. Right for the squad, whose
    /// motion sets name their own sets; the other types load with `load_type`.
    pub fn load(game: &Game, name: &str, lod: usize) -> Result<Self, String> {
        let &(_, compound) = game.characters.iter().find(|(n, _)| n == name)
            .ok_or_else(|| format!("unknown character {name}"))?;
        let face = game.character_types.get(&h(name)).map(|t| t.face.clone()).unwrap_or_default();
        Self::load_model(game, compound, h(name), h(&format!("{name}face")), &face, lod)
    }

    /// A character type's model (#128): its mesh (`<base mesh-name>`), the animation set its
    /// motion set names (animation-set-name: the type's +0xcc, FUN_00131a10; ms_feral_colonist
    /// plays brutus, ms_dm_lf lf, ...) and its `<face viseme-file>` set and settings (none for
    /// Shrikes and hounds). For the squad this is what `load` gives (BF_DUMP_TYPES checks it).
    pub fn load_type(game: &Game, t: &CharacterType, lod: usize) -> Result<Self, String> {
        let anims = game.motion_sets.get(&t.motion_set).map_or(0, |m| m.anim_set);
        Self::load_model(game, t.mesh, anims, t.face_set, &t.face, lod)
    }

    /// A character model: the compound archetype `compound` (its PARTs the skeleton, its LOD
    /// meshes the skin), with the clips of animation set `anim_set` and the face clips of set
    /// `face_set` (0: none), the face table built from them with `face`'s settings.
    fn load_model(game: &Game, compound: u32, anim_set: u32, face_set: u32, face: &FaceParams, lod: usize) -> Result<Self, String> {
        let (arch, _) = game.archetype(compound).ok_or("compound archetype not found")?;
        let all = arch.walk();

        // skeleton
        let parts: Vec<(u32, u32)> = all.iter().filter(|e| e.name == h("PART"))
            .map(|p| (hash_of(p.attr(h("part-name"))), hash_of(p.attr(h("archetype-name"))))).collect();
        let bones: Vec<u32> = parts.iter().map(|p| p.0).collect();
        let index: HashMap<u32, usize> = bones.iter().enumerate().map(|(i, b)| (*b, i)).collect();
        let (mut bind_rows, mut bind_pos, mut inverse_bind) = (vec![], vec![], vec![]);
        let mut hardpoints = HashMap::new();
        let mut part_collision = vec![];
        let mut part_mass_centre = vec![];
        let mut part_spheres = vec![];
        for (bi, &(_, an)) in parts.iter().enumerate() {
            let (pa, _) = game.archetype(an).ok_or("part archetype not found")?;
            for (k, hp) in weapon::parse_hardpoints(pa) {
                hardpoints.entry(k).or_insert((bi, hp));
            }
            part_collision.push(game.archetype_physics(an).map(|s| game.collision(s).into_iter().map(|(t, _)| t).collect()).unwrap_or_default());
            part_mass_centre.push(game.archetype_physics(an).and_then(|s| game.collision_mass_centre(s)));
            part_spheres.push(bounding_sphere(pa));
            let v = pa.child(H_INVBIND).and_then(|e| e.text.as_ref()).map(|t| t.floats()).unwrap_or_default();
            if v.len() < 12 {
                return Err("bad part matrix".into());
            }
            // stored: local = R v + t, R row-major (column-vector form)
            let r_col = Mat3::from_cols(Vec3::new(v[0], v[3], v[6]), Vec3::new(v[1], v[4], v[7]), Vec3::new(v[2], v[5], v[8]));
            let t = Vec3::new(v[9], v[10], v[11]);
            inverse_bind.push(Mat4::from_cols(r_col.x_axis.extend(0.0), r_col.y_axis.extend(0.0), r_col.z_axis.extend(0.0), t.extend(1.0)));
            let rr = rows(&v[..9]);                 // the same numbers as a rows matrix
            bind_rows.push(rr);
            bind_pos.push(-row_mul(t, rr));         // bone origin in the model: -t @ R
        }
        let n = bones.len();
        let (mut parent, mut parent_point, mut child_point) = (vec![None; n], vec![Vec3::ZERO; n], vec![Vec3::ZERO; n]);
        for j in all.iter().filter(|e| e.name == H_JOINT) {
            let c = *index.get(&hash_of(j.attr(h("child-part")))).ok_or("joint child")?;
            parent[c] = index.get(&hash_of(j.attr(h("parent-part")))).copied();
            if let Some(d) = j.children.first() {
                let vec3 = |name: &str| d.child(h(name)).and_then(|e| e.text.as_ref()).map(|t| t.floats())
                    .filter(|f| f.len() >= 3).map(|f| Vec3::new(f[0], f[1], f[2])).unwrap_or(Vec3::ZERO);
                parent_point[c] = vec3("parent-point");
                child_point[c] = vec3("child-point");
            }
        }
        // Free face joints (brows, cheeks, nose, lids...) store both points as zero; their
        // offset comes from the bind matrices. Left at zero they collapse onto the head bone
        // whenever no face channel moves them, which caves in the forehead.
        for c in 0..n {
            if let Some(p) = parent[c] {
                if parent_point[c] == Vec3::ZERO && child_point[c] == Vec3::ZERO {
                    parent_point[c] = row_mul(bind_pos[c] - bind_pos[p], bind_rows[p].transpose());
                }
            }
        }

        // mesh (LOD)
        let lods: Vec<u32> = all.iter().filter(|e| e.name == h("mesh"))
            .filter_map(|e| e.attr(h("mesh-name")).and_then(|v| v.as_hash())).collect();
        let lod_name = *lods.get(lod.min(lods.len().saturating_sub(1))).ok_or("no skin mesh")?;
        let (mesh, ivd) = game.mesh(lod_name).ok_or("skin mesh not found")?;
        let palettes: Vec<Vec<usize>> = mesh.children_named(H_PALETTE)
            .map(|p| p.children.first().and_then(|e| e.text.as_ref()).map(|t| t.ints().into_iter().map(|x| x as usize).collect()).unwrap_or_default())
            .collect();
        let mut geosets = vec![];
        let mut rigid = vec![];
        let mut bounds: Option<(Vec3, f32)> = None;
        for g in mesh.walk().into_iter().filter(|e| e.name == h("geoset")) {
            let rec = g.walk().into_iter().find(|e| e.name == H_DRAW).ok_or("geoset without draw record")?;
            let (gs, is_rigid) = read_geoset(rec, ivd, &palettes, hash_of(g.attr(h("material-name"))))?;
            rigid.push(is_rigid);
            geosets.push(gs);
            // its bounding sphere: <geoset h_1ab09530=radius><h_e99750a9>centre</h_e99750a9>
            let radius = g.attr(H_GEOSET_RADIUS).and_then(|v| v.as_f32());
            let centre = g.child(H_GEOSET_CENTRE).and_then(|e| e.text.as_ref()).map(|t| t.floats()).filter(|f| f.len() >= 3)
                .map(|f| Vec3::new(f[0], f[1], f[2]));
            if let (Some(r), Some(c)) = (radius.filter(|&r| r > 0.0), centre) {
                bounds = Some(bounds.map_or((c, r), |b| sphere_union(b, (c, r))));
            }
        }
        attach_rigid(&mut geosets, &rigid);

        let copy = |set: u32| -> Vec<AnimDef> {
            game.anim_sets.get(&set).map(|a| a.iter().map(|d| AnimDef {
                name: d.name, duration: d.duration, targets: d.targets.clone(), event_channel: d.event_channel, root_height: d.root_height,
                move_speed: d.move_speed }).collect()).unwrap_or_default()
        };
        let anims = copy(anim_set);
        let face_anims = if face_set == 0 { vec![] } else { copy(face_set) };
        let default_face = face_anims.iter().position(|a| a.name == SC_BASE)
            .or(if face_anims.is_empty() { None } else { Some(0) });
        let face = FaceTable::build(game, &bones, &face_anims, face);
        Ok(Character { bones, parent, bind_rows, bind_pos, parent_point, child_point,
                       inverse_bind, geosets, anims, face_anims, default_face, face, hardpoints, part_collision: Arc::new(part_collision), part_mass_centre, part_spheres, bounds })
    }

    /// Index of the animation whose (hashed) name is `script`, e.g. "Sc_w1_run".
    pub fn anim_by_name(&self, script: &str) -> Option<usize> {
        let target = h(script);
        self.anims.iter().position(|a| a.name == target)
    }

    /// Local transform (rotation, translation) of every bone at bind.
    pub fn bind_local(&self) -> Vec<(Quat, Vec3)> {
        (0..self.bones.len()).map(|i| match self.parent[i] {
            None => (quat_of_rows(self.bind_rows[i]), self.bind_pos[i]),
            Some(p) => {
                let l = self.bind_rows[i] * self.bind_rows[p].transpose();   // rows: child = L * parent
                (quat_of_rows(l), self.parent_point[i] - row_mul(self.child_point[i], l))
            }
        }).collect()
    }

    /// Local transforms at time t of animation `anim`, with face clip `face` (looping on its
    /// own clock `face_t`) layered over the face bones. Bones without a channel keep bind. The
    /// viewer layers a face clip to look at it; the demo doesn't (the game's body clips never
    /// move the face bones, so it passes None and `face::FaceTable` writes them).
    pub fn pose(&self, game: &Game, anim: usize, t: f32, face: Option<usize>, face_t: f32) -> Vec<(Quat, Vec3)> {
        let mut local = self.bind_local();
        let index: HashMap<u32, usize> = self.bones.iter().enumerate().map(|(i, b)| (*b, i)).collect();
        let mut apply = |a: &AnimDef, time: f32, skip_root: bool| {
            for &(bone, ch) in &a.targets {
                let (Some(&bi), Some(c)) = (index.get(&bone), game.channels.get(&ch)) else { continue };
                if skip_root && self.parent[bi].is_none() {
                    continue;
                }
                let (q, v) = sample(c, time);
                if let Some(q) = q {
                    local[bi].0 = q;
                }
                if let Some(v) = v {
                    local[bi].1 = v;
                }
            }
        };
        if let Some(a) = self.anims.get(anim) {
            apply(a, t, false);
        }
        if let Some(f) = face.and_then(|i| self.face_anims.get(i)) {
            // a viseme is a two-key 0.03 s pose and `Sc_base` one key over no time, not
            // animations: looping them would flip the mouth between the keys ~30 times a second,
            // so hold the first key (the one the game's face table reads)
            let ft = if f.duration < STATIC_FACE { 0.0 } else { face_t % f.duration.max(1e-6) };
            apply(f, ft, true);
        }
        local
    }

    /// World (model-space) transforms from local ones.
    pub fn world(&self, local: &[(Quat, Vec3)]) -> Vec<Mat4> {
        let mut w: Vec<Mat4> = Vec::with_capacity(local.len());
        for (i, (q, t)) in local.iter().enumerate() {
            let m = Mat4::from_rotation_translation(*q, *t);
            w.push(match self.parent[i] { Some(p) => w[p] * m, None => m });
        }
        w
    }
}

/// Row vector times a rows-convention matrix: v @ R.
fn row_mul(v: Vec3, r: Mat3) -> Vec3 {
    // `r` holds the rows matrix as a normal math matrix, so v @ R == R^T v
    r.transpose() * v
}

pub(crate) fn read_geoset(rec: &Element, ivd: &[u8], palettes: &[Vec<usize>], material: u32) -> Result<(Geoset, bool), String> {
    let cnt = int_of(rec, 0x0FDF_830E) as u64;
    let ioff = int_of(rec, 0xFBB8_81DA) as usize;
    let nv = int_of(rec, 0x0C36_8BC2) as usize;
    let vb = int_of(rec, 0x0CDF_FA25) as usize;
    let pal = int_of(rec, 0x0BDC_6E74);
    // vertex layouts: 32 bytes (position, packed normal, uv, 4 weights, 4 palette slots), the
    // static 24-byte one (h_1fe75072: no skin data), or terrain (h_ef44f398, see TERRAIN_*)
    let vtype = hash_of(rec.attr(h("vertex-type")));
    let terrain = vtype == TERRAIN_VERTEX;
    let stride = if vtype == 0x1FE7_5072 { 24 } else { 32 };
    let max_w = if stride == 24 || terrain { 0 } else { int_of(rec, 0xE80D_AE68) };
    let rd32 = |o: usize| u32::from_le_bytes(ivd[o..o + 4].try_into().unwrap());

    let (is_list, idx): (bool, Vec<u32>) = if cnt >> 16 != 0 {
        // NV2A push buffer: SET_BEGIN_END(prim) ARRAY_ELEMENT16/32 ... SET_BEGIN_END(0)
        let (mut o, mut prim, mut idx) = (ioff, 0u32, vec![]);
        loop {
            let v = rd32(o);
            o += 4;
            let (count, method) = (((v >> 18) & 0x7FF) as usize, v & 0x1FFC);
            let args: Vec<u32> = (0..count).map(|i| rd32(o + 4 * i)).collect();
            o += 4 * count;
            match method {
                0x17FC if args.first() == Some(&0) => break,
                0x17FC => prim = args[0],
                0x1800 => args.iter().for_each(|a| { idx.push(a & 0xFFFF); idx.push(a >> 16); }),
                0x1808 => idx.extend(args),
                _ => {}
            }
        }
        (prim == 5, idx)
    } else {
        let n = (cnt & 0xFFFF) as usize;
        (hash_of(rec.attr(0x1A7E_EC9F)) == LIST_PRIM,
         (0..n).map(|i| u16::from_le_bytes([ivd[ioff + 2 * i], ivd[ioff + 2 * i + 1]]) as u32).collect())
    };
    let mut indices = vec![];
    if is_list {
        indices.extend_from_slice(&idx[..idx.len() / 3 * 3]);
    } else {
        for i in 0..idx.len().saturating_sub(2) {
            let (a, b, c) = (idx[i], idx[i + 1], idx[i + 2]);
            if a != b && b != c && a != c {
                if i % 2 == 0 { indices.extend([a, b, c]) } else { indices.extend([b, a, c]) }
            }
        }
    }

    let palette = palettes.get(pal.max(0) as usize).cloned().unwrap_or_default();
    let mut g = Geoset { positions: vec![], normals: vec![], uvs: vec![], joints: vec![], weights: vec![], indices, material, indoor: false,
                         frames: vec![] };
    let f32at = |o: usize| f32::from_le_bytes(ivd[o..o + 4].try_into().unwrap());
    let sx = |x: u32, bits: u32| { let x = x as i32; if x >= 1 << (bits - 1) { x - (1 << bits) } else { x } };
    for i in 0..nv {
        let o = vb + i * stride;
        if terrain {
            // SHORT2 a, b: |a| = row * 65 + column on the 2 m grid, signs give x / z, |b| the
            // height in 1/16 m; then a packed normal and the colour layer's uv
            let a = i16::from_le_bytes([ivd[o], ivd[o + 1]]) as i32;
            let b = i16::from_le_bytes([ivd[o + 2], ivd[o + 3]]) as i32;
            let (row, col) = (a.unsigned_abs() / TERRAIN_ROW, a.unsigned_abs() % TERRAIN_ROW);
            let sign = |v: i32| if v >= 0 { 1.0 } else { -1.0 };
            g.positions.push([sign(a) * col as f32 * TERRAIN_CELL, b.unsigned_abs() as f32 * TERRAIN_HEIGHT,
                              sign(b) * row as f32 * TERRAIN_CELL]);
            let p = rd32(o + 4);
            let n = Vec3::new(sx(p & 0x7FF, 11) as f32 / 1023.0, sx((p >> 11) & 0x7FF, 11) as f32 / 1023.0,
                              sx((p >> 22) & 0x3FF, 10) as f32 / 511.0).normalize_or_zero();
            g.normals.push(n.into());
            g.uvs.push([f32at(o + 8), f32at(o + 12)]);
            g.joints.push([0; 4]);
            g.weights.push([1.0, 0.0, 0.0, 0.0]);
            // the tangent frame (TERRAIN_FRAME): v11's NORMSHORT3 the quaternion's x, y, z, v12.x's
            // byte its w as 1 - 2 b / 255
            let s = |k: usize| i16::from_le_bytes([ivd[o + k], ivd[o + k + 1]]) as f32 / 32767.0;
            let w = 1.0 - 2.0 * ivd[o + TERRAIN_FRAME_W] as f32 / 255.0;
            let q = Quat::from_xyzw(s(TERRAIN_FRAME), s(TERRAIN_FRAME + 2), s(TERRAIN_FRAME + 4), w).normalize();
            g.frames.push(q.to_array());
            continue;
        }
        g.positions.push([f32at(o), f32at(o + 4), f32at(o + 8)]);
        let p = rd32(o + 12);   // NORMPACKED3: 11/11/10-bit signed
        let n = Vec3::new(sx(p & 0x7FF, 11) as f32 / 1023.0, sx((p >> 11) & 0x7FF, 11) as f32 / 1023.0,
                          sx((p >> 22) & 0x3FF, 10) as f32 / 511.0).normalize_or_zero();
        g.normals.push(n.into());
        g.uvs.push([f32at(o + 16), f32at(o + 20)]);
        let mut j = [0u16; 4];
        let mut w = [0f32; 4];
        if max_w > 0 {
            for k in 0..4 {
                w[k] = ivd[o + 24 + k] as f32 / 255.0;
                let slot = (ivd[o + 28 + k] as i32 - 1) / 5;
                j[k] = if w[k] > 0.0 { palette.get(slot.max(0) as usize).copied().unwrap_or(0) as u16 } else { 0 };
            }
            let s: f32 = w.iter().sum();
            if s > 0.0 { w.iter_mut().for_each(|x| *x /= s) } else { w[0] = 1.0 }
        } else {
            w[0] = 1.0;
        }
        g.joints.push(j);
        g.weights.push(w);
    }
    Ok((g, max_w == 0))
}

/// Rigid geosets (hair, helmets) carry no bone data: attach each to the bone dominating the
/// nearest skinned vertices (majority vote), as char_render.py does. The nearest vertex of each is
/// found through a grid (`NearestGrid`: the scan of every skinned vertex it replaced took 5 to 15
/// ms on the female skeletons' models, 90 and 94 bones with rigid hair and gear, the whole of the
/// editor thumbnails' longest frames, #522; the grid takes 0.4 to 1.2 ms there and 0.15 ms on
/// average over the NPC tool's character types), and is the same vertex (a test build checks every
/// query against the scan: `every_character_type_attaches_as_the_scan_did`).
fn attach_rigid(geosets: &mut [Geoset], rigid: &[bool]) {
    let mut pts: Vec<(Vec3, u16)> = vec![];
    for (g, r) in geosets.iter().zip(rigid) {
        if !r {
            for i in 0..g.positions.len() {
                let k = (0..4).max_by(|&a, &b| g.weights[i][a].total_cmp(&g.weights[i][b])).unwrap();
                pts.push((Vec3::from(g.positions[i]), g.joints[i][k]));
            }
        }
    }
    if pts.is_empty() {
        return;
    }
    let grid = NearestGrid::new(&pts);
    for (g, r) in geosets.iter_mut().zip(rigid) {
        if !r {
            continue;
        }
        let mut votes: HashMap<u16, usize> = HashMap::new();
        for p in &g.positions {
            let p = Vec3::from(*p);
            let at = grid.nearest(p);
            // (a test build checks each query against the scan the grid replaced, over every character
            // type of the data: `every_character_type_attaches_as_the_scan_did`)
            #[cfg(test)]
            {
                assert_eq!(at, scan_nearest(&pts, p), "the grid's nearest vertex to {p:?} isn't the scan's");
                ATTACH_CHECKED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            *votes.entry(pts[at].1).or_default() += 1;
        }
        // (a tie goes to the lower bone: the map's order is another in every process, #240)
        let bone = votes.into_iter().max_by_key(|&(b, c)| (c, std::cmp::Reverse(b))).map(|(b, _)| b).unwrap_or(0);
        g.joints.iter_mut().for_each(|j| *j = [bone, 0, 0, 0]);
        g.weights.iter_mut().for_each(|w| *w = [1.0, 0.0, 0.0, 0.0]);
    }
}

/// The scan `NearestGrid::nearest` replaced: the first point of the least squared distance, compared
/// with `total_cmp`. A test build's `attach_rigid` checks every query against it.
#[cfg(test)]
fn scan_nearest(points: &[(Vec3, u16)], p: Vec3) -> usize {
    let best = points.iter().enumerate().min_by(|a, b| a.1 .0.distance_squared(p).total_cmp(&b.1 .0.distance_squared(p)));
    best.map_or(0, |b| b.0)
}

/// How many queries a test build's `attach_rigid` has checked against `scan_nearest`.
#[cfg(test)]
static ATTACH_CHECKED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// A uniform grid over a set of points, for the nearest of them to a query point: `nearest` gives the
/// index `points.iter().min_by(distance_squared)` gives (the first of the points that share the
/// least squared distance, compared with `total_cmp`), so a vote taken through it comes out as one
/// taken by scanning them all. The cells are cubes holding two or three points on average; a query
/// looks at the cell it falls in, then the cells round it in rings, until what's left of the grid
/// is farther than the best point found (or it has gone `MAX_RING` rings out, where it scans them
/// all).
struct NearestGrid<'a> {
    points: &'a [(Vec3, u16)],
    /// the corner of the first cell, and the cells' side
    lo: Vec3,
    cell: f32,
    /// how many cells there are along each axis
    dims: [i64; 3],
    /// the largest coordinate of the points' box plus its longest side: what the rounding of a cell's
    /// edge, and of the cell a point is put in, scales with (`nearest`'s slack)
    reach: f32,
    /// the points of cell `c` are `items[start[c]..start[c + 1]]`, by index into `points`, and
    /// `sorted[j]` is where `items[j]` is, so a cell's points lie together in memory (a query is
    /// mostly the reading of them)
    start: Vec<u32>,
    items: Vec<u32>,
    sorted: Vec<Vec3>,
    /// a point isn't finite, or the box is too wide to measure: every query scans them all, as nothing
    /// about distances holds
    scan: bool,
}

impl<'a> NearestGrid<'a> {
    /// The most cells along an axis (a thin set of points would give a very fine grid).
    const MAX_DIM: i64 = 128;
    /// How many rings a query looks through before it scans every point instead: a point this far
    /// from all the others (a gun held away from the body) would cost more rings than points.
    const MAX_RING: i64 = 8;

    fn new(points: &'a [(Vec3, u16)]) -> Self {
        let (lo, hi) = points.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(p.0), h.max(p.0)));
        let scan = points.iter().any(|p| !p.0.is_finite()) || !(hi - lo).is_finite();
        let extent = if scan { Vec3::ZERO } else { hi - lo };
        let reach = if scan { 0.0 } else { lo.abs().max(hi.abs()).max_element() + extent.max_element() };
        // (the cell: the side that gives about 2.5 points a cell over the box, the box's thin sides
        // taken as no thinner than a hundredth of its longest)
        let longest = extent.max_element();
        let thick = extent.max(Vec3::splat(longest * 0.01));
        let cell = (thick.x * thick.y * thick.z / (points.len() as f32 / 2.5).max(1.0)).cbrt();
        let cell = if cell.is_finite() && cell > 0.0 { cell } else { 1.0 };
        let dims = [extent.x, extent.y, extent.z].map(|e| ((e / cell).floor() as i64).saturating_add(1).clamp(1, Self::MAX_DIM));
        let mut g = NearestGrid { points, lo, cell, dims, reach, start: vec![], items: vec![], sorted: vec![], scan };
        if scan {
            return g;
        }
        let cells = (dims[0] * dims[1] * dims[2]) as usize;
        let of: Vec<usize> = points.iter().map(|p| g.index(g.cell_of(p.0))).collect();
        let mut start = vec![0u32; cells + 1];
        for &c in &of {
            start[c + 1] += 1;
        }
        for c in 0..cells {
            start[c + 1] += start[c];
        }
        let mut fill = start.clone();
        let mut items = vec![0u32; points.len()];
        for (i, &c) in of.iter().enumerate() {
            items[fill[c] as usize] = i as u32;
            fill[c] += 1;
        }
        g.sorted = items.iter().map(|&i| points[i as usize].0).collect();
        g.start = start;
        g.items = items;
        g
    }

    /// The cell a point falls in (one outside the grid in the nearest cell to it).
    fn cell_of(&self, p: Vec3) -> [i64; 3] {
        let d = (p - self.lo) / self.cell;
        let mut c = [0i64; 3];
        for (a, v) in [d.x, d.y, d.z].into_iter().enumerate() {
            c[a] = (v.floor() as i64).clamp(0, self.dims[a] - 1);
        }
        c
    }

    /// The number of a cell, its place in `start`.
    fn index(&self, c: [i64; 3]) -> usize {
        ((c[2] * self.dims[1] + c[1]) * self.dims[0] + c[0]) as usize
    }

    /// `best` (a squared distance and an index) or point `i`, at squared distance `d`, whichever is
    /// nearer, the lower index if they are as near.
    fn nearer(best: Option<(f32, u32)>, d: f32, i: u32) -> Option<(f32, u32)> {
        match best {
            Some((bd, bi)) if bd.total_cmp(&d).then(bi.cmp(&i)).is_lt() => best,
            _ => Some((d, i)),
        }
    }

    /// The index of the point nearest `p`, the first of those at the same distance.
    fn nearest(&self, p: Vec3) -> usize {
        let all = || (0..self.points.len() as u32).fold(None, |best, i| Self::nearer(best, self.points[i as usize].0.distance_squared(p), i)).map_or(0, |b| b.1 as usize);
        if self.scan || !p.is_finite() {
            return all();
        }
        let c = self.cell_of(p);
        // (how far the cells' edges, and the cell each point was put in, can be from where the sums
        // below place them: a few ulps of the largest coordinate in play, which for a model at the
        // origin is nothing and for one a long way off is more than a cell)
        let slack = 4.0 * f32::EPSILON * (self.reach + p.abs().max_element());
        let mut best: Option<(f32, u32)> = None;
        let look = |into: &mut Option<(f32, u32)>, x: i64, y: i64, z: i64| {
            let k = self.index([x, y, z]);
            for j in self.start[k] as usize..self.start[k + 1] as usize {
                *into = Self::nearer(*into, self.sorted[j].distance_squared(p), self.items[j]);
            }
        };
        for ring in 0i64.. {
            if ring > Self::MAX_RING {
                return all();
            }
            // the cells at distance `ring` (in cells, by the longest axis) from the point's: the
            // faces of the cube round it, clipped to the grid
            let (lo, hi) = (c.map(|v| v - ring), c.map(|v| v + ring));
            for z in lo[2].max(0)..=hi[2].min(self.dims[2] - 1) {
                for y in lo[1].max(0)..=hi[1].min(self.dims[1] - 1) {
                    if (z - c[2]).abs() == ring || (y - c[1]).abs() == ring {
                        for x in lo[0].max(0)..=hi[0].min(self.dims[0] - 1) {
                            look(&mut best, x, y, z);
                        }
                    } else {
                        for x in [lo[0], hi[0]] {
                            if (0..self.dims[0]).contains(&x) {
                                look(&mut best, x, y, z);
                            }
                        }
                    }
                }
            }
            // how far the cells not looked at yet are: to the cube's faces, on the sides the grid goes on
            let mut gap = f32::INFINITY;
            for a in 0..3 {
                let at = [p.x, p.y, p.z][a];
                let corner = [self.lo.x, self.lo.y, self.lo.z][a];
                if hi[a] + 1 < self.dims[a] {
                    gap = gap.min(corner + (hi[a] + 1) as f32 * self.cell - at);
                }
                if lo[a] > 0 {
                    gap = gap.min(at - (corner + lo[a] as f32 * self.cell));
                }
            }
            if gap == f32::INFINITY {
                break;
            }
            // (stop when what's left is farther than the best, by more than rounding could make of a
            // tie: the squared distances' 1.0001, and the edges' slack off the gap)
            let gap = gap - slack;
            if let Some((d, _)) = best {
                if gap > 0.0 && gap * gap > d * 1.0001 + 1e-9 {
                    break;
                }
            }
        }
        best.map_or(0, |b| b.1 as usize)
    }
}

fn quat_at(b: &[u8]) -> Quat {
    let c = |i: usize| i16::from_le_bytes([b[2 * i], b[2 * i + 1]]) as f32 / 32767.0;
    let (x, y, z) = (c(0), c(1), c(2));
    Quat::from_xyzw(x, y, z, (1.0 - x * x - y * y - z * z).max(0.0).sqrt())
}

fn vec_at(b: &[u8]) -> Vec3 {
    let c = |i: usize| f32::from_le_bytes(b[4 * i..4 * i + 4].try_into().unwrap());
    Vec3::new(c(0), c(1), c(2))
}

fn nlerp(a: Quat, b: Quat, f: f32) -> Quat {
    let b = if a.dot(b) < 0.0 { -b } else { b };
    Quat::from_vec4(Vec4::from(a).lerp(Vec4::from(b), f)).normalize()
}

/// Sample a channel: (rotation, translation) where present.
pub fn sample(c: &Channel, t: f32) -> (Option<Quat>, Option<Vec3>) {
    let n = c.frames.max(1);
    let per = c.size / n;
    let raw = &c.blob[c.offset..c.offset + c.size];
    let frame = |k: usize| &raw[k * per..(k + 1) * per];
    let (i, j, f, off) = if c.keyed {
        let times: Vec<f32> = (0..n).map(|k| f32::from_le_bytes(frame(k)[..4].try_into().unwrap())).collect();
        let i = times.partition_point(|&x| x <= t).saturating_sub(1).min(n - 1);
        let j = (i + 1).min(n - 1);
        let f = if i == j { 0.0 } else { ((t - times[i]) / (times[j] - times[i]).max(1e-9)).clamp(0.0, 1.0) };
        (i, j, f, 4)
    } else {
        // (an interval of 0 would make a NaN of the first key; none in the data has one, even the
        // one-key `Sc_base` channels give 1/30, but a held key is what such a channel would mean)
        let x = if c.interval > 0.0 { t / c.interval } else { 0.0 };
        let i = (x.max(0.0) as usize).min(n - 1);
        (i, (i + 1).min(n - 1), (x - i as f32).clamp(0.0, 1.0), 0)
    };
    let (a, b) = (&frame(i)[off..], &frame(j)[off..]);
    match c.data_type {
        DT_QUAT => (Some(nlerp(quat_at(a), quat_at(b), f)), None),
        DT_VEC => (None, Some(vec_at(a).lerp(vec_at(b), f))),
        DT_XFORM => (Some(nlerp(quat_at(&a[12..]), quat_at(&b[12..]), f)), Some(vec_at(a).lerp(vec_at(b), f))),
        _ => (None, None),
    }
}

/// The order the demo loads archives in (#338): what a level names alike is the first loaded one's.
#[cfg(test)]
mod load_order_tests {
    use super::*;

    /// A tiny compact surface (the layout `collision::surface` reads: a header whose +0x20 points
    /// at one leaf node, its ledge, one triangle of material 5 and its three points) as an .ipn.
    fn surface_blob(tri: [Vec3; 3]) -> Vec<u8> {
        let mut d = vec![0u8; 0x60];
        d[0x20..0x24].copy_from_slice(&0x24i32.to_le_bytes());
        // the node at 0x24: a leaf (no right child) whose ledge is 28 bytes on
        d[0x28..0x2c].copy_from_slice(&28i32.to_le_bytes());
        // the ledge at 0x40: its points 32 bytes on, one triangle (at +12), the triangle's header
        // (material 5 in its top byte) and its three points' indices
        d[0x40..0x44].copy_from_slice(&32i32.to_le_bytes());
        d[0x4c..0x4e].copy_from_slice(&1i16.to_le_bytes());
        d[0x50..0x54].copy_from_slice(&(5u32 << 24).to_le_bytes());
        for k in 0..3u32 {
            d[0x54 + 4 * k as usize..0x58 + 4 * k as usize].copy_from_slice(&k.to_le_bytes());
        }
        for p in tri {
            for c in [p.x, p.y, p.z, 0.0] {
                d.extend_from_slice(&c.to_le_bytes());
            }
        }
        d
    }

    /// An objects file's element with a surface table of `names`, each at offset 0 of its .ipn.
    fn objects_with(names: &[&str]) -> Element {
        let surface = |n: &&str| Element { name: H_PHYSICS, attrs: vec![(h("name"), Value::Hash(h(n))), (H_PHYSICS_OFFSET, Value::Int(0))], ..Default::default() };
        Element { name: h("objects"), children: vec![Element { name: H_PHYSICS_FILE, children: names.iter().map(surface).collect(), ..Default::default() }], ..Default::default() }
    }

    /// A level archive `<dir>/<name>.tgz` of `members` (path, bytes).
    fn write_archive(dir: &Path, name: &str, members: &[(&str, &[u8])]) {
        let file = std::fs::File::create(dir.join(format!("{name}.tgz"))).unwrap();
        let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(file, flate2::Compression::fast()));
        for (path, data) in members {
            let mut header = tar::Header::new_gnu();
            header.set_size(data.len() as u64);
            header.set_mode(0o644);
            tar.append_data(&mut header, path, *data).unwrap();
        }
        tar.into_inner().unwrap().finish().unwrap();
    }

    /// A collision surface already loaded keeps its name (`add_objects`): the blockers' and
    /// hinters' names are numbered alike in every level, so whichever objects file comes first
    /// decides their shape. A surface only the later file has is found.
    #[test]
    fn the_first_surface_of_a_name_stays() {
        let mut game = Game::empty(SchemaSet::default());
        let (played, other) = ([Vec3::ZERO, Vec3::X, Vec3::Y], [Vec3::ZERO, Vec3::X * 2.0, Vec3::Z]);
        game.add_objects(objects_with(&["blocker"]), Arc::new(vec![]), Arc::new(surface_blob(played)));
        game.add_objects(objects_with(&["blocker", "only_later"]), Arc::new(vec![]), Arc::new(surface_blob(other)));
        assert_eq!(game.collision(h("blocker")), vec![(played, 5)]);
        assert_eq!(game.collision(h("only_later")), vec![(other, 5)]);
        assert!(game.collision(h("neither")).is_empty());
    }

    /// The played level's cutscene scripts stay when a level loaded after it (the default level's
    /// data, the test map's) has one of the same name: `Game::scripts` keeps the first, and the
    /// script's `level` is the played one's (play_script.rs plays only the current map's).
    #[test]
    fn the_played_levels_script_stays() {
        let script = |duration: f32| format!("duration = {duration:.6};\nentities =\n{{\n}};\n\nevents =\n{{\n}};");
        let dir = std::env::temp_dir().join(format!("bf_load_order_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        write_archive(&dir, "played", &[("played/scripts/shared.gscr", script(1.0).as_bytes()), ("played/scripts/own.gscr", script(3.0).as_bytes())]);
        write_archive(&dir, "other", &[("other/scripts/shared.gscr", script(2.0).as_bytes()), ("other/scripts/theirs.gscr", script(4.0).as_bytes())]);
        let mut game = Game::empty(SchemaSet::default());
        let loaded = game.load_level(&dir, "played").and_then(|_| game.load_level_data(&dir, "other"));
        let _ = std::fs::remove_dir_all(&dir);
        loaded.unwrap();
        let by = |name: &str| game.scripts.get(&h(name)).map(|s| (s.level.clone(), s.duration));
        assert_eq!(by("shared"), Some(("played".to_string(), 1.0)));
        assert_eq!(by("own"), Some(("played".to_string(), 3.0)));
        assert_eq!(by("theirs"), Some(("other".to_string(), 4.0)));
    }
}

/// Sounds read from another level's libraries (`Game::sound_bank_from`, `Game::load_sounds_from`, #639): the hummer's
/// engine loop h_1f936150 (its wave goes by `seismic_long_mono` in the bank; streamed; defined in e16, e34 and e40 only) and its door h_1edc357e
/// (metal_door_1, streamed; in e10, m08_a, m08_b, mp8, sdm_e10, sdm_m03 and others, not in m03_c or e16), as the ticket lists
/// them. Skipped without the game's data (BF_DATA_DIR, else ../Brute Force/data).
#[cfg(test)]
mod donor_sound_tests {
    use super::*;

    /// The hummer's engine loop, h_1f936150 (the ticket's table): its wave goes by `seismic_long_mono` in the bank, which is only its label,
    /// not where the id comes from (that name hashes to h_fba42722).
    const ENGINE: u32 = 0x1F93_6150;
    /// The hummer's door, `metal_door_1` (h_1edc357e, by hashing).
    const DOOR: u32 = 0x1EDC_357E;

    /// The data folder and common's schemas, if the data is there.
    fn data() -> Option<(PathBuf, SchemaSet)> {
        let dir = std::env::var_os("BF_DATA_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("../Brute Force/data"));
        let common = Archive::open(&dir.join("common.tgz"), |n| n.ends_with(".xsb")).ok()?;
        let mut schemas = SchemaSet::default();
        for n in common.find("", ".xsb") {
            schemas.add(common.get(&n)?).ok()?;
        }
        Some((dir, schemas))
    }

    /// The engine comes out of e34's archive and its language bank alone, as the entry says (falloff 30, max distance 125, volume
    /// 0.9, Type h_... of a streamed sound), a 22050 Hz mono wave of whole 64-sample blocks about 4.01 s long; the door out of
    /// e10's (0.93 s, 10 / 25 / 1); an id no library of the archive has makes an empty bank, and e10, m03_c and e16 lack
    /// the sounds the ticket says.
    #[test]
    fn a_level_gives_the_sounds_asked_of_it_and_nothing_else() {
        let Some((dir, schemas)) = data() else { return };
        let ask = |level: &str, ids: &[u32]| Game::sound_bank_from(&schemas, &dir, level, "en", &ids.iter().copied().collect()).unwrap();
        let e34 = ask("e34", &[ENGINE, DOOR, 0x1234_5678]);
        assert_eq!(e34.ids().into_iter().filter(|&id| id == ENGINE || id == DOOR || id == 0x1234_5678).collect::<Vec<_>>().len(), e34.ids().len(), "only what was asked");
        assert!(e34.has(ENGINE) && !e34.has(0x1234_5678));
        let p = e34.params(ENGINE).expect("the engine's entry");
        assert_eq!((p.min_distance, p.max_distance, p.volume), (30.0, 125.0, 0.9));
        let (rate, pcm) = e34.pcm(ENGINE).expect("a mono ADPCM wave");
        assert_eq!(rate, 22050);
        assert_eq!(pcm.len() % 64, 0);
        assert!((pcm.len() as f32 / rate as f32 - 4.01).abs() < 0.02, "{} s", pcm.len() as f32 / rate as f32);
        let e10 = ask("e10", &[ENGINE, DOOR]);
        assert!(!e10.has(ENGINE) && e10.has(DOOR), "e10 has the door and not the engine");
        let p = e10.params(DOOR).unwrap();
        assert_eq!((p.min_distance, p.max_distance, p.volume), (10.0, 25.0, 1.0));
        let (rate, pcm) = e10.pcm(DOOR).expect("the door's wave");
        assert!((pcm.len() as f32 / rate as f32 - 0.93).abs() < 0.02, "{} s", pcm.len() as f32 / rate as f32);
        for level in ["m03_c", "e16"] {
            assert!(!ask(level, &[DOOR]).has(DOOR), "{level} has no door sound");
        }
        assert!(ask("e16", &[ENGINE]).has(ENGINE) && ask("e40", &[ENGINE]).has(ENGINE));
        assert!(Game::sound_bank_from(&schemas, &dir, "no_such_level", "en", &[ENGINE].into_iter().collect()).is_err());
    }

    /// A game with e10's sounds loaded takes the engine from the first donor that has it (e34, listed after one that hasn't),
    /// leaves its own door alone and notes what it borrowed; m03_c, which has no door, takes it from the first donor
    /// that has one; a sound no donor has stays missing, and asking again borrows nothing.
    #[test]
    fn a_game_borrows_what_its_own_libraries_lack() {
        let Some((dir, schemas)) = data() else { return };
        let mut game = Game::empty(schemas);
        // (as `load_map` has them: the level's library, then its language bank for the streamed sounds)
        game.load_extra_sounds(&dir, "e10").unwrap();
        game.load_level_streams(&dir, "e10", "en").unwrap();
        let (own_door, own_engine) = (game.sounds.has(DOOR), game.sounds.has(ENGINE));
        assert!(own_door && !own_engine);
        let found = game.load_sounds_from(&dir, &["e10", "e34", "e40"], "en", &[ENGINE, DOOR, 0x1234_5678]);
        assert_eq!(found, vec![(ENGINE, "e34".to_string())]);
        assert!(game.sounds.has(ENGINE) && game.sounds.params(ENGINE).map(|p| p.max_distance) == Some(125.0));
        assert_eq!(game.borrowed_sounds, found);
        assert!(!game.sounds.has(0x1234_5678));
        assert!(game.load_sounds_from(&dir, &["e34"], "en", &[ENGINE]).is_empty());
        // (m03_c: no door of its own)
        let mut game = Game::empty(game.schemas.clone());
        game.load_extra_sounds(&dir, "m03_c").unwrap();
        game.load_level_streams(&dir, "m03_c", "en").unwrap();
        assert!(!game.sounds.has(DOOR));
        let found = game.load_sounds_from(&dir, &["e16", "mp8", "e10"], "en", &[DOOR]);
        assert_eq!(found, vec![(DOOR, "mp8".to_string())]);
        assert!(game.sounds.has(DOOR));
    }
}

/// The chatter blocks' `<expression>` entries (`Game::load_chatter`, #326), read from Tex's file in
/// common (the one the take06 footage's hurt flick and the Berserker's grunt come from). Skipped
/// without the game's data (BF_DATA_DIR, else ../Brute Force/data).
#[cfg(test)]
mod chatter_expression_tests {
    use super::*;

    /// Tex's chatter as `load_chatter` reads it, if the data is there.
    fn tex() -> Option<Game> {
        let dir = std::env::var_os("BF_DATA_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("../Brute Force/data"));
        let common = Archive::open(&dir.join("common.tgz"), |n| n.ends_with(".xsb") || n.ends_with("tex_chatter.xmb")).ok()?;
        let mut schemas = SchemaSet::default();
        for n in common.find("", ".xsb") {
            schemas.add(common.get(&n)?).ok()?;
        }
        let mut game = Game::empty(schemas);
        game.load_chatter(&common, |who| who == "tex").ok()?;
        Some(game)
    }

    /// The entry of a block that has one expression and nothing else: type, the full range 0..100,
    /// start 0, duration 0 (tex_chatter.xml lines 53-55, 80-82, 89-91: line tags h_f2ce8278 ANGRY
    /// (0), h_ef32191d and h_0feee721 GREAT_PAIN (3)).
    #[test]
    fn a_block_keeps_its_expression_with_the_defaults() {
        let Some(game) = tex() else { return };
        let blocks = &game.chatter_blocks["tex"];
        for (tag, kind) in [(0xF2CE_8278u32, 0usize), (0xEF32_191D, 3), (0x0FEE_E721, 3)] {
            let x = &blocks[&tag].expressions;
            assert_eq!(x, &vec![ChatterExpression { kind, min: 0, max: 100, start: 0.0, duration: 0.0 }], "line h_{tag:08x}");
        }
    }

    /// Every expression Tex's blocks hold has a type of the enum's seven and no start or duration,
    /// as the whole of the game's chatter does (all 1236 entries, checked by a script over the
    /// decoded files).
    #[test]
    fn every_entry_starts_with_its_line_and_has_no_duration() {
        let Some(game) = tex() else { return };
        let all: Vec<&ChatterExpression> = game.chatter_blocks["tex"].values().flat_map(|b| b.expressions.iter()).collect();
        assert!(!all.is_empty());
        assert!(all.iter().all(|x| x.kind <= 6 && x.start == 0.0 && x.duration == 0.0 && (x.min, x.max) == (0, 100)));
    }
}

/// The skill toggle overlays a character finds through its type's motion set, not through the
/// squad name (`Game::type_skill_overlays`): the Berserker's draw from the rack and its stow for the
/// deathmatch and sdm_bf Texes.
#[cfg(test)]
mod skill_overlay_tests {
    use super::*;
    use super::super::character_type::Overlay;

    /// An `<overlay>` of the given type, script and prefix-type.
    fn overlay(motion_type: i64, script: &str, prefix: i64) -> Overlay {
        Overlay { motion_type, script: script.to_string(), prefix, ..Default::default() }
    }

    /// A game that has loaded the motion set `stem` with these overlays.
    fn game_with(stem: &str, overlays: Vec<Overlay>) -> Game {
        let mut game = Game::empty(SchemaSet::default());
        game.motion_sets.insert(h(stem), MotionSet { file: stem.to_string(), overlays, ..Default::default() });
        game.note_skill_overlays(stem);
        game
    }

    /// A character type of the motion set `stem`.
    fn type_of(key: u32, stem: &str) -> CharacterType {
        CharacterType { key, motion_set: h(stem), ..Default::default() }
    }

    /// ms_tex.xml's overlays (lines 1232-1244): the reload and its kin are no skill toggles, 44 is
    /// `Sc_w1_bz_start` and 43 `Sc_w1_bz_stop`, both prefix-type 0 (the script is the clip's whole
    /// name). Every type with `ms_tex` finds them: the squad's Tex h_fc310d72, the deathmatch
    /// library's h_e00f4e1d and sdm_bf's h_fa6ca831, which the lookup by the squad name missed (a type
    /// of its own has none), so they switched the Berserker on and off in the press's frame.
    #[test]
    fn every_type_of_ms_tex_has_the_berserk_clips() {
        let game = game_with("ms_tex", vec![overlay(38, "reload", 1), overlay(44, "Sc_w1_bz_start", 0), overlay(43, "Sc_w1_bz_stop", 0),
                                              overlay(12, "Sc_wc_cannon2rifle", 0)]);
        let want: SkillOverlays = [Some(("Sc_w1_bz_start".to_string(), false)), Some(("Sc_w1_bz_stop".to_string(), false))];
        for key in [h("tex"), 0xE00F_4E1D, 0xFA6C_A831] {
            assert_eq!(game.type_skill_overlays(&type_of(key, "ms_tex")), want, "type h_{key:08x}");
        }
    }

    /// A motion set with none of the two types has none (Kingman's `ms_kingman`: reload, use_item,
    /// place_hi and the pickups only), so a Berserker on his type of its own stays clipless, as the
    /// demo has it (#407, #409); one with one has that one only (`ms_brutus`: `spirit` on; the
    /// Feral Colonist's: `spirit` off); the prefix flag is kept (`ms_hawk`: `activate_stealth`, both ways);
    /// and a type whose set isn't loaded has none.
    #[test]
    fn a_set_has_the_skill_overlays_it_names() {
        let mut game = game_with("ms_kingman", vec![overlay(38, "reload", 1), overlay(35, "place_hi", 1), overlay(33, "Sc_w1_drop_pickup_w1", 0)]);
        assert_eq!(game.type_skill_overlays(&type_of(h("edward kingman"), "ms_kingman")), [None, None]);
        game.motion_sets.insert(h("ms_hawk"), MotionSet { overlays: vec![overlay(44, "activate_stealth", 1), overlay(43, "activate_stealth", 1)], ..Default::default() });
        game.motion_sets.insert(h("ms_brutus"), MotionSet { overlays: vec![overlay(44, "spirit", 1)], ..Default::default() });
        game.motion_sets.insert(h("ms_feral_colonist"), MotionSet { overlays: vec![overlay(43, "spirit", 1)], ..Default::default() });
        for stem in ["ms_hawk", "ms_brutus", "ms_feral_colonist"] {
            game.note_skill_overlays(stem);
        }
        let stealth = ("activate_stealth".to_string(), true);
        assert_eq!(game.type_skill_overlays(&type_of(h("hawk"), "ms_hawk")), [Some(stealth.clone()), Some(stealth)]);
        assert_eq!(game.type_skill_overlays(&type_of(h("brutus"), "ms_brutus")), [Some(("spirit".to_string(), true)), None]);
        assert_eq!(game.type_skill_overlays(&type_of(1, "ms_feral_colonist")), [None, Some(("spirit".to_string(), true))]);
        assert_eq!(game.type_skill_overlays(&type_of(2, "ms_not_loaded")), [None, None]);
        // an overlay with no script names no clip
        let game = game_with("ms_blank", vec![overlay(44, "", 0)]);
        assert_eq!(game.type_skill_overlays(&type_of(3, "ms_blank")), [None, None]);
    }

    /// The first copy of a motion set's overlays stays (every copy of a file is the same).
    #[test]
    fn the_first_noted_set_stays() {
        let mut game = game_with("ms_tex", vec![overlay(44, "Sc_w1_bz_start", 0)]);
        game.motion_sets.get_mut(&h("ms_tex")).unwrap().overlays = vec![overlay(44, "other", 0)];
        game.note_skill_overlays("ms_tex");
        assert_eq!(game.type_skill_overlays(&type_of(1, "ms_tex"))[0], Some(("Sc_w1_bz_start".to_string(), false)));
    }
}

/// An effect type's own records (#373): the Damage areas and the shakes it carries.
#[cfg(test)]
mod effect_type_tests {
    use super::*;

    /// An element `name` with the numeric attributes `attrs` (name hash, value).
    fn element(name: u32, attrs: &[(u32, f64)], children: Vec<Element>) -> Element {
        Element { name, attrs: attrs.iter().map(|&(k, v)| (k, Value::Float(v))).collect(), children, ..Default::default() }
    }

    /// The Supermutant's pound as e23's objecttypes has it (`h_ece33110`): one Damage record and
    /// one shake, read into the type's `damage` and `shakes` with the attribute roles
    /// FUN_00191170 and FUN_00191470 give them (the shake's two amplitudes: h_f944a10f the start's,
    /// h_f6d585b1 the end's).
    #[test]
    fn the_pounds_damage_and_shake_are_read() {
        let base = Element { name: h("base"), attrs: vec![(h("name"), Value::Hash(0xECE3_3110))], ..Default::default() };
        let damage = element(h("Damage"), &[(h("amount"), 50.0), (h("Type"), 11.0), (0xED58_2B3C, 2.5), (0xF724_CB8C, 0.0), (h("duration"), 1.0),
                                              (h("range"), 7.5), (h("falloff"), 0.0)], vec![]);
        let shake = element(H_EFFECT_SHAKE, &[(0xF724_CB8C, 1.0), (h("duration"), 2.0), (h("range"), 10.0), (h("falloff"), 2.0), (0xF944_A10F, 0.7),
                                              (0xF6D5_85B1, 0.0)], vec![]);
        let ty = Element { name: 0xE275_FB80, children: vec![base, element(H_EFFECT_DAMAGE, &[], vec![damage]),
                                                             element(h("shake-effects"), &[], vec![shake])], ..Default::default() };
        // (the objecttypes file's `<effect>` list holds the types)
        let root = Element { name: h("objecttypes"), children: vec![Element { name: h("effect"), children: vec![ty], ..Default::default() }],
                             ..Default::default() };
        let mut game = Game::empty(SchemaSet::default());
        game.add_effect_types(&root);
        let fx = &game.effect_type_defs[&0xECE3_3110];
        let d = fx.damage[0];
        assert_eq!((d.amount, d.damage_type, d.push, d.delay, d.duration, d.range, d.falloff), (50.0, 11, 2.5, 0.0, 1.0, 7.5, 0));
        assert_eq!(fx.shakes.len(), 1);
        let s = fx.shakes[0];
        assert_eq!((s.start, s.duration, s.range, s.falloff, s.from, s.to), (1.0, 2.0, 10.0, 2, 0.7, 0.0));
    }

    /// The Wrath of Garner's `<combat-skills>` block (#208): h_085b2f26 is the hash of
    /// `wrath-of-garner`, and the defaults are the shipped file's: one effect h_1e72e858, no scatter,
    /// no pitch, reach 50, rise 0, and an `attack-duration` of 3 s.
    #[test]
    fn the_wrath_block_is_the_shipped_one() {
        assert_eq!(h("wrath-of-garner"), H_WRATH_BLOCK);
        let w = WrathSkill::default();
        assert_eq!(w.effect, EffectData { count: 1, effect: 0x1E72_E858, scatter: 0.0, pitch: 0.0, reroll: false, reach: 50.0, rise: 0.0 });
        assert_eq!(w.duration, 3.0);
        assert_eq!(CombatSkills::default().wrath, w);
        // read from the block's element: its attack-duration and its effect-data, over the defaults
        let block = Element { name: H_WRATH_BLOCK, attrs: vec![(h("attack-duration"), Value::Float(4.5))],
                              children: vec![Element { name: H_EFFECT_DATA, attrs: vec![(H_EFFECT_NAME, Value::Hash(0x1234_5678)), (H_EFFECT_REACH, Value::Float(40.0))],
                                                       ..Default::default() }],
                              ..Default::default() };
        let r = WrathSkill::read(&block, w);
        assert_eq!((r.duration, r.effect.effect, r.effect.reach, r.effect.count), (4.5, 0x1234_5678, 40.0, 1));
        // a block with neither keeps the defaults
        assert_eq!(WrathSkill::read(&Element { name: H_WRATH_BLOCK, ..Default::default() }, w), w);
    }

    /// The Breath of Vengar's `<combat-skills>` block (#204): h_1199cb4a is the hash of
    /// `breath-of-vengar`, `duration` and `range` are FUN_0019e830's 0xe7bcd633 and 0x169716c2, and the
    /// defaults are the shipped file's: the effect type h_1ef8f6ba, 3 s, 15 m, 23 HP a second, no harm.
    #[test]
    fn the_breath_block_is_the_shipped_one() {
        assert_eq!((H_BREATH_BLOCK, h("duration"), h("range")), (0x1199_CB4A, 0xE7BC_D633, 0x1697_16C2));
        let b = BreathSkill::default();
        assert_eq!((b.effect, b.duration, b.range, b.heal, b.harm), (0x1EF8_F6BA, 3.0, 15.0, 23.0, 0.0));
        assert_eq!(CombatSkills::default().breath_of_vengar, b);
        // read from the block's element over the defaults, numbers as the decoder gives them (a float, or a
        // string the file kept)
        let block = Element { name: H_BREATH_BLOCK, attrs: vec![(H_BREATH_EFFECT, Value::Hash(0x1234_5678)), (h("duration"), Value::Float(4.0)),
                                                              (h("range"), Value::Str("12".into())), (H_BREATH_HEAL, Value::Float(30.0)),
                                                              (H_BREATH_HARM, Value::Int(5))],
                              ..Default::default() };
        let r = BreathSkill::read(&block, b);
        assert_eq!((r.effect, r.duration, r.range, r.heal, r.harm), (0x1234_5678, 4.0, 12.0, 30.0, 5.0));
        // a block with none of them keeps the defaults; an empty effect name is none
        assert_eq!(BreathSkill::read(&Element { name: H_BREATH_BLOCK, ..Default::default() }, b), b);
        let empty = Element { name: H_BREATH_BLOCK, attrs: vec![(H_BREATH_EFFECT, Value::Str(String::new()))], ..Default::default() };
        assert_eq!(BreathSkill::read(&empty, b).effect, 0);
    }

    /// Kingman's `<combat-skills>` block: `<kingman>` is the hash of its name; the defaults are the
    /// shipped file's briefcase h_f81fabb7 in the left hand h_f8474385, and a block read over them
    /// changes only what it names.
    #[test]
    fn the_kingman_block_is_the_shipped_one() {
        assert_eq!(h("kingman"), H_KINGMAN_BLOCK);
        let k = KingmanSkill::default();
        assert_eq!((k.item, k.hardpoint), (0xF81F_ABB7, 0xF847_4385));
        assert_eq!(CombatSkills::default().kingman, k);
        let block = Element { name: H_KINGMAN_BLOCK, attrs: vec![(H_KINGMAN_ITEM, Value::Hash(0x1234_5678)), (H_SKILL_HARDPOINT, Value::Hash(0x8765_4321))],
                              ..Default::default() };
        assert_eq!(KingmanSkill::read(&block, k), KingmanSkill { item: 0x1234_5678, hardpoint: 0x8765_4321 });
        assert_eq!(KingmanSkill::read(&Element { name: H_KINGMAN_BLOCK, ..Default::default() }, k), k);
    }

    /// The Phase's `<combat-skills>` block (#206): `<phase>` is the hash of its name (0x0c9a6a31); the
    /// defaults are the shipped file's (the move at 1 s, a 1 s fade-in and fade-out, the effect type
    /// h_e6c5afd7) and the skill's length (FUN_0013e980's +0x30) is the fade-in after the move, 2 s. A
    /// block read over them changes only what it names.
    #[test]
    fn the_phase_block_is_the_shipped_one() {
        assert_eq!(H_PHASE_BLOCK, 0x0C9A_6A31);
        let p = PhaseSkill::default();
        assert_eq!((p.move_at, p.fade_in, p.fade_out, p.effect), (1.0, 1.0, 1.0, 0xE6C5_AFD7));
        assert_eq!(p.length(), 2.0);
        assert_eq!(CombatSkills::default().phase, p);
        let block = Element { name: H_PHASE_BLOCK, attrs: vec![(H_PHASE_MOVE_AT, Value::Float(1.5)), (H_PHASE_FADE_IN, Value::Float(0.5)),
                                                               (H_PHASE_EFFECT, Value::Hash(0x1234_5678))],
                              ..Default::default() };
        let r = PhaseSkill::read(&block, p);
        assert_eq!((r.move_at, r.fade_in, r.fade_out, r.effect, r.length()), (1.5, 0.5, 1.0, 0x1234_5678, 2.0));
        assert_eq!(PhaseSkill::read(&Element { name: H_PHASE_BLOCK, ..Default::default() }, p), p);
    }

    /// The Molotov Mutant's `<combat-skills>` block (#211): h_1b917a1d is the hash of `molotov-mutant`
    /// and h_1a55c30b of `animation-duration` (the analyst's table of the settings, todo/npc-skills),
    /// and the defaults are the shipped file's: one effect h_1a256542 at the character itself (reach
    /// 1, no scatter, no pitch), 3 s of animation-duration, the bottle h_e8eb77f8 held at h_f8474385.
    #[test]
    fn the_molotov_block_is_the_shipped_one() {
        assert_eq!((H_MOLOTOV_BLOCK, h("animation-duration")), (0x1B91_7A1D, 0x1A55_C30B));
        let m = MolotovSkill::default();
        assert_eq!(m.effect, EffectData { count: 1, effect: 0x1A25_6542, scatter: 0.0, pitch: 0.0, reroll: false, reach: 1.0, rise: 0.0 });
        assert_eq!((m.duration, m.item, m.hardpoint), (3.0, 0xE8EB_77F8, 0xF847_4385));
        assert_eq!(CombatSkills::default().molotov_mutant, m);
        // read from the block's element: what it names replaces, the rest is the base's
        let block = Element { name: H_MOLOTOV_BLOCK, attrs: vec![(h("animation-duration"), Value::Float(2.0)), (H_MOLOTOV_ITEM, Value::Hash(0x1234_5678))],
                              children: vec![Element { name: H_EFFECT_DATA, attrs: vec![(H_EFFECT_NAME, Value::Hash(0x8765_4321))], ..Default::default() }],
                              ..Default::default() };
        let r = MolotovSkill::read(&block, m);
        assert_eq!((r.duration, r.item, r.hardpoint, r.effect.effect, r.effect.reach), (2.0, 0x1234_5678, 0xF847_4385, 0x8765_4321, 1.0));
        assert_eq!(MolotovSkill::read(&Element { name: H_MOLOTOV_BLOCK, ..Default::default() }, m), m);
    }

    /// The Cloak's `<combat-skills>` block (#205): h_e806e6f2 is the hash of `cloak` (the element
    /// dispatch's compare at 0x19f50c), its attributes are Hawk's block's two names, and the defaults
    /// are the shipped file's `<cloak h_f726177e="2" h_1d194665="0.25"/>`: a recovery of 2 a second
    /// (Hawk's is 4) and a noise floor of 0.25.
    #[test]
    fn the_cloak_block_is_the_shipped_one() {
        assert_eq!((h("cloak"), H_CLOAK_BLOCK), (0xE806_E6F2, 0xE806_E6F2));
        let c = CloakSettings::default();
        assert_eq!((c.level_recovery, c.noise_floor), (2.0, 0.25));
        assert_eq!(CombatSkills::default().cloak, c);
        assert_eq!(StealthSkill::default().level_recovery, 4.0);
        // read from the block's element: an attribute it lacks keeps the base's
        let block = Element { name: H_CLOAK_BLOCK, attrs: vec![(H_STEALTH_RECOVERY, Value::Float(3.0))], ..Default::default() };
        let r = CloakSettings::read(&block, c);
        assert_eq!((r.level_recovery, r.noise_floor), (3.0, 0.25));
        assert_eq!(CloakSettings::read(&Element { name: H_CLOAK_BLOCK, ..Default::default() }, c), c);
    }

    /// McTavish's `<tracking>` block (#207) as game-options has it (line 188): a box of 0.6 across
    /// (h_108f0925) and 0.3 down (h_081520f0), a double chance of 0.25 and a scoped factor of 0.8,
    /// Flint's weapon class, double factor and range; the defaults are the shipped file's, a block
    /// read over them changes only what it names, and Flint's own defaults are untouched. The block's
    /// name is the hash of `tracking`.
    #[test]
    fn mctavishs_tracking_block_is_the_shipped_one() {
        assert_eq!(h("tracking"), H_TRACKING_MCTAVISH_BLOCK);
        let t = Tracking::mctavish();
        assert_eq!((t.weapon_type, t.box_shares, t.double_chance, t.double_factor, t.scope_factor, t.range_weapon_type, t.range_factor),
                   (1, [0.6, 0.3], 0.25, 2.0, 0.8, 1, 1.25));
        let f = CombatSkills::default().tracking;
        assert_eq!((f.box_shares, f.double_chance, f.scope_factor), ([0.4, 0.4], 0.15, 1.5));
        let block = Element { name: H_TRACKING_MCTAVISH_BLOCK, attrs: vec![(H_DOUBLE_CHANCE, Value::Float(0.5))], ..Default::default() };
        let mut r = t;
        r.read_block(&block);
        assert_eq!((r.double_chance, r.box_shares, r.scope_factor), (0.5, [0.6, 0.3], 0.8));
    }

    /// An `<effect-data>` record (#200) as game-options has the Air Strike's (line 164): its count,
    /// its one effect, the scatter, the pitch, the re-roll, the reach and the rise, each by the
    /// attribute FUN_0013de50 copies; one it lacks keeps the base's, and an empty name is none. The
    /// block's and the record's names are the hashes of `orbital-beam` and `effect-data`.
    #[test]
    fn an_effect_data_record_is_read() {
        let record = Element { name: H_EFFECT_DATA, attrs: vec![(H_EFFECT_COUNT, Value::Int(1)), (H_EFFECT_NAME, Value::Hash(0x007A_A97D)),
                                                             (H_EFFECT_SCATTER, Value::Float(2.0)), (h("orientation-pitch"), Value::Float(1.0)),
                                                             (H_EFFECT_REROLL, Value::Str("false".into())), (H_EFFECT_REACH, Value::Float(50.0)),
                                                             (H_EFFECT_RISE, Value::Float(1.0))], ..Default::default() };
        let d = EffectData::read(&record, EffectData::orbital_beam());
        assert_eq!(d, EffectData { count: 1, effect: 0x007A_A97D, scatter: 2.0, pitch: 1.0, reroll: false, reach: 50.0, rise: 1.0 });
        let sparse = Element { name: H_EFFECT_DATA, attrs: vec![(H_EFFECT_NAME, Value::Str("".into())), (H_EFFECT_REROLL, Value::Str("true".into()))],
                               ..Default::default() };
        let d = EffectData::read(&sparse, EffectData::orbital_beam());
        assert_eq!((d.effect, d.reroll, d.reach, d.count), (0, true, 50.0, 1));
        assert_eq!((h("orbital-beam"), h("effect-data")), (H_ORBITAL_BLOCK, H_EFFECT_DATA));
    }

    /// The `<air-strike>` block (#203) as game-options has it (line 163): `trigger-frequency` 0.75 and
    /// the record of line 164, read over the defaults, which are the same (the shipped file's); a
    /// block with only the frequency (or a record with only some of its attributes) keeps the rest.
    /// The block's and the attribute's names are the hashes of `air-strike` and `trigger-frequency`.
    #[test]
    fn the_air_strike_block_is_read() {
        let record = Element { name: H_EFFECT_DATA, attrs: vec![(H_EFFECT_COUNT, Value::Int(1)), (H_EFFECT_NAME, Value::Hash(0x007A_A97D)),
                                                             (H_EFFECT_SCATTER, Value::Float(2.0)), (h("orientation-pitch"), Value::Float(1.0)),
                                                             (H_EFFECT_REROLL, Value::Str("false".into())), (H_EFFECT_REACH, Value::Float(50.0)),
                                                             (H_EFFECT_RISE, Value::Float(1.0))], ..Default::default() };
        let block = Element { name: H_AIR_STRIKE_BLOCK, attrs: vec![(H_TRIGGER_FREQUENCY, Value::Float(0.75))], children: vec![record], ..Default::default() };
        let read = AirStrikeSkill::read(&block, AirStrikeSkill::default());
        assert_eq!(read, AirStrikeSkill { frequency: 0.75, effect: EffectData { count: 1, effect: 0x007A_A97D, scatter: 2.0, pitch: 1.0, reroll: false, reach: 50.0, rise: 1.0 } });
        assert_eq!(read, AirStrikeSkill::default());
        assert_eq!(CombatSkills::default().air_strike, read);
        // (a string value, as the file's text gives, and a record the block lacks)
        let slow = Element { name: H_AIR_STRIKE_BLOCK, attrs: vec![(H_TRIGGER_FREQUENCY, Value::Str(" 1.5 ".into()))], ..Default::default() };
        let read = AirStrikeSkill::read(&slow, AirStrikeSkill::default());
        assert_eq!((read.frequency, read.effect), (1.5, EffectData::air_strike()));
        assert_eq!((h("air-strike"), h("trigger-frequency")), (H_AIR_STRIKE_BLOCK, H_TRIGGER_FREQUENCY));
    }
}

/// `Game::material_subset` (#522) holds what making a material reads, and only that.
#[cfg(test)]
mod material_subset_tests {
    use super::*;

    /// A game with material 0x11 (texture 0x99, a 4 x 4 DXT1 one, clamped one way and mirrored the
    /// other; shader type 5; one constant) and material 0x22 (a texture nobody has) and 0x33 (a
    /// third): the subset of 0x11 and 0x22 answers for those two as the game does, is blind to the
    /// third, has the texture's data shared and decodes it as the game does.
    #[test]
    fn a_subset_answers_as_its_game_does() {
        let mut game = Game::empty(SchemaSet::default());
        let (a, b, c, tex) = (0x11u32, 0x22u32, 0x33u32, 0x99u32);
        game.materials.insert(a, HashMap::from([(h("color"), tex)]));
        game.materials.insert(b, HashMap::from([(h("color"), 0x77)]));
        game.materials.insert(c, HashMap::from([(h("color"), tex)]));
        game.material_types.insert(a, 5);
        game.material_constants.insert(a, HashMap::from([(0xE166_4805, vec![0.3])]));
        game.material_address.insert(a, HashMap::from([(tex, [Address::Clamp, Address::Mirror])]));
        let blob = Arc::new(vec![0xFFu8, 0xFF, 0x00, 0x00, 0x1B, 0x1B, 0x1B, 0x1B]);
        let info = TexInfo { name: tex, fmt: 0x0C, w: 4, h: 4, mips: 1, offset: 0, size: 8 };
        game.textures.insert(tex, LoadedTexture { info, blob: blob.clone(), archive: COMMON.into() });
        let mut sub = game.material_subset(&[a, b]);
        assert_eq!((sub.material_texture(a), sub.material_type(a)), (Some(tex), 5));
        assert_eq!(sub.material_constant(a, 0xE166_4805), Some(&[0.3f32][..]));
        assert_eq!(sub.texture_address(a, tex), [Address::Clamp, Address::Mirror]);
        assert_eq!(sub.material_texture(b), Some(0x77));
        assert!(sub.texture_mips(0x77).is_none());
        assert_eq!(sub.material_texture(c), None);
        assert_eq!(sub.material_type(c), 0);
        let (mine, theirs) = (sub.texture_mips(tex).unwrap(), game.texture_mips(tex).unwrap());
        assert_eq!((mine.top().w, mine.top().h, &mine.top().px), (theirs.top().w, theirs.top().h, &theirs.top().px));
        assert_eq!(Arc::strong_count(&blob), 3);
    }
}

/// Every character of the data attached as the scan attached it (#522's review): each rigid vertex's
/// nearest skinned vertex, found through the grid in `attach_rigid`, is checked against the scan it
/// replaced (a test build's assertion there) while every character type of the data and every
/// squad member loads: 125 types, 17 characters and 6,976 rigid vertices when it was run for the review.
/// Ignored: it needs the game's data (BF_DATA_DIR, else ../Brute Force/data) and takes a few seconds; run it
/// with `cargo test --lib -- --ignored every_character --nocapture`.
#[cfg(test)]
mod attach_rigid_tests {
    use super::*;

    /// The levels the test map loads its weapons and their types from (play_testmap.rs TEST_LEVELS),
    /// after the first (`load_level`).
    const TEST_LEVELS: [&str; 11] = ["mp_common", "mp1", "mp2", "mp3", "mp4", "mp6", "mp7", "mp8", "m02_a", "m09_a", "sdm_e34"];

    /// The archives that define the rest of the character types (the test map's TYPE_ARCHIVES,
    /// play_testmap.rs: with the levels above, every type of the data).
    const TYPE_ARCHIVES: [&str; 31] = [
        "e05", "e06", "e10", "e13", "e16", "e23", "e34", "e40", "m01_a", "m01_b", "m02_b", "m02_c", "m03_a", "m03_b", "m03_c",
        "m04_a", "m05_a", "m05_c", "m05_d", "m05_y", "m07_a", "m07_b", "m07_c", "m08_a", "m08_b", "m09_b", "m09_c",
        "m14_a", "m14_b", "m14_d", "tutorial",
    ];

    /// Loads every character type (`Character::load_type`, LOD 0) and every squad member
    /// (`Character::load`) with the grid checked against the scan at each rigid vertex; any difference
    /// fails the test inside `attach_rigid`.
    #[test]
    #[ignore = "needs the game's data"]
    fn every_character_type_attaches_as_the_scan_did() {
        let dir = std::env::var_os("BF_DATA_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("../Brute Force/data"));
        // (the data as the test map has it: the first level, the others' definitions, the rest of the types)
        let mut game = Game::load(&dir).expect("the game's data");
        game.load_level(&dir, "sdm_e34").expect("sdm_e34");
        for level in TEST_LEVELS {
            game.load_level_data(&dir, level).unwrap_or_else(|e| panic!("{level}: {e}"));
        }
        for (archive, r) in game.load_type_assets(&dir, &TYPE_ARCHIVES, "en", |_| true) {
            r.unwrap_or_else(|e| panic!("{archive}: {e}"));
        }
        let before = ATTACH_CHECKED.load(std::sync::atomic::Ordering::Relaxed);
        let types: Vec<&CharacterType> = game.character_types.values().collect();
        let loaded = types.iter().filter(|t| Character::load_type(&game, t, 0).is_ok()).count();
        let members: Vec<String> = game.characters.iter().map(|(n, _)| n.clone()).collect();
        let squad = members.iter().filter(|n| Character::load(&game, n, 0).is_ok()).count();
        let checked = ATTACH_CHECKED.load(std::sync::atomic::Ordering::Relaxed) - before;
        println!("attach_rigid: {loaded} of {} character types and {squad} of {} squad members loaded, {checked} rigid vertices checked against the scan, none different",
                 types.len(), members.len());
        assert!(loaded >= 120 && checked > 5000, "too little was checked: {loaded} types, {checked} vertices");
    }
}

/// `NearestGrid` (#522) finds the vertex the scan `attach_rigid` used to make found, whatever the
/// points: spread through a box, on a sheet, on a line, on a lattice (many at the same distance), all
/// the same, one far off, one not finite.
#[cfg(test)]
mod nearest_grid_tests {
    use super::*;

    /// A xorshift generator: the same numbers in every run, no crate needed.
    struct Rng(u64);

    impl Rng {
        /// The next number between 0 and 1.
        fn next(&mut self) -> f32 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 40) as f32 / (1u64 << 24) as f32
        }
    }

    /// The scan the grid replaces (`scan_nearest`).
    fn scanned(points: &[(Vec3, u16)], p: Vec3) -> usize {
        scan_nearest(points, p)
    }

    /// Checks `queries` queries (inside the points' box, beyond it, and at the points themselves)
    /// against the scan.
    fn agrees(points: &[(Vec3, u16)], rng: &mut Rng, queries: usize) {
        let grid = NearestGrid::new(points);
        let (lo, hi) = points.iter().filter(|p| p.0.is_finite()).fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(p.0), h.max(p.0)));
        let span = (hi - lo).max(Vec3::splat(0.5));
        for q in 0..queries {
            let p = match q % 3 {
                0 => lo + span * Vec3::new(rng.next(), rng.next(), rng.next()),
                1 => lo - span * 0.5 + span * 2.0 * Vec3::new(rng.next(), rng.next(), rng.next()),
                _ => points[(rng.next() * points.len() as f32) as usize % points.len()].0,
            };
            assert_eq!(grid.nearest(p), scanned(points, p), "query {q} at {p:?}");
        }
    }

    /// The points are numbered by their bone (an arbitrary value: only the index is compared).
    fn tagged(points: impl Iterator<Item = Vec3>) -> Vec<(Vec3, u16)> {
        points.enumerate().map(|(i, p)| (p, i as u16)).collect()
    }

    /// Points spread through a box, a sheet (a body is a surface), a line and a lattice.
    #[test]
    fn the_grid_finds_what_the_scan_finds() {
        let mut rng = Rng(0x2545_F491_4F6C_DD1D);
        let mut r = || rng.next();
        let boxed = tagged((0..3000).map(|_| Vec3::new(r(), r() * 2.0, r() * 0.5)));
        let sheet = tagged((0..3000).map(|_| Vec3::new(r() * 1.8, r() * 0.9, 0.25)));
        let line = tagged((0..500).map(|_| Vec3::new(r() * 1.7, 0.1, 0.3)));
        let shell = tagged((0..4000).map(|_| {
            let (a, b) = (r() * std::f32::consts::TAU, r() * std::f32::consts::PI);
            Vec3::new(b.sin() * a.cos(), b.cos() * 1.7, b.sin() * a.sin()) * 0.4
        }));
        // (a lattice: many points at the same distance from the middle of four, the first index must win)
        let lattice = tagged((0..1000).map(|i| Vec3::new((i % 10) as f32, ((i / 10) % 10) as f32, (i / 100) as f32) * 0.125));
        let few = tagged([Vec3::ZERO, Vec3::ONE].into_iter());
        let one = tagged([Vec3::new(0.5, 0.5, 0.5)].into_iter());
        let same = tagged((0..40).map(|_| Vec3::splat(2.0)));
        let mut again = Rng(7);
        for points in [&boxed, &sheet, &line, &shell, &lattice, &few, &one, &same] {
            agrees(points, &mut again, 600);
        }
    }

    /// The queries on and between the points of a lattice of side 0.125, all of them exact in f32
    /// (every sum and square is): the lattice's points themselves, the middles of its edges and faces
    /// and cells (2, 4 and 8 points at one distance, and beyond its sides), a pass each way over it.
    fn lattice_queries() -> Vec<Vec3> {
        let mut queries = vec![];
        for kx in -2..12 {
            for ky in -2..12 {
                for kz in -2..12 {
                    for mid in 0..8u32 {
                        let half = |bit: u32| if mid & bit != 0 { 0.0625 } else { 0.0 };
                        queries.push(Vec3::new(kx as f32 * 0.125 + half(1), ky as f32 * 0.125 + half(2), kz as f32 * 0.125 + half(4)));
                    }
                }
            }
        }
        queries
    }

    /// Ties go to the first point, as the scan has it, with the lattice where it is and moved to
    /// 4,096 and 100,000 from the origin along each axis (every coordinate still exact, so the
    /// distances, and the answers, are the same as at the origin's), where a cell's edge is only a few
    /// ulps from the next and the stop test's slack decides.
    #[test]
    fn ties_on_a_lattice_go_to_the_first_point_near_and_far_from_the_origin() {
        let lattice = |shift: Vec3| tagged((0..1000).map(|i| Vec3::new((i % 10) as f32, ((i / 10) % 10) as f32, (i / 100) as f32) * 0.125 + shift));
        let queries = lattice_queries();
        let near = lattice(Vec3::ZERO);
        let near_grid = NearestGrid::new(&near);
        let answers: Vec<usize> = queries.iter().map(|&p| near_grid.nearest(p)).collect();
        for (q, p) in queries.iter().enumerate() {
            assert_eq!(answers[q], scanned(&near, *p), "at the origin: query {q} at {p:?}");
        }
        for shift in [Vec3::new(4096.0, -4096.0, 4096.0), Vec3::splat(100_000.0), Vec3::new(-100_000.0, 3.0, 65_536.0)] {
            let far = lattice(shift);
            let grid = NearestGrid::new(&far);
            for (q, p) in queries.iter().enumerate() {
                let at = grid.nearest(*p + shift);
                assert_eq!(at, scanned(&far, *p + shift), "{shift:?}: query {q} at {p:?}");
                assert_eq!(at, answers[q], "{shift:?}: query {q} at {p:?} isn't the origin's answer");
            }
        }
    }

    /// Random points far from the origin (a few cells' width off, the rounding of an edge a good part
    /// of a cell) give the scan's answer, in a box, on a sheet and in a thin cluster.
    #[test]
    fn points_far_from_the_origin_are_found_as_the_scan_finds_them() {
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        let mut r = || rng.next();
        for shift in [Vec3::new(1.0e4, -2.0e4, 3.0e4), Vec3::splat(5.0e5), Vec3::new(-1.0e7, 0.0, 2.0e6)] {
            let boxed = tagged((0..2000).map(|_| Vec3::new(r(), r() * 2.0, r() * 0.5) + shift));
            let sheet = tagged((0..2000).map(|_| Vec3::new(r() * 1.8, r() * 0.9, 0.25) + shift));
            let thin = tagged((0..300).map(|_| Vec3::new(r() * 0.001, r() * 0.001, r() * 0.001) + shift));
            let mut again = Rng(11);
            for points in [&boxed, &sheet, &thin] {
                agrees(points, &mut again, 500);
            }
        }
    }

    /// A box too wide to measure (opposite corners of f32's range: its width isn't a number) is
    /// scanned, and a cloud of points that is all far apart gets a grid of at most MAX_DIM a side.
    #[test]
    fn a_box_too_wide_to_measure_is_scanned() {
        let points = tagged([Vec3::splat(-3.0e38), Vec3::splat(3.0e38), Vec3::ZERO, Vec3::new(1.0, 2.0, 3.0)].into_iter());
        let grid = NearestGrid::new(&points);
        assert!(grid.scan);
        for p in [Vec3::ZERO, Vec3::new(1.0, 2.0, 2.0), Vec3::splat(2.0e38), Vec3::splat(-1.0e38)] {
            assert_eq!(grid.nearest(p), scanned(&points, p), "at {p:?}");
        }
        let spread = tagged((0..500).map(|i| Vec3::new(i as f32 * 1.0e6, (i % 7) as f32 * 3.0e5, (i % 13) as f32 * 2.0e5)));
        let grid = NearestGrid::new(&spread);
        assert!(grid.dims.iter().all(|&d| (1..=NearestGrid::MAX_DIM).contains(&d)));
        let mut rng = Rng(3);
        agrees(&spread, &mut rng, 400);
    }

    /// A point far from all the others (a long way past the grid) and an outlier among the points
    /// give the scan's answer, the former through the ring limit.
    #[test]
    fn a_far_point_is_found_by_the_scan() {
        let mut rng = Rng(99);
        let mut points = tagged((0..2000).map(|_| Vec3::new(rng.next(), rng.next(), rng.next())));
        points.push((Vec3::new(40.0, 0.5, 0.5), 9999));
        let grid = NearestGrid::new(&points);
        for p in [Vec3::new(39.0, 0.5, 0.5), Vec3::new(-30.0, 0.2, 0.9), Vec3::new(20.0, 20.0, 20.0), Vec3::new(0.5, 0.5, 0.5)] {
            assert_eq!(grid.nearest(p), scanned(&points, p), "at {p:?}");
        }
    }

    /// A point that isn't finite puts every query to the scan, which picks what `total_cmp` does.
    #[test]
    fn points_that_are_not_finite_are_scanned() {
        let mut rng = Rng(5);
        let mut points = tagged((0..200).map(|_| Vec3::new(rng.next(), rng.next(), rng.next())));
        points[17].0 = Vec3::new(f32::NAN, 0.0, 0.0);
        points[30].0 = Vec3::new(f32::INFINITY, 0.0, 0.0);
        let grid = NearestGrid::new(&points);
        for p in [Vec3::splat(0.5), Vec3::ZERO, Vec3::new(f32::NAN, 0.0, 0.0), Vec3::splat(9.0)] {
            assert_eq!(grid.nearest(p), scanned(&points, p), "at {p:?}");
        }
    }
}

/// The deathmatch team colours of game-options (#786): each `<team-color>` entry's name, flag and
/// colour in the file's order (lines 99-118 of the decoded decompiled/xml/common/game-options-en.xml),
/// from an entry made here and, with the game's data there (BF_DATA_DIR, else ../Brute Force/data),
/// from the data's own list.
#[cfg(test)]
mod team_color_tests {
    use super::*;

    /// An entry as the parser gives it: its name and flag attributes and its colour, a list of numbers.
    #[test]
    fn a_team_colour_keeps_its_name_flag_and_colour() {
        let entry = Element {
            name: h("team-color"),
            attrs: vec![(h("color-id"), Value::Hash(0x0685_B609)), (H_TEAM_FLAG, Value::Hash(0x1EF8_6276))],
            children: vec![Element { name: h("rgb-color"), attrs: vec![], children: vec![],
                                     text: Some(Value::List(vec![Value::Int(180), Value::Int(180), Value::Int(225)])) }],
            text: None,
        };
        let list = Element { name: H_GAME_CHARACTERS, attrs: vec![], children: vec![entry], text: None };
        let colours = team_colors(&list);
        assert_eq!(colours.len(), 1);
        assert_eq!((colours[0].name, colours[0].flag, colours[0].rgb), (0x0685_B609, 0x1EF8_6276, [180, 180, 225]));
    }

    /// The data's list: Blue, Red, Green, Yellow and No Allegiance, each with its flag and colour.
    #[test]
    fn the_data_has_the_five_team_colours() {
        let dir = std::env::var_os("BF_DATA_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("../Brute Force/data"));
        let Ok(common) = Archive::open(&dir.join("common.tgz"), |n| n.ends_with(".xsb") || n.ends_with("game-options-en.xmb")) else { return };
        let mut schemas = SchemaSet::default();
        for n in common.find("", ".xsb") {
            schemas.add(common.get(&n).expect("a schema")).expect("a schema");
        }
        let game = Game::empty(schemas);
        let root = game.parse(&common, "game-options-en.xmb").expect("game-options").expect("game-options");
        let list = root.walk().into_iter().find(|e| e.name == H_GAME_CHARACTERS).expect("the list");
        let got: Vec<(u32, u32, [u8; 3])> = team_colors(list).iter().map(|c| (c.name, c.flag, c.rgb)).collect();
        assert_eq!(got, [
            (0x0685_B609, 0x1EF8_6276, [180, 180, 225]),
            (0xF506_71E3, 0x067F_E919, [225, 180, 180]),
            (0x1B69_90E7, 0x0609_5769, [180, 225, 180]),
            (0x0368_8869, 0x1200_F886, [225, 225, 180]),
            (0x1595_4C7A, 0x1E8E_DC06, [120, 120, 120]),
        ]);
    }
}
