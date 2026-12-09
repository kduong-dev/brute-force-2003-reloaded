//! The liquids the levels pool (#186): what the map editor's pools offer (bf_play's
//! play_editor_pools.rs), read from the level archives on threads (`scan_all`) as the ground
//! textures are (grounds.rs), and drawn from their own archive (`Game::load_ground` holds its
//! materials and textures, as for a ground texture).
//!
//! A level's liquid is a placed object of class h_04366a6a (`water-lava-flow-object`,
//! character.rs H_LIQUID_OBJECT): its type (objecttypes `<h_fa2f5452>`, `LiquidType`) gives its
//! kind and what it does to whoever is in it, and its model's surface wears a liquid material
//! (BF_LavaMaterial h_f124a774 or BF_OceanMaterialBase h_0f8904b9, level_scene.rs
//! `liquid_materials`). Each liquid type a level places is a liquid here: its type's settings, its
//! surface's material, how its level lays that material's textures on (`LiquidKind::uv`, fitted
//! to the surface's vertices as a ground texture's is), its surface's height in its model (the
//! water's ramp coordinate) and a picture of its first texture.

use std::path::Path;
use std::sync::Arc;

use super::archive::Archive;
use super::bxml::{self, Element};
use super::character::{Game, LiquidType, H_LIQUID_OBJECT};
use super::grounds::{fit, picture, scan_each};
use super::hash::h;
use super::weapon::WeaponModel;
use crate::level_scene::{LIQUID_LAYERS, LIQUID_WATER};

/// A placed object's type attribute (level.rs H_TYPE): what a placed liquid's type is named by.
const H_TYPE: u32 = 0xFF80_51EE;

/// One liquid type a level places, as a liquid to pool.
#[derive(Clone, Debug)]
pub struct LiquidKind {
    /// its type's name (the objecttypes entry's `<base name>`, what a placed liquid's `type` names)
    pub name: u32,
    /// that type's settings (character.rs `LiquidType`: its kind, damage, effects and sounds)
    pub liquid: LiquidType,
    /// its surface's material (of one of the two liquid classes)
    pub material: u32,
    /// the texture its picture shows: its material's `texture-0`, else its `texture-1` (0: none)
    pub texture: u32,
    /// how its level lays the surface's textures on: the uv at model (x, z) is (`uv[0]`, `uv[1]`) .
    /// (x, z, 1), the plane that fits the surface's vertices best (grounds.rs `fit`)
    pub uv: [[f32; 3]; 2],
    /// the surface's highest vertex's height in its model (m): a water surface's ramp coordinate
    /// (level_scene.rs `water_mesh`: sdm_e10's pond and the e40 pools sit at 1, opaque; the e40
    /// ocean spans 0 to 1)
    pub model_height: f32,
    /// how many of its level's liquids are of it
    pub count: usize,
    /// its picture (grounds.rs `picture`): None without a texture
    pub picture: Option<Vec<u8>>,
}

impl LiquidKind {
    /// Its liquid-type in words: the LT_ names at 0x3be754 (character.rs `LiquidType::kind`).
    pub fn kind_word(&self) -> &'static str {
        kind_word(self.liquid.kind)
    }
}

/// A liquid-type in words (the LT_ names at 0x3be754: character.rs `LiquidType::kind`).
pub fn kind_word(kind: i64) -> &'static str {
    match kind {
        0 => "ocean water",
        1 => "swamp water",
        2 => "lava",
        3 => "toxic waste",
        4 => "sludge",
        5 => "chloride",
        _ => "liquid",
    }
}

/// One level archive's liquids (see the module's notes), in the order its level first places each
/// type: its level file's liquid objects, its object types (the liquids' and their meshes'), its
/// objects (the models) and materials, on `base`'s textures (common's) with its own library. A type
/// whose model has no surface of a liquid class is left out (none of the data's).
fn scan_archive(base: &Game, data_dir: &Path, archive: &str) -> Result<Vec<LiquidKind>, String> {
    let keep = |n: &str| ["levels-", "objects-", "materials-", "textures-", "objecttypes"].iter().any(|p| n.starts_with(p));
    let ar = Archive::open(&data_dir.join(format!("{archive}.tgz")), keep)?;
    let parse = |n: &str| bxml::parse(ar.get(n).unwrap_or(&[]), &base.schemas).map_err(|e| format!("{n}: {e}"));
    let Some(level) = ar.find("levels-", ".xmb").first().map(|n| parse(n)).transpose()? else { return Ok(vec![]) };
    // (the liquids' types, in the order first placed, and how many of each)
    let mut placed: Vec<(u32, usize)> = vec![];
    for e in level.walk().into_iter().filter(|e| e.name == H_LIQUID_OBJECT) {
        let Some(kind) = e.attr(H_TYPE).and_then(|v| v.as_hash()) else { continue };
        match placed.iter_mut().find(|p| p.0 == kind) {
            Some(p) => p.1 += 1,
            None => placed.push((kind, 1)),
        }
    }
    if placed.is_empty() {
        return Ok(vec![]);
    }
    let mut game = base.scenery_base();
    for n in ar.find("objecttypes", ".xmb") {
        let root: Element = parse(&n)?;
        game.add_liquid_types(&root);
        game.add_object_meshes(&root, None);
    }
    for n in ar.find("objects-", ".xmb") {
        let root: Element = parse(&n)?;
        let ivd = Arc::new(ar.get(&n.replace(".xmb", ".ivd")).unwrap_or(&[]).to_vec());
        game.add_objects(root, ivd, Arc::new(vec![]));
    }
    for n in ar.find("materials-", ".xmb") {
        game.add_materials(&parse(&n)?, |_| true);
    }
    game.load_textures(&ar, archive, true)?;
    let mut out = vec![];
    for (name, count) in placed {
        let (Some(liquid), Some(&arch)) = (game.liquids.get(&name).copied(), game.object_meshes.get(&name)) else { continue };
        let Ok(model) = WeaponModel::load(&game, arch) else { continue };
        let Some(g) = model.parts.iter().flat_map(|p| p.geosets.iter()).find(|g| [LIQUID_LAYERS, LIQUID_WATER].contains(&game.material_type(g.material))) else {
            continue;
        };
        let Some((uv, _)) = fit(g) else { continue };
        let texture = ["texture-0", "texture-1"].iter().find_map(|n| game.material_param_texture(g.material, h(n)).filter(|&t| t != 0 && t != h(""))).unwrap_or(0);
        let model_height = g.positions.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
        let picture = (texture != 0).then(|| game.texture_mips(texture)).flatten().and_then(|m| picture(&m));
        out.push(LiquidKind { name, liquid, material: g.material, texture, uv, model_height, count, picture });
    }
    Ok(out)
}

/// Every archive of `archives`' liquids (`scan_archive`), in the list's order, on the ground
/// textures' threads (grounds.rs `scan_each`); `base` gives each archive common's textures (a Game
/// from `Game::scenery_base`). Per archive its liquids or why it couldn't be read.
pub fn scan_all(base: &Game, data_dir: &Path, archives: &[String]) -> Vec<(String, Result<Vec<LiquidKind>, String>)> {
    scan_each(archives, |a| scan_archive(base, data_dir, a))
}
