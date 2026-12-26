//! Brute Force data readers (`bf`) and Bevy scene helpers (`scene`), shared by the viewer
//! (`bf_viewer`), Brute Force Reloaded (`bf_play`) and `glb_viewer`; where the game's files are
//! (`game_dir`, #762), which bf_play, bf_level and bf_viewer look up the same way; and the import of
//! those files out of the player's disc image (`import`, #763, with `sha1`), and the conversions with
//! the player's ffmpeg that end the import: its movies (`movies`, #764) and the Game Demos launcher's
//! files (`demos`, #790).
pub mod bf;
pub mod demos;
pub mod game_dir;
pub mod import;
pub mod movies;
pub mod sha1;
pub mod scene;
pub mod level_scene;
pub mod glare;
pub mod arena;
// Reloaded's own models, built into the program, and the light of their engines (#1022).
pub mod own_models;
pub mod engine_glow;
pub mod ale_fx;
pub mod digest;
// The game's icon picture as pixels and .ico files (#849): build.rs and the runtime icon.
pub mod icon_art;
pub mod json;
