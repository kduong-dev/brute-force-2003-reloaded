//! The HUD fading out with the letterbox's bars (#380; found in #222 and #282). Written from the
//! code (the addresses are in viewer/docs/code-map/cutscenes.md, "Cutscenes"): the HUD's update
//! FUN_000b8e30 sets the HUD's alpha, every frame, to clamp(1 - 2 x the bars' amount, 0, 1) (the
//! view's +0x78, `script::Cutscenes::bars`), and every top-level widget's draw takes it
//! (FUN_000bb170), which hands it to the widget's own draws as a multiplier of their alpha. So the
//! HUD is whole with the bars out, fades as they come in, is gone by half bars and comes back as
//! they go. The takes agree (viewer/docs/cutscenes.md, "The letterbox"): take03 has no HUD at 26.3
//! s with the bars at 0.37 of full, a faint one at 26.4 s (0.17) and all of it at 26.6 s; take09 at
//! 39.95 s has it half there at 0.14. Before #380 the demo cut it at 0.25 of full, a fit.
//!
//! **The death's fade** (#86) is a second use of the same machinery. The controlled character's
//! bars panel (the health and stamina box, widget 0xb83c0) and weapon panel (0xcc710) each test their
//! character's dead bit in their update: dead, the widget's fade rate is 127; alive, its fade level is
//! 255 and the rate 0, every frame. FUN_000ba730 takes rate x dt off the level, truncated to a whole
//! level: 5 a frame at the game's 30, a straight line from 255 to 0 in 51 frames, 1.70 s from the death
//! frame (the item box's, play_itembox.rs, is the same widget rule: its `DEATH_FADE_RATE` is the one
//! used here, and its draw takes its level on the same blend, `drawn_level`). Every widget's draw takes
//! its level (FUN_000bb170), so everything the two panels draw fades with it, and nothing else does:
//! the radar and its portraits, the labels, the popups and the hint lines have no such test. Nothing
//! fades back in: each squad member's HUD entry has panels of its
//! own that are held at 255 while it lives, so the next member's HUD is whole on the hand-over's first
//! frame (here: the controlled player is alive again, so the level is 1 at once), and with nobody left
//! the panels stay out. Recording `Friendly Fire 2 + Death Cam.mp4` (todo/86-death-hud): the stamina
//! fill's strength against the picture behind it is 0.93 / 0.83 / 0.69 / 0.55 / 0.41 / 0.25 / 0.11 /
//! 0.03 / 0 at 0.117 / 0.267 / 0.517 / 0.767 / 1.017 / 1.267 / 1.517 / 1.667 / 1.717 s after the death,
//! 1 - t / 1.70 within 0.02; the bars' frame, both icons, the weapon panel and the item box go with it,
//! gone by frame 1803 for a death at 1700. The nodes are marked `hud::DeathFade`, and `apply` multiplies
//! the level, on the demo's blend (`HudFade::drawn_death`), into theirs.
//!
//! **A pilot's HUD** (#1036, play_flight_hud.rs, **Reloaded's own**: the game has no vehicle's) is a third use of it: as it fades in, what stands where it
//! does or is of no use to a pilot fades out (`HudFade::aside`), the weapon panel, a chopper pilot's bars, and with the view from the cockpit the radar's
//! panel. They are back at once when it goes.
//!
//! The mission title card (play_title.rs) is a widget FUN_000bb170 doesn't give the alpha
//! ([hud+0x135c], the credits' parent), so it isn't touched: it is not a `HudRoot`.
//!
//! **How it is drawn.** Bevy's UI has no group opacity, and the HUD's parts set their own colours
//! and alphas each frame (the pings' fades, the portraits' flashes, the messages), so the alpha is
//! not written into them. It is applied to what the UI hands the renderer: after Bevy's extract
//! systems have made each node's quad or glyph run (`ExtractedUiNodes`), the ones that belong to a
//! `HudRoot` (the HUD, the item box, the Squad Command menu and the hint lines, the four roots the
//! cutscene's bars used to hide, then the special-use ring, play_special_use.rs, and the cash
//! display's popups, play_cash_display.rs) have their alpha multiplied by the share the HUD's
//! alpha comes to on the demo's blend (`HudFade::drawn`). That is the game's own multiply too: each
//! of a widget's draws takes the alpha, layer by layer, not the widget as a group.
//!
//! **The blend.** The console blends the stored sRGB values and Bevy blends in linear light, so
//! the same alpha doesn't give the same picture, and a fade is drawn with the alpha raised to a
//! power (`BLEND_POWER`, 1.4). It is not the 2.2 of play_hud.rs's and play_title.rs's fades:
//! 2.2 is exact for a layer over black (those fades are over the title's black bars or a dark
//! ground), but over a lit picture the power that gives the console's result is lower and
//! depends on the backdrop. A worked example: a layer of stored value s 0.9 over a picture of
//! d 0.45 at the game's alpha 0.33 comes out at an effective stored alpha of 0.13 with 2.2,
//! 0.29 with 1.4 and 0.43 with 1.0, where the console's is 0.33. So no single power is right for
//! every part (the radar's dark glass, the ammo panel's bright digits), and the takes' per-frame
//! strengths settled 1.4 as the best compromise (cutscenes.md, "The letterbox"). The real fix,
//! blending the UI in the console's stored values, is a follow-up (the same issue as the lamps'
//! glow, #379).
//!
//! The scope's frame and Flint's overlay (play_scope_view.rs) are drawn in their own pass in the
//! console's blend, so that pass takes the HUD's alpha itself (`HudFade::alpha`), not `drawn`.
//!
//! Test hook: BF_HUD_FADE_LOG=1 prints the HUD's alpha at each frame it changes (with the bars'
//! amount), to compare with the takes' brightness, and the death fade's level at each frame it changes.

use std::collections::HashSet;

use bevy::render::{Extract, ExtractSchedule, RenderApp};
use bevy::ui::{ExtractedUiNodes, RenderUiSystem};

use super::*;

/// The alpha the bars leave the HUD, clamp(1 - `FADE_PER_BAR` x the bars' amount, 0, 1): the HUD
/// update's FUN_000b8e30 doubles the amount (so the HUD is gone at half bars).
const FADE_PER_BAR: f32 = 2.0;
/// The power the alpha is raised to for the demo's blend, which is linear light where the console
/// blends the stored sRGB values: a FIT, 1.4, not the 2.2 of play_hud.rs's fades and play_title.rs
/// `SRGB_POWER`. The takes' HUD is the game's alpha itself in stored values (take03's bars going
/// out at video 28.7-29.3 s and take09's coming in at 39.7-40.3 s: the health bar's strength is
/// 0.87 / 0.75 / 0.60 / 0.45 / 0.34 / 0.21 at bars 0.05 / 0.13 / 0.19 / 0.25 / 0.33 / 0.39, the
/// game's 0.90 / 0.75 / 0.61 / 0.50 / 0.34 / 0.22). The demo's frames through the same
/// transition (the stored-value alpha per region, cutscenes.md) read 0.14-0.22 at the game's 0.33
/// with 2.2, 0.37-0.44 with 1.0, and 0.32 (health bar) to 0.42 (radar, item box) with 1.4: the
/// best single power over the HUD's parts. It is below 2.2 because 2.2 is exact only for a layer
/// over black; over a lit picture the power the console's stored-value blend needs is lower and
/// depends on the backdrop (a stored 0.9 over 0.45 at the game's alpha 0.33: effective 0.13 with
/// 2.2, 0.29 with 1.4, 0.43 with 1.0), so the parts differ (the module notes).
const BLEND_POWER: f32 = 1.4;
/// The death's fade rate, levels of whole a second: the bars panel's and the weapon panel's update
/// write the fade rate 127 (0x42ff0000, 0xb83f9 / 0xcc90e: these and the item widget's 0xabc79 are
/// its only uses) while their character is dead, and FUN_000ba730 takes rate x dt off the level,
/// truncated to a whole one (0x2ebf10): 5 a frame at the game's 30 a second, 150 a second, 255 to 0
/// in 1.70 s. It is the item box's (`itembox::DEATH_FADE_RATE`, #196, measured on its take18), the
/// same rule in the third widget.
const DEATH_FADE_RATE: f32 = super::itembox::DEATH_FADE_RATE;

/// How far a pilot's HUD has put each of three parts of the body's aside (play_flight_hud.rs, #1036): 0 not at all, 1 they are gone.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Aside {
    /// the bars panel, the health and the stamina (`hud::DeathFade::Bars`)
    pub bars: f32,
    /// the weapon panel (`hud::DeathFade::Guns`)
    pub guns: f32,
    /// the radar's panel (`hud::RadarPanel`)
    pub radar: f32,
}

/// The HUD's alpha under the letterbox, and the nodes it applies to.
#[derive(Resource)]
pub(crate) struct HudFade {
    /// the game's alpha: clamp(1 - 2 x the bars' amount, 0, 1) (FUN_000b8e30); 1 in the map
    /// editor's edit mode, where the bars aren't drawn and the HUD is the editor's
    pub alpha: f32,
    /// every node under a `HudRoot`, collected only while the alpha is under 1 (empty otherwise)
    nodes: HashSet<Entity>,
    /// the bars panel's and the weapon panel's fade level (+0x12 / 255 of their widgets, FUN_000ba730):
    /// 1 while the controlled character lives, down `DEATH_FADE_RATE` a second from its death's frame
    /// to 0, and 1 again at once when it is alive (a hand-over, a respawn)
    pub death: f32,
    /// what a pilot's HUD has put aside of those two panels and of the radar's
    pub aside: Aside,
    /// every node of the bars panel (the `hud::DeathFade::Bars` nodes and what hangs from them), collected
    /// only while the level is under 1 or it is put aside (empty otherwise)
    bars: HashSet<Entity>,
    /// the same of the weapon panel (`hud::DeathFade::Guns`)
    guns: HashSet<Entity>,
    /// the same of the radar's panel (`hud::RadarPanel`), only while it is put aside
    radar: HashSet<Entity>,
    /// the alpha and the death level last logged (BF_HUD_FADE_LOG)
    logged: (f32, f32),
}

impl Default for HudFade {
    fn default() -> Self {
        Self { alpha: 1.0, nodes: default(), death: 1.0, aside: default(), bars: default(), guns: default(), radar: default(), logged: (1.0, 1.0) }
    }
}

impl HudFade {
    /// The multiplier the UI's nodes take on the demo's blend: the alpha to `BLEND_POWER` (1.4, a
    /// fit, not 2.2: see the module notes).
    pub fn drawn(&self) -> f32 {
        drawn_level(self.alpha)
    }

    /// The multiplier the death's fade gives the two panels' nodes on the demo's blend: the level to
    /// `BLEND_POWER`, as `drawn` does the letterbox's alpha.
    pub fn drawn_death(&self) -> f32 {
        drawn_level(self.death)
    }

    /// The multiplier of what is put aside by `aside` (0 to 1), on the same blend.
    fn drawn_aside(aside: f32) -> f32 {
        drawn_level((1.0 - aside).clamp(0.0, 1.0))
    }
}

/// A fade level (0..1, the game's +0x12 / 255 or a HUD alpha) on the demo's blend: the level to
/// `BLEND_POWER`, whole at 1 and gone at 0. The one place the power is taken: the two panels' nodes
/// (`apply`) and the item box's own death factor (play_itembox.rs `draw`, which fades itself, not
/// through `apply`) both come through it, so the three widgets the game fades by one rule
/// (FUN_000ba730, the same level from the same frame) are drawn at the same strength (#86's review:
/// the box at the plain level read 0.63 where the bars panel read 0.50, 1.0 s after the death).
pub(crate) fn drawn_level(level: f32) -> f32 {
    level.powf(BLEND_POWER)
}

/// The death's fade level after a frame of `dt` s: `level` down by `DEATH_FADE_RATE` x `dt`, to 0, while
/// the controlled character is `dead`; 1 at once while it lives (the widgets' alive branch sets 255
/// every frame, 0xb8410 / 0xcc92d). The game keeps whole levels, 5 a frame at 30 a second, which this
/// follows to within a level at that rate (150 a second).
pub(crate) fn death_level(level: f32, dead: bool, dt: f32) -> f32 {
    if dead { (level - DEATH_FADE_RATE * dt).max(0.0) } else { 1.0 }
}

/// The alpha the HUD's update gives for bars `bars` of full (FUN_000b8e30): clamp(1 - 2 bars, 0, 1).
pub(crate) fn alpha_for(bars: f32) -> f32 {
    (1.0 - FADE_PER_BAR * bars).clamp(0.0, 1.0)
}

pub fn plugin(app: &mut App) {
    app.init_resource::<HudFade>()
        // (after the UI's layout: the HUD's record-text glyphs (play_fonts.rs `draw`, before
        // UiSystem::Prepare) and game texts (play_text.rs `draw`, before UiSystem::Layout) are spawned
        // by PostUpdate systems that run before it, and a glyph node made this frame and not yet in
        // the set would draw at full alpha for a frame)
        .add_systems(PostUpdate, collect.after(bevy::ui::UiSystem::Layout).run_if(in_state(AppState::Playing)))
        .add_systems(OnExit(AppState::Playing), |mut fade: ResMut<HudFade>| *fade = HudFade::default());
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        // (after every extract that makes a node of the UI: the quads, images, borders, text)
        render.add_systems(
            ExtractSchedule,
            apply.after(RenderUiSystem::ExtractBackgrounds)
                .after(RenderUiSystem::ExtractImages)
                .after(RenderUiSystem::ExtractBorders)
                .after(RenderUiSystem::ExtractTextShadows)
                .after(RenderUiSystem::ExtractText),
        );
    }
}

/// The nodes `tops` and every one that hangs from them.
fn hanging_from(tops: impl Iterator<Item = Entity>, children: &Query<&Children>) -> HashSet<Entity> {
    let mut nodes = HashSet::new();
    for node in tops {
        nodes.insert(node);
        nodes.extend(children.iter_descendants(node));
    }
    nodes
}

/// The HUD's alpha for this frame (`view` in play_script.rs has stepped the bars), and while it is
/// under 1 the nodes under the HUD's roots that it applies to.
#[allow(clippy::too_many_arguments)]
fn collect(time: Res<Time>, player: Res<Player>, cutscenes: Res<script::Cutscenes>, mode: Option<Res<State<super::editor::EditorMode>>>,
           mut fade: ResMut<HudFade>, roots: Query<Entity, With<hud::HudRoot>>, marked: Query<(Entity, &hud::DeathFade)>,
           radar: Query<Entity, With<hud::RadarPanel>>, children: Query<&Children>) {
    // (in the map editor's edit mode the bars aren't drawn and the HUD is the editor's)
    let editing = mode.is_some_and(|m| *m.get() == super::editor::EditorMode::Edit);
    // the death's fade, stepped here (once a frame, after the frame's deaths and hand-overs): the
    // editor's stand-in counts as dead but has no HUD to fade
    let level = death_level(fade.death, player.dead && !player.stand_in && !editing, frame_dt(&time));
    if fade.death != level {
        fade.death = level;
    }
    let panel = |which: hud::DeathFade| hanging_from(marked.iter().filter(|(_, of)| **of == which).map(|(node, _)| node), &children);
    if level < 1.0 || fade.aside.bars > 0.0 {
        fade.bars = panel(hud::DeathFade::Bars);
    } else if !fade.bars.is_empty() {
        fade.bars.clear();
    }
    if level < 1.0 || fade.aside.guns > 0.0 {
        fade.guns = panel(hud::DeathFade::Guns);
    } else if !fade.guns.is_empty() {
        fade.guns.clear();
    }
    // (the radar's panel, while a pilot's HUD has it aside: #1036)
    if fade.aside.radar > 0.0 {
        fade.radar = hanging_from(radar.iter(), &children);
    } else if !fade.radar.is_empty() {
        fade.radar.clear();
    }
    let alpha = if editing { 1.0 } else { alpha_for(cutscenes.bars()) };
    if fade.alpha != alpha {
        fade.alpha = alpha;
    }
    if alpha >= 1.0 {
        if !fade.nodes.is_empty() {
            fade.nodes.clear();
        }
    } else {
        fade.nodes = hanging_from(roots.iter(), &children);
    }
    if std::env::var("BF_HUD_FADE_LOG").is_ok() {
        if fade.logged.0 != alpha {
            println!("hud fade: bars {:.3}, alpha {alpha:.3} (drawn {:.3}), {} nodes", cutscenes.bars(), fade.drawn(), fade.nodes.len());
            fade.logged.0 = alpha;
        }
        if fade.logged.1 != level {
            println!("hud death fade: level {level:.3} (drawn {:.3}), {} nodes", fade.drawn_death(), fade.bars.len() + fade.guns.len());
            fade.logged.1 = level;
        }
    }
}

/// The render world's half (ExtractSchedule): the extracted quads and glyph runs of the HUD's
/// nodes take the alpha, and those of the two panels the death's level too, as FUN_000bb170's
/// multiply gives each draw of a widget (the letterbox's alpha and its own level, one on the other);
/// and what a pilot's HUD has put aside goes by as much (`HudFade::aside`, #1036).
fn apply(fade: Extract<Res<HudFade>>, mut extracted: ResMut<ExtractedUiNodes>) {
    if fade.nodes.is_empty() && fade.bars.is_empty() && fade.guns.is_empty() && fade.radar.is_empty() {
        return;
    }
    let (k, death) = (fade.drawn(), fade.drawn_death());
    let (bars, guns) = (death * HudFade::drawn_aside(fade.aside.bars), death * HudFade::drawn_aside(fade.aside.guns));
    let radar = HudFade::drawn_aside(fade.aside.radar);
    for node in &mut extracted.uinodes {
        let id = node.main_entity.id();
        if fade.nodes.contains(&id) {
            node.color.alpha *= k;
        }
        if fade.bars.contains(&id) {
            node.color.alpha *= bars;
        }
        if fade.guns.contains(&id) {
            node.color.alpha *= guns;
        }
        if fade.radar.contains(&id) {
            node.color.alpha *= radar;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The alpha is 1 with the bars out, falls twice as fast as they come in, and is 0 from half.
    #[test]
    fn alpha_is_one_minus_twice_the_bars() {
        assert_eq!(alpha_for(0.0), 1.0);
        assert!((alpha_for(0.17) - 0.66).abs() < 1e-5);
        assert!((alpha_for(0.25) - 0.5).abs() < 1e-5);
        assert_eq!(alpha_for(0.5), 0.0);
        assert!((alpha_for(0.37) - 0.26).abs() < 1e-5);
        assert_eq!(alpha_for(1.0), 0.0);
    }

    /// The death's fade runs 255 to 0 in 1.70 s whatever the step, is whole at once for a living
    /// character (a hand-over, a respawn) and stays out for a dead one (nobody left).
    #[test]
    fn the_death_fades_in_one_point_seven_seconds() {
        for dt in [1.0 / 30.0, 1.0 / 15.0, 1.0 / 60.0] {
            let (mut level, mut t) = (1.0, 0.0);
            let mut at_half = 0.0;
            while level > 0.0 {
                level = death_level(level, true, dt);
                t += dt;
                if level > 0.5 {
                    at_half = t;
                }
            }
            assert!((t - 1.7).abs() <= dt + 1e-3, "out after {t} s at a step of {dt}");
            assert!((at_half - 0.85).abs() <= dt + 1e-3, "half at {at_half} s");
        }
        // (a straight line: 1 - t / 1.70, the recording's strength within 0.02 at its samples)
        let mut level = 1.0;
        for _ in 0..8 {
            level = death_level(level, true, 1.0 / 30.0);
        }
        assert!((level - (1.0 - 8.0 / 30.0 / 1.7)).abs() < 1e-3, "{level}");
        assert_eq!(death_level(0.3, false, 1.0 / 30.0), 1.0);
        assert_eq!(death_level(0.0, true, 1.0 / 30.0), 0.0);
    }

    /// The blend's power leaves a whole HUD whole and a gone one gone.
    #[test]
    fn drawn_share() {
        let mut f = HudFade::default();
        assert_eq!(f.drawn(), 1.0);
        f.alpha = 0.0;
        assert_eq!(f.drawn(), 0.0);
        f.alpha = 0.5;
        assert!((f.drawn() - 0.5_f32.powf(BLEND_POWER)).abs() < 1e-6);
        // (and what a pilot's HUD puts aside, whole until it is up and gone once it is)
        assert_eq!([0.0, 1.0].map(HudFade::drawn_aside), [1.0, 0.0]);
    }
}
