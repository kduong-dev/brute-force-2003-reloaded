//! Vehicles 4 (#556, under the vehicles epic #552): the HUD while the player is in a hummer. The ride is play_vehicles.rs's, its
//! view play_vehicle_camera.rs's.
//!
//! **What the real game does: nothing like it** (no vehicle HUD: todo/vehicles-research/leads.md §2.4). How the game tells a
//! player he is running something else is the turret's HUD (play_turret_hud.rs: its glyph line "[A] to disconnect" over the safe
//! area's bottom, fading in over 1.0 s), which this follows. **The demo's own**, every number marked so:
//!  - **The body's HUD stays** (the bars, which go down in the seat as they do on foot, the radar and the portraits, the weapon panel: its
//!    loadout is what it gets out with), but not the crosshair (play_hud.rs: the body's gun is off while it is parked) nor the
//!    item box (play_itembox.rs: its items can't be used or changed aboard, its controls being off).
//!  - **The hummer's health** (`bar`): a bar in the health bar's own look, one channel cut from the tutorial's picture of the
//!    health and stamina frame (`hud::TUTORIAL_BAR`: its top edge and health channel, `TOP_ROWS`, over its bottom edge,
//!    `BOTTOM_ROWS`), glass as that frame is (`hud::TB_ALPHA`), with the health bar's red fill (`hud::HEALTH_FILL`) at the
//!    characters' 1.66 units a hit point (`hud::BAR_PER_HP`; `BAR_FULL` at most), its label "Hummer" beside it in the hint lines'
//!    look. It reads the hummer's hit points as the shots and the blasts leave them (play_scenery.rs `Scenery::hit_points`: the
//!    hummer is a breakable object, 100 hit points, and a round's BALLISTIC, LASER or PARTICLE damage x0.25 since #677 (not a blast's), the demo's own:
//!    play_vehicle_wreck.rs `damage_factor`; the game's x1), full being the more of its type's hit
//!    points and what it had as the ride started (`RideHud::full`: BF_SCENERY_HP may give it more). It stands centred over the
//!    leave line, `BAR_GAP` above it.
//!  - **The leave line**: the X glyph and "to get out." (`GET_OUT`, Reloaded's own English) in the turret's controls line's look and
//!    place (#826: the X button, the one that gets the player in, gets him out, E on the keyboard; it was A's glyph before): the
//!    hint lines' glyph line (`hints::glyph_line`), its top at the HUD safe area's bottom less the line's height (play_turret_hud.rs
//!    `safe_bottom`, `LINE_HEIGHT`), centred.
//!  - **The righting's line** (#635, play_vehicle_righting.rs): while an overturned hummer can be righted (`Righting::offered`), the Y glyph
//!    and "to flip it upright." (`RIGHT`, the demo's English) stand beside the leave line as the turret's second line ("[Y] to
//!    self-destruct.") stands beside its first: the pair centred, 25 units between (play_turret_hud.rs `lines_place`, 0xcabc9-0xcac7d),
//!    the leave line's glyph at x 176, clear of the radar (the turret's HUD hides the radar; this one keeps it). The leave line alone stays where it
//!    was (`Lines`).
//!  - **The fade**: both fade in together as the turret's controls widget does (0xca980: its alpha -1 made, 0 at its first update,
//!    dt more at each after, whole at 1.0 s; the alpha's byte drawn, the text on the HUD fade's blend and the shadows on the dark
//!    layers', play_turret_hud.rs). They go with the ride, and with its pilot's death where a chopper falls with him (`update`).
//!  - **Hidden** while the Squad Command menu or its Move To cursor is up (its own hint rows stand at the same place, and its buttons
//!    are its own then), in the map editor's edit mode, under a turret's HUD and under the OPTIONS screen over the paused game
//!    (`HudHidden::off_screen`, #514): `update` writes the root's visibility every frame, so the settings screen's own hide of the
//!    HUD's roots, which keeps each one's visibility and gives it back on Back, leaves this one alone (play_pause_settings.rs
//!    `HudRoots`; kept there, it was kept hidden and given back hidden in Back's frame, #514's re-review). The root is a
//!    `hud::HudRoot`, so the letterbox fades it with the rest (play_hud_fade.rs). Back on foot nothing of it is left and the body's
//!    HUD is as it was.
//!  - **With the HUD off** for the level (`hud::HudOff`: `BF_NO_HUD` or the HUD setting) the bar and its label aren't made and the
//!    leave line is, as the turret's HUD makes its controls line and not its rings (#478's rule, the PO's: the hint lines and the
//!    prompts stay with the HUD off).
//!  - **The flash and the blink** (#663): the bar does what the game's bar widget does (FUN_000b6cc0, the health and stamina bars'
//!    class; the stamina bar has it since #120, play_hud.rs `StaminaBar`). A change of the hit points brightens the fill toward white,
//!    1.0 on a fall and 0.5 on a rise (FUN_000b7850: `hud::BRIGHTEN_FALL`, `hud::BRIGHTEN_RISE`), fading 0.5 a second
//!    (FUN_000b75a0: `hud::BRIGHTEN_FADE`), the fill drawn mixed toward white in sRGB (FUN_000b73d0: its own copy of the fill's texels,
//!    `hud::brightened`), so a hit's flash is gone in 2 s; at or under the widget's own threshold, 0.25 of the full (FUN_000b6cc0's +0x68:
//!    `hud::LOW_HEALTH`, 25 of the hummer's 100), the frame blinks red, 1 s red and 1 s glass, starting red (FUN_000b76c0's wave:
//!    `hud::low_blink_step`; the draw 0xb71d0's red, `hud::low_red`). The game's health bar tints its half of the two-bar frame; the
//!    hummer's frame is one bar's, so all of it. The game ties neither to a vehicle (it has no vehicle HUD): taking the widget's
//!    rules for the hummer's bar is the product owner's call (2026-12-10).
//!
//!  - **A chopper's** (#562, play_chopper.rs): its bottom row is the leave line with the flight's two lines beside it, "[RT] to climb." and
//!    "[LT] to descend." (`chopper::CLIMB`, `chopper::DESCEND`: the triggers' glyphs, the right trigger's 'F' and the left's 'E',
//!    play_hints.rs's VB 5 and 7), the three centred with the turret's 25 units between, clear of the radar (`row_place`). Reloaded's own
//!    English and layout; the left stick's flying goes without saying, as on foot. In the first-person view the row isn't there in the air, where it
//!    would lie over the sight (#1036, `RideHud::step_row`). Its bar is a piece of the pilot's HUD since #1036 (play_flight_hud.rs), by this
//!    one's rules (`RideHud::hull`): full at its type's 400 hit points, with the flash and the blink.
//!
//! Test hooks: BF_VEHICLE_LOG logs the HUD made (the bar's full and its place), each change of the hummer's hit points it shows with
//! the flash it starts, the flash's end and each turn of the blink; BF_TEST_HIT with BF_TEST_HIT_NEAR and BF_TEST_HIT_ANY
//! (play_scenery.rs: 50 ballistic a hit on the breakable nearest a point), BF_TEST_VEHICLE_DAMAGE (play_vehicle_wreck.rs) and
//! BF_SCENERY_HP hurt the hummer for the bar.

use super::briefing::FontAtlas;
use super::hud::{self, HudHidden, HudImages};
use super::triggers::hints::{self, Cell};
use super::vehicles::{Craft, VehicleControl, HUMMER, VB_X};
use super::*;

/// The "get out" line's words (Reloaded's own English), after the X glyph (`vehicles::VB_X`, #826; the A glyph before it, of the same
/// width: the icon font's 'A' and 'C' both advance 22, play_hints.rs `ICON_GLYPHS`, so the lines stand where they stood).
const GET_OUT: &str = "to get out.";
/// The righting's line's words (the demo's own English, #635), after the Y glyph (play_vehicle_righting.rs `VB_Y`). Short enough that the
/// pair, centred, keeps clear of the radar's bottom portrait and its tab (to about x 150 on the lines' row): "to flip the hummer upright."
/// put the leave line's glyph at x 134, against them (the first build's frames).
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
/// How soon a chopper's bottom row goes as it takes off and comes back as it lands, in the first-person view (s): **Reloaded's own**.
const ROW_FADE: f32 = 0.3;

/// The HUD of a ride (`Session::hud`, play_vehicles.rs): its root once made, the fade's alpha (the turret widget's: -1 made, 0 at
/// its first update) and the hummer's full hit points (`full`) and the ones last shown (the log's); the bar widget's state (#663:
/// the value its flash compares with, the flash and the blink, `update`) and what it draws them with (`make`).
pub(super) struct RideHud {
    root: Option<Entity>,
    alpha: f32,
    full: f32,
    shown: Option<f32>,
    /// the widget's value (+0x34: the hit points) as last set (None until the first frame, which sets it with no flash, as a bar
    /// made for a character starts: play_hud.rs `StaminaBar`)
    value: Option<f32>,
    /// the flash (the widget's +0x4c brighten, 0-1) and the brighten the fill's image was last made with
    brighten: f32,
    drawn: f32,
    /// the blink's wave (+0x40) and its way (+0x44), and whether the frame was red at the last frame (the log's)
    blink: f32,
    blink_dir: f32,
    red: bool,
    /// the fill's own image, remade as the flash fades, and the fill texture's texels it is made from (none with the HUD off)
    fill: Option<Handle<Image>>,
    texels: Vec<u8>,
    /// the frame's pieces, each with its glass image and its red copy (the blink's)
    frames: Vec<(Entity, Handle<Image>, Handle<Image>)>,
    /// how strong the bottom row is (0 to 1), and whether the last frame was seen from the pilot's eyes (#1036)
    row: f32,
    glass: bool,
}

/// A chopper's hull for its pilot's HUD (`RideHud::hull`, #1036): the share of its full hit points left, how far its fill is flashed toward white (0 to 1)
/// and whether the low blink has it red.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Hull {
    pub share: f32,
    pub flash: f32,
    pub red: bool,
}

impl Default for RideHud {
    fn default() -> Self {
        RideHud { root: None, alpha: -1.0, full: 0.0, shown: None, value: None, brighten: 0.0, drawn: 0.0, blink: 0.0, blink_dir: -1.0, red: false,
                  fill: None, texels: vec![], frames: vec![], row: 1.0, glass: false }
    }
}

impl RideHud {
    /// One frame (`dt` s) of the bar widget for the hummer's hit points `hp` (#663, see the module notes): a change of them brightens
    /// the fill (FUN_000b7850: `hud::BRIGHTEN_FALL` on a fall, `hud::BRIGHTEN_RISE` on a rise; none at the first frame), the brighten
    /// fades (FUN_000b75a0: `hud::BRIGHTEN_FADE` a second) and the blink runs while they are at or under `hud::LOW_HEALTH` of the full
    /// (FUN_000b76c0, `hud::low_blink_step`). Returns the flash a change started, if one did.
    fn step(&mut self, hp: Option<f32>, dt: f32) -> Option<f32> {
        let mut flashed = None;
        if let Some(h) = hp {
            if let Some(v) = self.value.filter(|&v| v != h) {
                self.brighten = if h > v { hud::BRIGHTEN_RISE } else { hud::BRIGHTEN_FALL };
                flashed = Some(self.brighten);
            }
            self.value = Some(h);
        }
        self.brighten = (self.brighten - dt * hud::BRIGHTEN_FADE).max(0.0);
        let low = self.value.is_some_and(|v| v <= hud::LOW_HEALTH * self.full);
        hud::low_blink_step(&mut self.blink, &mut self.blink_dir, low, dt);
        flashed
    }

    /// The hull as the bar's rules have it (`Hull`), for the pilot's HUD (#1036). None for a craft with no hit points.
    pub(super) fn hull(&self) -> Option<Hull> {
        self.value.map(|v| Hull { share: (v / self.full.max(1.0)).clamp(0.0, 1.0), flash: self.brighten, red: self.blink < 0.0 })
    }

    /// How far the HUD has faded in (0 to 1, `level`): the pilot's fades in with it.
    pub(super) fn level(&self) -> f32 {
        level(self.alpha)
    }

    /// One frame (`dt` s) of the bottom row's strength: whole, but in the view from a pilot's eyes (`glass`) only on the ground (not `aloft`), as he
    /// can't get out in the air and the row lies over the cockpit's sight. It fades, but not where the view itself has changed.
    fn step_row(&mut self, glass: bool, aloft: bool, dt: f32) {
        let to = if glass && aloft { 0.0 } else { 1.0 };
        self.row = if glass != self.glass { to } else { self.row + (to - self.row).clamp(-dt / ROW_FADE, dt / ROW_FADE) };
        self.glass = glass;
    }
}

/// The ride's HUD's root: what the ride's end removes. pub(crate) for the settings screen over the paused
/// game, whose hide of the HUD's roots leaves this one to `update` (play_pause_settings.rs `HudRoots`, #514).
#[derive(Component)]
pub(crate) struct VehicleHudRoot;

/// A node of the ride's HUD that the fade tints: a glyph line's cell (its colour at full alpha, and whether it is a shadow), a piece
/// of the bar's frame (glass), the bar's fill (its length set each frame).
#[derive(Component, Clone, Copy)]
pub(super) enum Part {
    Cell { colour: Color, shadow: bool },
    Frame,
    Fill,
}

/// Which layout of the bottom line a glyph line's cell belongs to (#635): the leave line alone, centred as it always was (`Alone`), or the
/// leave line and the righting's side by side, placed as the turret's two lines are (`Paired`, play_turret_hud.rs `lines_place`). The pair
/// shows while the righting is offered (play_vehicle_righting.rs `Righting::offered`), the leave line alone otherwise (`update`).
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Lines {
    Alone,
    Paired,
}

/// The HUD's systems in the ride's schedule, after its view (play_vehicle_camera.rs `place_view`).
pub fn plugin(app: &mut App) {
    app.add_systems(vehicles::VehicleUpdate, pilot_keys.after(update).run_if(in_state(AppState::Playing)));
    app.add_systems(vehicles::VehicleUpdate, update.after(super::vehicle_camera::place_view).run_if(in_state(AppState::Playing)));
}

/// Additional pilot legend. The existing helicopter button prompts keep their own fade.
#[derive(Component)]
struct PilotKeys(bool, bool, Option<(bool, bool)>, Option<u8>);

/// Draw the live keyboard layout above the helicopter's button row, or below the large ship's view.
/// Rebuild when the pilot changes layout, gear target or displayed throttle percentage. None for a dead one.
fn pilot_keys(ships: Query<&ships::Ship>, mut commands: Commands, ctl: Res<VehicleControl>, pilot: Res<ship_flight::Pilot>, settings: Res<Settings>, player: Res<Player>,
              mut rows: Query<(Entity, &PilotKeys, &mut Visibility)>, font: Option<Res<FontAtlas>>,
              hidden: Res<HudHidden>, off: Res<hud::HudOff>, menu: Res<squad_menu::SquadMenu>) {
    let ship = pilot.flying();
    let gear = pilot.aircraft().and_then(|root| ships.get(root).ok()).map(|s| (s.stowing(), s.ramp_closed()));
    let classic = settings.classic_flight;
    let throttle = pilot.throttle().filter(|_| !classic);
    let showing = !off.0 && !player.dead && (ship || ctl.piloted().is_some());
    let visibility = if menu.up() || hidden.off_screen() { Visibility::Hidden } else { Visibility::Inherited };
    for (e, row, mut vis) in &mut rows {
        if showing && (row.0, row.1, row.2, row.3) == (ship, classic, gear, throttle) {
            *vis = visibility;
            return;
        }
        commands.entity(e).despawn();
    }
    let Some(font) = font.filter(|_| showing) else { return };
    let root = commands.spawn((hud::HudRoot, PilotKeys(ship, classic, gear, throttle), visibility, GlobalZIndex(super::turret_hud::HUD_Z),
        Node { position_type: PositionType::Absolute, width: Val::Percent(100.), height: Val::Percent(100.),
               justify_content: JustifyContent::Center, ..default() })).id();
    let screen = commands.spawn((Node { height: Val::Percent(100.), aspect_ratio: Some(4. / 3.), ..default() }, ChildOf(root))).id();
    let line = if classic { "W/S Move   A/D Turn   Space/Shift Height" }
               else { "Aim Steer   W/S Height   A/D Slide   V Look" };
    let gear_hint = match gear {
        Some((false, false)) => "   G Gear Up   R Close Ramp",
        Some((false, true)) => "   G Gear Up   R Open Ramp",
        Some((true, false)) => "   G Gear Down   R Close Ramp",
        Some((true, true)) => "   G Gear Down   R Open Ramp",
        None => "",
    };
    if let Some(percent) = throttle {
        pilot_line(&mut commands, screen, &font, &format!("Throttle  {percent}%    Wheel or Shift/Ctrl"), 386.);
    }
    pilot_line(&mut commands, screen, &font, &format!("{line}{gear_hint}"), if ship { 410. } else { 385. });
}

/// One centered pilot legend in the 640 by 480 HUD frame.
fn pilot_line(commands: &mut Commands, screen: Entity, font: &FontAtlas, line: &str, y: f32) {
    let (cells, width) = hints::text_line(line);
    let scale = (420.0 / width).min(0.88);
    let corner = Vec2::new(320.0 - width * scale * 0.5, y);
    for c in cells {
        let at = corner + c.at * scale;
        commands.spawn((ImageNode { rect: Some(c.rect), color: c.colour, ..ImageNode::new(font.0.clone()) },
            hud::at(at.x, at.y, c.size.x * scale, c.size.y * scale), ChildOf(screen)));
    }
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

/// How far right of the screen's left edge (units) the bar's label starts at least (#562), clear of the radar's frame: its lower right
/// edge reaches about x 172 at the label's top row (384) and runs down and left from there, measured on #562's first flight's frames
/// (frame 60: the chopper's label, centred with its 249 unit bar, started at 150, under that edge); 4 units more. **Reloaded's own.**
/// The hummer's block, centred, starts right of it (about 190); the chopper's bar is the pilot's HUD's since #1036.
const BAR_CLEAR: f32 = 176.0;

/// The bar's place (`Layout`): its length `hud::BAR_PER_HP` a hit point, `BAR_FULL` at most; the frame's middle stretched so the
/// bar's end meets the channel's (as play_hud.rs `frame_stretch` does the body's), the bar starting a unit before the channel as the
/// body's does (`hud::BAR_X`'s 73 against the channel's 74); label, gap and frame centred together, `BAR_GAP` over the line, a block
/// that would start left of `BAR_CLEAR` (a long bar's) starting there.
fn layout(full: f32, label_w: f32, line_top: f32) -> Layout {
    let piece = |(a, b): (u32, u32)| (b - a) as f32;
    let length = (full.max(1.0) * hud::BAR_PER_HP).min(BAR_FULL);
    let (left, right) = (piece(hud::TB_LEFT), piece(hud::TB_RIGHT));
    // (the channel in the frame: from its column TB_BAR_COLS.0 to TB_BAR_COLS.1, the frame starting at TB_LEFT.0)
    let into = (hud::TB_BAR_COLS.0 - hud::TB_LEFT.0) as f32 - 1.0;
    let end = (hud::TB_BAR_COLS.1 - hud::TB_LEFT.0) as f32;
    let middle = (piece(hud::TB_MIDDLE) + into + length - end).max(0.0);
    let width = label_w + LABEL_GAP + left + middle + right;
    let x = ((SCREEN.x - width) * 0.5).trunc().max(BAR_CLEAR);
    let high = piece(TOP_ROWS) + piece(BOTTOM_ROWS);
    let top = (line_top - BAR_GAP - high).trunc();
    let frame = Vec2::new(x + label_w + LABEL_GAP, top);
    let channel = hud::TB_BAR_ROWS[0];
    Layout { label: Vec2::new(x, top + LABEL_DROP), frame, middle, bar: Vec2::new(frame.x + into, top + (channel.0 - TOP_ROWS.0) as f32), length,
             high: (channel.1 - channel.0) as f32 }
}

/// A piece of the one-bar frame (`TOP_ROWS` over `BOTTOM_ROWS`, columns `cols`) from the tutorial's bar picture (`w` x `h`, its
/// texels `px` stored upside down, as the game's textures are), the health channel cleared (`hud::TB_EMPTY`) for the live bar;
/// `red`: the low blink's copy of it (#663), every texel but the channel's inside in the blink's red (`hud::low_red`), as the
/// stamina frame's lower half is tinted (play_hud.rs `tutorial_piece`).
fn bar_piece(w: u32, h: u32, px: &[u8], (x0, x1): (u32, u32), red: bool) -> Image {
    let (rows, cols) = (hud::TB_BAR_ROWS[0], hud::TB_BAR_COLS);
    let mut out = vec![];
    for y in (TOP_ROWS.0..TOP_ROWS.1).chain(BOTTOM_ROWS.0..BOTTOM_ROWS.1) {
        for x in x0..x1 {
            if (rows.0..rows.1).contains(&y) && (cols.0..cols.1).contains(&x) {
                out.extend_from_slice(&hud::TB_EMPTY);
                continue;
            }
            let i = (((h - 1 - y) * w + x) * 4) as usize;
            let p = [px[i], px[i + 1], px[i + 2], px[i + 3]];
            out.extend_from_slice(&if red { hud::low_red(p) } else { p });
        }
    }
    let high = (TOP_ROWS.1 - TOP_ROWS.0) + (BOTTOM_ROWS.1 - BOTTOM_ROWS.0);
    Image::new(bevy::render::render_resource::Extent3d { width: x1 - x0, height: high, depth_or_array_layers: 1 },
               bevy::render::render_resource::TextureDimension::D2, out, bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
               bevy::asset::RenderAssetUsages::default())
}

/// The ride's HUD each frame (see the module notes): made at the ride's first frame (`make`; the bar not with the HUD off for the
/// level, `off`), removed when it ends (also on the frame it is left: the body's HUD is the HUD again) and while the player is dead in it,
/// in a chopper that falls with him (whoever he has next, in a chair of a transport, gets it anew); the fade stepped, each node
/// tinted by it, the bar's fill set to the hummer's hit points and drawn with its flash, its frame red while the blink is (#663,
/// `RideHud::step`), the leave line alone or beside the righting's (`Lines`, #635), and the whole hidden while the Squad Command menu,
/// the map editor's edit mode or a turret's HUD is up. A chopper's has no bar here, and its bottom row goes in the air in the view from its pilot's eyes
/// (#1036).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn update(mut commands: Commands, mut ctl: ResMut<VehicleControl>, mut game: ResMut<GameData>, mut images: ResMut<Assets<Image>>,
          mut cache: ResMut<HudImages>, font: Option<Res<FontAtlas>>, menu: Res<super::squad_menu::SquadMenu>, hidden: Res<HudHidden>,
          time: Res<Time>, player: Res<Player>, scenery: Res<super::scenery::Scenery>, off: Res<hud::HudOff>,
          mut roots: Query<(Entity, &mut Visibility), With<VehicleHudRoot>>, mut parts: Query<(Entity, &Part, &mut ImageNode, &mut Node)>,
          righting: Res<super::vehicle_righting::Righting>, mut lines: Query<(&Lines, &mut Visibility), Without<VehicleHudRoot>>) {
    let Some(s) = ctl.session.as_mut().filter(|s| !s.ending && !player.dead) else {
        for (e, _) in &roots {
            commands.entity(e).despawn();
        }
        if let Some(s) = ctl.session.as_mut() {
            s.hud = default();
        }
        return;
    };
    let log = std::env::var("BF_VEHICLE_LOG").is_ok();
    let hp = world::arena().and_then(|a| a.breakable(s.vehicle.object)).and_then(|b| scenery.hit_points(b));
    let craft = s.craft;
    let hud = &mut s.hud;
    if hud.root.is_none() {
        let Some(font) = font else { return };
        // (its type's hit points: the hummer's 100, a chopper's 400, the transport chopper's 40, #562, #824: its model is its type's)
        let kind = if craft == Craft::Chopper { s.vehicle.arch } else { HUMMER };
        let ty = game.0.shootable(kind).map_or(0.0, |t| t.hitpoints);
        hud.full = ty.max(hp.unwrap_or(0.0));
        make(&mut commands, &mut game.0, &mut images, &mut cache, &font.0, hud, hp.is_some() && !off.0, craft);
        if log && craft == Craft::Chopper {
            let bar = if off.0 { "no bar (the HUD is off)" } else { "the bar the pilot's HUD's" };
            let widths = flight_lines(&game.0.strings).map(|(_, w)| w);
            let (xs, _) = row_place(&widths, super::turret_hud::safe_bottom(game.0.hud_safe[1]));
            println!("t {:.2}: {} HUD: health {} of {:.1} (its type's {ty:.1}), {bar}, the leave line and the flight's two beside it at x {:.0?} ({:.0?} units wide)",
                     player.sim_time, vehicles::name_of(s.vehicle.name), hp.map_or("none".to_string(), |h| format!("{h:.1}")), hud.full, xs, widths);
        } else if log {
            let l = layout(hud.full, hints::text_line(LABEL).1, line_top(&game.0));
            let bar = if off.0 { "no bar (the HUD is off)".to_string() } else { format!("the bar {:.1} units at {:.1}, the frame at {:.1}", l.length, l.bar, l.frame) };
            // (#635: where the leave line and the righting's stand while the righting is offered)
            let (w1, w2) = (hints::glyph_line(VB_X, GET_OUT, &game.0.strings).1, hints::glyph_line(super::vehicle_righting::VB_Y, RIGHT, &game.0.strings).1);
            let (x1, x2, _) = paired(w1, w2, game.0.hud_safe[1]);
            println!("t {:.2}: {} HUD: health {} of {:.1} (its type's {ty:.1}), {bar}, the leave line under it (with the righting's beside it, \
                      while offered: at x {x1:.0} and {x2:.0}, {w1:.0} and {w2:.0} units wide)", player.sim_time, vehicles::name_of(s.vehicle.name),
                     hp.map_or("none".to_string(), |h| format!("{h:.1}")), hud.full);
        }
    }
    let dt = frame_dt(&time);
    hud.alpha = faded(hud.alpha, dt);
    hud.step_row(craft == Craft::Chopper && s.chase.eyes.seeing(), super::chopper::aloft(s.vehicle.object as u32), dt);
    // (whole for a hummer, whose view from the seat has its HUD as the third person's has: #1036)
    let lv = level(hud.alpha) * hud.row;
    // the bar: the hummer's share of its full hit points (`hud::BAR_MIN` at least above none, as the body's)
    let full_len = layout(hud.full, 0.0, 0.0).length;
    let fill = hp.map_or(0.0, |h| if h > 0.0 { (full_len * h / hud.full.max(1.0)).clamp(hud::BAR_MIN, full_len) } else { 0.0 });
    // the widget's flash and blink (#663), said only where there is a bar to show them (none with the HUD off; a chopper's is the pilot's HUD's, #1036)
    let flashed = hud.step(hp, dt);
    let drawn = if craft == Craft::Chopper { hp.is_some() && !off.0 } else { hud.fill.is_some() };
    let name = vehicles::name_of(s.vehicle.name);
    if log && hp != hud.shown {
        if hud.shown.is_some() {
            let flash = match flashed.filter(|_| drawn) {
                Some(b) => format!(", its fill flashed to {b:.1} toward white (a {}: FUN_000b7850), fading {} a second", if b == hud::BRIGHTEN_FALL { "fall" } else { "rise" },
                                   hud::BRIGHTEN_FADE),
                None => String::new(),
            };
            let bar = match hud.hull().filter(|_| craft == Craft::Chopper) {
                Some(hull) => format!("{:.1} % of it", hull.share * 100.0),
                None => format!("the bar {fill:.1} of {full_len:.1} units"),
            };
            println!("t {:.2}: {name} HUD: health {} of {:.1}, {bar}{flash}", player.sim_time, hp.map_or("none".to_string(), |h| format!("{h:.1}")), hud.full);
        }
        hud.shown = hp;
    }
    // the fill's image remade mixed toward white by the flash (in sRGB, as the stamina bar's: play_hud.rs `update_stamina_bar`), and
    // once more when it is all gone
    if hud.brighten != hud.drawn && ((hud.brighten - hud.drawn).abs() > 1e-3 || hud.brighten == 0.0) {
        if log && drawn && hud.brighten == 0.0 {
            println!("t {:.2}: {name} HUD: the fill's flash has faded", player.sim_time);
        }
        hud.drawn = hud.brighten;
        if let Some(data) = hud.fill.as_ref().and_then(|f| images.get_mut(f)).and_then(|i| i.data.as_mut()) {
            hud::brightened(data, &hud.texels, hud.brighten);
        }
    }
    let red = hud.blink < 0.0;
    if log && drawn && red != hud.red {
        println!("t {:.2}: {name} HUD: the bar's frame {} (the low blink: health {} of {:.1}, {} at or under {} of it)", player.sim_time,
                 if red { "turns red" } else { "is glass again" }, hp.map_or("none".to_string(), |h| format!("{h:.1}")), hud.full,
                 if hud.value.is_some_and(|v| v <= hud::LOW_HEALTH * hud.full) { "still" } else { "no longer" }, hud::LOW_HEALTH);
    }
    hud.red = red;
    for (e, part, mut image, mut node) in &mut parts {
        let want = match *part {
            Part::Cell { colour, shadow } => if shadow { colour.with_alpha(super::turret_hud::shadow_alpha(lv)) } else {
                colour.with_alpha(colour.alpha() * super::hud_fade::drawn_level(lv))
            },
            Part::Frame => {
                // (the glass piece or its red copy, as the blink is)
                if let Some((_, glass, tinted)) = hud.frames.iter().find(|f| f.0 == e) {
                    let want = if red { tinted } else { glass };
                    if image.image != *want {
                        image.image = want.clone();
                    }
                }
                Color::srgba(1.0, 1.0, 1.0, hud::TB_ALPHA * super::hud_fade::drawn_level(lv))
            }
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
        // (the editor's hide of every `HudRoot`, written each frame in `Update`, and a turret's, in `TurretUpdate`, come before this system,
        // which keeps them; the settings screen's over the paused game is this system's own: its hide of the HUD's roots runs after this,
        // in `PauseSettingsUpdate`, and leaves this root alone, play_pause_settings.rs `HudRoots`, #514)
        let want = if menu.up() || hidden.off_screen() { Visibility::Hidden } else { Visibility::Inherited };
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

/// A chopper's bottom row (#562): the leave line ("[X] to get out.", #826) and the flight's two, "[RT] to climb." (the right
/// trigger, VB_FIRE 5's glyph 'F') and "[LT] to descend." (the left trigger, VB 7's glyph 'E'), each with its width
/// (`hints::glyph_line`).
fn flight_lines(strings: &std::collections::HashMap<u32, String>) -> [(Vec<Cell>, f32); 3] {
    [hints::glyph_line(VB_X, GET_OUT, strings), hints::glyph_line(super::chopper::VB_RT, super::chopper::CLIMB, strings),
     hints::glyph_line(super::chopper::VB_LT, super::chopper::DESCEND, strings)]
}

/// How far right of the screen's left edge (units) a line on the bottom row starts at least, clear of the radar's bottom portrait and its
/// tab: about 150 on that row, measured on #635's first build's frames ("to flip the hummer upright." put the leave line's glyph at 134, against
/// them; `RIGHT`). A chopper's row (#562), 360 units wide, would start at 140 centred.
const RADAR_CLEAR: f32 = 150.0;

/// Where lines `widths` wide stand side by side over the HUD safe area's bottom `bottom` (#562: a chopper's three): the turret's two lines'
/// rule (play_turret_hud.rs `lines_place`, 0xcabc9-0xcac7d) for any number, the row centred with `turret_hud::LINE_GAP` between, each x
/// truncated, the top the safe area's bottom less a line's height; a row that would start left of `RADAR_CLEAR` starts there
/// (Reloaded's own). Their x and their top.
fn row_place(widths: &[f32], bottom: f32) -> (Vec<f32>, f32) {
    let gap = super::turret_hud::LINE_GAP;
    let total = widths.iter().sum::<f32>() + gap * widths.len().saturating_sub(1) as f32;
    let mut x = ((SCREEN.x - total) * 0.5).trunc().max(RADAR_CLEAR);
    let mut xs = vec![];
    for w in widths {
        xs.push(x);
        x = (x + w + gap).trunc();
    }
    (xs, (bottom - super::turret_hud::LINE_HEIGHT).trunc())
}

/// The ride's HUD made (see the module notes) into `ride` (its root, and what the bar's flash and blink are drawn with, #663), at
/// alpha 0 until `update` tints it: the root (a `hud::HudRoot`, the screen's 4:3 box in it), the leave line, for a hummer with hit
/// points with the HUD on (`bar`) its label, frame (each piece with its red copy) and fill (on an image of its own, a copy of the
/// health fill's texels, so its flash leaves the body's bar alone), and last the leave line and the righting's side by side, hidden
/// until the righting is offered (`Lines`, #635). A chopper's (`craft`, #562) has, for its bottom row, the leave line beside the flight's two
/// (`flight_lines`), no righting, and since #1036 no bar.
#[allow(clippy::too_many_arguments)]
fn make(commands: &mut Commands, game: &mut Game, images: &mut Assets<Image>, cache: &mut HudImages, font: &Handle<Image>, ride: &mut RideHud, bar: bool,
        craft: Craft) {
    let full = ride.full;
    let icons = hints::icon_atlas(game, images, cache);
    let root = commands.spawn((hud::HudRoot, VehicleHudRoot, Name::new("vehicle HUD"), GlobalZIndex(super::turret_hud::HUD_Z),
                               Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0),
                                      justify_content: JustifyContent::Center, ..default() })).id();
    let screen = commands.spawn((Node { height: Val::Percent(100.0), aspect_ratio: Some(4.0 / 3.0), ..default() }, ChildOf(root))).id();
    // the leave line (a chopper's with the flight's two beside it, #562)
    let top = line_top(game);
    if craft == Craft::Chopper {
        let lines = flight_lines(&game.strings);
        let (xs, row) = row_place(&lines.each_ref().map(|l| l.1), super::turret_hud::safe_bottom(game.hud_safe[1]));
        for ((cells, _), x) in lines.into_iter().zip(xs) {
            spawn_cells(commands, screen, cells, Vec2::new(x, row), icons.as_ref(), font, Some(Lines::Alone));
        }
    } else {
        let (cells, width) = hints::glyph_line(VB_X, GET_OUT, &game.strings);
        spawn_cells(commands, screen, cells, Vec2::new(((SCREEN.x - width) * 0.5).trunc(), top), icons.as_ref(), font, Some(Lines::Alone));
    }
    if bar && craft == Craft::Hummer {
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
                let image = images.add(bar_piece(w, h, &px, cols, false));
                let tinted = images.add(bar_piece(w, h, &px, cols, true));
                let e = commands.spawn((ImageNode::new(image.clone()).with_color(Color::NONE), hud::at(x, l.frame.y, wide, high), Part::Frame, ChildOf(screen))).id();
                ride.frames.push((e, image, tinted));
                x += wide;
            }
        }
        let (x0, y0, x1, y1) = hud::BAR_FILL_RECT;
        // (the fill's own image, the health fill's texels as the HUD's cached one has them, `hud::texture`)
        let red = match game.texture_rgba(hud::HEALTH_FILL) {
            Some((w, h, px)) => {
                let image = images.add(Image::new(bevy::render::render_resource::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                                                  bevy::render::render_resource::TextureDimension::D2, px.clone(),
                                                  bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::default()));
                ride.fill = Some(image.clone());
                ride.texels = px;
                image
            }
            None => hud::texture(game, images, cache, hud::HEALTH_FILL).unwrap_or_default(),
        };
        commands.spawn((ImageNode { rect: Some(Rect::new(x0, y0, x1, y1)), ..hud::flipped(red).with_color(Color::NONE) }, hud::at(l.bar.x, l.bar.y, l.length, l.high),
                        Part::Fill, ChildOf(screen)));
    }
    // the leave line beside the righting's, hidden until it is offered (#635); a chopper isn't righted (#562)
    if craft == Craft::Hummer {
        let (leave, w1) = hints::glyph_line(VB_X, GET_OUT, &game.strings);
        let (right, w2) = hints::glyph_line(super::vehicle_righting::VB_Y, RIGHT, &game.strings);
        let (x1, x2, top) = paired(w1, w2, game.hud_safe[1]);
        spawn_cells(commands, screen, leave, Vec2::new(x1, top), icons.as_ref(), font, Some(Lines::Paired));
        spawn_cells(commands, screen, right, Vec2::new(x2, top), icons.as_ref(), font, Some(Lines::Paired));
    }
    ride.root = Some(root);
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
        // (the hummer's real label, centred, clear of the radar's frame; with the longest bar held clear of it, its frame's end inside the screen's
        // right margin)
        let label = |s: &str| hints::text_line(s).1;
        let hummer = layout(100.0, label(LABEL), 414.0);
        let width = label(LABEL) + LABEL_GAP + 29.0 + hummer.middle + 27.0;
        assert_eq!(hummer.label.x, ((640.0 - width) * 0.5).trunc());
        assert!(hummer.label.x > BAR_CLEAR, "{hummer:?}");
        let long = layout(400.0, label(LABEL), 414.0);
        assert_eq!((long.length, long.label.x), (BAR_FULL, BAR_CLEAR));
        assert!(long.frame.x + 29.0 + long.middle + 27.0 <= 600.0, "{long:?}");
    }

    /// A chopper's bottom row (#1036): always there from behind the craft; from the pilot's eyes it fades out as he takes off and in as he lands, in `ROW_FADE`, and
    /// changes at once with the view.
    #[test]
    fn the_row_is_there_on_the_ground_and_from_behind() {
        let (dt, mut r) = (1.0 / 15.0, RideHud::default());
        let mut go = |glass, aloft, n: usize| {
            for _ in 0..n {
                r.step_row(glass, aloft, dt);
            }
            r.row
        };
        assert_eq!(go(true, false, 3), 1.0);
        let half = go(true, true, 2);
        assert!(half > 0.5 && half < 0.6, "{half}");
        assert_eq!(go(true, true, 4), 0.0);
        assert_eq!(go(false, true, 1), 1.0, "from behind, at once");
        assert_eq!(go(true, true, 1), 0.0, "and from the seat again");
        assert!(go(true, false, 1) > 0.0 && go(true, false, 5) == 1.0);
    }

    /// The bar widget's flash and blink on the hummer's bar (#663): none at the first frame; a fall flashes 1.0 and a rise 0.5, fading
    /// 0.5 a second, so a hit's is gone in 2 s; at or under 25 of 100 the frame blinks, red at once, then 1 s red and 1 s glass; back
    /// above it, glass at once.
    #[test]
    fn the_bar_flashes_on_a_hit_and_blinks_when_low() {
        let dt = 1.0 / 15.0;
        let mut r = RideHud { full: 100.0, ..default() };
        assert_eq!(r.step(Some(100.0), dt), None);
        assert_eq!(r.brighten, 0.0);
        assert_eq!(r.step(Some(50.0), dt), Some(hud::BRIGHTEN_FALL));
        assert!((r.brighten - (1.0 - dt * 0.5)).abs() < 1e-6, "{}", r.brighten);
        // (gone 2 s after the hit: 30 frames at 15 a second, the hit's own among them)
        for _ in 0..28 {
            r.step(Some(50.0), dt);
        }
        assert!(r.brighten > 0.0 && r.brighten < 0.05, "{}", r.brighten);
        r.step(Some(50.0), dt);
        assert!(r.brighten < 1e-5, "{}", r.brighten);
        assert!(r.blink >= 0.0, "50 of 100 doesn't blink");
        assert_eq!(r.step(Some(60.0), dt), Some(hud::BRIGHTEN_RISE));
        // (25 of 100: red at once, then runs of about 15 frames each way)
        r.step(Some(25.0), dt);
        assert!(r.blink < 0.0);
        let reds: Vec<bool> = (0..75).map(|_| {
            r.step(Some(25.0), dt);
            r.blink < 0.0
        }).collect();
        let mut runs = vec![];
        let mut n = 1;
        for w in reds.windows(2) {
            if w[0] == w[1] {
                n += 1;
            } else {
                runs.push((w[0], n));
                n = 1;
            }
        }
        // (the first red run counted from the second red frame)
        assert!(runs.len() >= 4, "{runs:?}");
        assert!(runs[0].0 && (13..=15).contains(&runs[0].1), "{runs:?}");
        for &(_, n) in &runs[1..] {
            assert!((14..=16).contains(&n), "{runs:?}");
        }
        // (above it: glass at once)
        r.step(Some(26.0), dt);
        assert!(r.blink >= 0.0);
    }

    /// The leave line and the righting's stand as the turret's two lines do (#635): the pair centred with 25 units between, on the leave
    /// line's own row (its top `line_top`'s).
    #[test]
    fn the_righting_line_stands_beside_the_leave_line() {
        let (x1, x2, top) = paired(100.0, 180.0, 36.0);
        assert_eq!((x1, x2), (((640.0f32 - (100.0 + 180.0 + 25.0)) * 0.5).trunc(), (((640.0f32 - 305.0) * 0.5).trunc() + 125.0).trunc()));
        assert_eq!(top, (super::super::turret_hud::safe_bottom(36.0) - super::super::turret_hud::LINE_HEIGHT).trunc());
        // (the real lines, 107 and 155 units: the leave line's glyph at x 176, clear of the radar's bottom portrait and its tab, to about x 150 on
        // that row; the pair's end well inside the screen)
        let none = std::collections::HashMap::new();
        let (_, w1) = hints::glyph_line(VB_X, GET_OUT, &none);
        let (_, w2) = hints::glyph_line(super::super::vehicle_righting::VB_Y, RIGHT, &none);
        let (x1, x2, _) = paired(w1, w2, 36.0);
        assert!(x1 >= 170.0 && x2 + w2 <= 470.0, "{w1} {w2}: {x1} {x2}");
    }

    /// A chopper's bottom row (#562): two lines stand as the turret's pair does (`paired`), three centred the same way with 25 units
    /// between; a row that would start under the radar starts clear of it (`RADAR_CLEAR`): the real three lines (107, 91 and 112 units)
    /// start at 150, not 140, and end inside the screen's right margin.
    #[test]
    fn the_flight_lines_stand_in_a_row() {
        let bottom = super::super::turret_hud::safe_bottom(36.0);
        let (xs, top) = row_place(&[100.0, 180.0], bottom);
        let (x1, x2, top2) = paired(100.0, 180.0, 36.0);
        assert_eq!((xs[0], xs[1], top), (x1, x2, top2));
        let (xs, _) = row_place(&[60.0, 80.0, 100.0], bottom);
        assert_eq!(xs[0], ((640.0f32 - (240.0 + 50.0)) * 0.5).trunc());
        assert_eq!((xs[1], xs[2]), ((xs[0] + 85.0).trunc(), (xs[0] + 190.0).trunc()));
        let (xs, _) = row_place(&[100.0, 120.0, 140.0], bottom);
        assert_eq!(xs, vec![RADAR_CLEAR, RADAR_CLEAR + 125.0, RADAR_CLEAR + 270.0]);
        let none = std::collections::HashMap::new();
        let widths = flight_lines(&none).map(|(_, w)| w);
        let (xs, _) = row_place(&widths, bottom);
        assert!(xs[0] >= RADAR_CLEAR && xs[2] + widths[2] <= 600.0, "{widths:?}: {xs:?}");
    }
}
