//! Turrets (#475): the objecttypes `<turret>` list, the turret's own block over its weapon:
//!
//!   <turret><h_e275fb80 alignment-type h_1eb8a872 h_ee39c970 h_0e73afd7 h_e7f09b64 h_fcd2c0e2>
//!     <base weapon-type ..><base class-type ..><base mesh-name=MODEL ..><base name=T object-type=29/>
//!       <combat-target hitpoints ..> <h_197caf14 debris> <h_1edc28b5 amount ..>  (character.rs
//!       `ObjectType`, as any object type's)
//!     <h_f738f302 h_e41cb542="hp_fire1 hp_fire2"/>  (weapon.rs `WeaponDef::muzzles`)
//!
//! The turret type's loader FUN_00229530 moves the block's values into the type (+0x3ec..+0x400;
//! the names recovered by hashing, todo/233-campaign-turrets leads2 §14). Four types in the data,
//! the only object-type 29 (OT_ 0x1d) there is: the human turret h_13e090b2 (e05, e16, m08_b) and
//! h_fb6e2a46 (m03_b) on the model h_ee8ee849, the Shrike turret h_e2bbcbc5 (m09_x, m09_b, m09_c)
//! and h_f35e1e0e (m14_a-d) on h_0d80116a. A level places them as `turret-object`s (49 in all).

use super::bxml::Element;
use super::hash::h;

/// The `<base object-type>` of a turret type (OT_ 0x1d: the class FUN_000bf6d0's team branch
/// tests, 0xbf6e2; the turret object's vtable 0x394548).
pub const OBJECT_TURRET: i64 = 29;

/// The object type of the static base the levels stand the human turret on (#614): a `game-object`
/// of object-type 2 (static geometry), mesh h_1b0b40ec (3.8 m), 40 hit points, EXPLOSION x10, no
/// debris. e05, e16, m03_b and m08_b place one at the exact transform (position and height) of each
/// of their human turrets (h_13e090b2, m03_b's h_fb6e2a46): 1 + 1 + 2 + 4 pairs in the four levels'
/// files (decompiled/xml/<level>/levels-<level>.xml: e05's is the game-object named h_06bc85b3 at
/// 42.20804 50.76033 -58.8993 and the turret-object h_e6c32f56 at the same transform). The Shrike
/// turrets (m09, m14) have none. The turret's own blast (its debris list's h_fbb764a6, 80 EXPLOSION
/// within 3 m) kills it, and it stays (no debris list).
pub const HUMAN_TURRET_STAND: u32 = 0x1B0B_40EC;

/// A level's turret placement element (`<turret-object h_ff8051ee=T name ..>`; its item
/// attributes, `item-alignment` among them, through the item object's handler 0x14a0a0).
pub const H_TURRET_OBJECT: u32 = h("turret-object");

/// `rotation-object-name` (h_0e73afd7, the name recovered by hashing): the model part the
/// turret turns about its yaw hinge (type +0x3f0; the create 0x229610 finds it in the model,
/// turret +0x390). h_e9f6788d on all four types.
const H_YAW_PART: u32 = 0x0E73_AFD7;
/// `elevation-object-name` (h_e7f09b64): the part its pitch hinge turns (type +0x3f4, turret
/// +0x398). h_1975f964 on all four.
const H_PITCH_PART: u32 = 0xE7F0_9B64;
/// `rotation-rate-degrees` (h_1eb8a872): the yaw hinge's slew cap, degrees a second (type +0x3f8,
/// x pi / 180). 45 on the human turrets, 90 on the Shrike ones.
const H_YAW_RATE: u32 = 0x1EB8_A872;
/// `elevation-rate-degrees` (h_ee39c970): the pitch hinge's (type +0x3fc). 90 (89.99989) on all
/// four.
const H_PITCH_RATE: u32 = 0xEE39_C970;
/// `elevation-offset-degrees` (h_fcd2c0e2): added to the AI's wanted pitch (type +0x400). 0
/// everywhere.
const H_ELEVATION_OFFSET: u32 = 0xFCD2_C0E2;
/// `ui-data` (h_0f6c37d4): the block's child FUN_0018dd90 reads the turret HUD's values from
/// (type +0x404..+0x40d), `enable-auto-zoom` among them.
const H_UI_DATA: u32 = 0x0F6C_37D4;
/// `enable-auto-zoom` (h_00d71ab8, on `ui-data`): the gunner update zooms the view with the
/// trigger (type +0x40c, FUN_0022a7c0). true on all four types.
const H_AUTO_ZOOM: u32 = 0x00D7_1AB8;
/// The ring count (h_0e6fd478, on `ui-data`; type +0x404): how many of the controls widget's three
/// concentric rings the turret's HUD draws (FUN_000ca4e0 holds it to `MAX_RINGS`). 3 on the human
/// turrets, 1 on the Shrike ones.
const H_RINGS: u32 = 0x0E6F_D478;
/// `enable-reticule-motion` (h_f27b13b7, on `ui-data`; type +0x40d): the rings move with the sticks
/// (the controls widget's update 0xca980 tests the byte at 0xcad67 before it steps the ring offset
/// multiplier by 8). true on the human turrets, false on the Shrike ones.
const H_RETICLE_MOTION: u32 = 0xF27B_13B7;
/// Most rings the controls widget has (the table 0x38dd38's 3, which FUN_000ca4e0 puts in place of
/// a ring count over 2).
pub const MAX_RINGS: usize = 3;

/// A turret type's own block (FUN_00229530's values): what its object needs beyond the object
/// type (`ObjectType`: hit points, damage factors, debris, kill reward) and the weapon
/// (`WeaponDef`). #475 draws the two hinges at rest and gives the object its team; the rates and
/// the offset are for the turret's aim and AI (#477, #480).
#[derive(Clone, Debug, PartialEq)]
pub struct TurretType {
    /// the object type (`<base name>`: h_13e090b2 ...)
    pub name: u32,
    /// `alignment-type` (type +0x3ec): the team the create gives a new turret (0x229610), which
    /// a placement's `item-alignment` then overwrites (0x14a0a0). 1 (the enemies', SHRIKE) on all
    /// four; -1 without one
    pub alignment: i64,
    /// the yaw hinge's part (`H_YAW_PART`); 0 without one
    pub yaw_part: u32,
    /// the pitch hinge's part (`H_PITCH_PART`); 0 without one
    pub pitch_part: u32,
    /// the yaw hinge's slew cap (radians a second: `H_YAW_RATE` x pi / 180)
    pub yaw_rate: f32,
    /// the pitch hinge's slew cap (radians a second: `H_PITCH_RATE` x pi / 180)
    pub pitch_rate: f32,
    /// the AI's pitch offset (radians: `H_ELEVATION_OFFSET` x pi / 180)
    pub elevation_offset: f32,
    /// the view zooms with the trigger (`H_AUTO_ZOOM` on `H_UI_DATA`, type +0x40c): read by the
    /// gunner update (FUN_0022a7c0, play_turret_gun.rs). false without the block (the loader's
    /// default isn't traced: every turret type has one)
    pub auto_zoom: bool,
    /// the rings the turret's HUD draws (`H_RINGS`, at most `MAX_RINGS`): the controls widget's
    /// constructor FUN_000ca4e0 makes that many. 0 without the block
    pub rings: usize,
    /// the rings move with the sticks (`H_RETICLE_MOTION`, type +0x40d): read by the controls
    /// widget's update (0xca980, play_turret_hud.rs). false without the block
    pub reticle_motion: bool,
}

/// The turret types of an objecttypes document: each entry of its `<turret>` lists, by the
/// `<base name>` of the element with its object-type.
pub fn parse_turret_types(root: &Element) -> Vec<TurretType> {
    let num = |e: &Element, k: u32| e.attr(k).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32)));
    let part = |e: &Element, k: u32| e.attr(k).and_then(|v| v.as_hash()).filter(|&x| x != h("")).unwrap_or(0);
    root.children_named(h("turret")).flat_map(|l| l.children.iter()).filter_map(|t| {
        let name = t.walk().into_iter().find(|e| e.attr(h("object-type")).is_some()).and_then(|e| e.attr(h("name"))).and_then(|v| v.as_hash())
            .filter(|&x| x != 0 && x != h(""))?;
        Some(TurretType {
            name,
            alignment: t.attr(h("alignment-type")).and_then(|v| v.as_i64()).unwrap_or(-1),
            yaw_part: part(t, H_YAW_PART),
            pitch_part: part(t, H_PITCH_PART),
            yaw_rate: num(t, H_YAW_RATE).unwrap_or(0.0).to_radians(),
            pitch_rate: num(t, H_PITCH_RATE).unwrap_or(0.0).to_radians(),
            elevation_offset: num(t, H_ELEVATION_OFFSET).unwrap_or(0.0).to_radians(),
            auto_zoom: t.children_named(H_UI_DATA).next().and_then(|u| u.attr(H_AUTO_ZOOM)).and_then(|v| v.as_i64()).is_some_and(|v| v != 0),
            rings: t.children_named(H_UI_DATA).next().and_then(|u| u.attr(H_RINGS)).and_then(|v| v.as_i64()).map_or(0, |n| (n.max(0) as usize).min(MAX_RINGS)),
            reticle_motion: t.children_named(H_UI_DATA).next().and_then(|u| u.attr(H_RETICLE_MOTION)).and_then(|v| v.as_i64()).is_some_and(|v| v != 0),
        })
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bf::bxml::Value;

    /// e05's `<turret>` entry, as its objecttypes has it (the attributes the block's loader reads;
    /// the type's name on the innermost `<base>`; its `ui-data` after the weapon's `<base>`).
    #[test]
    fn the_turret_block_gives_its_hinges_and_team() {
        let el = |name: u32, attrs: Vec<(u32, Value)>, children: Vec<Element>| Element { name, attrs, children, text: None };
        let inner = el(h("base"), vec![(h("name"), Value::Hash(0x13E0_90B2)), (h("object-type"), Value::Int(29))], vec![]);
        let mesh = el(h("base"), vec![(h("mesh-name"), Value::Hash(0xEE8E_E849))], vec![inner]);
        let ui = el(H_UI_DATA, vec![(0x0E6F_D478, Value::Int(3)), (0xF0FC_BAF3, Value::Int(0)), (H_AUTO_ZOOM, Value::Bool(true)), (0xF27B_13B7, Value::Bool(true))], vec![]);
        let entry = el(0xE275_FB80, vec![(h("alignment-type"), Value::Int(1)), (H_YAW_RATE, Value::Int(45)), (H_PITCH_RATE, Value::Float(89.99989)),
                                         (H_YAW_PART, Value::Hash(0xE9F6_788D)), (H_PITCH_PART, Value::Hash(0x1975_F964)), (H_ELEVATION_OFFSET, Value::Int(0))],
                       vec![el(h("base"), vec![], vec![el(h("base"), vec![], vec![mesh])]), ui]);
        let root = el(0, vec![], vec![el(h("turret"), vec![], vec![entry])]);
        let t = parse_turret_types(&root);
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].name, t[0].alignment, t[0].yaw_part, t[0].pitch_part), (0x13E0_90B2, 1, 0xE9F6_788D, 0x1975_F964));
        assert!((t[0].yaw_rate - 45f32.to_radians()).abs() < 1e-6 && (t[0].pitch_rate - 89.99989f32.to_radians()).abs() < 1e-6);
        assert_eq!(t[0].elevation_offset, 0.0);
        assert!(t[0].auto_zoom);
        // (the ring count and the reticule motion: e05's human turret has three rings that move)
        assert_eq!((t[0].rings, t[0].reticle_motion), (3, true));
    }

    /// The Shrike turrets' `ui-data` (m09_b, m14_a: ring count 1, reticule motion false), and a count
    /// over the table's three held to it (FUN_000ca4e0).
    #[test]
    fn the_shrike_turret_has_one_ring_that_stays() {
        let el = |name: u32, attrs: Vec<(u32, Value)>, children: Vec<Element>| Element { name, attrs, children, text: None };
        let inner = el(h("base"), vec![(h("name"), Value::Hash(0xE2BB_CBC5)), (h("object-type"), Value::Int(29))], vec![]);
        let make = |rings: i64, motion: bool| {
            let ui = el(H_UI_DATA, vec![(H_RINGS, Value::Int(rings)), (H_AUTO_ZOOM, Value::Bool(true)), (H_RETICLE_MOTION, Value::Bool(motion))], vec![]);
            let entry = el(0xE275_FB80, vec![], vec![el(h("base"), vec![], vec![inner.clone()]), ui]);
            parse_turret_types(&el(0, vec![], vec![el(h("turret"), vec![], vec![entry])]))
        };
        let t = make(1, false);
        assert_eq!((t[0].rings, t[0].reticle_motion), (1, false));
        assert_eq!(make(7, true)[0].rings, MAX_RINGS);
    }
}
