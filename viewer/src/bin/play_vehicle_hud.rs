//! Vehicles 4 (#556, under the vehicles epic #552): the HUD while the player is in a hummer. The ride is play_vehicles.rs's, its
//! view play_vehicle_camera.rs's.
//!
//! **What the real game does: nothing like it** (no vehicle HUD: todo/vehicles-research/leads.md §2.4). How the game tells a
//! player he is running something else is the turret's HUD (play_turret_hud.rs: its glyph line "[A] to disconnect" over the safe
//! area's bottom, fading in over 1.0 s), which this follows. **The demo's own**, every number marked so:
//!  - **The body's HUD stays** (the bars, the radar and the portraits, the weapon panel: the body takes no damage aboard, #649, but its bars are its own, and
//!    its loadout is what it gets out with), but not the crosshair (play_hud.rs: the body's gun is off while it is parked) nor the
//!    item box (play_itembox.rs: its items can't be used or changed aboard, its controls being off).
//!  - **The hummer's health** (`bar`): a bar in the health bar's own look, one channel cut from the tutorial's picture of the
//!    health and stamina frame (`hud::TUTORIAL_BAR`: its top edge and health channel, `TOP_ROWS`, over its bottom edge,
//!    `BOTTOM_ROWS`), glass as that frame is (`hud::TB_ALPHA`), with the health bar's red fill (`hud::HEALTH_FILL`) at the
//!    characters' 1.66 units a hit point (`hud::BAR_PER_HP`; `BAR_FULL` at most), its label "Hummer" beside it in the hint lines'
//!    look. It reads the hummer's hit points as the shots and the blasts leave them (play_scenery.rs `Scenery::hit_points`: the
//!    hummer is a breakable object, 100 hit points and the ballistic factor 1 on sdm_e10), full being the more of its type's hit
//!    points and what it had as the ride started (`RideHud::full`: BF_SCENERY_HP may give it more). It stands centred over the
//!    leave line, `BAR_GAP` above it.
//!  - **The leave line**: the A glyph and "to get out." (`GET_OUT`, the demo's English) in the turret's controls line's look and
//!    place: the hint lines' glyph line (`hints::glyph_line`), its top at the HUD safe area's bottom less the line's height
//!    (play_turret_hud.rs `safe_bottom`, `LINE_HEIGHT`), centred.
//!  - **The righting's line** (#635, play_vehicle_righting.rs): while an overturned hummer can be righted (`Righting::offered`), the Y glyph
//!    and "to flip it upright." (`RIGHT`, the demo's English) stand beside the leave line as the turret's second line ("[Y] to
//!    self-destruct.") stands beside its first: the pair centred, 25 units between (play_turret_hud.rs `lines_place`, 0xcabc9-0xcac7d),
//!    the A glyph at x 176, clear of the radar (the turret's HUD hides the radar; this one keeps it). The leave line alone stays where it
//!    was (`Lines`).
//!  - **The fade**: both fade in together as the turret's controls widget does (0xca980: its alpha -1 made, 0 at its first update,
//!    dt more at each after, whole at 1.0 s; the alpha's byte drawn, the text on the HUD fade's blend and the shadows on the dark
//!    layers', play_turret_hud.rs). They go with the ride (`update`).
//!  - **Hidden** while the Squad Command menu or its Move To cursor is up (its own hint rows stand at the same place, and its buttons
//!    are its own then), in the map editor's edit mode and under a turret's HUD (`HudHidden`); the root is a `hud::HudRoot`, so the
//!    letterbox fades it with the rest (play_hud_fade.rs). Back on foot nothing of it is left and the body's HUD is as it was.
//!  - **With the HUD off** for the level (`hud::HudOff`: `BF_NO_HUD` or the HUD setting) the bar and its label aren't made and the
//!    leave line is, as the turret's HUD makes its controls line and not its rings (#478's rule, the PO's: the hint lines and the
//!    prompts stay with the HUD off).
//!
//! Test hooks: BF_VEHICLE_LOG logs the HUD made (the bar's full and its place) and each change of the hummer's hit points it shows;
//! BF_TEST_HIT with BF_TEST_HIT_NEAR and BF_TEST_HIT_ANY (play_scenery.rs: 50 ballistic a hit on the breakable nearest a point) and
//! BF_SCENERY_HP hurt the hummer for the bar.

use super::briefing::FontAtlas;
use super::hud::{self, HudHidden, HudImages};
use super::triggers::hints::{self, Cell};
use super::vehicles::{VehicleControl, HUMMER, VB_A};
use super::*;

/// The "get out" line's words (the demo's own English), after the A glyph.
const GET_OUT: &str = "to get out.";
/// The righting's line's words (the demo's own English, #635), after the Y glyph (play_vehicle_righting.rs `VB_Y`). Short enough that the
/// pair, centred, keeps clear of the radar's bottom portrait and its tab (to about x 150 on the lines' row): "to flip the hummer upright."
/// put the A glyph at x 134, against them (the first build's frames).
const RIGHT: &str = "to flip it upright.";
/// The hummer's bar's label (the demo's own English).
const LABEL: &str = "Hummer";
/// The HUD's 640 x 480 unit screen: play_turret_hud.rs's.
const SCREEN: Vec2 = Vec2::new(640.0, 480.0);
/// The upright rows of the tutorial's bar picture (`hud::TUTORIAL_BAR`, 256 x 64) the one-bar frame is cut from: the frame's top
/// edge and its health channel (rows 12-31: the channel is `hud::TB_BAR_ROWS[0]`, 22-27), then its bottom edge (rows 44-50, under
/// the stamina channel's 35-41 and the inner bevel). **The demo's own** cut.
const TOP_ROWS: (u32, u32) = (12, 32);
const BOTTOM_ROWS: (u32, u32) = (44, 51);
/// The units between the bar's frame and the leave line under it: **invented**.
const BAR_GAP: f32 = 4.0;
/// The units between the label and the frame: **invented**, about a space and a half of the body font.
const LABEL_GAP: f32 = 6.0;
/// How far the label's line top is under the frame's top (units): **invented**, its letters level with the channel.
const LABEL_DROP: f32 = 1.0;
/// The bar's longest (units): the game's bar widget's full length, 249 at its reference value of 150 (FUN_000b7050: +0x84 over
/// +0x6c); holding the hummer's bar to it is **the demo's own** choice (the game has no hummer bar), so a hummer given more than 150
/// hit points (BF_SCENERY_HP) has a bar of that length, filled by its share.
const BAR_FULL: f32 = 249.0;

/// The HUD of a ride (`Session::hud`, play_vehicles.rs): its root once made, the fade's alpha (the turret widget's: -1 made, 0 at
/// its first update) and the hummer's full hit points (`full`) and the ones last shown (the log's).
pub(super) struct RideHud {
    root: Option<Entity>,
    alpha: f32,
    full: f32,
    shown: Option<f32>,
}

impl Default for RideHud {
    fn default() -> Self {
        RideHud { root: None, alpha: -1.0, full: 0.0, shown: None }
    }
}

/// The ride's HUD's root: what the ride's end removes.
#[derive(Component)]
struct VehicleHudRoot;

/// A node of the ride's HUD that the fade tints: a glyph line's cell (its colour at full alpha, and whether it is a shadow), a piece
/// of the bar's frame (glass), the bar's fill (its length set each frame).
#[derive(Component, Clone, Copy)]
enum Part {
    Cell { colour: Color, shadow: bool },
    Frame,
    Fill,
}

/// Which layout of the bottom line a glyph line's cell belongs to (#635): the leave line alone, centred as it always was (`Alone`), or the
/// leave line and the righting's side by side, placed as the turret's two lines are (`Paired`, play_turret_hud.rs `lines_place`). The pair
/// shows while the righting is offered (play_vehicle_righting.rs `Righting::offered`), the leave line alone otherwise (`update`).
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Lines {
    Alone,
    Paired,
}

/// The HUD's systems in the ride's schedule, after its view (play_vehicle_camera.rs `place_view`).
pub fn plugin(app: &mut App) {
    app.add_systems(vehicles::VehicleUpdate, update.after(super::vehicle_camera::place_view).run_if(in_state(AppState::Playing)));
}

/// One frame of the fade (0xca980): from -1 (made) to 0 at the first update, then dt more each, to 1.
fn faded(alpha: f32, dt: f32) -> f32 {
    if alpha < 0.0 { 0.0 } else { (alpha + dt).min(1.0) }
}

/// The alpha as the widget's draws take it: its byte (the alpha x 255 truncated, 0xcaa7e-0xcaa92) over 255.
fn level(alpha: f32) -> f32 {
    (alpha.max(0.0) * 255.0) as u8 as f32 / 255.0
}

/// Where the bar goes (units on the 640 x 480 screen) for a hummer of `full` hit points, its label `label_w` wide, over a leave
/// line whose top is `line_top`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Layout {
    /// the label's top left
    label: Vec2,
    /// the frame's top left, and its middle piece's width (stretched for the bar's length)
    frame: Vec2,
    middle: f32,
    /// the bar's left edge, top, full length and height (the channel's open rows)
    bar: Vec2,
    length: f32,
    high: f32,
}

/// The bar's place (`Layout`): its length `hud::BAR_PER_HP` a hit point, `BAR_FULL` at most; the frame's middle stretched so the
/// bar's end meets the channel's (as play_hud.rs `frame_stretch` does the body's), the bar starting a unit before the channel as the
/// body's does (`hud::BAR_X`'s 73 against the channel's 74); label, gap and frame centred together, `BAR_GAP` over the line.
fn layout(full: f32, label_w: f32, line_top: f32) -> Layout {
    let piece = |(a, b): (u32, u32)| (b - a) as f32;
    let length = (full.max(1.0) * hud::BAR_PER_HP).min(BAR_FULL);
    let (left, right) = (piece(hud::TB_LEFT), piece(hud::TB_RIGHT));
    // (the channel in the frame: from its column TB_BAR_COLS.0 to TB_BAR_COLS.1, the frame starting at TB_LEFT.0)
    let into = (hud::TB_BAR_COLS.0 - hud::TB_LEFT.0) as f32 - 1.0;
    let end = (hud::TB_BAR_COLS.1 - hud::TB_LEFT.0) as f32;
    let middle = (piece(hud::TB_MIDDLE) + into + length - end).max(0.0);
    let width = label_w + LABEL_GAP + left + middle + right;
    let x = ((SCREEN.x - width) * 0.5).trunc();
    let high = piece(TOP_ROWS) + piece(BOTTOM_ROWS);
    let top = (line_top - BAR_GAP - high).trunc();
    let frame = Vec2::new(x + label_w + LABEL_GAP, top);
    let channel = hud::TB_BAR_ROWS[0];
    Layout { label: Vec2::new(x, top + LABEL_DROP), frame, middle, bar: Vec2::new(frame.x + into, top + (channel.0 - TOP_ROWS.0) as f32), length,
             high: (channel.1 - channel.0) as f32 }
}

/// A piece of the one-bar frame (`TOP_ROWS` over `BOTTOM_ROWS`, columns `cols`) from the tutorial's bar picture (`w` x `h`, its
/// texels `px` stored upside down, as the game's textures are), the health channel cleared (`hud::TB_EMPTY`) for the live bar.
fn bar_piece(w: u32, h: u32, px: &[u8], (x0, x1): (u32, u32)) -> Image {
    let (rows, cols) = (hud::TB_BAR_ROWS[0], hud::TB_BAR_COLS);
    let mut out = vec![];
    for y in (TOP_ROWS.0..TOP_ROWS.1).chain(BOTTOM_ROWS.0..BOTTOM_ROWS.1) {
        for x in x0..x1 {
            if (rows.0..rows.1).contains(&y) && (cols.0..cols.1).contains(&x) {
                out.extend_from_slice(&hud::TB_EMPTY);
                continue;
            }
            let i = (((h - 1 - y) * w + x) * 4) as usize;
            out.extend_from_slice(&px[i..i + 4]);
        }
    }
    let high = (TOP_ROWS.1 - TOP_ROWS.0) + (BOTTOM_ROWS.1 - BOTTOM_ROWS.0);
    Image::new(bevy::render::render_resource::Extent3d { width: x1 - x0, height: high, depth_or_array_layers: 1 },
               bevy::render::render_resource::TextureDimension::D2, out, bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
               bevy::asset::RenderAssetUsages::default())
}

/// The ride's HUD each frame (see the module notes): made at the ride's first frame (`make`; the bar not with the HUD off for the
/// level, `off`), removed when it ends (also on the frame it is left: the body's HUD is the HUD again); the fade stepped, each node
/// tinted by it, the bar's fill set to the hummer's hit points, the leave line alone or beside the righting's (`Lines`, #635), and the
/// whole hidden while the Squad Command menu, the map editor's edit mode or a turret's HUD is up.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update(mut commands: Commands, mut ctl: ResMut<VehicleControl>, mut game: ResMut<GameData>, mut images: ResMut<Assets<Image>>,
          mut cache: ResMut<HudImages>, font: Option<Res<FontAtlas>>, menu: Res<super::squad_menu::SquadMenu>, hidden: Res<HudHidden>,
          time: Res<Time>, player: Res<Player>, scenery: Res<super::scenery::Scenery>, off: Res<hud::HudOff>,
          mut roots: Query<(Entity, &mut Visibility), With<VehicleHudRoot>>, mut parts: Query<(&Part, &mut ImageNode, &mut Node)>,
          righting: Res<super::vehicle_righting::Righting>, mut lines: Query<(&Lines, &mut Visibility), Without<VehicleHudRoot>>) {
    let Some(s) = ctl.session.as_mut().filter(|s| !s.ending) else {
        for (e, _) in &roots {
            commands.entity(e).despawn();
        }
        return;
    };
    let log = std::env::var("BF_VEHICLE_LOG").is_ok();
    let hp = world::arena().and_then(|a| a.breakable(s.vehicle.object)).and_then(|b| scenery.hit_points(b));
    let hud = &mut s.hud;
    if hud.root.is_none() {
        let Some(font) = font else { return };
        let ty = game.0.shootable(HUMMER).map_or(0.0, |t| t.hitpoints);
        hud.full = ty.max(hp.unwrap_or(0.0));
        hud.root = Some(make(&mut commands, &mut game.0, &mut images, &mut cache, &font.0, hud.full, hp.is_some() && !off.0));
        if log {
            let l = layout(hud.full, hints::text_line(LABEL).1, line_top(&game.0));
            let bar = if off.0 { "no bar (the HUD is off)".to_string() } else { format!("the bar {:.1} units at {:.1}, the frame at {:.1}", l.length, l.bar, l.frame) };
            // (#635: where the leave line and the righting's stand while the righting is offered)
            let (w1, w2) = (hints::glyph_line(VB_A, GET_OUT, &game.0.strings).1, hints::glyph_line(super::vehicle_righting::VB_Y, RIGHT, &game.0.strings).1);
            let (x1, x2, _) = paired(w1, w2, game.0.hud_safe[1]);
            println!("t {:.2}: {} HUD: health {} of {:.1} (its type's {ty:.1}), {bar}, the leave line under it (with the righting's beside it, \
                      while offered: at x {x1:.0} and {x2:.0}, {w1:.0} and {w2:.0} units wide)", player.sim_time, vehicles::name_of(s.vehicle.name),
                     hp.map_or("none".to_string(), |h| format!("{h:.1}")), hud.full);
        }
    }
    hud.alpha = faded(hud.alpha, frame_dt(&time));
    let lv = level(hud.alpha);
    // the bar: the hummer's share of its full hit points (`hud::BAR_MIN` at least above none, as the body's)
    let full_len = layout(hud.full, 0.0, 0.0).length;
    let fill = hp.map_or(0.0, |h| if h > 0.0 { (full_len * h / hud.full.max(1.0)).clamp(hud::BAR_MIN, full_len) } else { 0.0 });
    if log && hp != hud.shown {
        if hud.shown.is_some() {
            println!("t {:.2}: {} HUD: health {} of {:.1}, the bar {fill:.1} of {full_len:.1} units", player.sim_time, vehicles::name_of(s.vehicle.name),
                     hp.map_or("none".to_string(), |h| format!("{h:.1}")), hud.full);
        }
        hud.shown = hp;
    }
    for (part, mut image, mut node) in &mut parts {
        let want = match *part {
            Part::Cell { colour, shadow } => if shadow { colour.with_alpha(super::turret_hud::shadow_alpha(lv)) } else {
                colour.with_alpha(colour.alpha() * super::hud_fade::drawn_level(lv))
            },
            Part::Frame => Color::srgba(1.0, 1.0, 1.0, hud::TB_ALPHA * super::hud_fade::drawn_level(lv)),
            Part::Fill => {
                let w = Val::Percent(fill / SCREEN.x * 100.0);
                if node.width != w {
                    node.width = w;
                }
                Color::srgba(1.0, 1.0, 1.0, super::hud_fade::drawn_level(lv))
            }
        };
        if image.color != want {
            image.color = want;
        }
    }
    for (_, mut v) in &mut roots {
        // (the editor's and a turret's hides of every `HudRoot` are written each frame in `Update`, and this system runs after them: it keeps them)
        let want = if menu.up() || hidden.editor || hidden.turret { Visibility::Hidden } else { Visibility::Inherited };
        if *v != want {
            *v = want;
        }
    }
    // (the leave line alone, or beside the righting's while it is offered: #635)
    let paired = righting.offered();
    for (line, mut v) in &mut lines {
        let want = if (*line == Lines::Paired) == paired { Visibility::Inherited } else { Visibility::Hidden };
        if *v != want {
            *v = want;
        }
    }
}

/// The leave line's top on the 640 x 480 screen: the turret's controls line's (the safe area's bottom less the line's height).
fn line_top(game: &Game) -> f32 {
    (super::turret_hud::safe_bottom(game.hud_safe[1]) - super::turret_hud::LINE_HEIGHT).trunc()
}

/// The ride's HUD made (see the module notes), at alpha 0 until `update` tints it: the root (a `hud::HudRoot`, the screen's 4:3 box
/// in it), the leave line, for a hummer with hit points with the HUD on (`bar`) its label, frame and fill, and last the leave line
/// and the righting's side by side, hidden until the righting is offered (`Lines`, #635).
fn make(commands: &mut Commands, game: &mut Game, images: &mut Assets<Image>, cache: &mut HudImages, font: &Handle<Image>, full: f32, bar: bool) -> Entity {
    let icons = hints::icon_atlas(game, images, cache);
    let root = commands.spawn((hud::HudRoot, VehicleHudRoot, Name::new("vehicle HUD"), GlobalZIndex(super::turret_hud::HUD_Z),
                               Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0),
                                      justify_content: JustifyContent::Center, ..default() })).id();
    let screen = commands.spawn((Node { height: Val::Percent(100.0), aspect_ratio: Some(4.0 / 3.0), ..default() }, ChildOf(root))).id();
    // the leave line
    let top = line_top(game);
    let (cells, width) = hints::glyph_line(VB_A, GET_OUT, &game.strings);
    spawn_cells(commands, screen, cells, Vec2::new(((SCREEN.x - width) * 0.5).trunc(), top), icons.as_ref(), font, Some(Lines::Alone));
    if bar {
        // the hummer's bar: its label, its frame's three pieces (the middle stretched) and its fill
        let (label, label_w) = hints::text_line(LABEL);
        let l = layout(full, label_w, top);
        spawn_cells(commands, screen, label, l.label, icons.as_ref(), font, None);
        game.load_textures_for(&super::data_dir(), "tutorial", hud::TUTORIAL_BAR);
        if let Some((w, h, px)) = game.texture_rgba(hud::TUTORIAL_BAR) {
            let piece = |(a, b): (u32, u32)| (b - a) as f32;
            let high = piece(TOP_ROWS) + piece(BOTTOM_ROWS);
            let mut x = l.frame.x;
            for (cols, wide) in [(hud::TB_LEFT, piece(hud::TB_LEFT)), (hud::TB_MIDDLE, l.middle), (hud::TB_RIGHT, piece(hud::TB_RIGHT))] {
                let image = images.add(bar_piece(w, h, &px, cols));
                commands.spawn((ImageNode::new(image).with_color(Color::NONE), hud::at(x, l.frame.y, wide, high), Part::Frame, ChildOf(screen)));
                x += wide;
            }
        }
        let (x0, y0, x1, y1) = hud::BAR_FILL_RECT;
        let red = hud::texture(game, images, cache, hud::HEALTH_FILL).unwrap_or_default();
        commands.spawn((ImageNode { rect: Some(Rect::new(x0, y0, x1, y1)), ..hud::flipped(red).with_color(Color::NONE) }, hud::at(l.bar.x, l.bar.y, l.length, l.high),
                        Part::Fill, ChildOf(screen)));
    }
    // the leave line beside the righting's, hidden until it is offered (#635)
    let (leave, w1) = hints::glyph_line(VB_A, GET_OUT, &game.strings);
    let (right, w2) = hints::glyph_line(super::vehicle_righting::VB_Y, RIGHT, &game.strings);
    let (x1, x2, top) = paired(w1, w2, game.hud_safe[1]);
    spawn_cells(commands, screen, leave, Vec2::new(x1, top), icons.as_ref(), font, Some(Lines::Paired));
    spawn_cells(commands, screen, right, Vec2::new(x2, top), icons.as_ref(), font, Some(Lines::Paired));
    root
}

/// Where the leave line (`w1` units wide) and the righting's (`w2`) stand side by side (#635): the turret's two lines' places
/// (play_turret_hud.rs `lines_place`, both shown) over the HUD safe area's bottom (its margin `margin`, `Game::hud_safe`'s y), as (the
/// leave line's x, the righting's x, their top).
fn paired(w1: f32, w2: f32, margin: f32) -> (f32, f32, f32) {
    super::turret_hud::lines_place(w1, w2, false, super::turret_hud::safe_bottom(margin))
}

/// A glyph line's cells as nodes under `parent` from `corner` (units on the 640 x 480 screen): the icon font's from `icons`
/// (`hints::icon_atlas`), the body font's from `font`, each at alpha 0 until `update` tints it (play_turret_hud.rs's); a bottom line's
/// marked with its layout (`line`), the pair's hidden until `update` shows it.
fn spawn_cells(commands: &mut Commands, parent: Entity, cells: Vec<Cell>, corner: Vec2, icons: Option<&Handle<Image>>, font: &Handle<Image>,
               line: Option<Lines>) {
    for c in cells {
        let image = if c.icon { icons.cloned() } else { Some(font.clone()) };
        let Some(image) = image else { continue };
        let at = corner + c.at;
        let rect = if c.icon { hints::icon_rect(c.rect) } else { c.rect };
        let mut e = commands.spawn((ImageNode { rect: Some(rect), color: c.colour.with_alpha(0.0), ..ImageNode::new(image) }, hud::at(at.x, at.y, c.size.x, c.size.y),
                                    Part::Cell { colour: c.colour, shadow: c.shadow }, ChildOf(parent)));
        if let Some(line) = line {
            e.insert((line, if line == Lines::Paired { Visibility::Hidden } else { Visibility::Inherited }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The fade is the turret widget's: 0 at the first update, whole a second on, held there; the byte truncates.
    #[test]
    fn the_hud_fades_in_over_a_second() {
        let mut a = faded(-1.0, 1.0 / 15.0);
        assert_eq!(a, 0.0);
        for _ in 0..15 {
            a = faded(a, 1.0 / 15.0);
        }
        assert!((a - 1.0).abs() < 1e-5, "{a}");
        assert_eq!(faded(1.0, 0.5), 1.0);
        assert_eq!(level(0.5), 127.0 / 255.0);
    }

    /// The hummer's 100 hit points make a 166 unit bar (the characters' 1.66 a hit point) whose end meets the stretched channel's,
    /// the label, gap and frame centred over the line, the bar's top the channel's.
    #[test]
    fn the_bar_is_laid_out_over_the_line() {
        let l = layout(100.0, 50.0, 414.0);
        assert!((l.length - 166.0).abs() < 1e-3, "{l:?}");
        // (the frame: left cap 29, the middle, right cap 27; the bar from 9 into it to where the picture's channel, 154 into it
        // unstretched, ends once the middle is stretched)
        assert!((l.bar.x - (l.frame.x + 9.0)).abs() < 1e-4);
        assert!((l.bar.x + l.length - (l.frame.x + 154.0 + (l.middle - 110.0))).abs() < 1e-3, "{l:?}");
        let width = 50.0 + LABEL_GAP + 29.0 + l.middle + 27.0;
        assert!((l.label.x - ((640.0 - width) * 0.5).trunc()).abs() < 1e-4, "{l:?}");
        assert_eq!(l.frame.y, (414.0 - BAR_GAP - 27.0f32).trunc());
        assert_eq!((l.bar.y, l.high), (l.frame.y + 10.0, 6.0));
        // (a hummer given 1000 hit points keeps the game's longest bar)
        assert_eq!(layout(1000.0, 50.0, 414.0).length, BAR_FULL);
    }

    /// The leave line and the righting's stand as the turret's two lines do (#635): the pair centred with 25 units between, on the leave
    /// line's own row (its top `line_top`'s).
    #[test]
    fn the_righting_line_stands_beside_the_leave_line() {
        let (x1, x2, top) = paired(100.0, 180.0, 36.0);
        assert_eq!((x1, x2), (((640.0f32 - (100.0 + 180.0 + 25.0)) * 0.5).trunc(), (((640.0f32 - 305.0) * 0.5).trunc() + 125.0).trunc()));
        assert_eq!(top, (super::super::turret_hud::safe_bottom(36.0) - super::super::turret_hud::LINE_HEIGHT).trunc());
        // (the real lines, 107 and 155 units: the A glyph at x 176, clear of the radar's bottom portrait and its tab, to about x 150 on
        // that row; the pair's end well inside the screen)
        let none = std::collections::HashMap::new();
        let (_, w1) = hints::glyph_line(VB_A, GET_OUT, &none);
        let (_, w2) = hints::glyph_line(super::super::vehicle_righting::VB_Y, RIGHT, &none);
        let (x1, x2, _) = paired(w1, w2, 36.0);
        assert!(x1 >= 170.0 && x2 + w2 <= 470.0, "{w1} {w2}: {x1} {x2}");
    }
}
