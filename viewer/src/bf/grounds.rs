//! The ground textures every level's terrain is drawn with (#195): what the map editor's paint
//! (play_editor_ground.rs, play_editor_paint.rs) offers, read from the level archives on threads
//! (`scan_all`), and a picked one's archive loaded on its own to draw it from (`Game::load_ground`).
//!
//! A level's terrain is its file's `<Terrain mesh-name>` mesh (`Level::terrain_geosets`), one geoset
//! a layer: the ground, then the layers its masks blend over it (levels/terrain.md). Each layer's
//! material is of the terrain class (h_0ec4edf0, `BF_DetailTextureBlend`), and each is a ground
//! texture here: its colour texture as its level lays it on (`GroundTexture::uv`, fitted to its
//! geoset's vertices), with a small picture of it for the editor's list. Its detail and its bump map
//! are read from its material when it's drawn (level_scene.rs `terrain_detail`).

use std::path::Path;
use std::sync::Arc;

use super::archive::Archive;
use super::bxml::{self, Element};
use super::character::{Game, Geoset};
use super::hash::h;
use super::level::Level;
use super::texture::Mips;

/// The size of a ground texture's picture (px a side): the editor's thumbnails' (play_thumbs.rs
/// THUMB_PX), so its grid shows it as it shows a rendered piece.
pub const PICTURE_PX: u32 = 128;
/// At most this many archives are read at once (`scan_all`): each holds its objects' vertices and its
/// texture library while it's read (10 to 20 MB), so the scan's peak stays bounded on a many-core PC
/// (pieces.rs SCAN_THREADS's reason).
const SCAN_THREADS: usize = 8;

/// One terrain layer of a level as a ground texture to paint with.
#[derive(Clone, Debug)]
pub struct GroundTexture {
    /// its layer's material (of the terrain class)
    pub material: u32,
    /// its colour texture (`Game::material_texture`)
    pub texture: u32,
    /// which layer of its level's terrain it is: 0 the ground, the others blended over it
    pub layer: usize,
    /// how its level lays it on: the colour's (u, v) at world (x, z) is (`uv[0]`, `uv[1]`) . (x, z,
    /// 1), the plane that fits its geoset's vertices best (least squares; `fit`)
    pub uv: [[f32; 3]; 2],
    /// how far the fit misses its vertices' own uv (the most, in uv units: 0.01 is a hundredth of a
    /// repeat)
    pub miss: f32,
    /// how many triangles it has in its level
    pub triangles: usize,
    /// its picture: PICTURE_PX square, sRGB RGBA, opaque (`picture`); None if its texture isn't in
    /// the archive nor common's
    pub picture: Option<Vec<u8>>,
}

impl GroundTexture {
    /// How far one repeat of the texture reaches across the ground (m): 1 over how fast u changes.
    pub fn repeat(&self) -> f32 {
        let [a, b, _] = self.uv[0];
        1.0 / (a * a + b * b).sqrt().max(1e-6)
    }
}

/// The plane (a x + b z + c) that fits each of a geoset's uv channels best over its vertices (least
/// squares, in f64), and the most it misses a vertex by. None for a geoset with fewer than three
/// vertices, or whose vertices lie on a line.
pub fn fit(g: &Geoset) -> Option<([[f32; 3]; 2], f32)> {
    let n = g.positions.len().min(g.uvs.len());
    if n < 3 {
        return None;
    }
    // (the normal equations of [x z 1] . (a b c) = u, about the vertices' mean for their condition)
    let (mx, mz) = g.positions[..n].iter().fold((0.0f64, 0.0f64), |(x, z), p| (x + p[0] as f64, z + p[2] as f64));
    let (mx, mz) = (mx / n as f64, mz / n as f64);
    let (mut sxx, mut sxz, mut szz) = (0.0f64, 0.0f64, 0.0f64);
    let mut su = [[0.0f64; 3]; 2];
    for (p, t) in g.positions[..n].iter().zip(&g.uvs[..n]) {
        let (x, z) = (p[0] as f64 - mx, p[2] as f64 - mz);
        sxx += x * x;
        sxz += x * z;
        szz += z * z;
        for k in 0..2 {
            su[k][0] += x * t[k] as f64;
            su[k][1] += z * t[k] as f64;
            su[k][2] += t[k] as f64;
        }
    }
    let det = sxx * szz - sxz * sxz;
    if det.abs() < 1e-9 * (sxx * szz).max(1e-12) {
        return None;
    }
    let mut out = [[0.0f32; 3]; 2];
    for k in 0..2 {
        let a = (su[k][0] * szz - su[k][1] * sxz) / det;
        let b = (su[k][1] * sxx - su[k][0] * sxz) / det;
        let c = su[k][2] / n as f64 - a * mx - b * mz;
        out[k] = [a as f32, b as f32, c as f32];
    }
    let miss = g.positions[..n].iter().zip(&g.uvs[..n]).map(|(p, t)| {
        (0..2).map(|k| (out[k][0] * p[0] + out[k][1] * p[2] + out[k][2] - t[k]).abs()).fold(0.0f32, f32::max)
    }).fold(0.0f32, f32::max);
    Some((out, miss))
}

/// A texture's picture, PICTURE_PX square: its first mip level no bigger than that (the 128 of a
/// 256-texel texture), sampled to the square (nearest) where it isn't one, opaque (a terrain layer's
/// colour is drawn opaque, its alpha being its mask's: level_scene.rs `material`).
pub fn picture(mips: &Mips) -> Option<Vec<u8>> {
    let l = mips.levels.iter().find(|l| l.w <= PICTURE_PX && l.h <= PICTURE_PX).or(mips.levels.last())?;
    if l.w == 0 || l.h == 0 || l.px.len() < (l.w * l.h * 4) as usize {
        return None;
    }
    let mut out = Vec::with_capacity((PICTURE_PX * PICTURE_PX * 4) as usize);
    for y in 0..PICTURE_PX {
        let sy = (y * l.h / PICTURE_PX) as usize;
        for x in 0..PICTURE_PX {
            let sx = (x * l.w / PICTURE_PX) as usize;
            let i = (sy * l.w as usize + sx) * 4;
            out.extend_from_slice(&[l.px[i], l.px[i + 1], l.px[i + 2], 255]);
        }
    }
    Some(out)
}

/// One level archive's ground textures (see the module's notes), its layers in order: its level file,
/// objects (the terrain mesh and its vertices) and materials read on `base`'s textures (common's) with
/// its own texture library. A material its terrain uses twice is listed once. An archive with no level
/// file, or whose terrain mesh is on no archive (sdm_m07's: the map is all objects), has none.
fn scan_archive(base: &Game, data_dir: &Path, archive: &str) -> Result<Vec<GroundTexture>, String> {
    let keep = |n: &str| ["levels-", "objects-", "materials-", "textures-"].iter().any(|p| n.starts_with(p));
    let ar = Archive::open(&data_dir.join(format!("{archive}.tgz")), keep)?;
    let parse = |n: &str| bxml::parse(ar.get(n).unwrap_or(&[]), &base.schemas).map_err(|e| format!("{n}: {e}"));
    let Some(level) = ar.find("levels-", ".xmb").first().map(|n| parse(n)).transpose()? else { return Ok(vec![]) };
    let walk = level.walk();
    let Some(terrain) = walk.iter().find(|e| e.name == h("Terrain")).map(|t| (*t).clone()) else { return Ok(vec![]) };
    drop(walk);
    let mut game = base.scenery_base();
    for n in ar.find("objects-", ".xmb") {
        let root: Element = parse(&n)?;
        let ivd = Arc::new(ar.get(&n.replace(".xmb", ".ivd")).unwrap_or(&[]).to_vec());
        // (no collision surfaces: the vertices are all it needs)
        game.add_objects(root, ivd, Arc::new(vec![]));
    }
    for n in ar.find("materials-", ".xmb") {
        game.add_materials(&parse(&n)?, |_| true);
    }
    game.load_textures(&ar, archive, true)?;
    let Ok(geosets) = Level::terrain_geosets(&game, &terrain) else { return Ok(vec![]) };
    let mut out: Vec<GroundTexture> = vec![];
    for (layer, g) in geosets.iter().enumerate() {
        if let Some(t) = out.iter_mut().find(|t| t.material == g.material) {
            t.triangles += g.indices.len() / 3;
            continue;
        }
        let Some(texture) = game.material_texture(g.material) else { continue };
        let Some((uv, miss)) = fit(g) else { continue };
        out.push(GroundTexture { material: g.material, texture, layer, uv, miss, triangles: g.indices.len() / 3,
                                 picture: game.texture_mips(texture).and_then(|m| picture(&m)) });
    }
    Ok(out)
}

/// Every archive of `archives`' ground textures (`scan_archive`), in the list's order, on the scan's
/// threads (`scan_each`); `base` gives each archive common's textures (a Game from
/// `Game::scenery_base`). Per archive its textures or why it couldn't be read.
pub fn scan_all(base: &Game, data_dir: &Path, archives: &[String]) -> Vec<(String, Result<Vec<GroundTexture>, String>)> {
    scan_each(archives, |a| scan_archive(base, data_dir, a))
}

/// `scan` run on every archive of `archives`, on up to SCAN_THREADS threads, each taking the next: per
/// archive, in the list's order, what it gave, or why not (a reader that panicked: "its reader
/// stopped"). The ground textures' (`scan_all`) and the liquids' (liquids.rs, #186).
pub fn scan_each<T: Send>(archives: &[String], scan: impl Fn(&str) -> Result<T, String> + Sync) -> Vec<(String, Result<T, String>)> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, SCAN_THREADS.min(archives.len().max(1)));
    let mut found: Vec<Option<Result<T, String>>> = (0..archives.len()).map(|_| None).collect();
    std::thread::scope(|s| {
        let workers: Vec<_> = (0..threads).map(|_| s.spawn(|| {
            let mut mine = vec![];
            loop {
                let i = next.fetch_add(1, Ordering::SeqCst);
                let Some(a) = archives.get(i) else { break };
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan(a))).unwrap_or_else(|_| Err("its reader stopped".into()));
                mine.push((i, r));
            }
            mine
        })).collect();
        for w in workers {
            for (i, r) in w.join().unwrap_or_default() {
                found[i] = Some(r);
            }
        }
    });
    archives.iter().zip(found).map(|(a, r)| (a.clone(), r.unwrap_or_else(|| Err("not read".into())))).collect()
}

impl Game {
    /// Load `archive`'s materials and texture library (the textures-*.xmb and the .tex, kept whole):
    /// what its ground textures are drawn from (play_editor_paint.rs), on a Game from `scenery_base`.
    /// Entries already loaded win, but for textures, as `load_scenery`'s. How many bytes of texture
    /// data it keeps.
    pub fn load_ground(&mut self, data_dir: &Path, archive: &str) -> Result<usize, String> {
        let keep = |n: &str| n.starts_with("materials-") || n.starts_with("textures-");
        let ar = Archive::open(&data_dir.join(format!("{archive}.tgz")), keep)?;
        for n in ar.find("materials-", ".xmb") {
            let root = bxml::parse(ar.get(&n).unwrap_or(&[]), &self.schemas).map_err(|e| format!("{n}: {e}"))?;
            self.add_materials(&root, |_| true);
        }
        self.load_textures(&ar, archive, true)?;
        Ok(ar.find("textures-", ".tex").iter().filter_map(|n| ar.get(n)).map(|d| d.len()).sum())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A geoset of a grid's vertices whose uv is `f` of (x, z).
    fn grid(f: impl Fn(f32, f32) -> [f32; 2]) -> Geoset {
        let mut g = Geoset { positions: vec![], normals: vec![], uvs: vec![], joints: vec![], weights: vec![], indices: vec![], material: 1,
                             indoor: false, frames: vec![] };
        for j in 0..5 {
            for i in 0..5 {
                let (x, z) = (i as f32 * 2.0 - 30.0, j as f32 * 2.0 + 7.0);
                g.positions.push([x, (i * j) as f32 * 0.3, z]);
                g.uvs.push(f(x, z));
            }
        }
        g
    }

    /// A planar uv is fitted exactly, whatever the heights: its plane, its repeat, no miss.
    #[test]
    fn a_planar_uv_is_fitted() {
        let g = grid(|x, z| [x / 8.0 + 0.25, -z / 8.0]);
        let (uv, miss) = fit(&g).expect("a fit");
        let t = GroundTexture { material: 1, texture: 2, layer: 0, uv, miss, triangles: 0, picture: None };
        assert!((uv[0][0] - 0.125).abs() < 1e-5 && uv[0][1].abs() < 1e-5 && (uv[0][2] - 0.25).abs() < 1e-4, "{uv:?}");
        assert!(uv[1][0].abs() < 1e-5 && (uv[1][1] + 0.125).abs() < 1e-5 && uv[1][2].abs() < 1e-4, "{uv:?}");
        assert!(miss < 1e-4 && (t.repeat() - 8.0).abs() < 1e-3, "{miss} {}", t.repeat());
        // (a uv that isn't a plane misses by what it bends)
        let (_, bent) = fit(&grid(|x, z| [x / 8.0 + (z * 0.5).sin() * 0.1, z / 8.0])).expect("a fit");
        assert!(bent > 0.05, "{bent}");
        // (vertices on a line give no plane)
        let mut line = grid(|x, z| [x, z]);
        line.positions.iter_mut().for_each(|p| p[2] = 0.0);
        assert!(fit(&line).is_none());
    }

    /// A picture is the texture's 128 level, opaque; a smaller texture is sampled up to the size.
    #[test]
    fn a_picture_is_the_128_level() {
        let level = |w: u32, v: u8| super::super::texture::MipLevel { w, h: w, px: (0..w * w).flat_map(|_| [v, v, v, 7]).collect() };
        let mips = Mips { levels: vec![level(256, 10), level(128, 20), level(64, 30)] };
        let p = picture(&mips).expect("a picture");
        assert_eq!(p.len(), (PICTURE_PX * PICTURE_PX * 4) as usize);
        assert!(p.chunks_exact(4).all(|t| t == [20, 20, 20, 255]));
        let small = picture(&Mips { levels: vec![level(32, 40)] }).expect("a picture");
        assert_eq!(small.len(), (PICTURE_PX * PICTURE_PX * 4) as usize);
        assert!(small.chunks_exact(4).all(|t| t == [40, 40, 40, 255]));
    }

    /// Every level's ground textures as the scan finds them, printed: its layers, their textures, their
    /// repeat and how well the plane fits their uv. Ignored: it needs the game's data (BF_DATA_DIR,
    /// else ../Brute Force/data); run it with `cargo test --lib -- --ignored every_level --nocapture`.
    #[test]
    #[ignore = "needs the game's data"]
    fn every_levels_ground_textures() {
        let dir = std::env::var_os("BF_DATA_DIR").map(std::path::PathBuf::from).unwrap_or_else(|| "../Brute Force/data".into());
        let game = Game::load(&dir).expect("the game's data");
        let mut names: Vec<String> = std::fs::read_dir(&dir).expect("the data").filter_map(|e| e.ok())
            .filter_map(|e| e.file_name().to_str().and_then(|n| n.strip_suffix(".tgz")).map(String::from))
            .filter(|n| !["common", "mp_common", "splash_screen"].contains(&n.as_str())).collect();
        names.sort();
        let t = std::time::Instant::now();
        let found = scan_all(&game.scenery_base(), &dir, &names);
        let secs = t.elapsed().as_secs_f32();
        let (mut levels, mut textures, mut worst) = (0, 0, 0.0f32);
        for (a, r) in &found {
            match r {
                Ok(v) => {
                    levels += !v.is_empty() as usize;
                    textures += v.len();
                    for t in v {
                        worst = worst.max(t.miss);
                        println!("{a} layer {} material h_{:08x} texture h_{:08x}: repeat {:.2} m, u {:.4?} v {:.4?}, misses {:.4}, {} triangles{}",
                                 t.layer, t.material, t.texture, t.repeat(), t.uv[0], t.uv[1], t.miss, t.triangles,
                                 if t.picture.is_some() { "" } else { ", no picture" });
                    }
                }
                Err(e) => println!("{a}: {e}"),
            }
        }
        println!("{textures} ground textures of {levels} levels in {secs:.1} s; the worst fit misses by {worst:.4}");
        assert!(levels > 40 && textures > 100, "{levels} levels, {textures} textures");
    }
}
