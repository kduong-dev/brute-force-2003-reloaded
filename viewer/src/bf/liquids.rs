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
//! to the surface's vertices as a ground texture's is, or its largest triangle's own where the level
//! lays the texture tile by tile: `laid`), its surface's height in its model (the
//! water's ramp coordinate) and a picture of its first texture.

use std::path::Path;
use std::sync::Arc;

use super::archive::Archive;
use super::bxml::{self, Element};
use super::character::{Game, Geoset, LiquidType, H_LIQUID_OBJECT};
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
    /// (x, z, 1), the plane that fits the surface's vertices best (grounds.rs `fit`), or its largest
    /// triangle's where no one plane fits (`laid`)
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

/// How far (in repeats of the texture) the best plane may miss a vertex before `laid` takes the
/// surface as laid tile by tile. Reloaded's own: the levels' surfaces miss by 0.04 at
/// most or by 0.47 and more.
const TILED_MISS: f32 = 0.05;

/// How a level lays a liquid's texture on its surface `g`: the plane that fits its vertices' uv
/// (grounds.rs `fit`), or, where that misses one by more than TILED_MISS, the plane of the largest
/// triangle (seen from above). A surface laid tile by tile starts its uv again at each tile, so no one
/// plane fits it and the best one stretches the texture across the pool; inside a tile every triangle
/// has the level's own repeat. None as for `fit`.
fn laid(g: &Geoset) -> Option<[[f32; 3]; 2]> {
    let (mut uv, miss) = fit(g)?;
    if miss <= TILED_MISS {
        return Some(uv);
    }
    let mut largest = 0.0f32;
    for t in g.indices.chunks_exact(3) {
        let at = [t[0] as usize, t[1] as usize, t[2] as usize];
        if at.iter().any(|&i| i >= g.positions.len() || i >= g.uvs.len()) {
            continue;
        }
        let (p, q) = (at.map(|i| g.positions[i]), at.map(|i| g.uvs[i]));
        let (x1, z1, x2, z2) = (p[1][0] - p[0][0], p[1][2] - p[0][2], p[2][0] - p[0][0], p[2][2] - p[0][2]);
        // (twice its area from above: 0 for an upright or an empty triangle)
        let area = x1 * z2 - x2 * z1;
        if area.abs() <= largest {
            continue;
        }
        largest = area.abs();
        for (k, plane) in uv.iter_mut().enumerate() {
            let (u1, u2) = (q[1][k] - q[0][k], q[2][k] - q[0][k]);
            let (a, b) = ((u1 * z2 - u2 * z1) / area, (x1 * u2 - x2 * u1) / area);
            *plane = [a, b, q[0][k] - a * p[0][0] - b * p[0][2]];
        }
    }
    Some(uv)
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
        let Some(uv) = laid(g) else { continue };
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Tiles in a row along x, 4 m square and two triangles each, whose uv is `f` of (tile, x, z).
    fn tiles(n: usize, f: impl Fn(usize, f32, f32) -> [f32; 2]) -> Geoset {
        let mut g = Geoset { positions: vec![], normals: vec![], uvs: vec![], joints: vec![], weights: vec![], indices: vec![], material: 1,
                             indoor: false, frames: vec![] };
        for i in 0..n {
            let first = g.positions.len();
            for (x, z) in [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)] {
                let x = x + i as f32 * 4.0;
                g.positions.push([x, 1.0, z]);
                g.uvs.push(f(i, x, z));
            }
            g.indices.extend([0, 1, 2, 0, 2, 3].map(|k| first as u32 + k));
        }
        g
    }

    /// A surface laid by one plane keeps it; one that starts its uv again at each tile gets a tile's own
    /// repeat (4 m here), not the stretched one the best plane has.
    #[test]
    fn a_tiled_surface_keeps_its_repeat() {
        let whole = laid(&tiles(4, |_, x, z| [x / 8.0, z / 8.0])).expect("a plane");
        assert!((whole[0][0] - 0.125).abs() < 1e-5 && whole[0][1].abs() < 1e-5 && (whole[1][1] - 0.125).abs() < 1e-5, "{whole:?}");
        let g = tiles(4, |i, x, z| [(x - i as f32 * 4.0) / 4.0, z / 4.0]);
        let (stretched, miss) = fit(&g).expect("a plane");
        assert!(miss > TILED_MISS && stretched[0][0] < 0.1, "{stretched:?} {miss}");
        let uv = laid(&g).expect("a plane");
        assert!((uv[0][0] - 0.25).abs() < 1e-5 && uv[0][1].abs() < 1e-5 && (uv[1][1] - 0.25).abs() < 1e-5, "{uv:?}");
    }
}
