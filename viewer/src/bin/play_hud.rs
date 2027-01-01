//! The in-game HUD, laid out as in Brute Force: health / energy bars top left, the weapon panel
//! (icon, the count by the gun's kind, red as the clip runs low, a full list for a moment after a
//! switch) top right, radar with the character's portrait bottom left, and the crosshair above
//! centre. (The item box, bottom right, is play_itembox.rs's.)
//!
//! Positions are in the game's 640 x 480 screen, measured from an xemu capture, inside a 4:3 area
//! centred in the window (so it scales with the window like the game). Textures are the game's
//! own (data/common.tgz), identified by the HUD page of the options screen
//! (common/game-options-en.xml: radar 132e4ee1 + 17d0ee37, weapon panel e11fb292, portraits) and
//! the weapon definitions' icon (h_e5ec3f1f); like all the game's textures they are stored
//! upside down, so they are drawn flipped. Text uses Bevy's font, not the game's bitmap font.

use super::*;
use bevy::render::camera::CameraProjection;
use super::fonts::{record_text, Across, RecordText, BODY12, BODY14, HEADING24};
use super::portrait_parts::{self as portrait, FaceTint, Flashes};
use super::text::{game_text, Align, GameText, AMMO_ORANGE, MESSAGE_BLUE};

/// radar frame (octagon); its disc, circles and wedge are play_radar_disc.rs's
const RADAR_FRAME: u32 = 0x132E_4EE1;
/// weapon panel background (128 x 32)
const WEAPON_PANEL: u32 = 0xE11F_B292;
const CROSSHAIR_TEX: u32 = 0x1D2A_68D0;
const ENERGY_ICON: u32 = 0x1AC4_1530;

/// The target ring (the ring widget, vtable 0x3a02e8): its size once zoomed in (+0x94, 48.0 from
/// its constructor 0xa9b90; take11's ring 48 units across on the L-Shot-50 and 47 at the gate's
/// panel, #17, where this was 60 from an earlier fit), and how much bigger it starts: its update
/// (0xa9bf0) draws it 48 x (1 + 1.5 (1 - c^4)) across at alpha c^4, c its zoom (`Ring::open`).
const RING_SIZE: f32 = 48.0;
const RING_GROW: f32 = 1.5;
/// Its colours (0xa9bf0's bytes, the sprite's +0x2c red, +0x2d green, +0x2e blue): 23 53 d4 for a
/// target the character can use (take11: (33-36, 80, 206) through the video), a0 20 20 for one it
/// can't (#61 take04's red ring on the Jax-iP), 3c 69 dc while it's being used (take11 300.6-301.1:
/// (60, 101, 210)).
const RING_BLUE: Color = Color::srgb(0x23 as f32 / 255.0, 0x53 as f32 / 255.0, 0xD4 as f32 / 255.0);
const RING_RED: Color = Color::srgb(0xA0 as f32 / 255.0, 0x20 as f32 / 255.0, 0x20 as f32 / 255.0);
const RING_IN_USE: Color = Color::srgb(0x3C as f32 / 255.0, 0x69 as f32 / 255.0, 0xDC as f32 / 255.0);
/// The pickup lines (#17, #314): the widget FUN_000ad690 makes (HUD name 0x1eeaa123) has three
/// of them, `FEED_LINES`, each 14 points of the body font (its constructor sets the record 0xc626fd5
/// at 0xe: play_fonts.rs BODY14), centred on the middle of the screen (x 320), with line k 20 units
/// under the first (its update 0xad860: y = k x 0x14). The first line's place is a fit, the
/// layout data that puts the widget isn't found: take12 of the tutorial (`todo/28-tutorial`,
/// 278.5 s, 1280 x 720 with the 4:3 picture at x 160-1120, 1.5 px a unit) has one line alone with
/// its ink 346.7 units from the top ("Frag Grenades (full)", F's top at video y 520) and, with a
/// second, that one's at 366.7 ("31x High ROF Ammo", y 550), 20.0 units on; `FEED_TOP` is the
/// record text's top that puts the demo's ink there.
const FEED_LINES: usize = super::pickups::FEED_SLOTS;
const FEED_STEP: f32 = 20.0;
const FEED_TOP: f32 = 341.5;
/// The message line (the HUD entry's widget +0x114, name 0xe2548d48, constructor FUN_000b32d0):
/// the body font at 12 points (FUN_000cd9c0(0xc626fd5, 12): play_fonts.rs BODY12) in
/// (192, 255, 255) (its constructor's bytes from FUN_000b87a0's c0 d7 ff ff, the green taken from
/// the third byte: take10's "No need to heal" (192, 245, 244)) with a shadow (+0x3b bit 4), centred
/// at x 320; its alpha 255 x min(1, 2 x time left) (its update 0xb33b0: a 0.5 s fade). Its top is
/// a fit: the takes' glyph tops at 292.7-294.7 (take10 8.5 s, take21 4.5 s, take11 3.2 s, take26
/// 7.0 s, #196 spec AC-27); at 289 the demo's "No need to heal" spanned y 293.3-305.3 against
/// take10's 292.0-304.0 (8.0 s; x 269.3-370.0 in both), so 1.3 higher.
const MESSAGE_RGB: [u8; 3] = [192, 255, 255];
const MESSAGE_TOP: f32 = 287.7;
/// Strings: "switch to %s." (after the Y button's icon), "Regen".
const S_SWITCH_TO: u32 = 0xFF01_7DF6;
const S_REGEN: u32 = 0xE246_DE1D;
/// A pickup line that took nothing, its stack full (#17): "<name> (full)", the word h_f1416a07
/// (FUN_000ad790 at 0xad7d9), in FUN_000b8820's colour, bytes a0 20 20 (the line's +0x38 red,
/// +0x3a green, +0x39 blue, as the message lines take them): the DNA video's "Bio Ammo (full)",
/// measured (170, 42, 30) through the video's compression.
const S_FULL: u32 = 0xF141_6A07;
const FULL_RED: Color = Color::srgb(160.0 / 255.0, 32.0 / 255.0, 32.0 / 255.0);
/// A weapon row's icon size (HUD units) where its item names none: 128 x 64, the rifles' and
/// heavy guns'. The five pistols (weapon-type 0: the Saryl-23, Foley, MNR-7 Bio, LZR-10 and
/// Jax-iP) name 64 x 64 (`WeaponDef::icon_size`, #64). Its top left is (463, the row's y - 25).
const WEAPON_ICON: [f32; 2] = [128.0, 64.0];
/// "[Y] switch to %s." while the held gun's clip and the reserve are both empty and nothing is in
/// reach: the use prompt widget's own line (FUN_000aa600, its dry-gun test FUN_000aad50), which
/// shows its target's line instead while it has a target (the update 0xaa130, #969). Top left
/// under the health bar, pale blue (todo/49 take02 19 s), and lowered as the prompt is (play_hints.rs
/// `prompt_drop`). Here the key (Q) stands for the button's icon (the wall panel's prompt draws the
/// game's glyph line: play_hints.rs). Measured there: "switch"'s letters span y 90-104 (14 units;
/// with CAP 11.5 ours spanned 12.5, so CAP is scaled to 13), and TOP (the text line's top, with
/// nothing to lower it) puts them at 90.
const SWITCH_HINT_X: f32 = 53.0;
const SWITCH_HINT_TOP: f32 = 85.8;
const SWITCH_HINT_CAP: f32 = 13.0;
/// portraits by character (CHARACTERS order: Brutus, Flint, Hawk, Tex) round the radar: the whole
/// squad, Tex top, Hawk left, Flint right, Brutus bottom (same order as the options screen's HUD
/// page). The faces are packed into the top left of their 32 x 32 textures (Flint and Hawk
/// 21 x 27, Brutus 27 x 24, Tex 27 x 30 from the second row); the game draws the whole texture
/// in a 32 x 32 box (PORTRAIT_BOX) at the table's place (FACE_AT), so the art lands where those
/// texels are.
const PORTRAITS: [u32; 4] = [0xFDFB_4331, 0xEB2F_DA05, 0x0823_79F7, 0x076B_684B];
/// Where each slot's portrait box (PORTRAIT_BOX) is drawn: its top left from the radar panel's
/// corner (RADAR_FRAME_AT), by character (Brutus slot 3, Flint 2, Hawk 4, Tex 1). The portrait
/// group's constructor (FUN_000c2d70, 0xc2dc9-0xc2dd7) puts the slot's portrait widget (class
/// 0xe9535a, which FUN_000c3680 gives five parts) at the table 0x3c8c68's entry, the slot less 1
/// (4 on for a small screen): (51, -15), (112, 51), (51, 112), (-4, 51) for Tex, Flint, Brutus,
/// Hawk; the widget draws its whole 32 x 32 texture from there (#342). The takes agree: each
/// face texture slid over take03's frames (1.0 s and 7.0 s, steps of a quarter unit, normalised
/// correlation of the art's luminance) fits best exactly at the table's place for Flint (168,
/// 352), Brutus (107, 413) and Hawk (52, 352) (correlation 0.88-0.94), and Tex (107, 286) within
/// 0.5-0.75 up (his yellow bracket over the art in those frames). (The demo's faces were fitted
/// by eye against a screenshot, on average (1.7, 3) too far right and down, when the frame was
/// drawn at (57.5, 305): #347.)
const FACE_AT: [(f32, f32); 4] = [(51.0, 112.0), (112.0, 51.0), (-4.0, 51.0), (51.0, -15.0)];
/// The centre of each slot's own face's art (its opaque box in the texture, from FACE_AT): where a
/// thing aimed at the portrait points (the selection's chevrons; the "?" of a face with none). The
/// box itself isn't used any more, the whole texture being drawn: these are the numbers it gave.
const PORTRAIT_CENTRE: [(f32, f32); 4] = [(120.5, 425.0), (178.5, 365.5), (62.5, 365.5), (120.5, 302.0)];
/// The frame's four portrait notches, as texel boxes (x0, y0, x1, y1) in the frame texture, **by
/// character like `FACE_AT`** (Brutus bottom, Flint right, Hawk left, Tex top; #351: they were in
/// the place order top, right, bottom, left, which hid a living member's fill when another died).
/// The boxes are the notches' open parts in the texture, a fit from the takes.
const NOTCHES: [(f32, f32, f32, f32); 4] = [(48.0, 110.0, 78.0, 119.0), (110.0, 50.0, 119.0, 80.0), (8.0, 48.0, 17.0, 78.0), (50.0, 8.0, 80.0, 17.0)];
/// The command tab beside each portrait (#333): the tab widget FUN_000c3d10 (vtable 0x39f4f0, its
/// update 0xc3f80 at +0x14 and draw 0xc4130 at +0x18; the HUD factory makes one a portrait at
/// 0xb9af8), an 8-unit sprite whose texture and size its update sets each frame by the command
/// mode of its slot's member's brain (+0x58, its jump table 0xc40e0 on the mode less 1; the
/// constructor loads the five textures): FOLLOW (Cover Me, the squad's start) h_eeaa5549, green
/// arrows, 16 x 8; GUARD (Stand Ground) h_fa29b7a4, yellow bars, 8 x 16; WINGMAN (Fire At Will)
/// h_f6722366, a ring of red and orange dots, 16 x 16; MOVE_OUT (Move To) h_eed3270a, a blue arrow,
/// 16 x 16; FORMATION and any other mode (FREEWILL, the frozen 6) none: hidden (#35 take18, the
/// trainer's squad in mode 6: Brutus's and Flint's tabs empty). The fifth, h_e878453f (+0x40), is
/// loaded and never shown. Measured: take03 1.0 s the four green arrows; Hawk's and Flint's
/// yellow bars from 5.25 s after Stand Ground; take08 Hawk's blue arrow from 25.8 s after Move To,
/// her bars from 31.1 s at the point; #33 take05 Fire At Will's ring on Flint's, Brutus's and
/// Hawk's tabs from 5.4 s.
const TAB_FOLLOW: (u32, f32, f32) = (0xEEAA_5549, 16.0, 8.0);
const TAB_GUARD: (u32, f32, f32) = (0xFA29_B7A4, 8.0, 16.0);
const TAB_WINGMAN: (u32, f32, f32) = (0xF672_2366, 16.0, 16.0);
const TAB_MOVE_OUT: (u32, f32, f32) = (0xEED3_270A, 16.0, 16.0);
/// Each tab's top left (FUN_000c3f40 from the update: the table 0x3c8ea8, (x, y) by the game slot
/// less 1, 4 on for a small screen), from the radar panel's corner, by character (CHARACTERS:
/// Brutus slot 3, Flint 2, Hawk 4, Tex 1). Each icon's art fills its texture's top left. The
/// corner is the one the demo draws the radar frame and the brackets from (RADAR_FRAME_AT, the
/// code's (56, 301) since #347: FUN_000c2be0), where take03's and take08's icons start (Hawk's
/// arrows, bars and arrow from (61, 382), Tex's arrows from (94, 306)), so each icon sits in its
/// box of the frame as in the takes. (The frame was drawn 1.5 right and 4 lower until #347,
/// take03 1.0 s: Tex's box's edges at x 90.7 / 104.7, y 302.7 / 317.3 against the demo's then
/// 92.0 / 106.0, 306.0 / 320.7.)
const TAB_AT: [(f32, f32); 4] = [(82.0, 114.0), (115.0, 37.0), (5.0, 81.0), (38.0, 5.0)];
/// The tab's flash at a new icon: the update sets +0x4c and zeroes +0x48 whenever the texture
/// changes (0xc4002-0xc4099, the first one set included), FUN_000c4100 adds 1.5 (0x40d6b0) x the
/// HUD's dt and ends it past 1.0 (0.67 s). Its draw (0xc4130) puts a copy of the icon under it
/// first: the widget's scale set to s = 1 + 1.8 t (0x3a5234; its +0x18 through the vtable's
/// +0x1c 0xa9270), the sprite draw (0xba950, which takes the size and the offset times that scale)
/// at the offset -1.8 (s - 1) each way (0x40d6ac, 0x40d6a8) and alpha 255 x clamp(2 (1 - t)^2, 0, 1)
/// (0x3a50e8); then the scale back to 1 and the icon (the base draw 0xbb300). So a copy that grows
/// to 2.8 times, whole for its first 0.2 s and gone at 0.67. take03: Hawk's bars a 9.3 x 12 blob
/// 5.35-5.55 s against their 7 x 9.3 after; the green arrows bold at 14.2-14.3 s after Cover Me.
const TAB_FLASH_RATE: f32 = 1.5;
const TAB_FLASH_GROW: f32 = 1.8;
const TAB_FLASH_SHIFT: f32 = -1.8;
const HEALTH_ICON: u32 = 0x1BFA_5678;
/// bar fills (4 x 8 gradients): health red, energy blue
pub(super) const HEALTH_FILL: u32 = 0xE801_997B;
/// The charge meter (the recordings, every grenade): a blue outlined bar x 354.0-367.7,
/// y 162.0-221.7 right of the crosshair (todo/119 take01: outline y 161.3-222.0, fill y 164.0-218.7,
/// tick y 178-180); its fill x 355.3-365.7 grows linearly from
/// y 218.7 to 164.3 (full), sRGB (255, 160, 53) at ~0.65 opacity; a dark divider at y ~179.
/// (left, top, right, bottom)
const METER_BOX: (f32, f32, f32, f32) = (354.0, 162.0, 367.7, 221.7);
/// (left, right, top when full, bottom)
const METER_FILL: (f32, f32, f32, f32) = (355.3, 365.7, 164.3, 218.7);
const METER_TICK_Y: f32 = 178.5;
/// The fill: sRGB (255, 160, 53) at 0.65, blended by the console in stored values (over the
/// recording's grey ground (63, 63, 55) it gives (188, 126, 54)). The UI blends in linear light,
/// so it's drawn as the colour that gives the same result over that ground: (226, 148, 54) at
/// 0.65 (fitted over that one ground colour; lighter or darker ground comes out a little off).
const METER_ORANGE: Color = Color::srgba(226.0 / 255.0, 148.0 / 255.0, 54.0 / 255.0, 0.65);
/// The dark bar across the meter at METER_TICK_Y (the frame texture h_e4d89656's grey-63 bar,
/// 0xadac0; the demo's colour).
const METER_TICK: Color = Color::srgb(0.08, 0.12, 0.25);
/// The meter's fade, drawn in linear light. The game's widget alpha (0xad950: clamp(2 x timer,
/// 0, 1)^3) blends in stored sRGB values, so the strength the take measures, the share of the
/// change from the ground to the full meter, is that alpha; the UI blends in linear light, where
/// the same alpha looks stronger. So the demo's alpha is the one that gives that strength over
/// take01's ground inside the box (sRGB (37, 27, 20), #119 spec §5.3), as luminances with a 2.2
/// gamma: METER_GROUND that ground's, METER_FULL the full fill's over it in the demo (188, 122,
/// 45). Against the exact sRGB curves per channel it's within 0.007 (#162); over a lighter
/// ground the demo's fade comes out a little fainter than the game's.
const METER_GROUND: f32 = 28.0 / 255.0;
const METER_FULL: f32 = 130.0 / 255.0;
/// radar: centre of the disc (screen units; the radar widget's place + 64, its +0xd4 / +0xd8:
/// FUN_000adbc0 sets them to 0x40 and FUN_000adf20 again on a full screen), (120, 365) from the
/// corner RADAR_FRAME_AT. take07's viewer dot is at (119.6, 364.9).
const RADAR_CENTRE: (f32, f32) = (RADAR_FRAME_AT.0 + 64.0, RADAR_FRAME_AT.1 + 64.0);
/// The radar's max-range circle in screen units: its +0x88, 39 on a full screen (set at 0xadc70
/// and by FUN_000adf20; 29 on a small or split one). FUN_000b0550 turns a world offset by the view
/// and scales it by this over the game options' max-range (+0x94 = +0x88 / +0x90,
/// 0xae255-0xae26a): 120 m across 39 units, 0.325 a metre. take07 agrees: the waypoint 17.4 m off
/// drawn 5.4 units from the middle (5.65 by the code), the next, 55.5 m off, 17.0 (18.0). (The
/// demo's 40 m across 44 units before #228 had no source.)
pub(super) const RADAR_UNITS: f32 = 39.0;
/// The squad's blips: FUN_000ae7c0's colour for a friend (a character on the viewer's team, a team
/// not hostile to itself: FUN_0004b960), 90 200 40 (0xae9a9-0xae9b9); take11's marines are green.
/// (The demo's yellow before #228 had no source.)
const SQUAD_GREEN: Color = Color::srgb(90.0 / 255.0, 200.0 / 255.0, 40.0 / 255.0);
/// The viewer's own dot in the radar's middle: 180 180 180 (FUN_000ae7c0's colour for the HUD's
/// own character, 0xae7f0 / 0xae934, in every mode; take03 and take07 show it pale grey). The
/// squad deathmatch recordings' green middle is its squadmates' dots over it: within a few metres
/// of the viewer at 0.325 units a metre (the demo draws its squad's blips over it too).
const VIEWER_GREY: Color = Color::srgb(180.0 / 255.0, 180.0 / 255.0, 180.0 / 255.0);
/// FUN_000ae7c0's colours for the other characters on the radar (radar-contact 1, or 6 for a
/// boss: the second of each pair): a friend 90 200 40 / 40 100 20 (0xae992-0xae9b9); one whose
/// team the viewer's is hostile to (FUN_000a8520) 200 40 90 / 100 20 40 (0xaea3d-0xaea84: take08
/// and take11's terrorists are red); anyone else 70 70 70 (0xaea9d).
const CHARACTER_FRIEND: [[f32; 3]; 2] = [[90.0 / 255.0, 200.0 / 255.0, 40.0 / 255.0], [40.0 / 255.0, 100.0 / 255.0, 20.0 / 255.0]];
const CHARACTER_HOSTILE: [[f32; 3]; 2] = [[200.0 / 255.0, 40.0 / 255.0, 90.0 / 255.0], [100.0 / 255.0, 20.0 / 255.0, 40.0 / 255.0]];
const CHARACTER_NEUTRAL: [f32; 3] = [70.0 / 255.0; 3];
/// The radar's dot texture h_ecea7a68 (the radar's +0x34, looked up at 0xadd15): an 8 x 8 soft
/// white disc (A8), what each of its contact records is drawn with (0xb01b0).
const RADAR_DOT: u32 = 0xECEA_7A68;
/// An objective's record lives this long when its object wasn't seen in the last SEEN_TIME s (the
/// radar's +0xa4, 1.0) and PING_LIFE (+0xa0, 0.3) otherwise (FUN_000aece0 picks by FUN_000ae360).
const PING_NEW_LIFE: f32 = 1.0;
const PING_LIFE: f32 = 0.3;
/// How long an object counts as seen after its last record (the radar's +0xa8, 3.0: FUN_000ae360
/// sets it, FUN_000ae300 counts it down).
const SEEN_TIME: f32 = 3.0;
/// A record's alpha x min(life / PING_FADE, 1) (+0x98, 0.25: 0xb02bd); it grows by PING_GROWTH
/// a second (+0x9c, 8.0 on a full screen: FUN_000ae3f0) from a half-size of 1 unit (+0xdc).
const PING_FADE: f32 = 0.25;
const PING_GROWTH: f32 = 8.0;
/// An objective beyond the max-range: its rim marker. FUN_000aece0 hands FUN_000b0ad0 its point on
/// the circle (A) and 5.0 x +0xac (1.0 on a full screen): B, this far in from A on the way to the
/// object. FUN_000af840 draws the record (type 1, 0xafaa0) as a line list from A to B pushed out
/// to each side by as much, square to A-B (0xaf9a5-0xaf9c5): an "L" with its corner on the circle,
/// its arms 5 in and 5 across (7.1 units long). take11 at 330 s and the squad deathmatch recordings
/// show it so.
const RIM_DEPTH: f32 = 5.0;
/// The rim marker's line width (units): the game's is a line list, a pixel of its 640 x 480;
/// take11's and the recordings' are ~2 px of their 1280 x 720 frames, 1.33 units (a fit).
const RIM_LINE: f32 = 1.33;
/// The blink's dim alpha: 255 >> 6 (0xaedd5), on the half of each 2 s where frac(t / 2) < 0.5.
const BLINK_DIM: f32 = 3.0;
/// The objectives' colour, 255 255 0, and the important pickup's (7: the memory chip), 30 90 30
/// (FUN_000aece0's record +0x10 / +0x14 / +0x18, which the draw packs as D3DCOLOR ARGB with them
/// as R G B, 0xb033c-0xb0374; take07's dot is pure yellow).
const OBJECTIVE_YELLOW: [f32; 3] = [1.0, 1.0, 0.0];
const PICKUP_GREEN: [f32; 3] = [30.0 / 255.0, 90.0 / 255.0, 30.0 / 255.0];
/// The radar overlay's pixels per screen unit (its image is 128 units square).
const OVERLAY_PX: usize = 2;
/// Where the radar panel sits (screen units): the corner the radar's disc, its frame, the brackets
/// and the command tabs are placed from. The code's: FUN_000c2be0 puts the panel (128 x 128) at the
/// HUD safe area's left + 5 and its bottom - 10 less the panel's height, (56, 301); the radar
/// widget and the frame draw 128 x 128 from it. The takes agree: the frame texture's edges fit
/// take03 (1.0 s) and the tutorial's take07 (5.0 s) best at (56.0, 301.0) of 2337 corners tried
/// 0.25 apart over 52-62 x 296-310 (the old (57.5, 305.0), #333's finding, ranked 1926th and
/// 1675th). It was (57.5, 305.0) until #347.
const RADAR_FRAME_AT: (f32, f32) = (56.0, 301.0);
/// The radar panel's slide while the Squad Command menu is open (#319): the radar and its
/// portraits are one widget (0xc2d40, 128 x 128, its update 0xc2ac0), which FUN_000c2be0 places
/// each frame between its corner, the HUD safe area's left + 5 and bottom - 10 less its height
/// (56, 301), and the screen's middle less its width and 20 across, (480 - 128) / 2 + 5 down
/// (172, 181), by 1 - (1 - fade / 0.3)^3 of the menu's fade (play_squad_menu.rs
/// `SquadMenu::radar_slide`). take01: its middle dot 114 right and 124 up with the menu open
/// (the dots' blips blur it a unit or two).
const RADAR_SLIDE: (f32, f32) = (116.0, -120.0);
/// The radar panel over the menu's backdrop (play_squad_menu.rs MENU_Z, 2), which darkens the rest
/// of the HUD but not it (take01 4.0 s: the radar and its faces as bright as before), under the
/// menus (20).
const RADAR_Z: i32 = 3;
/// A selected member on the radar (FUN_000c86d0 true): FUN_000ae7c0 draws its record 200 200 200
/// (take03: the middle dot pale with members selected) ...
const SELECTED_GREY: Color = Color::srgb(200.0 / 255.0, 200.0 / 255.0, 200.0 / 255.0);
/// ... its portrait in FUN_000b87e0's ff a0 6a (0xc4280 gives the portrait's colour bytes that
/// while its flag is set) ...: not as a plain multiply, though: take01 and take03's selected faces
/// are the face's brightness in that orange, their red risen (Brutus's face (55, 80, 106) went
/// (96, 61, 42), Hawk's (102, 114, 139) (145, 92, 61): both its luminance x the orange x 1.28).
/// How the sprite draw makes it isn't traced: SELECTED_GAIN is that fit (`selected_face`).
const SELECTED_TINT: [f32; 3] = [1.0, 160.0 / 255.0, 106.0 / 255.0];
const SELECTED_GAIN: f32 = 1.28;
/// The selected faces' images in HudImages: under their texture's name xor this.
const SELECTED_KEY: u32 = 0x0519_E1EC;
/// ... and a bracket round its portrait shown, the part 0x1207a43b (FUN_000c3a50, its update
/// FUN_000c3bc0): h_ff5d4d4f for Tex and Brutus (slots 1 and 3, 0xc3c79 / 0xc3c8d), h_fdec2fc6 for
/// Flint and Hawk, placed by the table 0x3c8ca8 (FUN_000c3cc0: x, y, width, height from the radar
/// panel's corner, a negative size mirrored), by slot as CHARACTERS: Brutus (49, 133, 32, -32),
/// Flint (133, 49, -32, 32), Hawk (-4, 49, 32, 32), Tex (49, -5, 32, 32). take03: Hawk's "]" and
/// Flint's "[" closed toward the radar, Brutus's open below.
const SELECT_FRAMES: [(u32, (f32, f32, f32, f32)); 4] = [(0xFF5D_4D4F, (49.0, 133.0, 32.0, -32.0)), (0xFDEC_2FC6, (133.0, 49.0, -32.0, 32.0)),
                                                         (0xFDEC_2FC6, (-4.0, 49.0, 32.0, 32.0)), (0xFF5D_4D4F, (49.0, -5.0, 32.0, 32.0))];
/// The squad switch's name label (#88): the widget FUN_000c92e0 makes (vtable 0x39f1e8), the
/// name in the heading font at 24 points (its text's font 0x97ecc77 at 0x18: the record 0x3c7b90 on
/// h_e0afcd52, `fonts::HEADING24`), centred on the screen (FUN_000c9610: at half its parent's
/// size, the HUD entry's 640 x 480). Shown for LABEL_SHOW + LABEL_OUT from each selection
/// (0xc9507: its timer +0x4c = +0x50 + +0x54), whole for the first, then over the last its alpha
/// falls to 0 and it swells (its update 0xc9690). The recordings agree: "HAWK" from 31.847 s to
/// about 32.5 s in `Friendly Fire 2 + Death Cam.mp4`, fading from about 32.2 s; "BRUTUS" from
/// 22.867 s, fading from 23.267 s.
const LABEL_SHOW: f32 = 0.4;
/// (+0x54: see LABEL_SHOW) the zoom-out's length (s)
const LABEL_OUT: f32 = 0.3;
/// +0x58: its alpha while whole (0.8: the recordings' (209, 138, 86) over the gas)
const LABEL_ALPHA: f32 = 0.8;
/// +0x5c and +0x60: its scale, 1 + 3 k^3 with k the zoom-out's share gone (0xc973f-0xc974b): 4x
/// at its end (the recordings: 1.13, 1.28, 1.6, 2.1 and 2.73 times "HAWK"'s width at 32.30,
/// 32.335, 32.37, 32.40 and 32.435 s, its alpha falling with it)
const LABEL_SCALE: f32 = 1.0;
const LABEL_SWELL: f32 = 3.0;
/// Its colour: FUN_000b87e0's, bytes ff a0 6a (0xc9581-0xc9599 put them in its text's red, green,
/// blue), orange. (The label of a character the select widget already holds, its +0x68, takes
/// 0x4a5c90's 3c 69 dc, blue: the demo never draws that.)
const LABEL_ORANGE: Color = Color::srgb(1.0, 160.0 / 255.0, 106.0 / 255.0);
/// Its centre on the 640 x 480 screen (FUN_000c9610; the recordings' "HAWK" ink 272.0-368.7 x
/// 230-251)
const LABEL_CENTRE: (f32, f32) = (320.0, 240.0);
/// the selection arrow: the game's chevron texture (158f87c1, drawn mirrored / turned to point at
/// the portrait), three of them 5 units apart, 30 units square, the first 28 units short of the
/// portrait's centre (capture), red, lit one after another
const CHEVRON: u32 = 0x158F_87C1;
const CHEVRON_RED: Color = Color::srgb(1.0, 0.33, 0.2);
/// How far the outermost chevron's centre sits from its portrait's centre, toward the radar's
/// middle, by character (Brutus, Flint, Hawk, Tex): the demo's own fit, not the game's (its flash
/// widget draws h_016c3d13 and h_091adf04 in the boxes of the table 0x3c8e28 and steps them 6
/// units: not done). It was 28 for all, fitted when the faces stood (1.7, 3) off the game's
/// places (#347); with them at the code's places, take02's taps (Hawk's at 2.20 s, the red
/// chevrons' extent x 71.3-91.3; Tex's at 5.70 s, y 313.3-338.0) fit 30.65 and 34.8. Flint's
/// and Brutus's are those mirrored (the boxes are symmetric about the radar's middle: Hawk's
/// (26, 49, 16, 32) and Flint's (103, 49, -16, 32), Tex's (48, 23, 32, 16) and Brutus's
/// (48, 105, 32, -16)): no take presses them with the menu shut, a guess.
const CHEVRON_GAP: [f32; 4] = [34.8, 30.65, 30.65, 34.8];
/// A d-pad press's chevron flash (#319): the flash widget (0xf5c0f471, FUN_000c48c0, its draw
/// 0xc4ba0) draws its three chevrons at FUN_000c4cd0's alpha, clamp((level - 0.5 - 0.1 n) x
/// 3.333, 0, 1) x 254 (0x3a4f74, 0x3a4ff0, 0x3a5174, 0x3a516c), n 0 for the one nearest the
/// portrait: the level falling from 1 (play_squad_menu.rs `SquadMenu::flash`), the outer two go
/// first and the last 0.25 s after the press (take01: all three at 2.10-2.15 s, the inner one
/// alone at 2.20, gone by 2.30).
const PRESS_FADE: (f32, f32, f32) = (0.5, 0.1, 3.333);

/// A press flash's chevron `k` (the demo's: 0 the farthest from the portrait) at the flash's
/// `level` (PRESS_FADE).
fn press_alpha(level: f32, k: usize) -> f32 {
    let n = 2usize.saturating_sub(k) as f32;
    ((level - PRESS_FADE.0 - PRESS_FADE.1 * n) * PRESS_FADE.2).clamp(0.0, 1.0) * 254.0 / 255.0
}

/// The box every portrait and skull is drawn in, 32 x 32 HUD units with the whole texture
/// stretched to it (#342): the portrait widget 0xc3550 sets its size to 32 x 32 in its constructor
/// (0xc3556-0xc355f) and its draw FUN_000bb300 sends width +0xe and height +0xc with UV 0..1,
/// never reading the texture's own size. All the portrait and skull textures are 32 x 32
/// (textures-common.xml, the multiplayer libraries), so they are drawn 1:1; the "wide" Brutus
/// skull and the narrow others are the drawings inside their canvases.
const PORTRAIT_BOX: f32 = 32.0;
/// a dead member's portrait: their type's skull (h_00c51907, `CharacterType::skull`: for every
/// predefined squad its slot's, four textures in common, the slot-3 one the wide one), dimmed;
/// their command tab and radar health channel's fill go. A type without one (the tutorial's
/// marines) shows nothing in its place once dead: the widget FUN_000c3590 hides itself with no
/// texture (0xc361d-0xc3625), and there is no fallback by race or slot in the code (#342).
/// The dimming is the code's: the portrait's flash part sets its colour bytes to (128, 128, 128)
/// while the member's health is 0 (0xc452f-0xc453a, `portrait::SKULL_GREY`), and the sprite draw
/// multiplies the texture by them. #351 had fitted 0.40, 0.46, 0.43 for the footage's skull
/// (`todo/reference/Friendly Fire 2 + Death Cam.mp4` at 31.5 s: its core (49.2, 52.2, 47.6) over a
/// ground of (59.6, 47.3, 41.2)) because this was not found. The console blends in stored values
/// and the demo's UI in linear light, so the code's 128 reads a little lighter here: Brutus's
/// skull rendered on e34 and put on the footage's ground gives (52.6, 54.8, 52.8), 3.4, 2.6 and
/// 5.2 levels over the footage's (play/radar.md, "The portrait box and the skulls").
const SKULL_TINT: Color = Color::srgb(portrait::SKULL_GREY as f32 / 255.0, portrait::SKULL_GREY as f32 / 255.0, portrait::SKULL_GREY as f32 / 255.0);
/// The test map's squad slots (#302, play_testsquad.rs) hold any type: a member whose type has no
/// portrait (`CharacterType::portrait`: the campaign's enemies) shows a "?" in its place instead,
/// this tall (units) with its line's top this many heights above the place's centre, which
/// centres the glyph on the place (the demo's choice: the game never shows one; at 0.55 the
/// captures had it 2.5-3 units low).
const UNKNOWN_CAP: f32 = 14.0;
const UNKNOWN_TOP: f32 = 0.75;

/// The crosshair: the held weapon's 64 x 64 texture drawn 1:1, centred at (320, 192); in the
/// scope it moves to the middle, (320, 240), the same size. Measured for all 11 weapons in their
/// take01s (todo/49-68, 2.5 s: each texture's alpha box matches the screen box to 1-2 units),
/// the same standing, firing and strafing (no growth); scoped in the Foley's, MK's and L-Shot's
/// (both zoom steps). (The scope's frame and Flint's overlay are play_scope_view.rs's.)
const CROSSHAIR_SIZE: f32 = 64.0;
const CROSSHAIR_Y: f32 = 192.0;

/// The health / energy frame's top-left corner (common h_0cdf5876, 32 x 16: the notched outer
/// edge and the bars' inset channel), mirrored into the other three, its last column stretched
/// between.
const BAR_FRAME_CORNER: u32 = 0x0CDF_5876;
/// the frame's width in texels (its height is two corners: 32), for its 208 x 37 place
const BAR_FRAME_WIDTH: u32 = 180;
/// its opacity (the capture's frame is glass: the scene shows through it)
const BAR_FRAME_ALPHA: f32 = 0.55;
/// where the frame is drawn (screen units), and its height in texels (two corners of 16)
const BAR_FRAME_AT: (f32, f32) = (64.0, 40.0);
const BAR_FRAME_SIZE: (f32, f32) = (208.0, 37.0);
const BAR_FRAME_TEXELS_HIGH: f32 = 32.0;
/// the frame's two channels, health then stamina: their open interiors in texel rows (upright:
/// the corner's lines are rows 5 and 12, mirrored below to 19 and 26)
const BAR_CHANNELS: [(f32, f32); 2] = [(6.0, 12.0), (20.0, 26.0)];
/// and their open interiors in texel columns (the corner's vertical line is column 4, mirrored
/// to 175): the bars fill them end to end (inset by hand, they left gaps at both ends)
const BAR_CHANNEL_COLS: (f32, f32) = (5.0, 175.0);
/// The bar fills (HEALTH_FILL, ENERGY_FILL: 4 x 8 texels) are coloured in their texel rows
/// 2-7 only (rows 0-1, as stored, are clear): just those are drawn, filling the channel's 6 open
/// rows exactly (drawn whole, the clear rows left the colour off-centre in its box)
pub(super) const BAR_FILL_RECT: (f32, f32, f32, f32) = (0.0, 2.0, 4.0, 8.0);

/// The bars' left edge and full width on screen (the channels' open columns).
fn bar_span() -> (f32, f32) {
    let k = BAR_FRAME_SIZE.0 / BAR_FRAME_WIDTH as f32;
    (BAR_FRAME_AT.0 + BAR_CHANNEL_COLS.0 * k, (BAR_CHANNEL_COLS.1 - BAR_CHANNEL_COLS.0) * k)
}

/// The open interior of the frame's channel `i` (0 health, 1 stamina) on screen: top and height.
fn bar_channel(i: usize) -> (f32, f32) {
    let (top, bottom) = BAR_CHANNELS[i];
    let k = BAR_FRAME_SIZE.1 / BAR_FRAME_TEXELS_HIGH;
    (BAR_FRAME_AT.1 + top * k, (bottom - top) * k)
}

/// The original's health / stamina frame: the tutorial's picture of it (tutorial h_17f34cbe,
/// 256 x 64, the + and bolt icons, the frame with its corner tabs and divider, both bars baked
/// in). Cut in three across: the left cap with the icons, a middle that stretches, the right cap.
/// Its baked bars are cleared (TB_EMPTY) and the live bars drawn over them. Upright texel columns
/// and rows:
pub(super) const TUTORIAL_BAR: u32 = 0x17F3_4CBE;
/// the picture's frame (icons to the right tab) and its pieces: the icons (drawn solid), then the
/// frame's left cap, middle and right cap (drawn as glass)
const TB_ROWS: (u32, u32) = (12, 51);
const TB_ICONS: (u32, u32) = (34, 46);
pub(super) const TB_LEFT: (u32, u32) = (46, 75);
pub(super) const TB_MIDDLE: (u32, u32) = (75, 185);
pub(super) const TB_RIGHT: (u32, u32) = (185, 212);
/// the bars (health, stamina): rows, and the columns both span
pub(super) const TB_BAR_ROWS: [(u32, u32); 2] = [(22, 28), (35, 41)];
pub(super) const TB_BAR_COLS: (u32, u32) = (56, 200);
/// The bars' empty part is see-through, the channel's inside clear (#35 spec 5.1: the sky shows
/// through the empty stamina channel, take10 14 s; the dark scene through both, take07). It was
/// the picture's own empty-bar navy (0 20 107) before the takes.
pub(super) const TB_EMPTY: [u8; 4] = [0, 20, 107, 0];
/// where the picture's icons and frame go on the 640 x 480 screen (their top-left, native size: its body
/// is 38 texels high, the old frame's 37)
const TB_AT: (f32, f32) = (52.0, 39.0);
/// how opaque the frame is drawn (the picture is opaque, baked on the tutorial's screen; the
/// capture's frame is glass, the sky showing through)
pub(super) const TB_ALPHA: f32 = 0.45;
/// The picture row where the frame's lower half begins: the stamina widget's own frame (its
/// pieces h_1289112b / h_f5678943 / h_0565a96e, 0xb7cb0), which the low-stamina blink tints
/// (#35 spec 5.4: from y 57.3 down, take02; TB_AT puts picture row 12 at y 39, so 57.3 is row
/// ~30).
const TB_LOWER: u32 = 30;

/// The bars' left edge on the screen: the take's fill starts at x 73.0-73.3 in every take (#35
/// spec 5.1; the picture's channel starts at 74, so the bar covers its first column).
const BAR_X: f32 = 73.0;
/// The bars' length per hit point of the character's maximum health: the bar widget's length is
/// value / +0x6c (150) x +0x84 (249) units (FUN_000b7050), its value hit points for the health
/// bar and stamina / max-stamina x max health for the stamina bar (FUN_000b7fb0, 0xb817d): 1.66
/// units a hit point. Measured at full (#35 spec 5.1): Tex 190.0, Brutus 174.0, Flint 148.7,
/// Hawk 106.7 (the code's 190.9, 174.3, 149.4, 107.9).
pub(super) const BAR_PER_HP: f32 = 249.0 / 150.0;
/// A bar above 0 is drawn at least this long (FUN_000b7050: 2 units; the takes' sliver at 0.4
/// stamina, take02 16.3-17.0 s).
pub(super) const BAR_MIN: f32 = 2.0;

/// The bars' full length (screen units) for a maximum health.
fn bar_length(max_health: f32) -> f32 {
    max_health.max(1.0) * BAR_PER_HP
}

/// A bar's drawn length for its value (in hit points; FUN_000b7050).
fn bar_fill(value: f32) -> f32 {
    if value > 0.0 { (value * BAR_PER_HP).max(BAR_MIN) } else { 0.0 }
}

/// The throw meter's strength (0-1, its parts' alpha over their full alpha) for the time left on
/// its timer (`Player::meter_after`, METER_TIME): the meter's update (0xad950, 0xada4f-0xadaa0)
/// sets the widget's alpha to clamp(2 x timer, 0, 1)^3, so it holds full 0.5 s and fades to
/// nothing at 1.0 s, drawn in linear light as METER_GROUND says.
fn meter_strength(left: f32) -> f32 {
    let w = (2.0 * left).clamp(0.0, 1.0).powi(3);
    let lin = |v: f32| v.powf(2.2);
    (lin(METER_GROUND + w * (METER_FULL - METER_GROUND)) - lin(METER_GROUND)) / (lin(METER_FULL) - lin(METER_GROUND))
}

/// How far the frame's middle stretches and its right cap moves for a maximum health: the bars'
/// end against the picture's own bar end (column TB_BAR_COLS.1).
fn frame_stretch(max_health: f32) -> f32 {
    BAR_X + bar_length(max_health) - (TB_AT.0 + (TB_BAR_COLS.1 - TB_ICONS.0) as f32)
}

/// The low-stamina blink's red: a red copy of the frame's lower half, each texel's luminance in
/// red and this share of it in green, no blue, its own alpha. The takes: a red-phase pixel is
/// ~ (L, 0.15 L + 14, ~24) of the normal pixel's luminance L (rms 6-11 levels, take02; the
/// game's tint, bytes a0 20 20 ff at 0xb720a, combines in a way not traced). The bar channel's
/// inside stays as it is.
const LOW_GREEN: f32 = 0.15;

/// A frame texel in the low blink's red (see LOW_GREEN): its luminance in red, `LOW_GREEN` of it in green, no blue, its own alpha.
/// The stamina frame's lower half (`tutorial_piece`) and the hummer bar's frame (play_vehicle_hud.rs, #663) are tinted so.
pub(super) fn low_red(p: [u8; 4]) -> [u8; 4] {
    let l = 0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32;
    [l.round() as u8, (l * LOW_GREEN).round() as u8, 0, p[3]]
}

/// One piece of the tutorial picture, its columns (upright, all its rows TB_ROWS), the bars
/// emptied; `red`: the low-stamina blink's copy of it, its lower half (from TB_LOWER) in red
/// (LOW_GREEN), the stamina channel's inside kept. (The halves are one image, not two nodes: two
/// nodes left a seam between them.)
fn tutorial_piece(w: u32, h: u32, px: &[u8], (x0, x1): (u32, u32), red: bool) -> Image {
    let at = |x: u32, y: u32| -> [u8; 4] {
        let in_bar = TB_BAR_ROWS.iter().any(|&(a, b)| (a..b).contains(&y)) && (TB_BAR_COLS.0..TB_BAR_COLS.1).contains(&x);
        if in_bar {
            return TB_EMPTY;
        }
        let i = (((h - 1 - y) * w + x) * 4) as usize;
        let p = [px[i], px[i + 1], px[i + 2], px[i + 3]];
        if red && y >= TB_LOWER {
            return low_red(p);
        }
        p
    };
    let mut out = vec![];
    for y in TB_ROWS.0..TB_ROWS.1 {
        for x in x0..x1 {
            out.extend_from_slice(&at(x, y));
        }
    }
    Image::new(bevy::render::render_resource::Extent3d { width: x1 - x0, height: TB_ROWS.1 - TB_ROWS.0, depth_or_array_layers: 1 },
               bevy::render::render_resource::TextureDimension::D2, out,
               bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::default())
}

/// The tutorial picture cut up (see TUTORIAL_BAR): the icons; the frame's left cap, middle and
/// right cap, and their copies with the lower half red for the blink.
struct TutorialFrame {
    icons: Handle<Image>,
    pieces: [Handle<Image>; 3],
    red: [Handle<Image>; 3],
}

/// A piece of the frame: its image and its copy with the lower half (the stamina widget's own
/// frame) red, shown while the low-stamina blink is red.
#[derive(Component)]
struct FrameBlink(Handle<Image>, Handle<Image>);

/// The health / energy frame from its corner and edge (see BAR_FRAME_CORNER).
fn bar_frame(cw: u32, ch: u32, px: &[u8]) -> Image {
    let (w, h) = (BAR_FRAME_WIDTH.max(2 * cw), 2 * ch);
    // the pieces, upright
    let corner = |x: u32, y: u32| -> [u8; 4] {
        let i = (((ch - 1 - y) * cw + x) * 4) as usize;
        [px[i], px[i + 1], px[i + 2], px[i + 3]]
    };
    // the cap's own blank columns at its inner end give way to the edge
    let cap = (0..cw).rev().find(|&x| (0..ch).any(|y| corner(x, y)[3] > 0)).map_or(cw, |x| x + 1);
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        let cy = if y < ch { y } else { h - 1 - y };
        for x in 0..w {
            let cx = if x < cap { Some(x) } else if x >= w - cap { Some(w - 1 - x) } else { None };
            // the middle continues the cap's inner column: the cap holds the step down from its
            // raised outer end to the middle's level (the edge-like texture h_eee38815 sits
            // higher: stretched there, the frame looked inside out)
            out.extend_from_slice(&corner(cx.unwrap_or(cap - 1), cy));
        }
    }
    Image::new(bevy::render::render_resource::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
               bevy::render::render_resource::TextureDimension::D2, out,
               bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::default())
}

/// A portrait's own image (to show again after the skull).
#[derive(Component)]
struct PortraitArt(Handle<Image>);

/// A face texture `id` as the HUD draws it, whole in PORTRAIT_BOX at the table's place (#342, #347):
/// its image, if the texture has anything to draw (a texel with alpha over 40: the scan is only
/// that test, the box it finds isn't used; a type whose portrait is clear shows the "?"). Kept in
/// `faces` by texture; None when the texture isn't found or is clear.
fn face_art(game: &mut Game, images: &mut Assets<Image>, cache: &mut HudImages, faces: &mut HashMap<u32, Option<Handle<Image>>>,
            id: u32) -> Option<Handle<Image>> {
    if let Some(art) = faces.get(&id) {
        return art.clone();
    }
    let art = (|| {
        let (_, _, px) = game.texture_rgba(id)?;
        if !px.chunks_exact(4).any(|p| p[3] > 40) {
            return None;
        }
        texture(game, images, cache, id)
    })();
    faces.insert(id, art.clone());
    art
}

/// A face texture `id` as a selected member's portrait shows it (#319, SELECTED_TINT): each texel's
/// luminance (0.3, 0.59, 0.11, as `texture_grey`) x SELECTED_GAIN in the selection's orange, its
/// alpha kept; cached (SELECTED_KEY). The same texels as the face, drawn in the same box.
fn selected_face(game: &mut Game, images: &mut Assets<Image>, cache: &mut HudImages, id: u32) -> Option<Handle<Image>> {
    cache.0.entry(id ^ SELECTED_KEY).or_insert_with(|| {
        let (w, h, mut px) = game.texture_rgba(id)?;
        for p in px.chunks_exact_mut(4) {
            let l = 0.3 * p[0] as f32 + 0.59 * p[1] as f32 + 0.11 * p[2] as f32;
            for (k, t) in SELECTED_TINT.iter().enumerate() {
                p[k] = (l * SELECTED_GAIN * t).min(255.0) as u8;
            }
        }
        Some(images.add(Image::new(
            bevy::render::render_resource::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            bevy::render::render_resource::TextureDimension::D2, px,
            bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
            bevy::asset::RenderAssetUsages::default())))
    }).clone()
}

/// What a squad slot's portrait place shows (`update_squad_hud`): its own face (`PortraitArt`:
/// its own type); another face (#302: a squad type's in another's place, or another type's
/// portrait from its data, `CharacterType::portrait`); nothing (a slot with no member in the
/// world, `slot_member`: the members a zone doesn't have, #303, or the test map's emptied slots);
/// or a "?" (a member whose type has no portrait). A dead member's skull goes over any of them.
#[derive(Clone)]
enum Face {
    Own,
    Other(Handle<Image>),
    Empty,
    Unknown,
}

/// Squad slot `c`'s member in the world: the controlled character or one of the squad's (not an
/// NPC), alive or dead, but not one out of the world (`absent`: a member whose spawn-trigger
/// hasn't spawned it, or whose copy the session took away, FUN_00209900). None for a slot whose
/// member the zone doesn't have (#303: the level spawns only the zone's members, so the
/// tutorial's and m01_a's squad is Tex alone, the zone's h_ed54d255 "brutus hawk flint"), and for
/// the test map's emptied slots (#302). Such a slot has no face, follow tab or channel fill; its
/// channel's frame outline is drawn all the same (`SquadPart::ChannelFrame`: the channel's draw
/// 0xc3390 draws the frame whenever its textures are bound, and the member only sets the empty
/// fraction, 1.0 with none, which empties the fill).
/// The game's HUD keeps a squad list of five entries (+0x34), one per slot by the character's
/// type +0x150 (1-4): each frame FUN_000bd790 drops the characters no longer on the list it
/// reads (FUN_000c8570) and adds the new ones (FUN_000c84e0), so a slot holds a character only
/// once one is in the world (which list it reads, and that the portraits draw from it, aren't
/// traced). take04 (`todo/28-tutorial`, 60 s) shows Tex's face alone, no tabs or channel fills,
/// and the other three channels as their bare outlines.
fn slot_member<'a>(player: &'a Player, squad: &'a Squad, c: usize) -> Option<&'a Player> {
    std::iter::once(player).chain(squad.0.iter()).find(|u| u.character == c && u.in_squad() && !u.absent)
}

/// Generated HUD images: the radar's health channels and icons as the game's sprite program makes
/// them, the selection chevrons, the faces.
#[derive(Resource, Default)]
struct HudGen {
    /// the health / stamina frame is the original's (TUTORIAL_BAR), its length following the
    /// character's maximum health
    tutorial_frame: bool,
    /// per character: its channel's frame sprite as drawn white (the texture, its colour bled into
    /// the clear texels) and red (FRAME_RED through the tint program, `portrait::tint_texels`), see
    /// `frame_images`; None where the texture isn't found
    frames: [Option<[Handle<Image>; 2]>; 4],
    /// per character: its channel's fill sprite for each threshold of its gradient, ascending: the
    /// texels whose blue is at least that level kept, the rest clear (`fill_images`)
    fills: [Vec<(u8, Handle<Image>)>; 4],
    /// the game's chevron, white, pointing right / left / up / down
    chevrons: [Handle<Image>; 4],
    /// the three portrait icons (speech, "!", ring) in ICON_RGB through the tint program
    icons: [Handle<Image>; 3],
    /// the faces drawn so far, by texture (`face_art`): the squad's four, and on the test map any
    /// type's portrait a squad slot's member shows (#302)
    faces: HashMap<u32, Option<Handle<Image>>>,
    /// the faces as the health flash tints them, by texture and the flash's green and blue byte
    /// (`flashed_face`)
    flashed: HashMap<(u32, u8), Option<Handle<Image>>>,
    /// the stamina bar's fill (ENERGY_FILL), remade mixed toward white by its brighten, and the
    /// texture's own texels it's made from
    stamina_fill: Handle<Image>,
    stamina_texels: Vec<u8>,
    /// the health bar's fill (HEALTH_FILL) and its copy in the "full" flash's colour
    /// (`flash_texels`, `BarFlash`), swapped in while the flash is tinted
    health_fill: Option<Handle<Image>>,
    health_flash: Option<Handle<Image>>,
    /// the weapon panel's sprite (WEAPON_PANEL) as drawn white, the texture as it is, and red,
    /// through the tint program in `PANEL_RED`; `update_hud_widgets` swaps them by each slot's
    /// blink (`AmmoBlink`)
    panel: Option<[Handle<Image>; 2]>,
    /// the three no-gun icons (`PLACEHOLDER_ICONS`) in `PLACEHOLDER_RGB` through the tint program; None
    /// where the texture isn't found
    placeholders: [Option<Handle<Image>>; 3],
}

/// An image from a texture's RGBA texels, in the library's order (bottom row first, so a node
/// shows it `flipped`).
fn rgba_image(w: u32, h: u32, px: Vec<u8>) -> Image {
    Image::new(bevy::render::render_resource::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
               bevy::render::render_resource::TextureDimension::D2, px,
               bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::default())
}

/// A texture through the sprite tint program in `rgb` (`portrait::tint_texels`) as an image; None if
/// the texture isn't found.
fn tinted(game: &mut Game, images: &mut Assets<Image>, id: u32, rgb: [u8; 3]) -> Option<Handle<Image>> {
    let (w, h, px) = game.texture_rgba(id)?;
    Some(images.add(rgba_image(w, h, portrait::tint_texels(&px, rgb))))
}

/// A channel's frame texture `id` as the two images its node shows: the texture as it is, its colour
/// bled into the clear texels at the outline so the filter can't lighten the edge toward their white
/// (`portrait::bleed`), and the same through the tint program in `portrait::FRAME_RED`; None if the
/// texture isn't found.
fn frame_images(game: &mut Game, images: &mut Assets<Image>, id: u32) -> Option<[Handle<Image>; 2]> {
    let (w, h, px) = game.texture_rgba(id)?;
    let white = portrait::bleed(&px, w as usize, h as usize);
    let red = portrait::tint_texels(&white, portrait::FRAME_RED);
    Some([images.add(rgba_image(w, h, white)), images.add(rgba_image(w, h, red))])
}

/// A face texture `id` as the portrait is drawn while the health flash colours it (255, `a`, `a`),
/// `a` not 255 (that is white, the plain face): the tint program on its texels, in the face's own
/// size and layout, kept in `flashed` by (texture, a); None if the texture isn't found.
fn flashed_face(game: &mut Game, images: &mut Assets<Image>, flashed: &mut HashMap<(u32, u8), Option<Handle<Image>>>,
                id: u32, a: u8) -> Option<Handle<Image>> {
    flashed.entry((id, a)).or_insert_with(|| tinted(game, images, id, [255, a, a])).clone()
}

/// A health channel's fill texture `id` once per threshold: for each level its gradient has (the
/// texels' blue, ascending), the image whose texels at or above that level are white at their own
/// alpha and the rest clear. The fill sprite's pixel program keeps a texel while its blue is at
/// least the empty byte (`portrait::fill_shows`), and the colour comes from the node's tint, flat.
/// Hence the image for a byte is the first level at or above it; none above the gradient's top.
fn fill_images(game: &mut Game, images: &mut Assets<Image>, id: u32) -> Vec<(u8, Handle<Image>)> {
    let Some((w, h, px)) = game.texture_rgba(id) else { return vec![] };
    let mut levels: Vec<u8> = px.chunks_exact(4).filter(|p| p[3] > 0).map(|p| p[2]).collect();
    levels.sort_unstable();
    levels.dedup();
    levels.into_iter().map(|level| {
        let out: Vec<u8> = px.chunks_exact(4).flat_map(|p| [255, 255, 255, if portrait::fill_shows(p[2], level) { p[3] } else { 0 }]).collect();
        (level, images.add(rgba_image(w, h, out)))
    }).collect()
}

const ENERGY_FILL: u32 = 0xE11C_7D04;

/// The stamina bar widget (the HUD's bar widget, base class FUN_000b6cc0, stamina subclass
/// FUN_000b7bf0; #35 spec 5.2-5.4). The fill brightens toward white when the value changes:
/// set to 0.5 on a rise (+0xb8) and 1.0 on a fall (+0xbc) by FUN_000b7850, fading by 0.5 a
/// second (FUN_000b75a0). So it's white while a skill drains it and pale while it refills (take01
/// `f163`, `f1124`), and pale fades to teal in 1 s once full (take25 11.53-12.48 s). The hummer's
/// bar takes them too (play_vehicle_hud.rs, #663).
pub(super) const BRIGHTEN_RISE: f32 = 0.5;
pub(super) const BRIGHTEN_FALL: f32 = 1.0;
pub(super) const BRIGHTEN_FADE: f32 = 0.5;
/// The bar's shown value (the trail's end) follows the value up at +0x70 8 and down at +0x74 12
/// bar units a second (FUN_000b75a0), 12 x 1.66 = 19.9 screen units a second for everyone (take03
/// after the poke: 19.7 a second), after a delay of +0x64 / +0x60 (0 for stamina: FUN_000b7bf0;
/// the health bar's fall delay is 1.0).
const TRAIL_UP: f32 = 8.0;
const TRAIL_DOWN: f32 = 12.0;
/// The low-stamina blink (FUN_000b76c0): while the value is at most +0x68 0.15 of the max
/// (FUN_000b7bf0) a triangle wave +0x40 runs between -0.5 and +0.5 of +0xac (1.0) at 1 a second,
/// reset to 0 heading down whenever the value is above it; the frame's lower half is tinted
/// while it's below 0 (the draw at 0xb71d0). So 1.0 s red, 1.0 s normal, starting red, stopping at
/// once above 15% (take02, take03, take07, take11, take17: red 0.98-1.08 s, gaps 1.00-1.07 s).
const LOW_STAMINA: f32 = 0.15;
pub(super) const BLINK_SPAN: f32 = 1.0;
/// The bar widget's own low threshold, the base class's +0x68: 0.25 of the max (FUN_000b6cc0 stores
/// 0x3e800000 there; the stamina subclass puts `LOW_STAMINA` over it). The game's health bar blinks
/// under it; the demo's health bar doesn't yet (#142), the hummer's bar does (play_vehicle_hud.rs,
/// #663).
pub(super) const LOW_HEALTH: f32 = 0.25;

/// One frame (`dt` s) of the bar widget's low blink (FUN_000b76c0, see LOW_STAMINA): while the value
/// is low (`low`: at most the threshold's share of the max) the wave `blink` runs at 1 a second
/// toward its way `dir` (-1 down, 1 up), turning at -/+ half of `BLINK_SPAN`; above it the wave is
/// 0, heading down. The frame is red while the wave is below 0.
pub(super) fn low_blink_step(blink: &mut f32, dir: &mut f32, low: bool, dt: f32) {
    let half = BLINK_SPAN * 0.5;
    if !low {
        *blink = 0.0;
        *dir = -1.0;
    } else {
        *blink += dt * *dir;
        if *blink <= -half || *blink >= half {
            *dir = -*dir;
            *blink = blink.clamp(-half, half);
        }
    }
}

/// A fill's texels `texels` mixed toward white by `b` (0-1) in sRGB into `out` (the same length),
/// alpha kept: the brighten's draw (FUN_000b73d0, see `update_stamina_bar`).
pub(super) fn brightened(out: &mut [u8], texels: &[u8], b: f32) {
    for (o, i) in out.chunks_exact_mut(4).zip(texels.chunks_exact(4)) {
        for c in 0..3 {
            o[c] = (i[c] as f32 + (255.0 - i[c] as f32) * b).round() as u8;
        }
        o[3] = i[3];
    }
}
/// The bars' "full" flash (#15): a power-up the character can't take (its item set's "can take",
/// 0x148d40: HEALTH POWER at full health, STAMINA POWER at full stamina) starts the flash of the
/// bar it would fill, on the HUD of the player whose character it is (0x6ef00), through 0x146900:
/// when the bar widget's timer +0x48 is 0 it's set to [0x40c8fc] 4 x +0xb0 0.3 + +0xb4 5.0 = 6.2
/// s (FUN_000b6cc0 sets +0xb0 and +0xb4 for both bars). The bar's update counts it down to 0
/// (FUN_000b76c0); while it's above +0xb4 the fill is drawn in +0x59's colour (0xff3caae6, both
/// bars: FUN_000b6cc0, FUN_000b7bf0) on the half of each +0xb0 period FUN_000b73d0 picks
/// (`flash_tinted`), so four 0.15 s flashes over 1.2 s, then 5 s before a walk-over can start
/// another. #35 take20 (STAMINA POWER walked over at full stamina): the stamina fill amber at
/// 3.50-3.60, 3.80-3.90, 4.10-4.25 and 4.45-4.55 s, 0.3 s apart.
const FLASH_START: f32 = 4.0 * 0.3 + 5.0;
const FLASH_QUIET: f32 = 5.0;
const FLASH_PERIOD: f32 = 0.3;
/// The flash's colour, the bytes of 0xff3caae6 as the HUD's draw takes them (R e6, G aa, B 3c: the
/// low-stamina blink's a0 20 20 reads as red the same way), and how it tints the fill: each texel's
/// luminance x the colour x FLASH_GAIN. A fit to take20: the amber fill against the teal one in the
/// next frames (3.50 against 3.65 s), 1.64 over 600 texels (rms 15, 6, 19 levels), the same
/// combine the low-stamina blink's red copy fits (LOW_GREEN: L x (160, 32, 32) / 255 x ~1.6).
/// The game's colour operation isn't traced.
const FLASH_TINT: [f32; 3] = [230.0 / 255.0, 170.0 / 255.0, 60.0 / 255.0];
const FLASH_GAIN: f32 = 1.64;

/// The bars' "full" flash timers (the bar widgets' +0x48, see FLASH_START): the health bar's and
/// the stamina bar's, s, 0 when not flashing. play_powerups.rs starts them.
#[derive(Resource, Default)]
pub(crate) struct BarFlash {
    pub health: f32,
    pub stamina: f32,
}

impl BarFlash {
    /// 0x146900 on a bar's timer: a flash starts only when none runs.
    pub fn start(timer: &mut f32) {
        if *timer == 0.0 {
            *timer = FLASH_START;
        }
    }
}

/// Whether a bar whose flash timer is `t` draws its fill in the flash's colour (FUN_000b73d0):
/// above FLASH_QUIET, the part past it taken down by FLASH_PERIOD into (0, period], tinted when
/// that's at least half a period below the period (|f - period| >= period / 2): the second half
/// of each period as the timer counts down, so the first flash comes 0.15 s after the walk-over.
fn flash_tinted(t: f32) -> bool {
    if t <= FLASH_QUIET {
        return false;
    }
    let mut f = t - FLASH_QUIET;
    while f > FLASH_PERIOD {
        f -= FLASH_PERIOD;
    }
    (f - FLASH_PERIOD).abs() >= FLASH_PERIOD * 0.5
}

/// A fill's texels in the flash's colour (FLASH_TINT): each texel's luminance x the colour x
/// FLASH_GAIN, its alpha kept.
fn flash_texels(px: &[u8]) -> Vec<u8> {
    px.chunks_exact(4).flat_map(|c| {
        let l = 0.299 * c[0] as f32 + 0.587 * c[1] as f32 + 0.114 * c[2] as f32;
        let t = |k: usize| (l * FLASH_TINT[k] * FLASH_GAIN).round().clamp(0.0, 255.0) as u8;
        [t(0), t(1), t(2), c[3]]
    }).collect()
}

/// The skill's name under the bars (the HUD message widget h_1a5ceeb9, FUN_000c72b0 at hud+0xfc;
/// text FUN_000c75c0, its font h_0c626fd5 at size 14), in the message blue (the takes' letter
/// cores 189-197 206-212 242-249): the left edge, the line's top and the capital height, fitted
/// so "Berserker"'s bright letter cores span the take's box, x 56.7-130.0 and y 90.0-103.3
/// (take01 3.5 s, take03 7.93 s; the demo's font is the body atlas, a little narrower and
/// taller: at the switch hint's size it spanned 55.3-126.7, and now spans x 56.7-130.0, y
/// 89.6-103.6).
const LABEL_X: f32 = 56.9;
const LABEL_TOP: f32 = 85.5;
const LABEL_CAP: f32 = 13.4;
/// The label moves this much lower for each other message widget showing (0xc73b4-0xc73cb: 20
/// units full screen): the player view's two hint lines (+0x3c, +0x40: play_hints.rs, #224). Not
/// for the use prompt's widget, "switch to" included, which moves down for the label instead
/// (#969).
const LABEL_STACK: f32 = 20.0;
/// After the off the label stays at full for LABEL_HOLD, then fades at LABEL_FADE a second (the
/// widget's alpha, 3.0 at 0x39a848, 0xc7473). The hold is measured, 0.13-0.18 s after the bar
/// turns pale (takes 01, 02, 10, 15, 16, 17); what holds it in the code isn't traced.
const LABEL_HOLD: f32 = 0.15;
const LABEL_FADE: f32 = 3.0;

/// The stamina bar widget's state (see BRIGHTEN_RISE ...), its fill's brighten as last drawn,
/// and the skill's name label. Control passing resets it to the new character's at once, no
/// trail or brighten carried over and the label shown or hidden (FUN_000b7940; take19 4.867 s).
#[derive(Resource, Default)]
pub(crate) struct StaminaBar {
    /// the character it shows: its squad slot and type (a type change on the test map is a new one, #302)
    who: Option<(usize, u32)>,
    /// the value (+0x34) and the shown value (+0x38, the trail's end), in hit points
    value: f32,
    shown: f32,
    /// the brighten (+0x4c, 0..1) and the one the fill image was last made with
    brighten: f32,
    drawn: f32,
    /// the blink's wave (+0x40) and its way (+0x44)
    blink: f32,
    blink_dir: f32,
    /// the fill image was last made in the "full" flash's colour (`BarFlash`)
    drawn_flash: bool,
    /// the label: the skill's name (a string id), its opacity and the hold left after the off
    label: u32,
    label_alpha: f32,
    label_hold: f32,
}

impl StaminaBar {
    /// Whether the skill's name shows (the HUD's message widget hud+0xfc, which the use prompt
    /// stands 20 lower for: play_hints.rs).
    pub(crate) fn label_shown(&self) -> bool {
        self.label_alpha > 0.0 && self.label != 0
    }
}

/// weapon rows: the first at y 43, the next 45 below
const WEAPON_ROWS: usize = 3;
/// A weapon's name over its count (after a pickup, and in the list after a switch): its left
/// edge, how far above the panel's top its line starts, and its size. todo/49 take04 7.5 s:
/// "Bower 20"'s B spans x 465.3, y 43.0-56.8 (13.8 units; with the old size 11 ours was 10.3
/// tall, so the size is scaled by 1.34), the panel's top at 43.
const WEAPON_NAME_X: f32 = 465.0;
const WEAPON_NAME_UP: f32 = 5.7;
const WEAPON_NAME_CAP: f32 = 14.7;
/// How opaque the weapon's icon is under its name after a pickup (todo/49 take04 7.0-9.5 s: a
/// faint outline; the level is judged by eye, a guess).
const ICON_UNDER_NAME: f32 = 0.2;
const PALE: Color = Color::srgb(0.78, 0.85, 1.0);
const HUD_BLUE: Color = Color::srgb(0.24, 0.52, 1.0);

#[derive(Component, Clone, Copy, PartialEq)]
enum Part {
    Panel(usize),
    Icon(usize),
    Name(usize),
    Ammo(usize),
    Crosshair,
    /// "Q switch to <other weapon>." while the held gun and its reserve are empty
    /// and nothing to use is in reach (#969)
    SwitchHint,
    /// the special skill's name while it's on (and a moment after), under the bars
    SkillLabel,
    /// the blue target ring on a usable panel's button
    Ring,
}

/// The message line at the character ("No need to heal", "Inventory is empty", "Tex cannot pick
/// up Medkit."): a record text in the game's font (MESSAGE_RGB).
#[derive(Component)]
struct MessageLine;

/// A portrait's command tab (TAB_FOLLOW ...: `update_tabs`), by character: its icon, or the
/// flash's growing copy of it drawn under the icon (`copy`, TAB_FLASH_RATE).
#[derive(Component, Clone, Copy, PartialEq)]
struct CommandTab {
    slot: usize,
    copy: bool,
}

/// The tab widgets' state (`update_tabs`), by character: the icon each shows (the widget's texture
/// +0x20, with its size; None before its first, as FUN_000ba5b0 makes it) and its flash's share
/// done (+0x48) while one runs (+0x4c). A resource, reset with each level.
#[derive(Resource, Default)]
struct Tabs([(Option<(u32, f32, f32)>, Option<f32>); 4]);

/// The tab's icon for a member in command mode `mode` (TAB_FOLLOW ...): the texture and its size
/// (width, height), None where the tab is hidden.
fn tab_icon(mode: super::brain::Mode) -> Option<(u32, f32, f32)> {
    use super::brain::Mode;
    match mode {
        Mode::Follow => Some(TAB_FOLLOW),
        Mode::Guard => Some(TAB_GUARD),
        Mode::Wingman => Some(TAB_WINGMAN),
        Mode::MoveOut => Some(TAB_MOVE_OUT),
        Mode::Formation | Mode::Freewill => None,
    }
}

/// One frame of a tab's state (0xc3f80's switch and FUN_000c4100): a new icon starts the flash
/// from 0 (the first one too), which then runs TAB_FLASH_RATE a second on the HUD's clock (`dt`)
/// and ends past 1. `icon` None: no member in the slot (the update returns before the switch):
/// the state is kept and nothing runs. (A member in a mode without a tab would still run its
/// flash in the game, 0xc40b3 going on to FUN_000c4100: the squad never is in one here.)
fn tab_step(state: &mut (Option<(u32, f32, f32)>, Option<f32>), icon: Option<(u32, f32, f32)>, dt: f32) {
    let Some(icon) = icon else { return };
    if state.0 != Some(icon) {
        *state = (Some(icon), Some(0.0));
    }
    if let Some(t) = state.1.as_mut() {
        *t += TAB_FLASH_RATE * dt;
        if *t > 1.0 {
            state.1 = None;
        }
    }
}

/// The flash's copy at its share done `t` (0xc4130): its scale s, its offset from the tab's place
/// (each way, x the scale as the sprite draw takes it) and its alpha (0-1).
fn tab_flash(t: f32) -> (f32, f32, f32) {
    let s = 1.0 + TAB_FLASH_GROW * t;
    let offset = TAB_FLASH_SHIFT * (s - 1.0) * s;
    let alpha = (2.0 * (1.0 - t) * (1.0 - t)).clamp(0.0, 1.0);
    (s, offset, alpha)
}

/// The app's clock as the squad-switch chevrons read it (`update_squad_hud`): `play.rs`
/// `app_clock` less what it advanced while a menu held the HUD still (`now` is told which frames
/// those are). The game's app clock (+0x38) stands while the game is paused; the demo's runs on,
/// and a capture's counts its saved frames. Without a pause it is `app_clock` itself.
#[derive(Default)]
struct AppClock {
    last: Option<f32>,
    stopped: f32,
}

impl AppClock {
    /// The clock now: `raw` (the app clock this frame) less the time it ran while `held`.
    fn now(&mut self, raw: f32, held: bool) -> f32 {
        let ran = raw - self.last.replace(raw).unwrap_or(raw);
        if held {
            self.stopped += ran;
        }
        raw - self.stopped
    }
}

/// The HUD's clock step for the tabs (s): the HUD's widgets are updated through the Squad Command
/// menu's and the item list's pauses (their fades and slides: play_squad_menu.rs and
/// play_itembox.rs run on the same clock; take03's bars flash as the menu fades out), not while
/// another menu stops the game (the HUD isn't updated under it); the capture's fixed step while
/// capturing (none in its warm-up).
fn hud_step(time: &Time) -> f32 {
    if paused_by_other(PAUSE_SQUAD | PAUSE_ITEMS) {
        return 0.0;
    }
    if std::env::var("BF_CAPTURE").is_ok() {
        if WARMUP.load(std::sync::atomic::Ordering::Relaxed) > 0 { 0.0 } else { capture_step() }
    } else {
        time.delta_secs().min(0.1)
    }
}

/// The command tabs each frame (the tab widget's update 0xc3f80 and draw 0xc4130, TAB_FOLLOW ...):
/// for each slot's member in the world (`slot_member`: the controlled character's too, take03's
/// Tex), its icon by its brain's command mode (`tab_icon`), at TAB_AT from the radar panel's
/// corner (RADAR_FRAME_AT; the panel's slide moves it with the radar) at its own size, hidden
/// while the member is dead (its +0x70 bit 0, 0xc40bb) or has no tab in its mode; and its flash's
/// copy under it (`tab_flash`). The icons drawn whole, as the base draw's 255 (0xbb300); the copy's alpha raised
/// to 2.2, as the HUD's other fades are here: the console blends its stored sRGB values, Bevy in
/// linear light. BF_ORDER_LOG (play_orders.rs) prints each tab's change of icon too.
#[allow(clippy::too_many_arguments)]
fn update_tabs(time: Res<Time>, player: Res<Player>, squad: Res<Squad>, mut tabs: ResMut<Tabs>, mut game: ResMut<GameData>,
               mut images: ResMut<Assets<Image>>, mut cache: ResMut<HudImages>,
               mut nodes: Query<(&CommandTab, &mut Visibility, &mut Node, &mut ImageNode)>) {
    let dt = hud_step(&time);
    let log = std::env::var("BF_ORDER_LOG").is_ok();
    for c in 0..tabs.0.len() {
        let member = slot_member(&player, &squad, c);
        let icon = member.and_then(|u| tab_icon(u.command.mode));
        let was = tabs.0[c].0;
        tab_step(&mut tabs.0[c], icon, dt);
        if log && tabs.0[c].0 != was {
            println!("t={:.2} hud: {}'s command tab: h_{:08x} ({}), flashing", player.sim_time, CHARACTERS[c],
                     tabs.0[c].0.map_or(0, |i| i.0), member.map_or("none", |u| u.command.mode.name()));
        }
    }
    for (tab, mut vis, mut node, mut img) in &mut nodes {
        let c = tab.slot;
        let Some(&(icon, flash)) = tabs.0.get(c) else { continue };
        let member = slot_member(&player, &squad, c);
        // (shown for a member in the world, alive, in a mode with a tab; its copy while flashing)
        let shown = member.is_some_and(|u| !u.dead && tab_icon(u.command.mode).is_some());
        let (x, y) = (RADAR_FRAME_AT.0 + TAB_AT[c].0, RADAR_FRAME_AT.1 + TAB_AT[c].1);
        let (place, want) = match (icon, shown, tab.copy, flash) {
            (Some((id, w, h)), true, false, _) => ((x, y, w, h, 1.0), Some(id)),
            (Some((id, w, h)), true, true, Some(t)) => {
                let (s, off, a) = tab_flash(t);
                ((x + off, y + off, w * s, h * s, a.powf(2.2)), Some(id))
            }
            _ => ((0.0, 0.0, 0.0, 0.0, 0.0), None),
        };
        let handle = want.and_then(|id| texture(&mut game.0, &mut images, &mut cache, id));
        let on = handle.is_some();
        let v = if on { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != v {
            *vis = v;
        }
        let Some(handle) = handle else { continue };
        if img.image != handle {
            img.image = handle;
        }
        let colour = Color::srgba(1.0, 1.0, 1.0, place.4);
        if img.color != colour {
            img.color = colour;
        }
        let at = at_box(place.0, place.1, place.2, place.3);
        if node.left != at.left || node.top != at.top || node.width != at.width || node.height != at.height {
            (node.left, node.top, node.width, node.height) = (at.left, at.top, at.width, at.height);
        }
    }
}

/// The portraits' health flash parts, one step a frame (the update 0xc43b0, `portrait::Flash`): each
/// slot's member in the world gives its health and its most, on the HUD's clock (`hud_step`, as the
/// tabs' flash: the widgets update through the Squad Command menu's and the item list's pauses). A
/// slot with no member keeps its part as it was (the update returns at 0xc43e8 without a
/// character; its portrait is hidden then). The controlled character's slot runs the same part:
/// its own face blinks under 20% (#354 take02). Test hook: `BF_FLASH_LOG=1` prints a slot's part
/// whenever its last health, level or colour changes: the sim time, +0x34, +0x3c, the HUD's dt,
/// the portrait's colour, the channel's frame and the fill's whiteness (the rows of #354's
/// watch logs, which read the same three fields).
fn update_flashes(time: Res<Time>, player: Res<Player>, squad: Res<Squad>, mut flashes: ResMut<Flashes>) {
    let dt = hud_step(&time);
    let log = std::env::var("BF_FLASH_LOG").is_ok();
    for (c, flash) in flashes.0.iter_mut().enumerate() {
        if let Some(u) = slot_member(&player, &squad, c) {
            let was = *flash;
            flash.update(u.health, u.max_health, dt);
            if log && (was.level != flash.level || was.face != flash.face || was.last != flash.last) {
                println!("t={:.3} hud: {}'s flash part: +0x34 {:.2} +0x3c {:.3} (dt {:.4}), the portrait {:?}, the channel's frame {}, fill whiteness {}",
                         player.sim_time, CHARACTERS[c], flash.last, flash.level, dt, flash.face,
                         if flash.frame_red() { "red" } else { "white" }, flash.whiteness());
            }
        }
    }
}

/// Squad and grenade widgets (see update_squad_hud).
#[derive(Component, Clone, Copy, PartialEq)]
enum SquadPart {
    /// squad member's radar blip (by squad slot)
    Blip(usize),
    /// a slot's health channel on the radar (by character, `portrait::CHANNELS`): its frame sprite,
    /// white or red, drawn for every slot, and its fill sprite, a member's health left from the
    /// portrait end
    ChannelFrame(usize),
    ChannelFill(usize),
    /// the controlled character's health (top-left red bar)
    PlayerHealth,
    /// the stamina bar and its trail (see `StaminaBar`), and the frame's stretching middle and
    /// its right cap (the tutorial picture's frame: they follow the character's maximum health,
    /// see `bar_length`)
    PlayerStamina,
    StaminaTrail,
    FrameMiddle,
    FrameRight,
    /// the selection's three chevrons on the radar
    Chevron(usize),
    /// one of the icons beside a member's portrait (by character and icon, `portrait::ICON_AT`): 0 the
    /// speech bubble while the member talks, 1 the "!" while its skill is on, 2 the ring while it
    /// is scoped
    Icon(usize, usize),
    /// portrait (by squad slot: its member's face, `Face`): its skull when dead
    Portrait(usize),
    /// the "?" in a slot's place whose member's type has no portrait (UNKNOWN_CAP, #302)
    Unknown(usize),
    /// the dark fill in a frame notch behind a slot's portrait (by slot): gone while the slot shows
    /// a skull (#351)
    Notch(usize),
    /// the bracket round a selected member's portrait (by slot: SELECT_FRAMES, #319)
    Selected(usize),
    MeterBox,
    MeterFill,
    MeterTick,
}

/// The HUD's textures as UI images, by name (`texture`; a grey one under the name's complement,
/// `texture_grey`).
#[derive(Resource, Default)]
pub(super) struct HudImages(HashMap<u32, Option<Handle<Image>>>);

/// The squad switch's name label (LABEL_SHOW): the selection it was last shown for (the
/// character being selected last frame, to tell a new selection), whose name it shows and its
/// timer. A resource, reset with each level, so a label doesn't carry into the next one.
#[derive(Resource, Default)]
struct NameLabel {
    selecting: Option<usize>,
    character: usize,
    timer: f32,
}

/// The name label's record text (`NameLabel`).
#[derive(Component)]
struct NameLabelText;

pub fn plugin(app: &mut App) {
    app.init_resource::<HudImages>()
        .init_resource::<HudHidden>()
        .init_resource::<HudOff>()
        .init_resource::<NameLabel>()
        .init_resource::<StaminaBar>()
        .init_resource::<BarFlash>()
        .init_resource::<RadarMarks>()
        .init_resource::<Tabs>()
        .init_resource::<Flashes>()
        .init_resource::<AmmoBlink>()
        .add_systems(OnEnter(AppState::Playing), (setup_hud.after(snapshot_entities).in_set(HudSetup),
            (|mut commands: Commands| {
                commands.insert_resource(NameLabel::default());
                commands.insert_resource(StaminaBar::default());
                commands.insert_resource(BarFlash::default());
                commands.insert_resource(Tabs::default());
                commands.insert_resource(Flashes::default());
                commands.insert_resource(AmmoBlink::default());
            }).after(setup)))
        .init_resource::<HudGen>()
        // (after the death camera: its label and reticle show the frame it decides them; the
        // tabs after the frame's orders, the menu's and the AI's: `update_player` sets a Move To's
        // arrival; the portraits' flash parts before the radar's nodes read them; the weapon
        // panels' red timers before the widgets that paint them)
        .add_systems(Update, (update_stamina_bar.before(update_hud_widgets).before(update_squad_hud),
                              tick_ammo_blink.before(update_hud_widgets),
                              update_hud_widgets, update_squad_hud, update_message, update_feed, update_tabs.after(update_player),
                              update_flashes.before(update_squad_hud))
            .after(update_weapons).after(deathcam::death_cam)
            .run_if(in_state(AppState::Playing)))
        // the radar's objective dots, once the radar-triggers' contacts are in (#228)
        .add_systems(Update, update_radar_marks.after(super::triggers::radar::RadarApply).after(update_player).run_if(in_state(AppState::Playing)));
}

/// The HUD's set-up as a map starts: what draws over the HUD (Flint's targeting marker,
/// play_targeting.rs) is spawned after it.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct HudSetup;

/// The node the whole HUD hangs under (the window, with the game's 4:3 screen in it): the map
/// editor hides it in edit mode, where there's no character to show (play_editor.rs, #191).
#[derive(Component)]
pub(super) struct HudRoot;

/// A node of the bars panel (the health and stamina box, widget 0xb83c0) or of the weapon panel (0xcc710):
/// what the controlled character's death fades out, 255 to 0 in 1.70 s from the death's frame, and
/// the next member's HUD has whole (play_hud_fade.rs, #86). Everything that hangs from it fades with it.
/// The radar, the portraits, the labels, the messages and the crosshair aren't marked: they don't.
#[derive(Component)]
pub(super) struct DeathFade;

/// The weapon panel row's "no gun" icons (0x14bb00, the slot holder's placeholder, bound by FUN_000cbec0
/// for a row with no gun; all in textures-common): h_fcb4089a when the holder's class byte +0x36 (cannons)
/// is set, h_e04f3602 for +0x35 (rifles), else h_124a376e (what the type's `limit-weapon` leaves of the
/// holder's table, `weapon_pickups::holder_takes`). The death drops the character's guns, so its rows
/// show these, dark, for the 1.70 s they take to fade (Friendly Fire 2 frame 1700: a dark navy rifle
/// shape in the panel, no count).
const PLACEHOLDER_ICONS: [u32; 3] = [0xFCB4_089A, 0xE04F_3602, 0x124A_376E];
/// The no-gun icon's colour (FUN_000b8860's bytes 44 5a 8a, 0xcbbd0), through the sprite tint program
/// as the panel's red is (`tinted`).
const PLACEHOLDER_RGB: [u8; 3] = [0x44, 0x5A, 0x8A];
/// The no-gun icon's alpha: the row's alpha x 150 / 255 (0xcbbd0, [0x3a522c] = 150; the gun's own icon
/// is drawn at 255).
const PLACEHOLDER_ALPHA: f32 = 150.0 / 255.0;

/// Whether the map editor has the HUD hidden, kept by play_editor.rs `edit_view` (its edit mode,
/// and its camera's flight back to play). What draws only with the HUD that the game draws it
/// over (the scope's frame and Flint's overlay, play_scope_view.rs) reads this, not each
/// `HudRoot`'s visibility: that went with whichever root happened to be hidden, as the Squad
/// Command menu's was for a while (#319's first commit left Flint's overlay at 0, #348). The
/// letterbox no longer hides the HUD but fades it (`hud_fade::HudFade`, #380), which that pass
/// reads as well.
#[derive(Resource, Default)]
pub(crate) struct HudHidden {
    /// the editor's edit mode, or its camera's flight to play, hides it
    pub editor: bool,
    /// the player runs a turret (play_turret_control.rs, #476): his HUD root is drawn only while its
    /// view is on screen (the HUD draw's visitor FUN_000b88e0, through FUN_00072b60), and the root
    /// keeps the body's view (FUN_000bd390 sets it at a take-over of a character only, from
    /// FUN_0008a720) while the screen's slot now has the turret's camera (the player manager's
    /// refresh 0x8d130), so the whole root is skipped: bars, radar, item box, weapon box, prompt,
    /// reticles and the cash display (spec2 section 3: all of it from the cut's frame to the frame
    /// back). No hidden bit is set and the controlled character isn't asked (todo/492 leads §1.5).
    /// The root's widgets still update (FUN_000b9040 runs every player root): the cash display's
    /// popups are set and age unseen (play_cash_display.rs `step` doesn't read this)
    pub turret: bool,
    /// the OPTIONS screen is up over the paused game (play_pause_settings.rs, #514): the product
    /// owner's decision of 2026-12-13 hides the whole HUD under it, the title card too, and brings it
    /// back as it was with its Back. That screen hides the roots itself, keeping each one's visibility
    /// (`hide_hud`); this tells what sets its own visibility every frame (the title card, Flint's
    /// targeting marker, a turret's HUD, a hummer's) and what draws with the HUD outside its roots
    /// (`off_screen`). Set and cleared in `PreUpdate`, as the screen opens and goes
    pub settings: bool,
}

impl HudHidden {
    /// Whether the HUD's roots are hidden for the editor's sake or a turret's: what a root made
    /// meanwhile starts as (play_cash_display.rs `make_nodes`). The settings screen's hide isn't in
    /// it: that screen hides a root made under it itself and gives it back as it was made.
    pub fn any(&self) -> bool {
        self.editor || self.turret
    }

    /// Whether nothing of the HUD is on screen: `any`, or the settings screen over the game
    /// (`settings`). What draws with the HUD but isn't a node under one of its roots (the scope's
    /// frame and Flint's overlay, play_scope_view.rs) and a hummer's HUD read this.
    pub fn off_screen(&self) -> bool {
        self.any() || self.settings
    }
}

/// The radar panel: the radar, its portraits and what's drawn on them (the game's one widget,
/// 0xc2d40), a node the size of the screen that slides with the Squad Command menu (RADAR_SLIDE).
#[derive(Component)]
struct RadarPanel;

/// A game texture as a UI image (cached; None if the texture isn't found).
pub(super) fn texture(game: &mut Game, images: &mut Assets<Image>, cache: &mut HudImages, name: u32) -> Option<Handle<Image>> {
    cache.0.entry(name).or_insert_with(|| {
        let (w, h, px) = game.texture_rgba(name)?;
        Some(images.add(Image::new(
            bevy::render::render_resource::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            bevy::render::render_resource::TextureDimension::D2, px,
            bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
            bevy::asset::RenderAssetUsages::default())))
    }).clone()
}

/// A game texture after `edit` has changed its pixels (width, height, RGBA8 in; the same out), as a UI
/// image cached under `key` (a name the plain texture and the other edits don't use). None if the
/// texture isn't found. The icon atlas with a blank row added under its first row of cells is one
/// (`hints::icon_atlas`, #542).
pub(super) fn texture_edited(game: &mut Game, images: &mut Assets<Image>, cache: &mut HudImages, name: u32, key: u32,
                             edit: impl FnOnce(u32, u32, Vec<u8>) -> (u32, u32, Vec<u8>)) -> Option<Handle<Image>> {
    cache.0.entry(key).or_insert_with(|| {
        let (w, h, px) = game.texture_rgba(name)?;
        let (w, h, px) = edit(w, h, px);
        Some(images.add(Image::new(
            bevy::render::render_resource::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            bevy::render::render_resource::TextureDimension::D2, px,
            bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
            bevy::asset::RenderAssetUsages::default())))
    }).clone()
}

/// A game texture in grey (its luminance; cached under the name's complement): an item icon
/// while the item can't be used (capture: the medkit's at full health; #196 take10 2.55 s, its
/// saturation 0.04 against 0.38 usable; the icon's update FUN_000ace10 flags it, +0x13 bit 3).
pub(super) fn texture_grey(game: &mut Game, images: &mut Assets<Image>, cache: &mut HudImages, name: u32) -> Option<Handle<Image>> {
    cache.0.entry(!name).or_insert_with(|| {
        let (w, h, mut px) = game.texture_rgba(name)?;
        for p in px.chunks_exact_mut(4) {
            let l = (0.3 * p[0] as f32 + 0.59 * p[1] as f32 + 0.11 * p[2] as f32) as u8;
            (p[0], p[1], p[2]) = (l, l, l);
        }
        Some(images.add(Image::new(
            bevy::render::render_resource::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            bevy::render::render_resource::TextureDimension::D2, px,
            bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
            bevy::asset::RenderAssetUsages::default())))
    }).clone()
}

/// Game textures are stored bottom row first: draw them flipped.
pub(super) fn flipped(h: Handle<Image>) -> ImageNode {
    ImageNode { flip_y: true, ..ImageNode::new(h) }
}

/// Absolute placement in 640 x 480 screen units (as `at`, for moving nodes).
#[track_caller]
fn at_box(x: f32, y: f32, w: f32, h: f32) -> Node {
    at(x, y, w, h)
}

/// Absolute placement in 640 x 480 screen units. A number that isn't finite is 0 and logged once
/// with the caller's file and line (`ui_guard::finite`: a NaN place would reach bevy_ui's layout,
/// #349).
#[track_caller]
pub(super) fn at(x: f32, y: f32, w: f32, h: f32) -> Node {
    use super::ui_guard::finite;
    Node {
        position_type: PositionType::Absolute,
        left: Val::Percent(finite("a HUD node's x", x) / 6.4), top: Val::Percent(finite("a HUD node's y", y) / 4.8),
        width: Val::Percent(finite("a HUD node's width", w) / 6.4), height: Val::Percent(finite("a HUD node's height", h) / 4.8),
        ..default()
    }
}


/// Whether the HUD is off, from the two things that turn it off: `hook`, `BF_NO_HUD` is set (the
/// test hook, which wins), and `setting`, `Settings::hud` (OPTIONS' Gameplay tab, #510; the demo's
/// own: the game has no switch for its HUD). Off when the hook is set or the setting is.
fn hud_is_off(hook: bool, setting: bool) -> bool {
    hook || !setting
}

/// Whether the HUD is off for the level that is starting (`hud_is_off` of `BF_NO_HUD` and the HUD
/// setting). **Asked once for a level, as it starts**, so the HUD is all there or all away for the
/// whole level and a change of the setting comes with the next one: the makers that run as the level
/// starts ask it themselves (`setup_hud`: the radar, bars, weapon box and messages; the targeting
/// marker; the title card), and `setup_hud` keeps the answer in `HudOff` for the parts that are
/// made or drawn later in the level (the cash display's nodes at the first popup, the special-use
/// ring at the first countdown, the scope's pass, the test map's controls panel, the turret's three
/// rings at the take-over: its two controls lines stay, like the other hint lines and the use prompt,
/// the product owner's choice at #478's review), which read that and not the setting. Two makers
/// don't ask it, they ask only `BF_NO_HUD`: the Squad Command menu and the item list, which are
/// menus that pause the game, not readouts, so they draw with the HUD off by the setting
/// (play_squad_menu.rs `spawn_menu`, play_itembox.rs `spawn_widget`; the item box beside the list
/// follows `HudOff`).
pub(super) fn no_hud(settings: &Settings) -> bool {
    hud_is_off(std::env::var("BF_NO_HUD").is_ok(), settings.hud)
}

/// Whether the HUD is off for the level in play: `no_hud`'s answer as the level started
/// (`setup_hud` puts it here at every `OnEnter(AppState::Playing)`, before it makes anything). What
/// is made or drawn later in a level reads this and not the setting, so the setting changing in a
/// level (`BF_TEST_SETTINGS` does it; a menu in the pause menu's reach could) leaves the HUD as
/// the level began it: not the cash display and the special-use ring made, or not, by the
/// setting of the moment they first have something to show, and none of the HUD freezing half up.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct HudOff(pub bool);

fn setup_hud(mut commands: Commands, mut game: ResMut<GameData>, mut images: ResMut<Assets<Image>>, mut cache: ResMut<HudImages>,
             mut gen: ResMut<HudGen>, mode: Res<Mode>, settings: Res<Settings>) {
    // (no radar overlay until the radar is made below)
    commands.insert_resource(RadarMarks::default());
    // (the level's answer, for what is made later in it)
    let off = no_hud(&settings);
    commands.insert_resource(HudOff(off));
    if off {
        return;
    }
    // the chevron texture made white (its brightness kept for the tint) and turned four ways
    if let Some((w, h, px)) = game.0.texture_rgba(CHEVRON) {
        let at = |x: u32, y: u32| { let i = ((y * w + x) * 4) as usize; let l = px[i].max(px[i + 1]).max(px[i + 2]); [l, l, l, px[i + 3]] };
        let n = w.min(h);
        let make = |f: &dyn Fn(u32, u32) -> (u32, u32)| {
            let mut out = Vec::with_capacity((n * n * 4) as usize);
            for y in 0..n { for x in 0..n { let (sx, sy) = f(x, y); out.extend_from_slice(&at(sx, sy)); } }
            Image::new(bevy::render::render_resource::Extent3d { width: n, height: n, depth_or_array_layers: 1 },
                       bevy::render::render_resource::TextureDimension::D2, out,
                       bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
                       bevy::asset::RenderAssetUsages::default())
        };
        let m = n - 1;
        // the texture points left: right = mirrored, up / down = turned
        gen.chevrons = [images.add(make(&|x, y| (m - x, y))), images.add(make(&|x, y| (x, y))),
                        images.add(make(&|x, y| (y, x))), images.add(make(&|x, y| (m - y, x)))];
    }
    let chevrons = gen.chevrons.clone();
    let game = &mut game.0;
    // each channel's frame sprite (white as it is, red through the tint program) and its fill sprite
    // once per level of its gradient (`fill_images`; the two textures are shared by two characters
    // each), and the three portrait icons in their colour
    let mut fills: HashMap<u32, Vec<(u8, Handle<Image>)>> = HashMap::new();
    for (c, ch) in portrait::CHANNELS.iter().enumerate() {
        gen.frames[c] = frame_images(game, &mut images, ch.frame);
        gen.fills[c] = fills.entry(ch.fill).or_insert_with(|| fill_images(game, &mut images, ch.fill)).clone();
    }
    gen.icons = portrait::ICON_TEXTURES.map(|id| tinted(game, &mut images, id, portrait::ICON_RGB).unwrap_or_default());
    gen.placeholders = PLACEHOLDER_ICONS.map(|id| tinted(game, &mut images, id, PLACEHOLDER_RGB));
    game.load_textures_for(&super::data_dir(), "tutorial", TUTORIAL_BAR);
    // (the derived portraits' sources: the Feral Meancast's is cut from splash_screen's select
    // picture, which the pending archives would reach only after many; common's are loaded already)
    game.load_derived_face_sources(&super::data_dir());
    let tutorial = game.texture_rgba(TUTORIAL_BAR).map(|(w, h, px)| {
        let mut piece = |cols: (u32, u32), red: bool| images.add(tutorial_piece(w, h, &px, cols, red));
        TutorialFrame {
            icons: piece(TB_ICONS, false),
            pieces: [TB_LEFT, TB_MIDDLE, TB_RIGHT].map(|c| piece(c, false)),
            red: [TB_LEFT, TB_MIDDLE, TB_RIGHT].map(|c| piece(c, true)),
        }
    });
    // the stamina bar's own fill image, remade as it brightens (see `StaminaBar`)
    if let Some((w, h, px)) = game.texture_rgba(ENERGY_FILL) {
        gen.stamina_fill = images.add(Image::new(bevy::render::render_resource::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                                                 bevy::render::render_resource::TextureDimension::D2, px.clone(),
                                                 bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
                                                 bevy::asset::RenderAssetUsages::default()));
        gen.stamina_texels = px;
    }
    // the health bar's fill in the "full" flash's colour (see `BarFlash`)
    gen.health_flash = game.texture_rgba(HEALTH_FILL).map(|(w, h, px)| {
        images.add(Image::new(bevy::render::render_resource::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                              bevy::render::render_resource::TextureDimension::D2, flash_texels(&px),
                              bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
                              bevy::asset::RenderAssetUsages::default()))
    });
    let stamina_fill = gen.stamina_fill.clone();
    let bar_frame = game.texture_rgba(BAR_FRAME_CORNER).map(|(w, h, px)| images.add(bar_frame(w, h, &px)));
    // the weapon panel's red look (through the tint program, `PANEL_RED`)
    let panel_red = tinted(game, &mut images, WEAPON_PANEL, PANEL_RED);
    let mut tex = |name: u32| texture(game, &mut images, &mut cache, name);
    let (frame, panel, cross, bolt) =
        (tex(RADAR_FRAME), tex(WEAPON_PANEL), tex(CROSSHAIR_TEX), tex(ENERGY_ICON));
    gen.panel = panel.clone().zip(panel_red).map(|(white, red)| [white, red]);
    let image = |h: &Option<Handle<Image>>, color: Color| flipped(h.clone().unwrap_or_default()).with_color(color);

    // full window, with the game's 4:3 screen centred in it
    let window = commands.spawn((HudRoot, Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0),
                                                 justify_content: JustifyContent::Center, ..default() })).id();
    let screen = commands.spawn((Node { height: Val::Percent(100.0), aspect_ratio: Some(4.0 / 3.0), ..default() }, ChildOf(window))).id();
    // (the scope's frame and Flint's overlay, under the rest of the HUD: a pass over the picture,
    // play_scope_view.rs)

    // ---- health (red) and energy (blue), top left: in the game's glossy frame ----
    let (red, blue, plus) = (tex(HEALTH_FILL), tex(ENERGY_FILL), tex(HEALTH_ICON));
    gen.health_fill = red.clone();
    let (x0, y0, x1, y1) = BAR_FILL_RECT;
    let fill = |h: &Option<Handle<Image>>| ImageNode { rect: Some(Rect::new(x0, y0, x1, y1)), ..image(h, Color::WHITE) };
    gen.tutorial_frame = tutorial.is_some();
    if let Some(t) = tutorial {
        // the original's frame (see TUTORIAL_BAR): left cap with the icons, the middle stretched
        // and the right cap placed for the character (update_squad_hud), the bars over it; each
        // piece has a copy with its lower half red for the low-stamina blink
        let glass = Color::srgba(1.0, 1.0, 1.0, TB_ALPHA);
        let piece = |(a, b): (u32, u32)| (b - a) as f32;
        let (top, high) = (TB_AT.1, (TB_ROWS.1 - TB_ROWS.0) as f32);
        let left_x = TB_AT.0 + piece(TB_ICONS);
        let mid_x = left_x + piece(TB_LEFT);
        commands.spawn((ChildOf(screen), at(TB_AT.0, top, piece(TB_ICONS), high), ImageNode::new(t.icons), DeathFade));
        for (k, (cols, x)) in [(TB_LEFT, left_x), (TB_MIDDLE, mid_x), (TB_RIGHT, mid_x + piece(TB_MIDDLE))].into_iter().enumerate() {
            let node = commands.spawn((ChildOf(screen), at(x, top, piece(cols), high), ImageNode::new(t.pieces[k].clone()).with_color(glass),
                                       FrameBlink(t.pieces[k].clone(), t.red[k].clone()), DeathFade)).id();
            if let Some(p) = [None, Some(SquadPart::FrameMiddle), Some(SquadPart::FrameRight)][k] {
                commands.entity(node).insert(p);
            }
        }
        let row = |i: usize| (TB_AT.1 + (TB_BAR_ROWS[i].0 - TB_ROWS.0) as f32, (TB_BAR_ROWS[i].1 - TB_BAR_ROWS[i].0) as f32);
        let ((hy, hh), (sy, sh)) = (row(0), row(1));
        let full = piece(TB_BAR_COLS);
        commands.spawn((ChildOf(screen), at(BAR_X, hy, full, hh), fill(&red), SquadPart::PlayerHealth, DeathFade));
        // the stamina bar's trail (the lost part, in the plain texture) under its fill
        commands.spawn((ChildOf(screen), at(BAR_X, sy, 0.0, sh), fill(&blue), SquadPart::StaminaTrail, Visibility::Hidden, DeathFade));
        commands.spawn((ChildOf(screen), at(BAR_X, sy, full, sh), fill(&Some(stamina_fill.clone())), SquadPart::PlayerStamina, DeathFade));
    } else {
    match bar_frame {
        Some(f) => {
            // see-through glass, as in the capture: a faint blue tint inside, the frame over it
            commands.spawn((ChildOf(screen), at(67.0, 42.0, 202.0, 33.0), BackgroundColor(Color::srgba(0.15, 0.3, 0.7, 0.18)), DeathFade));
            commands.spawn((ChildOf(screen), at(BAR_FRAME_AT.0, BAR_FRAME_AT.1, BAR_FRAME_SIZE.0, BAR_FRAME_SIZE.1),
                            ImageNode::new(f).with_color(Color::srgba(1.0, 1.0, 1.0, BAR_FRAME_ALPHA)), DeathFade));
        }
        None => {
            commands.spawn((ChildOf(screen), BackgroundColor(Color::srgba(0.08, 0.18, 0.45, 0.45)), BorderColor(HUD_BLUE),
                            Node { border: UiRect::all(Val::Px(1.5)), ..at(64.0, 40.0, 208.0, 37.0) }, DeathFade));
        }
    }
    // (without the tutorial's picture: the frame built from its corner, a fixed length)
    // each bar fills its channel's open interior, its icon level with it
    let ((health_y, health_h), (stamina_y, stamina_h)) = (bar_channel(0), bar_channel(1));
    let (bar_x, bar_w) = bar_span();
    commands.spawn((ChildOf(screen), at(bar_x, health_y, bar_w, health_h), fill(&red), SquadPart::PlayerHealth, DeathFade));
    commands.spawn((ChildOf(screen), at(bar_x, stamina_y, bar_w, stamina_h), fill(&blue), DeathFade));
    commands.spawn((ChildOf(screen), at(49.0, health_y + health_h * 0.5 - 6.5, 13.0, 13.0), image(&plus, Color::WHITE), DeathFade));
    commands.spawn((ChildOf(screen), at(50.0, stamina_y + stamina_h * 0.5 - 8.0, 12.0, 16.0), image(&bolt, PALE), DeathFade));
    }

    // ---- weapons, top right ----
    for row in 0..WEAPON_ROWS {
        let y = 43.0 + 45.0 * row as f32;
        commands.spawn((ChildOf(screen), at(463.0, y, 128.0, 32.0), image(&panel, Color::WHITE), Part::Panel(row), Visibility::Hidden, DeathFade));
        commands.spawn((ChildOf(screen), at(463.0, y - 25.0, WEAPON_ICON[0], WEAPON_ICON[1]), flipped(Handle::default()), Part::Icon(row), Visibility::Hidden, DeathFade));
        commands.spawn((ChildOf(screen), game_text("", WEAPON_NAME_X, y - WEAPON_NAME_UP, WEAPON_NAME_CAP, AMMO_ORANGE, Align::Left), Part::Name(row), Visibility::Hidden, DeathFade));
        commands.spawn((ChildOf(screen), game_text("", 475.0, y + 9.0, 14.0, AMMO_ORANGE, Align::Left), Part::Ammo(row), Visibility::Hidden, DeathFade));
    }

    // ---- radar, bottom left (centre 121, 368): disc, view cone, frame, player, portrait; in
    // deathmatch there's no squad, and no radar (capture) ----
    let squad = !mode.deathmatch;
    // (the radar and its portraits on a panel of their own, the screen's size, which slides with
    // the Squad Command menu and draws over its backdrop: RADAR_SLIDE, RADAR_Z)
    let radar = commands.spawn((ChildOf(screen), RadarPanel, GlobalZIndex(RADAR_Z), Name::new("radar panel"),
                                Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Percent(100.0),
                                       height: Val::Percent(100.0), ..default() })).id();
    // (a map with no squad radar, or with none of its textures, has no disc layers: any a map
    // before it left are dropped as it was, `radar_disc::forget`, and here if that missed)
    commands.remove_resource::<super::radar_disc::RadarLayers>();
    if squad {
        // the disc, the squad's lit circles and the view wedge under the frame, 128 x 128 from the
        // panel's corner (play_radar_disc.rs, the radar widget's draw 0xaefb0)
        if let Some(disc) = super::radar_disc::layers(game, &mut images) {
            for layer in disc.images.clone() {
                commands.spawn((ChildOf(radar), at(RADAR_FRAME_AT.0, RADAR_FRAME_AT.1, 128.0, 128.0), ImageNode::new(layer)));
            }
            commands.insert_resource(disc);
        }
        commands.spawn((ChildOf(radar), at(RADAR_FRAME_AT.0, RADAR_FRAME_AT.1, 128.0, 128.0), image(&frame, Color::WHITE)));
        commands.spawn((ChildOf(radar), at(RADAR_CENTRE.0 - 2.0, RADAR_CENTRE.1 - 2.0, 4.0, 4.0), BackgroundColor(VIEWER_GREY),
                                  BorderRadius::all(Val::Percent(50.0))));
        // the objectives' dots and rim markers (#228): drawn into an image over the radar each
        // frame (`update_radar_marks`)
        let n = (128 * OVERLAY_PX) as u32;
        let overlay = images.add(Image::new(bevy::render::render_resource::Extent3d { width: n, height: n, depth_or_array_layers: 1 },
                                            bevy::render::render_resource::TextureDimension::D2, vec![0; (n * n * 4) as usize],
                                            bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
                                            bevy::asset::RenderAssetUsages::default()));
        let dot = game.texture_rgba(RADAR_DOT).map(|(w, h, px)| (w as usize, h as usize, px.chunks_exact(4).map(|p| p[3] as f32 / 255.0).collect()));
        if dot.is_none() {
            warn!("radar dot texture h_{RADAR_DOT:08x} not found: the objectives' dots are drawn as squares");
        }
        commands.insert_resource(RadarMarks { image: overlay.clone(), dot, ..default() });
        commands.spawn((ChildOf(radar), at(RADAR_FRAME_AT.0, RADAR_FRAME_AT.1, 128.0, 128.0), ImageNode::new(overlay), ZIndex(2)));
        // the frame's four portrait notches are open in its texture; the game fills them dark behind
        // the faces (texel boxes in the frame texture, `NOTCHES`, by character)
        for (i, &(x0, y0, x1, y1)) in NOTCHES.iter().enumerate() {
            commands.spawn((ChildOf(radar), at(RADAR_FRAME_AT.0 + x0, RADAR_FRAME_AT.1 + y0, x1 - x0, y1 - y0), BackgroundColor(Color::srgba(0.16, 0.2, 0.45, 0.9)),
                            SquadPart::Notch(i)));
        }
        for (i, &(cx, cy)) in PORTRAIT_CENTRE.iter().enumerate() {
            let Some(handle) = face_art(game, &mut images, &mut cache, &mut gen.faces, PORTRAITS[i]) else { continue };
            // (the game's table puts the box, not the art: whatever the slot shows, face or
            // skull, is drawn whole in it, #342, and it stays where it is)
            let (x, y) = FACE_AT[i];
            commands.spawn((ChildOf(radar), at(RADAR_FRAME_AT.0 + x, RADAR_FRAME_AT.1 + y, PORTRAIT_BOX, PORTRAIT_BOX),
                            flipped(handle.clone()), ZIndex(1),
                            SquadPart::Portrait(i), PortraitArt(handle)));
            // (a test map squad member whose type has no portrait: a "?" in its place, #302)
            commands.spawn((ChildOf(radar), game_text("?", cx, cy - UNKNOWN_CAP * UNKNOWN_TOP, UNKNOWN_CAP, MESSAGE_BLUE, Align::Centre),
                            ZIndex(1), SquadPart::Unknown(i), Visibility::Hidden));
        }
        // a selected member's bracket (SELECT_FRAMES, #319): a negative size is the game's
        // mirror, a positive one the textures' usual flip (`flipped`)
        for (c, &(tex_id, (x, y, w, h))) in SELECT_FRAMES.iter().enumerate() {
            let Some(handle) = texture(game, &mut images, &mut cache, tex_id) else { continue };
            let (left, top) = (RADAR_FRAME_AT.0 + x.min(x + w), RADAR_FRAME_AT.1 + y.min(y + h));
            commands.spawn((ChildOf(radar), at(left, top, w.abs(), h.abs()), ZIndex(2), SquadPart::Selected(c), Visibility::Hidden,
                            ImageNode { flip_x: w < 0.0, flip_y: h > 0.0, ..ImageNode::new(handle) }));
        }
        // each portrait's command tab (`update_tabs`): the flash's copy first, so the icon draws
        // over it (0xc4130)
        for slot in 0..TAB_AT.len() {
            for copy in [true, false] {
                commands.spawn((ChildOf(radar), at(0.0, 0.0, 0.0, 0.0), flipped(Handle::default()), CommandTab { slot, copy }, Visibility::Hidden));
            }
        }
    }

    // (the item box, bottom right, is play_itembox.rs's)

    // ---- a gate's wall panel or a lying gun in reach (#17): the target ring (the reticle texture
    // h_1d2a68d0) on the panel's button or the gun; its prompt, "Hold [X] to activate panel.",
    // "Hold [X] to swap L-Shot-50.", is a glyph line drawn with the hint lines (play_hints.rs
    // `draw_prompt`) ----
    commands.spawn((ChildOf(screen), game_text("", SWITCH_HINT_X, SWITCH_HINT_TOP, SWITCH_HINT_CAP, MESSAGE_BLUE, Align::Left), Part::SwitchHint, Visibility::Hidden));
    // the special skill's name, under the bars while it's on (see `StaminaBar`)
    commands.spawn((ChildOf(screen), game_text("", LABEL_X, LABEL_TOP, LABEL_CAP, MESSAGE_BLUE, Align::Left), Part::SkillLabel, Visibility::Hidden));
    let ring = texture(game, &mut images, &mut cache, CROSSHAIR_TEX);
    commands.spawn((ChildOf(screen), at(0.0, 0.0, RING_SIZE, RING_SIZE), image(&ring, RING_BLUE), Part::Ring, Visibility::Hidden));

    // ---- below the middle of the screen: the status message, the pickup lines under it ----
    let message_rgb = Color::srgb_u8(MESSAGE_RGB[0], MESSAGE_RGB[1], MESSAGE_RGB[2]);
    commands.spawn((ChildOf(screen), MessageLine, Visibility::Hidden,
                    record_text("", 320.0, MESSAGE_TOP, &BODY12, vec![message_rgb], Some(Color::BLACK), Across::Centre)));
    for i in 0..FEED_LINES {
        commands.spawn((ChildOf(screen), FeedText(i), Visibility::Hidden,
                        record_text("", 320.0, FEED_TOP + FEED_STEP * i as f32, &BODY14, vec![FEED_PALE], Some(Color::BLACK), Across::Centre)));
    }

    // ---- crosshair, above centre (320, 192) ----
    // the held weapon's own crosshair (its definition's reticule-prefix texture), 64 units across,
    // in the reticle's tint (play_reticle.rs)
    commands.spawn((ChildOf(screen), at(320.0 - CROSSHAIR_SIZE / 2.0, CROSSHAIR_Y - CROSSHAIR_SIZE / 2.0, CROSSHAIR_SIZE, CROSSHAIR_SIZE),
                    image(&cross, super::reticle::BLUE), Part::Crosshair));

    // ---- grenade throw: the charge meter, right of the crosshair (capture: box 354..367 x 163..221,
    // orange fill from the bottom, dark tick at ~72%). A thrown grenade has no crosshair of its own:
    // the gun's crosshair stays as it is meanwhile (todo/119 take01) ----
    // (the inside of the box is clear: the game draws only the fill and the frame, 0xadac0)
    commands.spawn((ChildOf(screen), SquadPart::MeterBox, Visibility::Hidden, BorderColor(HUD_BLUE),
                    Node { border: UiRect::all(Val::Px(1.5)), ..at(METER_BOX.0, METER_BOX.1, METER_BOX.2 - METER_BOX.0, METER_BOX.3 - METER_BOX.1) }));
    commands.spawn((ChildOf(screen), SquadPart::MeterFill, Visibility::Hidden, BackgroundColor(METER_ORANGE),
                    at(METER_FILL.0, METER_FILL.3, METER_FILL.1 - METER_FILL.0, 0.0)));
    commands.spawn((ChildOf(screen), SquadPart::MeterTick, Visibility::Hidden, BackgroundColor(METER_TICK),
                    at(METER_FILL.0, METER_TICK_Y, METER_FILL.1 - METER_FILL.0, 1.5)));

    // ---- squad: radar blips, selection marker, name over the chosen member ----
    if !squad {
        return;
    }
    for slot in 0..3 {
        commands.spawn((ChildOf(radar), SquadPart::Blip(slot), Visibility::Hidden, BackgroundColor(SQUAD_GREEN),
                        BorderRadius::all(Val::Percent(50.0)), ZIndex(2), at(0.0, 0.0, 4.0, 4.0)));
    }
    // three red chevrons on the radar pointing at the portrait of the member being given control
    for k in 0..3 {
        commands.spawn((ChildOf(radar), SquadPart::Chevron(k), Visibility::Hidden, ImageNode::new(chevrons[0].clone()).with_color(CHEVRON_RED),
                        ZIndex(2 + k as i32), at(0.0, 0.0, 30.0, 30.0)));
    }
    // the chosen member's name label (LABEL_SHOW): the heading font's record text
    commands.spawn((ChildOf(screen), NameLabelText, Visibility::Hidden, ZIndex(3),
                    record_text("", LABEL_CENTRE.0, LABEL_CENTRE.1, &HEADING24, vec![LABEL_ORANGE], None, Across::Centre)));
    // the icons beside each portrait (the speech bubble, the "!", the scope ring), 16 x 16 at the
    // table's places from the panel's corner (`portrait::ICON_AT`), over the faces
    for (c, row) in portrait::ICON_AT.iter().enumerate() {
        for (k, &(x, y)) in row.iter().enumerate() {
            commands.spawn((ChildOf(radar), SquadPart::Icon(c, k), Visibility::Hidden, flipped(gen.icons[k].clone()), ZIndex(2),
                            at(RADAR_FRAME_AT.0 + x, RADAR_FRAME_AT.1 + y, portrait::ICON_SIZE, portrait::ICON_SIZE)));
        }
    }
    // each slot's health channel (`portrait::CHANNELS`): the frame sprite, then the fill over it, 32
    // x 32 in the table's rect from the panel's corner, a negative size the mirror of the
    // texture's usual flip (as SELECT_FRAMES). The frame is shown whether the slot has a member or
    // not (the channel's draw 0xc3390 tests only that its two textures are bound, 0xc3399-0xc33a9),
    // the fill only for a member (`ChannelFill`)
    for (c, ch) in portrait::CHANNELS.iter().enumerate() {
        let (x, y, w, h) = ch.rect;
        let (left, top) = (RADAR_FRAME_AT.0 + x.min(x + w), RADAR_FRAME_AT.1 + y.min(y + h));
        let sprite = |image: Handle<Image>| ImageNode { flip_x: w < 0.0, flip_y: h > 0.0, ..ImageNode::new(image) };
        if let Some([white, _]) = gen.frames[c].clone() {
            commands.spawn((ChildOf(radar), SquadPart::ChannelFrame(c), ZIndex(1), at(left, top, w.abs(), h.abs()), sprite(white)));
        }
        commands.spawn((ChildOf(radar), SquadPart::ChannelFill(c), Visibility::Hidden, ZIndex(1),
                        at(left, top, w.abs(), h.abs()), sprite(gen.fills[c].first().map(|f| f.1.clone()).unwrap_or_default())
                            .with_color(Color::srgb_u8(portrait::FILL_RGB[0], portrait::FILL_RGB[1], portrait::FILL_RGB[2]))));
    }
}

/// The stamina bar widget each frame (see `StaminaBar`): FUN_000b7850 sets the value (the
/// brighten on a change), FUN_000b75a0 fades the brighten and moves the trail's end, FUN_000b76c0
/// runs the blink and counts the "full" flash down (both bars' timers, `BarFlash`). Then the fill
/// image is remade mixed toward white by the brighten in sRGB (the takes' rising bar, (139-145,
/// 183-186, 200-206), is the texture half way to white in sRGB, (144, 188, 206); Bevy mixes UI
/// colours in linear light, which gives (188, 202, 214)), or in the flash's colour while it's
/// tinted (`flash_tinted`), the frame's lower half is red while the blink is, and the skill's name
/// label is kept.
#[allow(clippy::too_many_arguments)]
fn update_stamina_bar(time: Res<Time>, player: Res<Player>, mut bar: ResMut<StaminaBar>, gen: Res<HudGen>, mut flash: ResMut<BarFlash>,
                      mut images: ResMut<Assets<Image>>, mut frame: Query<(&FrameBlink, &mut ImageNode)>) {
    let dt = frame_dt(&time);
    let flash = &mut *flash;
    for t in [&mut flash.health, &mut flash.stamina] {
        *t = (*t - dt).max(0.0);
    }
    let tinted = flash_tinted(flash.stamina);
    let max = player.max_health.max(1.0);
    // the HUD's value: stamina / max-stamina x max health, at least 1 when not 0 (FUN_000b7fb0)
    let v = player.stamina / player.max_stamina.max(1e-3) * max;
    let v = if v > 0.0 { v.clamp(1.0, max) } else { 0.0 };
    let name = player.skill.name().unwrap_or(0);
    if bar.who != Some((player.character, player.kind)) {
        // control passed, the type changed (or the map began): the new character's, at once (its
        // name shown while its skill is on or holds it, `Skill::name_hold`)
        let on = player.skill.on || player.skill.name_hold > 0.0;
        *bar = StaminaBar { who: Some((player.character, player.kind)), value: v, shown: v, blink_dir: -1.0, drawn: -1.0, label: name,
                            label_alpha: if on { 1.0 } else { 0.0 }, label_hold: if on { LABEL_HOLD } else { 0.0 }, ..default() };
    } else {
        if v != bar.value {
            bar.brighten = if v > bar.value { BRIGHTEN_RISE } else { BRIGHTEN_FALL };
            bar.value = v;
        }
        bar.brighten = (bar.brighten - dt * BRIGHTEN_FADE).max(0.0);
        if bar.shown < bar.value {
            bar.shown = (bar.shown + dt * TRAIL_UP).min(bar.value);
        } else if bar.shown > bar.value {
            bar.shown = (bar.shown - dt * TRAIL_DOWN).max(bar.value);
        }
        let low = bar.value <= LOW_STAMINA * max;
        let bar = &mut *bar;
        low_blink_step(&mut bar.blink, &mut bar.blink_dir, low, dt);
        // the label: full while on, then the hold, then the fade; full while a skill's own hold
        // of the name runs (the widget's timer, `Skill::name_hold`: the Orbital Beam's press sets
        // it to 0.2, FUN_0013e910, and it never goes on), then the fade at once
        if player.skill.on {
            bar.label = name;
            bar.label_alpha = 1.0;
            bar.label_hold = LABEL_HOLD;
        } else if player.skill.name_hold > 0.0 {
            bar.label = name;
            bar.label_alpha = 1.0;
            bar.label_hold = 0.0;
        } else if bar.label_hold > 0.0 {
            bar.label_hold -= dt;
        } else {
            bar.label_alpha = (bar.label_alpha - dt * LABEL_FADE).max(0.0);
        }
    }
    if (bar.brighten - bar.drawn).abs() > 1e-3 || tinted != bar.drawn_flash {
        bar.drawn = bar.brighten;
        bar.drawn_flash = tinted;
        let b = bar.brighten;
        let flashed = tinted.then(|| flash_texels(&gen.stamina_texels));
        if let Some(data) = images.get_mut(&gen.stamina_fill).and_then(|i| i.data.as_mut()) {
            match flashed {
                Some(f) if f.len() == data.len() => data.copy_from_slice(&f),
                _ => brightened(data, &gen.stamina_texels, b),
            }
        }
    }
    let red = bar.blink < 0.0;
    for (f, mut img) in &mut frame {
        let want = if red { &f.1 } else { &f.0 };
        if img.image != *want {
            img.image = want.clone();
        }
    }
}

/// Whether a gun's clip is infinite: ammo-count -1 (h_1b545176, the type's +0x28c and the data's
/// +0xe4; every weapon-type 7 definition, the creatures' Breath Attacks and Psionic Blasts, and
/// the four turret guns). The game's clip counter (weapon+0x1f8) starts at it and stays -1, as
/// FUN_0022fe00 takes no round from it and FUN_00120d40 won't reload it; the demo keeps such a
/// clip at 1 (`ammo.max(1)`, play.rs), so the panel asks the definition instead.
fn infinite_clip(def: &WeaponDef) -> bool {
    def.ammo < 0
}

/// The weapon panel row's count text (FUN_000cbdd0, which the row's update 0xcb970 calls each
/// frame): with an ammo-regen (data+0x14c, not 0) "%d Regen" (0x40d664: "99 Regen"); with none
/// but a magazine prop (data+0x174, the type's h_0bfde1e8) "%d / %d" (0x40d654: the clip and the
/// squad's reserve of the gun's ammo-type, 0 where the level has no such item); with neither (the
/// iKhan-GPL, whose h_0bfde1e8 is "") the clip alone as a number (FUN_000bb920 at 0xcbeac,
/// todo/55 take01 "16", take02 "3" ... "0"). **A clip of -1 writes nothing** (0xcbea2 `cmp edi,
/// -1; je`): the text keeps the empty string its constructor gave it, so an infinite gun's row is
/// its icon and name over no number. `clip` is the game's clip counter: -1 for an infinite one.
fn ammo_text(regen: f32, magazine: u32, clip: i64, reserve: i64, regen_word: &str) -> String {
    if regen != 0.0 {
        format!("{clip} {regen_word}")
    } else if magazine != 0 {
        format!("{clip} / {reserve}")
    } else if clip == -1 {
        String::new()
    } else {
        clip.to_string()
    }
}

/// What a weapon row's red timer is set to: 2.0, 0x40000000 stored at the row's +0x5c by 0xcb970
/// (the first 0.25 s of it is red, `BLINK_RED_ABOVE`).
const BLINK_CYCLE: f32 = 2.0;
/// The clip's share of its size up to which the timer starts again whenever it is at or below
/// `BLINK_FAST_RESET`: 0.1, the float at 0x3a4ff0 (0xcbb53). A cycle of 1.0 s.
const BLINK_TENTH: f64 = 0.1_f32 as f64;
/// The share up to which it starts again only at or below 0: 0.2, the float at 0x3a4f90
/// (0xcbb7f). A cycle of 2.0 s.
const BLINK_FIFTH: f64 = 0.2_f32 as f64;
/// The timer value at or below which a share of a tenth or less starts it again: 1.0, the float at
/// 0x3a4f78 (0xcbb69).
const BLINK_FAST_RESET: f32 = 1.0;
/// The row's draw (0xcbbd0) paints the panel in its red while the timer is above this: 1.75, the
/// float at 0x3a5230 (0xcbcb6), so for the first 0.25 s of each cycle, and all the time at a
/// share of 0 where it is set every frame. Measured in todo/55 take02 as 7-8 frames of the game's
/// 30 a second, 0.233 s.
const BLINK_RED_ABOVE: f32 = 1.75;
/// The colour the row's draw (0xcbbd0) gives the panel sprite while the timer is above
/// `BLINK_RED_ABOVE`: FUN_000b8820's bytes a0 20 20 (0xcbcc3; white, ff ff ff ff, otherwise). A
/// colour with unequal channels sends the sprite draw (0xba950) to its tint program (see
/// play_portrait_parts.rs: the colour times min(1, T.r^2 + T.g^2 + T.b^2) of the texel T, its alpha
/// kept), not to a plain multiply, so the red panel is `portrait::tint_texels` of the texture
/// (`HudGen::panel`), not a tint on it. Checked on todo/55 take02 (the white panel at 1.0 s, the red
/// at 7.0 s, the same background): from the white state and the texture's own alpha the program
/// predicts the red state's mean to within (+3, -1, -4) levels of (64, 41, 42) and 11 RMS, where a
/// plain multiply by a0 20 20 is (-21, -4, -2) and 18 off (a near-invisible panel) and the fit the
/// demo had before #408, a multiply by (1.0, 0.35, 0.3), (-15, +3, +10) and 16.
const PANEL_RED: [u8; 3] = portrait::FRAME_RED;

/// One weapon row's red timer after a frame (the update 0xcb970, 0xcbb27-0xcbbc4). `share` is the
/// clip over the gun's size, both as the ints they are taken as floats (`clip_share`), and `None`
/// where the row has no gun (the update skips it and only runs the timer down): at 0 the timer is
/// put to `BLINK_CYCLE`; up to a tenth, when it is at or below `BLINK_FAST_RESET`; up to a fifth,
/// when it is at or below 0; above a fifth (or not a number) it is cleared. Then, while above 0,
/// it runs down by `dt`.
fn blink_step(mut timer: f32, share: Option<f64>, dt: f32) -> f32 {
    if let Some(f) = share {
        if f == 0.0 {
            timer = BLINK_CYCLE;
        } else if f <= BLINK_TENTH {
            if timer <= BLINK_FAST_RESET {
                timer = BLINK_CYCLE;
            }
        } else if f <= BLINK_FIFTH {
            if timer <= 0.0 {
                timer = BLINK_CYCLE;
            }
        } else {
            timer = 0.0;
        }
    }
    if timer > 0.0 {
        timer -= dt;
    }
    timer
}

/// A gun's clip over its size as the update 0xcb970 takes it (`fild` of weapon+0x1f8 over `fidiv`
/// by data+0xe4): an infinite clip is -1 over -1, a share of 1 that is never red.
fn clip_share(def: &WeaponDef, clip: i64) -> f64 {
    let (clip, size) = if infinite_clip(def) { (-1, -1) } else { (clip, def.ammo) };
    clip as f64 / size as f64
}

/// The weapon panel rows' red timers (the row's +0x5c), one per weapon slot of the controlled
/// character: the game's rows are bound to the slots (the row classes made at 0xcc020 and 0xcc140
/// ask the character's inventory for slot 1's and slot 2's gun, FUN_0014d330 / FUN_0014d3b0), so a
/// gun's timer goes with it through a switch, where the demo's displayed rows put the one in hand
/// first. (#408)
#[derive(Resource, Default)]
struct AmmoBlink {
    timers: Vec<f32>,
}

impl AmmoBlink {
    /// Whether weapon slot `w`'s panel is painted red (0xcbcb6: its timer above `BLINK_RED_ABOVE`).
    fn red(&self, w: usize) -> bool {
        self.timers.get(w).is_some_and(|&t| t > BLINK_RED_ABOVE)
    }
}

/// Runs each weapon slot's red timer (`blink_step`) once a frame, ahead of the draw, as the game's
/// row updates run ahead of their draws; every slot's row, shown or not (an assumption: the
/// parent panel's calls into hidden rows aren't traced; a hidden row's phase shows for at most a
/// quarter second, as a switch's list comes up). The row of the gun in hand, between a weapon
/// pickup's release and its grab (nothing in the hand: `hand_empty`), takes no share. BF_AMMO_LOG
/// prints each slot's panel going red and going white again.
fn tick_ammo_blink(time: Res<Time>, player: Res<Player>, mut blink: ResMut<AmmoBlink>) {
    let Some(l) = player.loaded.as_ref() else { return };
    let dt = frame_dt(&time);
    let log = std::env::var("BF_AMMO_LOG").is_ok();
    blink.timers.resize(l.weapons.len(), 0.0);
    let gap = player.gun_use.as_ref().is_some_and(|u| u.hand_empty());
    for (w, weapon) in l.weapons.iter().enumerate() {
        let clip = player.ammo.get(w).map_or(0, |a| a[0]);
        let share = (!(gap && w == player.weapon)).then(|| clip_share(&weapon.def, clip));
        let timer = &mut blink.timers[w];
        let was = *timer > BLINK_RED_ABOVE;
        *timer = blink_step(*timer, share, dt);
        let now = *timer > BLINK_RED_ABOVE;
        if log && now != was {
            println!("t={:.2} weapon panel {} red (weapon {w} {}, clip {clip} of {})", player.sim_time, if now { "goes" } else { "stops being" },
                     weapon.def.label, weapon.def.ammo);
        }
    }
}

/// Weapon rows (the held weapon first; every weapon with names for a moment after a switch, the
/// held one's name for a moment after a pickup), ammo (`ammo_text`: "clip / reserve", the squad's
/// reserve of its ammo-type; "clip Regen" for a recharging gun; the clip alone for a gun with no
/// magazine prop; nothing for an infinite clip), the panel red as its slot's timer says
/// (`AmmoBlink`: the blink at a fifth and a tenth of the clip, steady at 0), the switch hint, the
/// skill's name, crosshair. (The portraits' command tabs are `update_tabs`'.)
#[allow(clippy::too_many_arguments)]
fn update_hud_widgets(
    player: Res<Player>,
    reserve: Res<super::ammo::Reserve>,
    held_name: Res<super::ammo::HeldName>,
    (switch_hint, hint_lines): (Res<super::ammo::SwitchHint>, Res<super::triggers::hints::HintLines>),
    use_panel: Res<super::UsePanel>,
    mut game: ResMut<GameData>,
    mut images: ResMut<Assets<Image>>,
    mut cache: ResMut<HudImages>,
    camera: Query<(&Camera, &Transform, &Projection), With<MainCamera>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut parts: Query<(&Part, &mut Visibility, Option<&mut ImageNode>, Option<&mut GameText>, Option<&mut Node>)>,
    stamina: Res<StaminaBar>,
    reticle: Res<super::reticle::Reticle>,
    (blink, gen): (Res<AmmoBlink>, Res<HudGen>),
) {
    let Some(l) = player.loaded.as_ref() else { return };
    // (#938) a character's start: the other guns' rows' alpha while its list is up, and the held gun's name's
    // (play_weapon_panel.rs; both 0 but at a start)
    let (start_rows, start_name) = (super::weapon_panel::list_alpha(player.panel_left), super::weapon_panel::alpha(player.panel_left));
    let list = player.hud_list > 0.0 || start_rows > 0.0;
    // the gun in hand's row, then (in Tex's berserk) the second hand's: both in a hand, both
    // tinted as held, two rows for as long as it's drawn (#35 take01 6.0 s, take04 8.5 s: "99
    // Regen" over "36 / 200"); the list after a switch adds the rest
    let second = player.second.map(|s| s.weapon).filter(|&w| w < l.weapons.len());
    // (a special use's stow, #145: no gun in a hand, so no row is the held one's, and the weapon box
    // shows only in the list the stow and the grab open: take01 4.6-6.4 s both rows blue, then
    // nothing; take04 7.0-8.2 s nothing during the countdown)
    let stowed = player.special.is_some() && !player.holding;
    let held = |w: usize| !stowed && (w == player.weapon || Some(w) == second);
    let mut order: Vec<usize> = (0..l.weapons.len()).collect();
    order.sort_by_key(|&i| (i != player.weapon, Some(i) != second));
    // (#938) a start's list is of the guns: an empty slot's stand-in (it carries the next gun's name) has no row in it
    if player.hud_list <= 0.0 && start_rows > 0.0 {
        order.retain(|&i| i == player.weapon || !l.weapons[i].empty);
    }
    order.truncate(if list { WEAPON_ROWS } else if stowed { 0 } else if second.is_some() { 2 } else { 1 });
    // a world point on the HUD's 640 x 480 screen (4:3, centred in the window), through the view
    // this frame draws: the camera's Transform as the cameras have just set it (it's a root, so
    // that's its place in the world), not its GlobalTransform, which is the last frame's until
    // PostUpdate propagates it and left the ring a frame behind its target while the view moves
    // (#17's review; the shake, play_shake.rs, is added after and isn't followed). Its lens is
    // likewise the Projection as they've just set it, not the Camera's matrix, which Bevy's
    // camera_system rebuilds from it in PostUpdate: on the first frame back from a turret at zoom
    // 2 or 3 that matrix was still the turret's narrow one, and the ring sat off its console for a
    // frame (#477's check). The steps are `Camera::world_to_viewport`'s (bevy_render 0.16.1), so a
    // frame whose lens didn't change places it to the bit as before
    let on_screen = |p: Vec3| -> Option<Vec2> {
        let (cam, at, lens) = camera.single().ok()?;
        let win = windows.single().ok()?;
        let rect = cam.logical_viewport_rect()?;
        let clip_from_view = match &cam.sub_camera_view {
            Some(sub) => lens.get_clip_from_view_for_sub(sub),
            None => lens.get_clip_from_view(),
        };
        let ndc = (clip_from_view * GlobalTransform::from(*at).compute_matrix().inverse()).project_point3(p);
        // (behind the near plane or past the far one: not on the screen)
        if ndc.is_nan() || ndc.z < 0.0 || ndc.z > 1.0 {
            return None;
        }
        let px = (Vec2::new(ndc.x, -ndc.y) + Vec2::ONE) / 2.0 * rect.size() + rect.min;
        let unit = win.height() / 480.0;
        // (a window with no height, minimised, has no screen to place it on: dividing by its unit
        // would be NaN or infinite, and a ring's place from it a NaN `left`, #349)
        if !(unit.is_finite() && unit > 0.0) {
            return None;
        }
        let place = Vec2::new((px.x - (win.width() - 640.0 * unit) / 2.0) / unit, px.y / unit);
        place.is_finite().then_some(place)
    };
    let regen_word = game.0.strings.get(&S_REGEN).cloned().unwrap_or("Regen".into());
    // the controlled character's death (the editor's stand-in counts as dead and has no panel to
    // change): its guns are dropped, so every row finds no gun (0xcb970, FUN_000cbec0's state 0): the
    // panel sprite stays, white, the name and the count are hidden and the icon is the holder's
    // placeholder, 64 wide for a holder that takes pistols (+0x34) and 128 else, 64 tall (0xcbbd0).
    // Only the held slot's row is drawn: the demo's choice. Friendly Fire 2's panel, with no weapon list
    // up, has the one row; where the list is up at the death (the e05 turret recipe lists both guns when
    // the turret's view ends) the game's second row would show its placeholder too, which isn't drawn (#86)
    let dead = player.dead && !player.stand_in;
    let no_gun = if dead {
        let [pistol, rifle, cannon] = super::weapon_pickups::holder_takes(&game.0, &player, player.weapon);
        (if cannon { 0 } else if rifle { 1 } else { 2 }, if pistol { 64.0 } else { 128.0 })
    } else {
        (2, 128.0)
    };
    // the switch hint (play_ammo.rs's SwitchHint) names the other weapon, when the switch has one to draw (`switch_target`: an
    // empty slot's stand-in carries the next gun's name, so it named the gun already in hand, #946). It's the use prompt
    // widget's line, so none while anything is in reach: the widget says the target's line, or nothing for a target nobody
    // can use (FUN_000aa600, the update 0xaa130's test of its target +0x78, #969)
    let other = super::switch_target(&l.weapons, player.weapon).map(|i| &l.weapons[i].def.label)
        .filter(|_| switch_hint.0 && use_panel.target.is_none());
    let switch_to = game.0.strings.get(&S_SWITCH_TO).cloned().unwrap_or("switch to %s.".into());
    // after a pickup: the held weapon's name over its count, its icon hidden meanwhile
    let name_shown = held_name.0 > 0.0;
    // its fade at the end (1: full), and the icon faint under it meanwhile, coming back as it
    // fades
    let name_alpha = (held_name.0 / super::ammo::NAME_FADE).min(1.0);
    for (part, mut vis, img, mut text, node) in &mut parts {
        let show = |v: &mut Visibility, on: bool| { let want = if on { Visibility::Inherited } else { Visibility::Hidden }; if *v != want { *v = want; } };
        let set = |t: Option<Mut<GameText>>, s: &str, color: Option<Color>| {
            if let Some(mut t) = t {
                if t.text != s { t.text = s.to_string(); }
                if let Some(c) = color { if t.color != c { t.color = c; } }
            }
        };
        match *part {
            Part::Panel(r) | Part::Icon(r) | Part::Name(r) | Part::Ammo(r) if dead => {
                match *part {
                    Part::Panel(_) => {
                        show(&mut vis, r == 0);
                        if let (Some(mut img), Some([white, _])) = (img, gen.panel.as_ref()) {
                            if img.image != *white {
                                img.image = white.clone();
                            }
                        }
                    }
                    Part::Icon(_) => {
                        let h = gen.placeholders[no_gun.0].clone();
                        show(&mut vis, r == 0 && h.is_some());
                        if let Some(mut n) = node {
                            let (width, height) = (Val::Percent(no_gun.1 / 6.4), Val::Percent(64.0 / 4.8));
                            if n.width != width || n.height != height {
                                n.width = width;
                                n.height = height;
                            }
                        }
                        if let (Some(mut img), Some(h)) = (img, h) {
                            if img.image != h {
                                img.image = h;
                            }
                            let c = Color::srgba(1.0, 1.0, 1.0, PLACEHOLDER_ALPHA);
                            if img.color != c {
                                img.color = c;
                            }
                        }
                    }
                    _ => show(&mut vis, false),
                }
            }
            Part::Panel(r) | Part::Icon(r) | Part::Name(r) | Part::Ammo(r) => {
                let Some(&w) = order.get(r) else { show(&mut vis, false); continue };
                // (a weapon pickup's release to its grab: nothing in the hand, the held row's panel
                // empty, in its usual tint, take11 300.8-301.1 s; #17. The faint grey shape the
                // take has over it there isn't drawn)
                let gap = r == 0 && player.gun_use.as_ref().is_some_and(|u| u.hand_empty());
                if gap && !matches!(*part, Part::Panel(_)) {
                    show(&mut vis, false);
                    continue;
                }
                let def = &l.weapons[w].def;
                let clip = player.ammo.get(w).map_or(0, |a| a[0]);
                let tint = if held(w) { AMMO_ORANGE } else { MESSAGE_BLUE };
                // (#938) a start's other rows fade out as its list's time ends; a switch's list goes at once
                let fade = if player.hud_list > 0.0 || held(w) { 1.0 } else { start_rows };
                match *part {
                    Part::Panel(_) => {
                        show(&mut vis, true);
                        if let (Some(mut img), Some([white, red])) = (img, gen.panel.as_ref()) {
                            let want = if blink.red(w) { red } else { white };
                            if img.image != *want {
                                img.image = want.clone();
                            }
                            let c = Color::WHITE.with_alpha(fade);
                            if img.color != c {
                                img.color = c;
                            }
                        }
                    }
                    Part::Icon(r) => {
                        let h = (def.icon != 0).then(|| texture(&mut game.0, &mut images, &mut cache, def.icon)).flatten();
                        show(&mut vis, h.is_some());
                        // at its own size (`WeaponDef::icon_size`, the item's h_e2bc2c81 x
                        // h_f71189bb) from the slot's top left: the MNR-7's 64 x 64, as #287
                        // take18 draws it, where the fixed 128 x 64 slot stretched it twice as wide
                        // (#64); WEAPON_ICON where the data gives none
                        if let Some(mut n) = node {
                            let [w, h] = match def.icon_size { [w, h] if w > 0.0 && h > 0.0 => [w, h], _ => WEAPON_ICON };
                            let (width, height) = (Val::Percent(w / 6.4), Val::Percent(h / 4.8));
                            if n.width != width || n.height != height {
                                n.width = width;
                                n.height = height;
                            }
                        }
                        // (a start's name lies over a whole icon, todo/800 take01: a pickup's over a faint one)
                        let faint = if r == 0 && name_shown && !list && start_name <= 0.0 { ICON_UNDER_NAME + (1.0 - ICON_UNDER_NAME) * (1.0 - name_alpha) } else { 1.0 };
                        if let (Some(mut img), Some(h)) = (img, h) {
                            if img.image != h { img.image = h; }
                            let c = Color::srgba(1.0, 1.0, 1.0, faint * fade);
                            if img.color != c { img.color = c; }
                        }
                    }
                    Part::Name(r) => {
                        show(&mut vis, list || (r == 0 && (name_shown || start_name > 0.0)));
                        // (a switch's list names every gun in full; a start's held gun is named a second past its list
                        // (#938); a pickup's name fades at its own end)
                        let alpha = if player.hud_list > 0.0 {
                            1.0
                        } else if r == 0 {
                            start_name.max(if name_shown { name_alpha } else { 0.0 })
                        } else {
                            fade
                        };
                        set(text, &def.label, Some(if alpha < 1.0 { tint.with_alpha(alpha) } else { tint }));
                    }
                    _ => {
                        show(&mut vis, true);
                        // (an infinite clip is -1 in the game: the demo keeps it at 1)
                        let game_clip = if infinite_clip(def) { -1 } else { clip };
                        let count = ammo_text(def.ammo_regen, def.magazine, game_clip, reserve.get(def.ammo_type), &regen_word);
                        set(text, &count, Some(if fade < 1.0 { tint.with_alpha(fade) } else { tint }));
                    }
                }
            }
            Part::SwitchHint => {
                show(&mut vis, other.is_some());
                // (the use prompt widget's place: lower for the skill's name and the first hint line, `prompt_drop`)
                let y = SWITCH_HINT_TOP + super::triggers::hints::prompt_drop(stamina.label_shown(), hint_lines.0[0]);
                if let Some(t) = text.as_mut() {
                    if t.y != y {
                        t.y = y;
                    }
                }
                if let Some(name) = other {
                    set(text, &format!("Q {}", switch_to.replace("%s", name)), None);
                }
            }
            Part::SkillLabel => {
                let name = game.0.strings.get(&stamina.label).cloned().unwrap_or_default();
                show(&mut vis, stamina.label_alpha > 0.0 && !name.is_empty());
                // (lower for each hint line up, not for the switch hint: LABEL_STACK)
                let lines = hint_lines.0[0] as usize + hint_lines.0[1] as usize;
                let y = LABEL_TOP + lines as f32 * LABEL_STACK;
                if let Some(t) = text.as_mut() {
                    if t.y != y {
                        t.y = y;
                    }
                }
                // (the console blends the stored sRGB values, so its fade is linear in them; Bevy
                // blends in linear light, where the same alpha looks brighter: raised to 2.2 the
                // fade matches take01's, 18.87-19.17 s)
                set(text, &name, Some(MESSAGE_BLUE.with_alpha(stamina.label_alpha.powf(2.2))));
            }
            Part::Ring => {
                // on a gate panel's button or a lying gun (#17), zooming in and out (`Ring`)
                let ring = use_panel.ring;
                let at = ring.at.filter(|_| player.scope < 0.5 && ring.open > 0.0).and_then(on_screen);
                show(&mut vis, at.is_some());
                let c4 = ring.open.powi(4);
                let size = RING_SIZE * (1.0 + RING_GROW * (1.0 - c4));
                if let (Some(c), Some(mut n)) = (at, node) {
                    let want = at_box(c.x - size / 2.0, c.y - size / 2.0, size, size);
                    if n.left != want.left || n.top != want.top || n.width != want.width {
                        (n.left, n.top, n.width, n.height) = (want.left, want.top, want.width, want.height);
                    }
                }
                if let Some(mut img) = img {
                    // (the console blends the stored sRGB values, Bevy in linear light, where the
                    // same alpha looks brighter: raised to 2.2, as the skill's name's fade is)
                    let colour = match ring.colour {
                        super::RingColour::Usable => RING_BLUE,
                        super::RingColour::Refused => RING_RED,
                        super::RingColour::InUse => RING_IN_USE,
                    }.with_alpha(c4.powf(2.2));
                    if img.color != colour {
                        img.color = colour;
                    }
                }
            }
            Part::Crosshair => {
                // (none once dead: the reference recording's reticle goes on the death frame; none
                // during a weapon switch from the drop to the grab: the takes' crosshair goes
                // ~0.5 s after Y and the new one shows at ~0.95 s, todo/49 and 58 take02). Kept through a
                // grenade throw's charge, release and motion: todo/119 take01 has the Therm Sweeper's
                // box x 294.7-346.7, y 172.0-210.7 on every frame of three full-charge Frag throws.
                // (and none while the body is parked in a hummer, #554: its gun is off and the picture is the ride's, play_vehicles.rs; nor
                // while it rides in a passenger's seat, #561, unless it aims and fires from it with its own view, #679:
                // play_vehicle_gunners.rs `chase_view`)
                show(&mut vis, !l.weapons.is_empty() && !player.dead && player.holding && !super::vehicle_gunners::chase_view(&player));
                // in the scope: in the middle of the screen, the same size
                let s = player.scope;
                let size = CROSSHAIR_SIZE;
                let (cx, cy) = (320.0, CROSSHAIR_Y + (240.0 - CROSSHAIR_Y) * s);
                if let Some(mut n) = node {
                    let want = at(cx - size / 2.0, cy - size / 2.0, size, size);
                    if n.top != want.top || n.width != want.width {
                        (n.left, n.top, n.width, n.height) = (want.left, want.top, want.width, want.height);
                    }
                }
                let id = l.weapons.get(player.weapon).map(|w| w.def.reticle).filter(|&r| r != 0).unwrap_or(CROSSHAIR_TEX);
                if let (Some(mut img), Some(h)) = (img, texture(&mut game.0, &mut images, &mut cache, id)) {
                    if img.image != h { img.image = h; }
                    // red with a lock, green on a teammate, yellow on a radar-contact 2 or 4, else
                    // blue: switched on the frame it changes; at the reticle's alpha, which Flint's
                    // targeting fades out (play_reticle.rs)
                    let tint = reticle.tint.color().with_alpha(reticle.alpha);
                    if img.color != tint { img.color = tint; }
                }
            }
        }
    }
}

/// A pickup line's text (by slot, `PickupFeed`'s `FeedLine::slot`).
#[derive(Component)]
struct FeedText(usize);

/// The pickup lines' colour: FUN_000b87a0's bytes c0 d7 ff, which FUN_000ad690 and FUN_000ad790
/// put in the text's +0x38 (red), +0x3a (green) and +0x39 (blue); take12's pale text measures
/// (201, 215, 252) through the video.
const FEED_PALE: Color = Color::srgb(0xC0 as f32 / 255.0, 0xD7 as f32 / 255.0, 1.0);

/// The pickup lines (`FeedText`): each slot shows the line `PickupFeed` holds in it, at the line's
/// alpha (FUN_000bb170 turns the widget's alpha into the text's: the fade in and out of
/// `PickupFeed::tick`). FUN_000ad790's text: "%dx %s" from a count of 2, the item's name alone for
/// 0x40d734 below it, "%s %s" with "(full)" in FUN_000b8820's red for a total of 0 (#17).
fn update_feed(feed: Res<super::pickups::PickupFeed>, game: Res<GameData>, mut texts: Query<(&FeedText, &mut Visibility, &mut RecordText)>) {
    let full_word = game.0.strings.get(&S_FULL).cloned().unwrap_or("(full)".into());
    for (slot, mut vis, mut t) in &mut texts {
        let line = feed.0.iter().find(|l| l.slot == slot.0);
        let want = if line.is_some_and(|l| l.alpha > 0.0) { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != want {
            *vis = want;
        }
        let Some(l) = line else { continue };
        let (text, colour) = match (l.full, l.count) {
            (true, _) => (format!("{} {full_word}", l.name), FULL_RED),
            (false, n) if n > 1 => (format!("{n}x {}", l.name), FEED_PALE),
            _ => (l.name.clone(), FEED_PALE),
        };
        if t.text != text {
            t.text = text;
        }
        if t.colours.first() != Some(&colour) {
            t.colours = vec![colour];
            t.redraw();
        }
        if (t.alpha - l.alpha).abs() > 1e-3 {
            t.alpha = l.alpha;
        }
    }
}

/// The message line (`MessageLine`): the status message's text while it has time left, at the
/// line's alpha 255 x min(1, 2 x time left) (its update 0xb33b0: full, then out over the last
/// 0.5 s; take15's message fades from 7.9 to 8.3 s video).
fn update_message(use_panel: Res<super::UsePanel>, mut line: Query<(&mut Visibility, &mut RecordText), With<MessageLine>>) {
    for (mut vis, mut t) in &mut line {
        let want = if use_panel.message.is_some() { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != want {
            *vis = want;
        }
        if let Some((m, left)) = &use_panel.message {
            if t.text != *m {
                t.text = m.clone();
            }
            let a = (2.0 * left).clamp(0.0, 1.0);
            if (t.alpha - a).abs() > 1e-3 {
                t.alpha = a;
            }
        }
    }
}

/// Squad blips on the radar (turning with the camera, at the radar's scale: RADAR_UNITS), the
/// selection marker and the name (centre of the screen) while control passes to another member,
/// and the grenade meter while a throw charges.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_squad_hud(
    time: Res<Time>,
    player: Res<Player>,
    squad: Res<Squad>,
    mut game: ResMut<GameData>,
    mut gen: ResMut<HudGen>,
    mut images: ResMut<Assets<Image>>,
    mut cache: ResMut<HudImages>,
    mut label: ResMut<NameLabel>,
    stamina: Res<StaminaBar>,
    (flash, flashes): (Res<BarFlash>, Res<Flashes>),
    mut parts: Query<(&SquadPart, &mut Visibility, &mut Node, Option<&mut Text>, Option<&mut TextFont>, Option<&mut TextColor>, Option<&mut ImageNode>, Option<&PortraitArt>,
                      Option<&mut BackgroundColor>, Option<&mut BorderColor>)>,
    mut name_text: Query<(&mut RecordText, &mut Visibility), (With<NameLabelText>, Without<SquadPart>)>,
    (menu, mut panel): (Res<super::squad_menu::SquadMenu>, Query<&mut Node, (With<RadarPanel>, Without<SquadPart>)>),
    mut clock: Local<AppClock>,
) {
    let dt = frame_dt(&time);
    // the chevrons' lighting runs on the app's clock (below), which stands while the game is paused
    // under a menu that stops the HUD too (the objectives menu, a panel, the pause menu: #40's
    // review: it cycled under the pause menu) and under the capture's own hold, BF_CAPTURE_FREEZE's
    // (`PAUSE_FREEZE`: the whole simulation stands then); through the Squad Command menu's and the
    // item list's pauses, where the HUD is updated, it runs, as it did
    let app_now = clock.now(super::app_clock(&time), paused_by_other(PAUSE_SQUAD | PAUSE_ITEMS | PAUSE_LOADING));
    // the radar panel's slide toward the middle while the Squad Command menu is open
    // (FUN_000c2be0, RADAR_SLIDE: #319)
    if let Ok(mut n) = panel.single_mut() {
        let k = super::ui_guard::finite("the radar panel's slide", menu.radar_slide());
        let (left, top) = (Val::Percent(RADAR_SLIDE.0 * k / 6.4), Val::Percent(RADAR_SLIDE.1 * k / 4.8));
        if n.left != left || n.top != top {
            (n.left, n.top) = (left, top);
        }
    }
    // squad slot c's member in the world (the controlled character or one of the squad's, not an
    // NPC: `slot_member`)
    let member = |c: usize| slot_member(&player, &squad, c);
    // the name label (LABEL_SHOW): each new selection shows the name for LABEL_SHOW + LABEL_OUT
    // (0xc9440 from the select widget's choice, FUN_000c8cc0, its own timer after: it runs on past
    // the hand-over, which comes SELECT_TIME after the selection); whole from its first frame,
    // over the death camera and on a manual switch alike (the recordings' "HAWK" and "BRUTUS")
    let selecting = player.select.map(|(c, _)| c);
    if selecting.is_some_and(|c| label.selecting != Some(c)) {
        (label.character, label.timer) = (selecting.unwrap_or(0), LABEL_SHOW + LABEL_OUT);
    } else {
        label.timer = (label.timer - dt).max(0.0);
    }
    label.selecting = selecting;
    if let Ok((mut t, mut vis)) = name_text.single_mut() {
        let want = if label.timer > 0.0 { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != want {
            *vis = want;
        }
        if label.timer > 0.0 {
            // 0xc9690: alpha 0.8 x min(1, timer / LABEL_OUT), scale 1 + 3 k^3, k = 1 - that share
            let share = (label.timer / LABEL_OUT).min(1.0);
            let k = 1.0 - share;
            let scale = LABEL_SCALE + LABEL_SWELL * k * k * k;
            // (the slot's member's name: on the test map any type's, #302)
            let name = member(label.character).map_or_else(|| CHARACTERS[label.character % CHARACTERS.len()].to_string(),
                                                            |u| display_name(u, &game.0)).to_uppercase();
            if t.text != name {
                t.text = name;
            }
            // (centred both ways on LABEL_CENTRE as it swells)
            let y = LABEL_CENTRE.1 - HEADING24.height() * scale * 0.5;
            if t.scale != scale || t.y != y {
                (t.scale, t.y) = (scale, y);
            }
            t.alpha = LABEL_ALPHA * share;
        }
    }
    let show = |v: &mut Visibility, on: bool| { let want = if on { Visibility::Inherited } else { Visibility::Hidden }; if *v != want { *v = want; } };
    // (a place that isn't finite is 0 and logged once, naming the node: #349)
    let pct = |what: &str, x: f32, y: f32, n: &mut Node| {
        n.left = super::ui_guard::percent(what, x / 6.4);
        n.top = super::ui_guard::percent(what, y / 4.8);
    };
    let fwd = Vec3::new(-player.cam_yaw.sin(), 0.0, -player.cam_yaw.cos());
    let right = Vec3::new(player.cam_yaw.cos(), 0.0, -player.cam_yaw.sin());
    let charging = player.charge > 0.0;
    // the meter (0xad950): shown while its timer runs (METER_TIME from the last charging frame),
    // at its level, at clamp(2 x timer, 0, 1)^3 strength
    let (after, left) = player.meter_after;
    let meter = charging || left > 0.0;
    let level = if charging { player.charge } else { after };
    let strength = if charging { 1.0 } else { meter_strength(left) };
    // beside the crosshair, which the scope moves to the middle (FUN_000ab390)
    let meter_shift = super::reticle::crosshair_centre(&player).y - CROSSHAIR_Y;
    // the chevrons point at the member control is passing to (FUN_000c4d80) or, a moment after a
    // d-pad press, at the one pressed (FUN_000c4dd0, #319: its level for their fade, `press_alpha`)
    let selected = player.select.and_then(|(c, _)| squad.0.iter().find(|m| m.character == c && m.in_squad()).map(|m| (c, m.position)));
    let press = if selected.is_none() { menu.flash() } else { None };
    let selected = selected.or(press.map(|(c, _)| (c, Vec3::ZERO)));
    // each slot's place: its member's face (`Face`), and its skull once it's dead (its type's,
    // `CharacterType::skull`; a dead member whose type has none shows nothing, #342)
    // (a slot with no member in the world shows nothing: #303)
    // (selected for the Squad Command menu, its face in the selection's orange: `selected_face`;
    // and while its health flash is red (`Flash`), its face through the tint program: `flashed_face`)
    let looks: Vec<(Face, Option<Handle<Image>>, Option<Handle<Image>>, Option<Handle<Image>>)> = (0..PORTRAITS.len()).map(|c| {
        let m = member(c);
        let mut face_id = PORTRAITS[c];
        let face = match m {
            None => Face::Empty,
            Some(u) if u.kind == squad_type(c) => Face::Own,
            Some(u) => {
                let id = match u.data_slot() {
                    OTHER => game.0.character_type(u.kind).map_or(0, |t| t.portrait),
                    d => PORTRAITS[d],
                };
                face_id = id;
                match (id != 0).then(|| face_art(&mut game.0, &mut images, &mut cache, &mut gen.faces, id)).flatten() {
                    Some(h) => Face::Other(h),
                    None => Face::Unknown,
                }
            }
        };
        // the dead: the type's skull texture (h_00c51907, the squad's from its data too); none
        // makes the place blank (FUN_000c3590 hides the widget with no texture)
        let skull = m.filter(|u| u.dead).map(|u| {
            let id = game.0.character_type(u.kind).map(|t| t.skull).filter(|&i| i != 0)
                .or_else(|| (u.data_slot() != OTHER).then(|| game.0.character_icons.get(u.data_name()).map_or(0, |i| i.1)));
            id.and_then(|id| texture(&mut game.0, &mut images, &mut cache, id))
        });
        let (face, skull) = match skull {
            Some(None) => (Face::Empty, None),
            Some(s) => (face, s),
            None => (face, None),
        };
        let lit = (menu.selected(c) && skull.is_none() && matches!(face, Face::Own | Face::Other(..)))
            .then(|| selected_face(&mut game.0, &mut images, &mut cache, face_id)).flatten();
        // the flash's red (255, a, a): on a face alive and shown, not over the selection's orange
        // (the selection part updates after the flash part and writes the colour last, 0xc4280),
        // and not on the hit's own first frame (a of 255 is white)
        let red = match flashes.0[c].face {
            FaceTint::Red(a) if a != 255 && lit.is_none() && skull.is_none() && matches!(face, Face::Own | Face::Other(..)) => Some(a),
            _ => None,
        };
        let flashed = red.and_then(|a| flashed_face(&mut game.0, &mut images, &mut gen.flashed, face_id, a));
        (face, skull, lit, flashed)
    }).collect();
    // the squad's blips: its living members in the world, not the NPCs the triggers or the test
    // tools spawned (the tutorial's terrorists showed as squad blips before #228)
    let members: Vec<&Player> = squad.0.iter().filter(|m| m.in_squad() && !m.dead && !m.absent && !m.stand_in).collect();
    // (the radar's scale, FUN_000b0550: see RADAR_UNITS)
    let scale = RADAR_UNITS / game.0.radar.max_range.max(1.0);
    for (part, mut vis, mut node, _text, _font, _color, img, art, background, border) in &mut parts {
        match *part {
            SquadPart::Blip(slot) => {
                let Some(m) = members.get(slot) else { show(&mut vis, false); continue };
                let rel = m.position - player.position;
                // (beyond the max-range the game pins the squad to the rim, FUN_000ae7c0 through
                // FUN_000b0ad0: here on the circle; within it a member shows only within the
                // player's reach, FUN_000b0670)
                let mut v = Vec2::new(rel.dot(right), rel.dot(fwd)) * scale;
                // (a member or a view heading that isn't finite has no place on the radar: the
                // blip is hidden, once saying whose, instead of a NaN `left` reaching bevy_ui's
                // border radius clamp, which panics: #349)
                if !v.is_finite() {
                    super::ui_guard::once(&format!("blip {slot}"), || format!(
                        "UI guard: radar blip {slot} ({}) has no place: its position {:?}, the player's {:?}, the camera's yaw {} and pitch {}: hidden (#349)",
                        unit_name(m), m.position, player.position, player.cam_yaw, player.cam_pitch));
                    show(&mut vis, false);
                    continue;
                }
                if v.length() > RADAR_UNITS {
                    v = v.normalize() * RADAR_UNITS;
                } else if radar_reach(&player, &game.0, m.position, game.0.radar.max_range.max(1.0)) <= 0.0 {
                    show(&mut vis, false);
                    continue;
                }
                show(&mut vis, true);
                pct("a radar blip", RADAR_CENTRE.0 + v.x - 2.0, RADAR_CENTRE.1 - v.y - 2.0, &mut node);
                // (selected for the Squad Command menu: 200 200 200, FUN_000c86d0)
                let want = if menu.selected(m.character) { SELECTED_GREY } else { SQUAD_GREEN };
                if let Some(mut c) = background.filter(|c| c.0 != want) {
                    c.0 = want;
                }
            }
            SquadPart::Selected(c) => {
                show(&mut vis, menu.selected(c) && member(c).is_some_and(|u| !u.dead));
            }
            SquadPart::Chevron(k) => {
                show(&mut vis, selected.is_some());
                if let Some((c, _)) = selected {
                    let (px, py) = PORTRAIT_CENTRE[c % PORTRAIT_CENTRE.len()];
                    let u = Vec2::new(px - RADAR_CENTRE.0, py - RADAR_CENTRE.1).normalize_or(Vec2::X);
                    let at = Vec2::new(px, py) - u * (CHEVRON_GAP[c % CHEVRON_GAP.len()] - 5.0 * k as f32);
                    pct("a selection chevron", at.x - 15.0, at.y - 15.0, &mut node);
                    let dir = if u.x.abs() > u.y.abs() { if u.x > 0.0 { 0 } else { 1 } } else if u.y < 0.0 { 2 } else { 3 };
                    // lit one after another toward the portrait, then all dim again; after a d-pad
                    // press, the game's fade (`press_alpha`)
                    let step = (app_now * 10.0) as usize % 4;
                    let lit = k < step;
                    if let Some(mut img) = img {
                        if img.image != gen.chevrons[dir] { img.image = gen.chevrons[dir].clone(); }
                        img.color = match press {
                            Some((_, level)) => CHEVRON_RED.with_alpha(press_alpha(level, k)),
                            None if lit => CHEVRON_RED,
                            None => CHEVRON_RED.darker(0.25).with_alpha(0.75),
                        };
                    }
                }
            }
            SquadPart::Icon(c, k) => {
                // (a living member in the world: the dead bit hides all three, tested at 0xc474f,
                // 0xc4862 and 0xc47c4; the speech icon while its voice line plays, the "!" while its
                // skill is on, the ring while it's scoped)
                let on = member(c).is_some_and(|u| !u.dead && match k {
                    0 => u.speaking > 0.0,
                    1 => u.skill.on,
                    _ => u.scope_level > 0,
                });
                show(&mut vis, on);
            }
            SquadPart::Portrait(c) => {
                if let (Some(mut img), Some(art), Some((face, skull, lit, red))) = (img, art, looks.get(c)) {
                    // (the face or the skull, whole, in the place's one box, PORTRAIT_BOX: the
                    // node's place is the table's, FACE_AT, set with the HUD, whatever it shows)
                    let own = match face {
                        Face::Other(h) => h.clone(),
                        _ => art.0.clone(),
                    };
                    show(&mut vis, skull.is_some() || matches!(face, Face::Own | Face::Other(..)));
                    // (red while its health flash is: the face through the tint program; then, if the
                    // member is selected for the Squad Command menu, in the selection's orange,
                    // 0xc4280, #319, which the flash's red gives way to)
                    let own = lit.clone().or_else(|| red.clone()).unwrap_or(own);
                    let (want, color) = match skull {
                        Some(s) => (s.clone(), SKULL_TINT),
                        None => (own, Color::WHITE),
                    };
                    if img.image != want { img.image = want; }
                    if img.rect.is_some() { img.rect = None; }
                    img.color = color;
                }
            }
            SquadPart::Notch(c) => {
                // (the game's skull sits on the terrain, no fill behind it: #351)
                show(&mut vis, looks.get(c).is_none_or(|(_, skull, _, _)| skull.is_none()));
            }
            SquadPart::Unknown(c) => {
                show(&mut vis, looks.get(c).is_some_and(|(face, skull, _, _)| matches!(face, Face::Unknown) && skull.is_none()));
            }
            SquadPart::ChannelFrame(c) => {
                // always drawn (the node is there when the texture is: 0xc3390 draws the frame
                // whenever its textures are bound, member or none, and take04's empty channels show
                // their outlines): white, or red while the slot's flash level is over 0.5
                // (0xc33df-0xc33ef). An empty slot's part isn't updated (0xc43e8), so it's white here
                // whatever level it was left at
                if let (Some(mut img), Some(frames)) = (img, &gen.frames[c]) {
                    let want = &frames[(member(c).is_some() && flashes.0[c].frame_red()) as usize];
                    if img.image != *want { img.image = want.clone(); }
                }
            }
            SquadPart::ChannelFill(c) => {
                // the health left in whole hundredths (FUN_000c32c0): the gradient's texels at or
                // above the empty byte (`portrait::fill_shows`), in the fill's colour pushed
                // toward white by the flash's whiteness (0xc3449)
                let Some(u) = member(c) else { show(&mut vis, false); continue };
                let empty = portrait::empty_byte(portrait::empty_fraction(u.health.max(0.0), u.max_health));
                let want = gen.fills[c].iter().find(|(level, _)| *level >= empty).map(|(_, h)| h.clone());
                show(&mut vis, want.is_some());
                if let (Some(mut img), Some(want)) = (img, want) {
                    if img.image != want { img.image = want; }
                    let [r, g, b] = portrait::pushed(portrait::FILL_RGB, flashes.0[c].whiteness());
                    let colour = Color::srgb_u8(r, g, b);
                    if img.color != colour { img.color = colour; }
                }
            }
            SquadPart::PlayerHealth => {
                let f = (player.health / player.max_health.max(1.0)).clamp(0.0, 1.0);
                // (health or its maximum not a number: an empty bar, once saying so, #349)
                let width = if gen.tutorial_frame && player.max_health >= 0.0 { bar_fill(player.health.clamp(0.0, player.max_health)) } else { bar_span().1 * f };
                node.width = super::ui_guard::percent("the player's health bar width", width / 6.4);
                // in the "full" flash's colour while it's tinted (`BarFlash`: a HEALTH POWER
                // walked over at full health)
                let want = if flash_tinted(flash.health) { gen.health_flash.clone() } else { gen.health_fill.clone() };
                if let (Some(mut img), Some(want)) = (img, want) {
                    if img.image != want {
                        img.image = want;
                    }
                }
            }
            // the stamina bar's value and its trail, as `update_stamina_bar` keeps them
            SquadPart::PlayerStamina => {
                node.width = super::ui_guard::percent("the stamina bar's width", bar_fill(stamina.value) / 6.4);
                show(&mut vis, stamina.value > 0.0);
            }
            SquadPart::StaminaTrail => {
                let (from, to) = (bar_fill(stamina.value), bar_fill(stamina.shown));
                show(&mut vis, to > from);
                node.left = super::ui_guard::percent("the stamina bar's trail", (BAR_X + from) / 6.4);
                node.width = super::ui_guard::percent("the stamina bar's trail", (to - from).max(0.0) / 6.4);
            }
            SquadPart::FrameMiddle => {
                // the middle takes up what the bars' length adds to (or takes from) the picture's
                node.width = super::ui_guard::percent("the health frame's middle", ((TB_MIDDLE.1 - TB_MIDDLE.0) as f32 + frame_stretch(player.max_health)).max(1.0) / 6.4);
            }
            SquadPart::FrameRight => {
                node.left = super::ui_guard::percent("the health frame's right end", (TB_AT.0 + (TB_RIGHT.0 - TB_ICONS.0) as f32 + frame_stretch(player.max_health)) / 6.4);
            }
            SquadPart::MeterBox => {
                show(&mut vis, meter);
                node.top = super::ui_guard::percent("the charge meter's box", (METER_BOX.1 + meter_shift) / 4.8);
                let want = HUD_BLUE.with_alpha(strength);
                if let Some(mut c) = border.filter(|c| c.0 != want) {
                    c.0 = want;
                }
            }
            SquadPart::MeterTick => {
                show(&mut vis, meter);
                node.top = super::ui_guard::percent("the charge meter's tick", (METER_TICK_Y + meter_shift) / 4.8);
                let want = METER_TICK.with_alpha(strength);
                if let Some(mut c) = background.filter(|c| c.0 != want) {
                    c.0 = want;
                }
            }
            SquadPart::MeterFill => {
                show(&mut vis, meter);
                let h = (METER_FILL.3 - METER_FILL.2) * level;
                node.top = super::ui_guard::percent("the charge meter's fill", (METER_FILL.3 - h + meter_shift) / 4.8);
                node.height = super::ui_guard::percent("the charge meter's fill", h / 4.8);
                let want = METER_ORANGE.with_alpha(METER_ORANGE.alpha() * strength);
                if let Some(mut c) = background.filter(|c| c.0 != want) {
                    c.0 = want;
                }
            }
        }
    }
}

// ---- the radar's objectives (#228): FUN_000ae580 -> FUN_000aece0, drawn by 0xb01b0 / 0xaf840 ----

/// One of the radar's contact records (the list at the radar's +0x3c, made by FUN_000aece0, aged
/// by FUN_000ae3f0, drawn by 0xb01b0): where (screen units from the radar's middle, whole numbers:
/// FUN_000b0550 casts them), its colour, its alpha byte, the time it has left and its scale.
struct Ping {
    x: f32,
    y: f32,
    rgb: [f32; 3],
    alpha: f32,
    life: f32,
    scale: f32,
}

/// An objective beyond the max-range this update (the list at +0x48, refilled by FUN_000aece0
/// each update): its marker's inner point and its point on the circle (screen units from the
/// middle), its colour and alpha byte. Drawn as two lines from the circle point, the corner, to
/// the inner point pushed out as far to each side (0xafaa0, record type 1; see RIM_DEPTH).
struct Rim {
    inner: Vec2,
    outer: Vec2,
    rgb: [f32; 3],
    alpha: f32,
}

/// The radar's objective dots and rim markers (#228) and the image they're drawn into, over the
/// radar (set up with the HUD, `setup_hud`; a default one where there's no radar).
#[derive(Resource, Default)]
struct RadarMarks {
    pings: Vec<Ping>,
    rims: Vec<Rim>,
    /// the objects seen in the last SEEN_TIME s (the radar's map at +0x78: FUN_000ae360,
    /// FUN_000ae300), by `radar::Contact::key`
    seen: HashMap<u32, f32>,
    /// time towards the radar's next update (one a game frame: `shots::TICK`)
    tick: f32,
    /// the overlay's image (128 x 128 units at OVERLAY_PX), and whether it holds anything
    image: Handle<Image>,
    drawn: bool,
    /// the dot texture h_ecea7a68: width, height and its alpha (the texels are white)
    dot: Option<(usize, usize, Vec<f32>)>,
    /// the hostiles the viewer knows of by its own sight (FUN_000ae470's FUN_000572a0 for the
    /// viewer: the controlled character's sensor keeps none, #197), each with how long it's been
    /// unseen: kept brain::FORGET s, as a contact is (`radar_knowledge`)
    viewer_known: HashMap<Who, f32>,
}

/// FUN_000ae470 with h_14be5318 off (as shipped): whether the radar shows a hostile, `who`: the
/// viewer knows of it (`RadarMarks::viewer_known`, from its own sight: `Sensor::scan` from the
/// controlled character, kept FORGET s unseen as a contact is) or a living squadmate does (one
/// with a squad record: the squad's members and the marines following, `Sensor::knows`; the
/// squad's broadcast tells them of each other's targets, play_brain.rs).
fn radar_knows(marks: &RadarMarks, squad: &Squad, who: Who) -> bool {
    marks.viewer_known.contains_key(&who)
        || squad.0.iter().any(|m| !m.dead && !m.absent && (m.in_squad() || m.brain.as_ref().is_some_and(|b| b.follows())) && m.sensor.knows(who))
}

/// The viewer's own knowledge for the radar (see `RadarMarks::viewer_known`): this frame's
/// sightings from the controlled character (none while it's dead) renewed, the rest a frame
/// older, the ones unseen brain::FORGET s or gone from the world dropped.
fn radar_knowledge(marks: &mut RadarMarks, player: &Player, squad: &Squad, dt: f32) {
    let sight = super::sight_list(std::iter::once(player).chain(squad.0.iter()), None);
    for t in marks.viewer_known.values_mut() {
        *t += dt;
    }
    if !player.dead && !player.absent {
        for (i, _) in player.sensor.scan(player, 0, &sight) {
            marks.viewer_known.insert(sight[i].who, 0.0);
        }
    }
    // (not of the player's side: another team, or No Allegiance's 7 in a deathmatch, #852)
    marks.viewer_known.retain(|w, t| *t < super::brain::FORGET && sight.iter().any(|s| s.who == *w && s.alive && !super::damage::same_side(s.team, player.team)));
}

/// FUN_000b0670 / FUN_000b0770: how much a character `at` shows on the radar by its distance
/// across from the player's character: its type's `radar-range` (type+0x2a0, eased toward
/// +0x2a4 by char+0x57c, taken as 0: its writers aren't traced beyond the character's set-up and
/// the radar's own reset), and none beyond; within it full but for the last 2 m, (reach - d) / 2.
/// A type with no `radar-range` shows to the radar's max-range.
pub(super) fn radar_reach(player: &Player, game: &Game, at: Vec3, max_range: f32) -> f32 {
    let reach = game.character_type(player.kind).and_then(|t| t.skill.as_ref()).map(|s| s.radar_range).filter(|&r| r > 0.0).unwrap_or(max_range);
    let d = Vec2::new(at.x - player.position.x, at.z - player.position.z).length();
    ((reach - d) * 0.5).clamp(0.0, 1.0)
}

/// FUN_000b0550: a world offset `rel` (from the viewer) on the radar, in screen units from its
/// middle (x right, y down), turned by the view (`fwd`, the demo's camera heading: the squad's
/// blips use the same) and scaled by `scale`; each cut to a whole number as the game's int casts do.
pub(super) fn radar_point(rel: Vec3, fwd: Vec3, scale: f32) -> Vec2 {
    let x = (rel.z * fwd.x - rel.x * fwd.z) * scale;
    let y = -(rel.x * fwd.x + rel.z * fwd.z) * scale;
    Vec2::new(x.trunc(), y.trunc())
}

/// The radar's objectives each frame (#228). The radar's update runs a game frame at a time
/// (`shots::TICK`: the records' count, and so how solid a dot looks, follows the game's 30 frames
/// a second whatever the demo's), cutscene or not (take03: the first waypoint's dot is whole the
/// frame the HUD comes back after the opening); a contact it hasn't seen gets its first record on
/// the frame it shows, as the game's update would in that frame:
///  * FUN_000ae300 ages the seen map and FUN_000ae3f0 the records: one whose life is out goes,
///    the others lose the frame's time and grow by PING_GROWTH a second;
///  * FUN_000ae580 / FUN_000aece0, for each objective contact (`radar::RadarContacts`: the
///    level's objects and the characters with 2, 3 or 7): a new record where it is when it's
///    within the max-range (FUN_000b0940: across, from the viewer), living PING_NEW_LIFE if it
///    wasn't seen in the last SEEN_TIME s (FUN_000ae360) and PING_LIFE if it was; one that's beyond
///    gets a rim marker (and, new, a record at its point on the circle). Yellow, the important
///    pickup green; its alpha 255, or BLINK_DIM on the off half of its blink (its time t above 0
///    and frac(t / 2) < 0.5).
/// The other characters (FUN_000ae7c0, for radar-contact 1 and 6): one within the max-range a
/// record as an objective's, coloured by its side (CHARACTER_FRIEND, CHARACTER_HOSTILE,
/// CHARACTER_NEUTRAL); the squad's own members are play_hud.rs's blips (`update_squad_hud`).
/// A hostile shows only once the viewer or a squadmate knows of it (FUN_000ae470, h_14be5318 off:
/// `radar_knows`), and every one only within the player's reach, fading over its edge
/// (FUN_000b0670, FUN_000b0770: `radar_reach`).
/// Then the records and markers are drawn into the overlay: each record a quad of the dot texture
/// 2 x its scale units across round its point, its alpha x min(life / PING_FADE, 1); each marker
/// an "L" with its corner on the circle (RIM_DEPTH, RIM_LINE). take07 shows the result: the new
/// waypoint's dot comes in full on its first frames (the new record's alpha was the blink's dim
/// one: set with time 2, t / 2 = 1 is on the off half), holds 1.1 s, is gone 0.8 s, then stays
/// (its records fading over their last 0.25 s); the old one goes over 0.2 s as its records run
/// out.
#[allow(clippy::too_many_arguments)]
fn update_radar_marks(time: Res<Time>, contacts: Res<super::triggers::radar::RadarContacts>, player: Res<Player>, squad: Res<Squad>,
                      game: Res<GameData>, mut marks: ResMut<RadarMarks>, mut images: ResMut<Assets<Image>>) {
    if marks.image == Handle::default() {
        return;
    }
    let dt = frame_dt(&time);
    let max_range = game.0.radar.max_range.max(1.0);
    let scale = RADAR_UNITS / max_range;
    let fwd = Vec3::new(-player.cam_yaw.sin(), 0.0, -player.cam_yaw.cos());
    let viewer = player.position;
    // the other characters FUN_000ae7c0 makes records of (see the notes above): each one's key in
    // the seen map (a trigger copy's name, else its NPC number, top bits set apart from the
    // objectives'), where it is and its colour
    // (the viewer's own knowledge, this frame's sight in it, FUN_000ae470)
    radar_knowledge(&mut marks, &player, &squad, dt);
    let characters: Vec<(u32, Vec3, [f32; 3], f32)> = squad.0.iter().enumerate()
        .filter(|(_, u)| !u.dead && !u.absent && !u.stand_in && !u.in_squad() && matches!(u.radar_contact, 1 | 6))
        .filter_map(|(k, u)| {
            let rel = Vec3::new(u.position.x - viewer.x, 0.0, u.position.z - viewer.z);
            // (FUN_000b0940: one beyond the range makes no record)
            if rel.length() >= max_range {
                return None;
            }
            // FUN_000b0670: within the player's reach; FUN_000b0770: fading over its last 2 m
            let show = radar_reach(&player, &game.0, u.position, max_range);
            if show <= 0.0 {
                return None;
            }
            let boss = usize::from(u.radar_contact == 6);
            // FUN_0004b960 (friends: the same team, one not hostile to itself), else FUN_000a8520
            // (the viewer's team hostile to its); a hostile only once the viewer or a squadmate
            // knows of it (FUN_000ae580 -> FUN_000ae470)
            let rgb = if u.team == player.team && !super::damage::hostile(u.team, u.team) {
                CHARACTER_FRIEND[boss]
            } else if super::damage::hostile(player.team, u.team) {
                if !radar_knows(&marks, &squad, u.who()) {
                    return None;
                }
                CHARACTER_HOSTILE[boss]
            } else {
                CHARACTER_NEUTRAL
            };
            let key = match (u.trigger_name, u.npc.as_ref()) {
                (0, Some(n)) => 0x4000_0000 | n.id,
                (0, None) => 0x2000_0000 | k as u32,
                (name, _) => 0x8000_0000 | name,
            };
            Some((key, rel, rgb, 255.0 * show))
        }).collect();
    // a contact's record for FUN_000aece0: where (pulled onto the circle beyond the range), its
    // colour and alpha (the blink), whether it's within the range
    let record = |c: &super::triggers::radar::Contact| {
        let rel = Vec3::new(c.at.x - viewer.x, 0.0, c.at.z - viewer.z);
        let inside = rel.length() < max_range;
        let rgb = if c.contact == 7 { PICKUP_GREEN } else { OBJECTIVE_YELLOW };
        let half = 0.5 * c.time;
        let alpha = if half > 0.0 && half.fract() < 0.5 { BLINK_DIM } else { 255.0 };
        // FUN_000b0940 pulls one beyond the range onto the circle
        let on_circle = if inside { rel } else { rel.normalize_or_zero() * max_range };
        (rel, on_circle, inside, rgb, alpha)
    };
    // a contact the radar hasn't seen lately gets its record on the frame it first shows (the
    // game's radar update runs every game frame, the frame a radar-trigger sets it too: take07's
    // new waypoint, set with time 2, starts on the blink's off half and its first record is dim)
    for c in &contacts.0 {
        if marks.seen.contains_key(&c.key) {
            continue;
        }
        marks.seen.insert(c.key, SEEN_TIME);
        let (_, on_circle, _, rgb, alpha) = record(c);
        let p = radar_point(on_circle, fwd, scale);
        marks.pings.push(Ping { x: p.x, y: p.y, rgb, alpha, life: PING_NEW_LIFE, scale: 1.0 });
    }
    for &(key, rel, rgb, alpha) in &characters {
        if marks.seen.insert(key, SEEN_TIME).is_none() {
            let p = radar_point(rel, fwd, scale);
            marks.pings.push(Ping { x: p.x, y: p.y, rgb, alpha, life: PING_NEW_LIFE, scale: 1.0 });
        }
    }
    marks.tick += dt;
    while marks.tick >= super::shots::TICK {
        marks.tick -= super::shots::TICK;
        let step = super::shots::TICK;
        // FUN_000ae300: kept while its time is above the frame's
        marks.seen.retain(|_, t| { let keep = *t > step; *t -= step; keep });
        // FUN_000ae3f0: kept while its life is above the frame's; it grows meanwhile
        marks.pings.retain_mut(|p| {
            let keep = p.life > step;
            p.life -= step;
            p.scale += step * PING_GROWTH;
            keep
        });
        marks.rims.clear();
        for c in &contacts.0 {
            // FUN_000ae360: seen lately (its time set back to SEEN_TIME), or new again
            let new = marks.seen.insert(c.key, SEEN_TIME).is_none();
            let (rel, on_circle, inside, rgb, alpha) = record(c);
            if inside || new {
                let p = radar_point(on_circle, fwd, scale);
                marks.pings.push(Ping { x: p.x, y: p.y, rgb, alpha, life: if new { PING_NEW_LIFE } else { PING_LIFE }, scale: 1.0 });
            }
            if !inside {
                // FUN_000b0ad0: the inner point RIM_DEPTH units in along the way to it
                let inner = on_circle - rel.normalize_or_zero() * (RIM_DEPTH / scale);
                marks.rims.push(Rim { inner: radar_point(inner, fwd, scale), outer: radar_point(on_circle, fwd, scale), rgb, alpha });
            }
        }
        // FUN_000ae7c0: the other characters within the range (FUN_000ae360 as for the objectives)
        for &(key, rel, rgb, alpha) in &characters {
            let new = marks.seen.insert(key, SEEN_TIME).is_none();
            let p = radar_point(rel, fwd, scale);
            marks.pings.push(Ping { x: p.x, y: p.y, rgb, alpha, life: if new { PING_NEW_LIFE } else { PING_LIFE }, scale: 1.0 });
        }
    }
    // the overlay: nothing to draw and nothing drawn before, the image is left alone
    if marks.pings.is_empty() && marks.rims.is_empty() && !marks.drawn {
        return;
    }
    let n = 128 * OVERLAY_PX;
    let mut px = vec![[0.0f32; 4]; n * n];
    for p in &marks.pings {
        let a = p.alpha / 255.0 * (p.life / PING_FADE).min(1.0);
        let s = 1.0 * p.scale;
        draw_dot(&mut px, n, marks.dot.as_ref(), 64.0 + p.x, 64.0 + p.y, s, p.rgb, a);
    }
    for r in &marks.rims {
        // (0xafaa0: the corner A on the circle, its arms to B pushed out to each side, square to
        // A-B by as much)
        let d = r.inner - r.outer;
        let side = Vec2::new(-d.y, d.x);
        let corner = Vec2::splat(64.0) + r.outer;
        for end in [r.inner + side, r.inner - side] {
            draw_line(&mut px, n, corner, Vec2::splat(64.0) + end, RIM_LINE, r.rgb, r.alpha / 255.0);
        }
    }
    marks.drawn = !marks.pings.is_empty() || !marks.rims.is_empty();
    if let Some(image) = images.get_mut(&marks.image) {
        image.data = Some(px.iter().flat_map(|p| [p[0], p[1], p[2], p[3]].map(|v| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8)).collect());
    }
}

/// One of the radar's records drawn into the overlay `px` (n x n, OVERLAY_PX a screen unit, straight
/// alpha): a quad `s` units each way round (`cx`, `cy`) (screen units from the radar's top left) of
/// the dot texture `dot` (its alpha, sampled bilinearly; a plain square without it), in `rgb` at
/// alpha `a`, laid over what's there (0xb01b0 draws them in the list's order, the newest last).
#[allow(clippy::too_many_arguments)]
fn draw_dot(px: &mut [[f32; 4]], n: usize, dot: Option<&(usize, usize, Vec<f32>)>, cx: f32, cy: f32, s: f32, rgb: [f32; 3], a: f32) {
    if a <= 0.0 || s <= 0.0 {
        return;
    }
    let k = OVERLAY_PX as f32;
    let (x0, x1, y0, y1) = ((cx - s) * k, (cx + s) * k, (cy - s) * k, (cy + s) * k);
    let (lo_x, hi_x) = (x0.floor().max(0.0) as usize, (x1.ceil().max(0.0) as usize).min(n));
    let (lo_y, hi_y) = (y0.floor().max(0.0) as usize, (y1.ceil().max(0.0) as usize).min(n));
    for y in lo_y..hi_y {
        for x in lo_x..hi_x {
            let (u, v) = ((x as f32 + 0.5 - x0) / (x1 - x0), (y as f32 + 0.5 - y0) / (y1 - y0));
            if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) {
                continue;
            }
            let t = match dot {
                Some((w, h, alpha)) => {
                    // bilinear, texel centres at (i + 0.5) / w, clamped at the edges
                    let fx = (u * *w as f32 - 0.5).clamp(0.0, (*w - 1) as f32);
                    let fy = (v * *h as f32 - 0.5).clamp(0.0, (*h - 1) as f32);
                    let (ix, iy) = (fx.floor() as usize, fy.floor() as usize);
                    let (jx, jy) = ((ix + 1).min(*w - 1), (iy + 1).min(*h - 1));
                    let (tx, ty) = (fx - ix as f32, fy - iy as f32);
                    let at = |x: usize, y: usize| alpha[y * *w + x];
                    (at(ix, iy) * (1.0 - tx) + at(jx, iy) * tx) * (1.0 - ty) + (at(ix, jy) * (1.0 - tx) + at(jx, jy) * tx) * ty
                }
                None => 1.0,
            };
            blend(&mut px[y * n + x], rgb, a * t);
        }
    }
}

/// A rim marker's line, `width` screen units wide (the game draws them as a line list, 0xaf8d6),
/// from `from` to `to` (screen units from the radar's top left) into the overlay, edges smoothed.
#[allow(clippy::too_many_arguments)]
fn draw_line(px: &mut [[f32; 4]], n: usize, from: Vec2, to: Vec2, width: f32, rgb: [f32; 3], a: f32) {
    let k = OVERLAY_PX as f32;
    let (p0, p1) = (from * k, to * k);
    let half = 0.5 * width * k;
    let (lo, hi) = (p0.min(p1) - Vec2::splat(half + 1.0), p0.max(p1) + Vec2::splat(half + 1.0));
    let along = p1 - p0;
    let len2 = along.length_squared().max(1e-6);
    for y in (lo.y.max(0.0) as usize)..(hi.y.max(0.0) as usize).min(n) {
        for x in (lo.x.max(0.0) as usize)..(hi.x.max(0.0) as usize).min(n) {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let t = ((p - p0).dot(along) / len2).clamp(0.0, 1.0);
            let d = p.distance(p0 + along * t);
            let cover = (half + 0.5 - d).clamp(0.0, 1.0);
            if cover > 0.0 {
                blend(&mut px[y * n + x], rgb, a * cover);
            }
        }
    }
}

/// `rgb` at alpha `a` laid over the overlay's pixel `dst` (straight alpha both).
fn blend(dst: &mut [f32; 4], rgb: [f32; 3], a: f32) {
    let a = a.clamp(0.0, 1.0);
    if a <= 0.0 {
        return;
    }
    let out = a + dst[3] * (1.0 - a);
    for c in 0..3 {
        dst[c] = (rgb[c] * a + dst[c] * dst[3] * (1.0 - a)) / out;
    }
    dst[3] = out;
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::brain::Mode;

    /// The HUD is off when `BF_NO_HUD` is set or the HUD setting is OFF, and the hook wins over a
    /// setting that says on (#510); the level's answer starts as "on" (`HudOff`'s default), so
    /// something that runs before any level has begun draws.
    #[test]
    fn the_hud_is_off_by_the_hook_or_the_setting() {
        assert!(!hud_is_off(false, true), "no hook, setting ON: drawn");
        assert!(hud_is_off(false, false), "the setting OFF");
        assert!(hud_is_off(true, true), "the hook wins over a setting that says ON");
        assert!(hud_is_off(true, false), "both");
        assert_eq!(HudOff::default(), HudOff(false));
    }

    /// The chevrons' clock is the app clock itself until a menu holds the HUD (#40's review: it ran on
    /// under the pause menu), then it stands where it was and carries on from there, the paused time
    /// gone from it for good.
    #[test]
    fn the_chevrons_clock_stands_while_the_hud_is_held() {
        let mut c = AppClock::default();
        assert_eq!(c.now(10.0, false), 10.0, "the first frame: the app clock");
        assert_eq!(c.now(10.5, false), 10.5, "running: the app clock");
        // held for 2 s of the app clock: it stands at 10.5
        assert_eq!(c.now(11.0, true), 10.5);
        assert_eq!(c.now(12.5, true), 10.5);
        // and goes on from there, not from 12.5
        assert!((c.now(13.0, false) - 11.0).abs() < 1e-6);
        assert!((c.now(14.0, false) - 12.0).abs() < 1e-6);
    }

    /// Each notch fill is the one beside its own character's portrait box (#351: both tables are by
    /// character, so a death hides its own fill and no other).
    #[test]
    fn notches_are_by_character() {
        let centre = |(x0, y0, x1, y1): (f32, f32, f32, f32)| ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        for (i, &n) in NOTCHES.iter().enumerate() {
            let (nx, ny) = centre(n);
            let near = |k: usize| {
                let (px, py) = (FACE_AT[k].0 + PORTRAIT_BOX / 2.0, FACE_AT[k].1 + PORTRAIT_BOX / 2.0);
                (nx - px).hypot(ny - py)
            };
            let nearest = (0..4).min_by(|&a, &b| near(a).total_cmp(&near(b))).unwrap();
            assert_eq!(nearest, i, "notch {i}");
        }
    }

    /// The tab's icon by command mode (0xc3f80's jump table): FOLLOW's green arrows 16 x 8, GUARD's
    /// bars 8 x 16, WINGMAN's ring and MOVE_OUT's arrow 16 x 16; FORMATION and FREEWILL none.
    #[test]
    fn tab_icons_by_mode() {
        assert_eq!(tab_icon(Mode::Follow), Some((0xEEAA_5549, 16.0, 8.0)));
        assert_eq!(tab_icon(Mode::Guard), Some((0xFA29_B7A4, 8.0, 16.0)));
        assert_eq!(tab_icon(Mode::Wingman), Some((0xF672_2366, 16.0, 16.0)));
        assert_eq!(tab_icon(Mode::MoveOut), Some((0xEED3_270A, 16.0, 16.0)));
        assert_eq!(tab_icon(Mode::Formation), None);
        assert_eq!(tab_icon(Mode::Freewill), None);
    }

    /// The count text by the gun's kind (FUN_000cbdd0, #408): a magazine prop gives "clip /
    /// reserve", an ammo-regen "clip Regen" (it wins over the prop), neither the clip alone (the
    /// iKhan-GPL's "16" in todo/55 take01, "3" and "0" in take02) and a clip of -1 nothing.
    #[test]
    fn the_count_text_follows_the_guns_kind() {
        assert_eq!(ammo_text(0.0, 0x0BFD_E1E8, 24, 50, "Regen"), "24 / 50");
        assert_eq!(ammo_text(0.0, 0x0BFD_E1E8, 0, 0, "Regen"), "0 / 0");
        assert_eq!(ammo_text(1.25, 0, 99, 0, "Regen"), "99 Regen");
        assert_eq!(ammo_text(1.0, 0x0BFD_E1E8, 7, 3, "Regen"), "7 Regen");
        assert_eq!(ammo_text(0.0, 0, 16, 0, "Regen"), "16");
        assert_eq!(ammo_text(0.0, 0, 3, 0, "Regen"), "3");
        assert_eq!(ammo_text(0.0, 0, 0, 0, "Regen"), "0");
        assert_eq!(ammo_text(0.0, 0, -1, 0, "Regen"), "");
    }

    /// The game's frame: 30 a second (todo/55 take02's red lasts 7-8 frames of it).
    const GAME_DT: f32 = 1.0 / 30.0;

    /// Runs `frames` frames of the row's update with the clip at `clip` of `size` (a gun there),
    /// from `timer`; whether the panel is red (the timer above 1.75) after each.
    fn run_blink(timer: &mut f32, clip: i64, size: i64, frames: usize) -> Vec<bool> {
        (0..frames).map(|_| {
            *timer = blink_step(*timer, Some(clip as f64 / size as f64), GAME_DT);
            *timer > BLINK_RED_ABOVE
        }).collect()
    }

    /// The runs of red frames in `red`: (the frame each starts at, its length).
    fn red_runs(red: &[bool]) -> Vec<(usize, usize)> {
        let mut out: Vec<(usize, usize)> = Vec::new();
        for (i, &r) in red.iter().enumerate() {
            match (r, i > 0 && red[i - 1]) {
                (true, false) => out.push((i, 1)),
                (true, true) => out.last_mut().unwrap().1 += 1,
                _ => {}
            }
        }
        out
    }

    /// With 0 in the clip the panel is red every frame; above a fifth of the clip's size (0.2
    /// itself still blinks) it is never red; the clip refilled past a fifth ends the red on that
    /// frame (todo/55 take02: red steady from 5.867 s at 0, none at 4 or more of 16 and on a full
    /// clip).
    #[test]
    fn the_panel_is_steady_red_at_0_and_never_above_a_fifth() {
        let mut t = 0.0;
        assert!(run_blink(&mut t, 0, 16, 200).iter().all(|&r| r));
        assert_eq!(run_blink(&mut t, 4, 16, 1), [false], "a quarter: cleared at once");
        assert!(run_blink(&mut t, 4, 16, 200).iter().all(|&r| !r));
        let mut t = 0.0;
        assert!(run_blink(&mut t, 16, 16, 200).iter().all(|&r| !r));
        assert!(run_blink(&mut t, 40, 100, 200).iter().all(|&r| !r));
        // an infinite clip is -1 over -1: a share of 1
        assert!(run_blink(&mut t, -1, -1, 200).iter().all(|&r| !r));
    }

    /// A fifth of the clip or less blinks once every 2.0 s, a tenth or less once a second; each
    /// red 7 frames of 30 a second (0.233 s). In single precision the 2.0 s cycle is 61 frames,
    /// 2.033 s, and the 1.0 s one 31: take02 has its reds at 1.767 and 3.800 s with 3 and 2 of 16
    /// (2.033 s apart). Over 100 clips: 20 and 11 are the fifth's, 10 and 1 the tenth's (the Ion
    /// Beamer's, takes 07 and 08 of #56).
    #[test]
    fn the_blink_is_every_two_seconds_to_a_fifth_and_every_second_to_a_tenth() {
        for (clip, size, period) in [(3, 16, 61), (2, 16, 61), (20, 100, 61), (11, 100, 61), (1, 16, 31), (10, 100, 31), (1, 100, 31)] {
            let mut t = 0.0;
            let red = run_blink(&mut t, clip, size, 400);
            let runs = red_runs(&red);
            assert!(runs.len() >= 6, "{clip} of {size}: {runs:?}");
            for r in &runs {
                assert_eq!(r.1, 7, "{clip} of {size}: a red of 7 frames");
            }
            for pair in runs.windows(2) {
                assert_eq!(pair[1].0 - pair[0].0, period, "{clip} of {size}: starts {} and {} frames", pair[0].0, pair[1].0);
            }
        }
    }

    /// Todo/55 take02's sequence: 3 of 16, red from the first frame; the clip at 1 (4.8 s: red
    /// again within a second), 0 (5.85 s: steady from the next frame); the poke to 2 (12.57 s) ends
    /// the steady red a quarter second on, and the drop to 1 (14.18 s), 1.6 s later, starts a red at
    /// once, the timer being low by then.
    #[test]
    fn take02s_clip_sequence() {
        let mut t = 0.0;
        let mut run = |clip: i64, frames: usize| run_blink(&mut t, clip, 16, frames);
        assert!(run(3, 90)[0], "red from the first frame");
        let to_one = run(1, 40);
        assert!(to_one.iter().position(|&r| r).is_some_and(|p| p <= 31), "the clip at 1 blinks within a second");
        assert!(run(0, 30).iter().all(|&r| r), "steady at 0");
        let after_poke = run(2, 48);
        assert_eq!(after_poke.iter().position(|&r| !r), Some(6), "the steady red runs on 7 frames in all, a quarter second");
        assert!(run(1, 10)[0], "the drop to 1 is red at once");
    }

    /// A row with no gun (between a weapon pickup's release and its grab) takes no share: its
    /// timer only runs down, and a red timer stays red for the rest of its quarter second.
    #[test]
    fn a_row_with_no_gun_only_runs_down() {
        let mut t = BLINK_CYCLE;
        let mut reds = 0;
        for _ in 0..30 {
            t = blink_step(t, None, GAME_DT);
            reds += (t > BLINK_RED_ABOVE) as usize;
        }
        assert_eq!(reds, 7, "the quarter second above 1.75");
        assert!(t > 0.9 && t < 1.1, "a second on");
        // and a timer already at 0 stays there
        assert_eq!(blink_step(0.0, None, GAME_DT), 0.0);
    }

    /// A new icon flashes for 1 / 1.5 s (the first one too); the same icon doesn't; an empty slot
    /// keeps the state.
    #[test]
    fn a_new_icon_flashes() {
        let dt = 0.125;
        let mut s = (None, None);
        tab_step(&mut s, Some(TAB_FOLLOW), dt);
        assert_eq!(s.0, Some(TAB_FOLLOW));
        assert_eq!(s.1, Some(TAB_FLASH_RATE * dt));
        let mut frames = 1;
        while s.1.is_some() {
            tab_step(&mut s, Some(TAB_FOLLOW), dt);
            frames += 1;
        }
        assert_eq!(frames, 6, "past 1 in its sixth eighth of a second: 0.67 s");
        tab_step(&mut s, None, dt);
        assert_eq!(s, (Some(TAB_FOLLOW), None));
        tab_step(&mut s, Some(TAB_GUARD), dt);
        assert!(s.0 == Some(TAB_GUARD) && s.1.is_some());
    }

    /// The flash's copy (0xc4130): the icon's size and place at the start, whole till 2 (1 - t)^2
    /// falls under 1 (t 0.29), 2.8 times the icon and gone at the end, shifted up and left by 1.8
    /// (s - 1) x s.
    #[test]
    fn the_flash_grows_and_fades() {
        assert_eq!(tab_flash(0.0), (1.0, 0.0, 1.0));
        let (_, _, a) = tab_flash(0.29);
        assert_eq!(a, 1.0);
        let (s, off, a) = tab_flash(0.5);
        assert!((s - 1.9).abs() < 1e-6 && (a - 0.5).abs() < 1e-6 && (off + 1.8 * 0.9 * 1.9).abs() < 1e-5);
        let (s, off, a) = tab_flash(1.0);
        assert!((s - 2.8).abs() < 1e-6 && a == 0.0 && (off + 1.8 * 1.8 * 2.8).abs() < 1e-5);
    }

    /// #969: "switch to %s." is the use prompt widget's own line (FUN_000aa600, its update 0xaa130): hidden while anything
    /// is in reach (a target nobody can use too), and lowered as the prompt is, 20 for the skill's name, 40 for the first
    /// hint line, 60 for both, none for the second line. The skill's name doesn't move for it, but for the hint lines alone.
    #[test]
    fn the_switch_hint_is_the_use_prompt_widgets_line() {
        use bevy::ecs::system::RunSystemOnce;
        use super::super::triggers::hints::HintLines;
        use super::super::weapon_pickups::tests::{armed, held};
        /// The skill's name's string id in this test.
        const SKILL: u32 = 0x969;
        let mut game = Game::empty(default());
        game.strings.insert(SKILL, "Berserker".into());
        let mut other = held(1, false);
        other.def.label = "Confed LZR-50".into();
        let mut world = World::new();
        world.insert_resource(GameData(game));
        world.insert_resource(armed(vec![held(1, false), other], 0));
        world.insert_resource(super::super::ammo::Reserve::default());
        world.insert_resource(super::super::ammo::SwitchHint(true));
        world.init_resource::<super::super::ammo::HeldName>();
        world.init_resource::<HintLines>();
        world.init_resource::<super::super::UsePanel>();
        world.init_resource::<Assets<Image>>();
        world.init_resource::<HudImages>();
        world.init_resource::<StaminaBar>();
        world.init_resource::<super::super::reticle::Reticle>();
        world.init_resource::<AmmoBlink>();
        world.init_resource::<HudGen>();
        world.resource_mut::<StaminaBar>().label = SKILL;
        let hint = world.spawn((game_text("", SWITCH_HINT_X, SWITCH_HINT_TOP, SWITCH_HINT_CAP, MESSAGE_BLUE, Align::Left), Part::SwitchHint,
                                Visibility::Hidden)).id();
        let name = world.spawn((game_text("", LABEL_X, LABEL_TOP, LABEL_CAP, MESSAGE_BLUE, Align::Left), Part::SkillLabel, Visibility::Hidden)).id();
        // one frame of the HUD, with the skill's name showing or not, these hint lines up and something in reach or not: the
        // top of each of the two texts' lines while it is drawn
        let mut frame = |label: bool, lines: [bool; 2], reach: bool| {
            world.resource_mut::<StaminaBar>().label_alpha = if label { 1.0 } else { 0.0 };
            world.resource_mut::<HintLines>().0 = lines;
            world.resource_mut::<super::super::UsePanel>().target = reach.then_some(Vec3::ZERO);
            world.run_system_once(update_hud_widgets).expect("update_hud_widgets");
            let top = |e: Entity| (world.get::<Visibility>(e) == Some(&Visibility::Inherited)).then(|| world.get::<GameText>(e).unwrap().y);
            (top(hint), top(name))
        };
        let hint_at = |drop: f32| Some(SWITCH_HINT_TOP + drop);
        let name_at = |drop: f32| Some(LABEL_TOP + drop);
        // alone, where it was
        assert_eq!(frame(false, [false, false], false), (hint_at(0.0), None));
        // something in reach: its line alone (play_hints.rs draws it), and the hint back when it goes
        assert_eq!(frame(false, [false, false], true), (None, None));
        assert_eq!(frame(false, [false, false], false), (hint_at(0.0), None));
        // the skill's name up: the hint under it, the name where it is
        assert_eq!(frame(true, [false, false], false), (hint_at(20.0), name_at(0.0)));
        assert_eq!(frame(true, [false, false], true), (None, name_at(0.0)));
        // the hint lines
        assert_eq!(frame(false, [true, false], false), (hint_at(40.0), None));
        assert_eq!(frame(false, [false, true], false), (hint_at(0.0), None));
        assert_eq!(frame(true, [true, false], false), (hint_at(60.0), name_at(20.0)));
        assert_eq!(frame(true, [true, true], false), (hint_at(60.0), name_at(40.0)));
        assert_eq!(frame(true, [false, true], false), (hint_at(20.0), name_at(20.0)));
    }

    /// #938: at a character's start both rows show with their names and counts, the other gun's fading out over the last
    /// half second of the list's 2 s and the held gun's name a second after it; with no start the held row shows alone,
    /// unnamed, and a switch's list is both rows whole, as before. An empty slot's stand-in has no row in a start's list.
    #[test]
    fn a_starts_list_fades_the_other_row_and_keeps_the_held_name() {
        use bevy::ecs::system::RunSystemOnce;
        use super::super::weapon_pickups::tests::{armed, held};
        let mut world = World::new();
        world.insert_resource(GameData(Game::empty(default())));
        let mut other = held(1, false);
        other.def.label = "Confed LZR-50".into();
        world.insert_resource(armed(vec![held(1, false), other], 0));
        world.insert_resource(super::super::ammo::Reserve::default());
        world.insert_resource(super::super::ammo::SwitchHint::default());
        world.init_resource::<super::super::ammo::HeldName>();
        world.init_resource::<super::super::triggers::hints::HintLines>();
        world.init_resource::<super::super::UsePanel>();
        world.init_resource::<Assets<Image>>();
        world.init_resource::<HudImages>();
        world.init_resource::<StaminaBar>();
        world.init_resource::<super::super::reticle::Reticle>();
        world.init_resource::<AmmoBlink>();
        world.init_resource::<HudGen>();
        world.resource_mut::<HudGen>().panel = Some([default(), default()]);
        // each row's panel sprite, name and count
        let rows = [0, 1].map(|r| {
            let text = || game_text("", LABEL_X, LABEL_TOP, LABEL_CAP, MESSAGE_BLUE, Align::Left);
            [world.spawn((ImageNode::default(), Part::Panel(r), Visibility::Hidden)).id(),
             world.spawn((text(), Part::Name(r), Visibility::Hidden)).id(),
             world.spawn((text(), Part::Ammo(r), Visibility::Hidden)).id()]
        });
        // one frame with these times left: per row, the alpha of its panel, name and count, None where not drawn
        let frame = |world: &mut World, start: f32, switch: f32| {
            let mut p = world.resource_mut::<super::super::Player>();
            (p.panel_left, p.hud_list) = (start, switch);
            world.run_system_once(update_hud_widgets).expect("update_hud_widgets");
            rows.map(|[panel, name, count]| {
                let shown = |e: Entity| world.get::<Visibility>(e) == Some(&Visibility::Inherited);
                let text = |e: Entity| shown(e).then(|| world.get::<GameText>(e).unwrap().color.alpha());
                (shown(panel).then(|| world.get::<ImageNode>(panel).unwrap().color.alpha()), text(name), text(count))
            })
        };
        let all = |a: f32| (Some(a), Some(a), Some(a));
        let unnamed = (Some(1.0), None, Some(1.0));
        let none = (None, None, None);
        let cut = super::super::weapon_panel::NAME_TIME;
        assert_eq!(frame(&mut world, cut, 0.0), [all(1.0), all(1.0)], "at the cut");
        assert_eq!(frame(&mut world, 1.25, 0.0), [all(1.0), all(0.25)], "the list half faded");
        assert_eq!(frame(&mut world, 1.0, 0.0), [all(1.0), none], "the list gone, the name still up");
        assert_eq!(frame(&mut world, 0.25, 0.0), [(Some(1.0), Some(0.25), Some(1.0)), none], "the name half faded");
        assert_eq!(frame(&mut world, 0.0, 0.0), [unnamed, none], "over");
        assert_eq!(frame(&mut world, 0.0, 1.0), [all(1.0), all(1.0)], "a switch's list");
        world.insert_resource(armed(vec![held(1, false), held(1, true)], 0));
        assert_eq!(frame(&mut world, cut, 0.0), [all(1.0), none], "no row for an empty slot");
    }
}

