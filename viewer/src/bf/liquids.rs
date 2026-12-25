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
//! to the surface's vertices as a ground texture's is, or a square plane of its
//! usual size where no plane fits: `laid`), its surface's height in its model (the
//! water's ramp coordinate) and a picture of its first texture.

use std::path::Path;
use std::sync::Arc;

use bevy::math::{Vec2, Vec3};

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
    /// (x, z, 1), the plane that fits the surface's vertices best (grounds.rs `fit`), or a square one of
    /// the surface's usual size where no one plane fits (`laid`)
    pub uv: [[f32; 3]; 2],
    /// the most the best plane misses one of the surface's vertices by, in repeats: over PLANE_MISS,
    /// `uv` isn't that plane (`laid`)
    pub miss: f32,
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

/// How far (in repeats of the texture) the best plane may miss a vertex before `laid` gives it up.
/// Reloaded's own: the levels' surfaces miss by 0.04 at most or by 0.47 and more.
const PLANE_MISS: f32 = 0.05;

/// How a level lays a liquid's texture on its surface `g`: the plane that fits its vertices' uv
/// (grounds.rs `fit`), or, where that misses one by more than PLANE_MISS, a square one of the
/// surface's usual size (`usual_size`). No one plane fits a wide sheet laid unevenly (e13's lava,
/// e40's ocean), a flow whose texture follows its slopes (e40's, m02's and m04_a's lava) or a ball
/// (m14_c's chloride), and the best one stretches the texture across the pool. The square one is
/// Reloaded's own: a flat pool can have such a surface's size, not its flow. With what the best plane misses by; None as for `fit`.
fn laid(g: &Geoset) -> Option<([[f32; 3]; 2], f32)> {
    let (uv, miss) = fit(g)?;
    if miss <= PLANE_MISS {
        return Some((uv, miss));
    }
    let Some((size, mirrored)) = usual_size(g) else { return Some((uv, miss)) };
    // (u runs along x the way the best plane has it, v along z as the surface's handedness wants, both
    // from where the best plane starts them)
    let u = if uv[0][0] < 0.0 { -1.0 / size } else { 1.0 / size };
    Some(([[u, 0.0, uv[0][2]], [0.0, if mirrored { -u } else { u }, uv[1][2]]], miss))
}

/// The side (m) of one repeat of the texture on a surface, measured along the surface, half of its area
/// having a larger one and half a smaller; and whether most of it, seen from above, has its texture
/// mirrored (u to v turning the other way than x to z): not where the two sides are level within a
/// thousandth, as on m14_c's ball. None without a triangle the texture lies on.
fn usual_size(g: &Geoset) -> Option<(f32, bool)> {
    let mut sizes: Vec<(f32, f32)> = vec![];
    let mut turn = 0.0f32;
    for t in g.indices.chunks_exact(3) {
        let at = [t[0] as usize, t[1] as usize, t[2] as usize];
        if at.iter().any(|&i| i >= g.positions.len() || i >= g.uvs.len()) {
            continue;
        }
        let p = at.map(|i| Vec3::from(g.positions[i]));
        let q = at.map(|i| Vec2::from(g.uvs[i]));
        // (each twice its area: on the surface, from above with its sign, in the texture with its sign)
        let across = (p[1] - p[0]).cross(p[2] - p[0]);
        let (area, above, texture) = (across.length(), -across.y, (q[1] - q[0]).perp_dot(q[2] - q[0]));
        let size = (area / texture.abs()).sqrt();
        if area > 0.0 && size.is_finite() {
            sizes.push((size, area));
            turn += above * texture.signum();
        }
    }
    sizes.sort_by(|a, b| a.0.total_cmp(&b.0));
    let half = sizes.iter().map(|s| s.1).sum::<f32>() / 2.0;
    let mut sum = 0.0;
    let size = sizes.iter().find(|s| {
        sum += s.1;
        sum >= half
    })?;
    Some((size.0, turn < -half * 0.002))
}

/// One level archive's liquids (see the module's notes), in the order its level first places each
/// type: its level file's liquid objects, its object types (the liquids' and their meshes'), its
/// objects (the models) and materials, on `base`'s textures (common's) with its own library. A type
/// whose model has no surface of a liquid class is left out (the surf bands, material class h_06591b8a:
/// e05's h_ece19bac, e40's and sdm_e40's h_ecb03551).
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
        let Some((uv, miss)) = laid(g) else { continue };
        let texture = ["texture-0", "texture-1"].iter().find_map(|n| game.material_param_texture(g.material, h(n)).filter(|&t| t != 0 && t != h(""))).unwrap_or(0);
        let model_height = g.positions.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
        let picture = (texture != 0).then(|| game.texture_mips(texture)).flatten().and_then(|m| picture(&m));
        out.push(LiquidKind { name, liquid, material: g.material, texture, uv, miss, model_height, count, picture });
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

    /// A surface laid by one plane keeps it; one no plane fits gets a square one of the size most of its
    /// area has (4 m here), not the best plane's stretched one, the way round the surface has it, and
    /// measured along a slope rather than from above.
    #[test]
    fn a_surface_no_plane_fits_keeps_its_usual_size() {
        let near = |a: f32, b: f32| (a - b).abs() < 1e-5;
        let (whole, _) = laid(&tiles(4, |_, x, z| [x / 8.0, z / 8.0])).expect("a plane");
        assert!(near(whole[0][0], 0.125) && near(whole[0][1], 0.0) && near(whole[1][1], 0.125), "{whole:?}");
        // (three tiles in four at 4 m a repeat, the first at 1 m; each starts its uv again)
        let uneven = |side: f32| move |i: usize, x: f32, z: f32| {
            let size = if i == 0 { 1.0 } else { 4.0 };
            [(x - i as f32 * 4.0) / size, side * z / size]
        };
        for side in [1.0, -1.0] {
            let g = tiles(4, uneven(side));
            let (stretched, miss) = fit(&g).expect("a plane");
            assert!(miss > PLANE_MISS && !near(stretched[0][0].abs(), 0.25), "{stretched:?} {miss}");
            let (uv, _) = laid(&g).expect("a plane");
            assert!(near(uv[0][0].abs(), 0.25) && near(uv[0][1], 0.0) && near(uv[1][0], 0.0), "{uv:?}");
            assert!(near(uv[1][1], side * uv[0][0]), "{side}: {uv:?}");
        }
        // (stood up on a slope three times as long as it is wide from above, a repeat covers more of it)
        let mut slope = tiles(4, uneven(1.0));
        slope.positions.iter_mut().for_each(|p| p[1] = p[2] * 8f32.sqrt());
        let (uv, _) = laid(&slope).expect("a plane");
        assert!(near(uv[0][0].abs(), 0.25 / 3f32.sqrt()), "{uv:?}");
    }

    /// Every level's liquids with their plane and what the best one misses by, printed (what
    /// viewer/docs/editor.md's "The list" sums up): none misses by about PLANE_MISS. Ignored: it needs the
    /// game's data (BF_DATA_DIR, else ../Brute Force/data); run it with
    /// `cargo test --lib -- --ignored the_levels_liquids --nocapture`.
    #[test]
    #[ignore = "needs the game's data"]
    fn the_levels_liquids_and_their_planes() {
        let dir = std::env::var_os("BF_DATA_DIR").map(std::path::PathBuf::from).unwrap_or_else(|| "../Brute Force/data".into());
        let game = Game::load(&dir).expect("the game's data");
        let mut names: Vec<String> = std::fs::read_dir(&dir).expect("the data").filter_map(|e| e.ok())
            .filter_map(|e| e.file_name().to_str().and_then(|n| n.strip_suffix(".tgz")).map(String::from))
            .filter(|n| !["common", "mp_common", "splash_screen"].contains(&n.as_str())).collect();
        names.sort();
        let (mut liquids, mut square) = (0, 0);
        for (a, r) in scan_all(&game.scenery_base(), &dir, &names) {
            for k in r.unwrap_or_else(|e| panic!("{a}: {e}")) {
                let sides = k.uv.map(|[a, b, _]| 1.0 / a.hypot(b));
                println!("{a} h_{:08x} {}: misses {:.3}, repeats {:.1} x {:.1} m, u {:.5?} v {:.5?}", k.name, k.kind_word(), k.miss, sides[0], sides[1], k.uv[0], k.uv[1]);
                assert!(k.miss < 0.04 || k.miss > 0.4, "{a} h_{:08x}: misses by {}, near PLANE_MISS", k.name, k.miss);
                liquids += 1;
                square += (k.miss > PLANE_MISS) as usize;
            }
        }
        println!("{liquids} liquids, {square} of them with a square plane");
        assert!(liquids > 50 && square > 0);
    }
}
