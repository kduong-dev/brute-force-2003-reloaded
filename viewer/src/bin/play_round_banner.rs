//! Squad deathmatch's round banner (#800): the band across the middle of the screen that says who
//! won the round (or the match, or that time is up) through the 4 s intermission. The game's
//! `sdm-round-menu` (game-options h_0ae93fa4: one static text, item h_e47cca70, 640 x 70 at
//! (0, 200), style h_057f15c7) opened by the squad deathmatch mode as a round ends (FUN_00088840 for
//! a round, FUN_00088770 for the match's end) and closed by its countdown (FUN_000888f0). Its text is
//! set once as it opens (FUN_000fa6f0, from the in-game controller's dispatch 0xfa9f0), replacing the
//! menu's own "%s WINS" (h_0217e8de, never shown):
//!
//!  * the first line (FUN_00088e90) through towupper (FUN_002eaddd: a-z only): "TIME IS UP"
//!    (h_1d8adad8) at the time limit; else for a tie "TIE ROUND" (h_e46cbcb8) when a team has reached
//!    the score limit (FUN_00088b40) and "TIE GAME" (h_e7d360fc) when not (the code's labels really
//!    are that way round: #800 take07, take08); else the winner's squad name;
//!  * with a winner (not after TIME IS UP or a tie), " [1]" / " [2]" (0x40cc78 / 0x40cc84) for team
//!    0 / 1 when both teams play the same squad, then a new line and "WINS THE GAME" (h_f2b1653e) when
//!    a team has reached the score limit, else "WINS THE ROUND" (h_e2f1146b).
//!
//! Drawn from the menu data as the end screen's static texts are (play_endmenu.rs `text_item`: the
//! heading font, the style's alignment, a line every 36 units, the style's black edge as the
//! shadow one unit down and right), but in the style's **color-normal** (215 236 251, the takes'
//! letters: #800 spec §2.2), not the disabled colour Reloaded's other static texts take, and with
//! the band (the style's fill, 153 209 251 at alpha 100) the whole window's width at the menu's y,
//! as the screen fade spans it (the game's picture is the band's width; a wide window's sides are
//! Reloaded's). Over the world and the HUD, under the screen fade (`BANNER_Z`); it opens and closes
//! in one frame (no animation-id on the item; every one of the takes' 13 banners).

use bf_viewer::bf::character::Game;
use bf_viewer::bf::menus::MenuStyle;

use super::mission::endmenu;
use super::*;

/// The banner's menu: game-options' `sdm-round-menu` (h_0ae93fa4, game-options-en.xml line 4023).
const MENU: u32 = 0x0AE9_3FA4;
/// Its one item, the static text h_e47cca70: 640 x 70 at (0, 200) of the 640 x 480 screen, style
/// h_057f15c7 (color-normal 215 236 251, fill 153 209 251 100, edge 0 0 0, heading 24, alignment
/// 2 / 2).
const ITEM: u32 = 0xE47C_CA70;
/// "TIME IS UP": the first line once the time limit is reached (FUN_00088e90).
const TIME_IS_UP: u32 = 0x1D8A_DAD8;
/// "TIE ROUND": a tie with a team at the score limit (FUN_00088e90; #800 take08).
const TIE_ROUND: u32 = 0xE46C_BCB8;
/// "TIE GAME": a tie in the middle of a match (FUN_00088e90; #800 take07).
const TIE_GAME: u32 = 0xE7D3_60FC;
/// "WINS THE GAME": the second line when a team has reached the score limit (FUN_000fa6f0 by
/// FUN_00088b40; #800 take06).
const WINS_THE_GAME: u32 = 0xF2B1_653E;
/// "WINS THE ROUND": the second line otherwise (FUN_000fa6f0; #800 take01).
const WINS_THE_ROUND: u32 = 0xE2F1_146B;
/// What follows the winner's name when both teams play the same squad, by team (FUN_000fa6f0's
/// L" [1]" at 0x40cc78 and L" [2]" at 0x40cc84; the takes' `BRUTE FORCE [1]`, `BRUTE FORCE [2]`).
const TEAM_MARKS: [&str; 2] = [" [1]", " [2]"];
/// The banner's place in the UI's order: over the HUD (its roots are at 0-4: the radar, the Squad
/// Command menu, the title card) and the letterbox's bars (10), under the screen fade
/// (play_mission.rs FADE_Z 15), which goes over it (#800 t09 f800: the HUD under the band is
/// tinted by it; the match end's fade darkens everything).
const BANNER_Z: i32 = 12;
/// The power the game's alpha is raised to for Reloaded's blend, which is in linear light where the
/// console blends the stored sRGB values: the HUD's (play_hud_fade.rs `BLEND_POWER`, a fit).
const BLEND_POWER: f32 = 1.4;
/// The backdrop (an sRGB grey) the band's colour is fitted at (`band_colour`): the takes' pictures
/// under the banner, mean luma 62-66 of 255 (#800 spec §3.1: take09 66.0, take10 62.6, take11
/// 62.2). A fit: over backdrops of 25 to 153 the band comes out within 7 levels (RMS) of the game's
/// stored-value blend, 16 at the worst.
const BAND_GREY: f32 = 64.0 / 255.0;

/// How a round (or the match) ended, for the banner's words: the time limit, a tie (both teams
/// wiped in the same update, or `BF_MATCH_ROUND`'s `tie`), or a team's win (0 the player's side,
/// 1 the other).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Outcome {
    Time,
    Tie,
    Won(usize),
}

/// An sRGB value in linear light (the standard transfer function).
fn linear(v: f32) -> f32 {
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

/// The band's colour for Reloaded's blend from the style's fill (RGBA): its alpha raised to
/// BLEND_POWER, and each channel the colour that makes a backdrop of BAND_GREY come out as the
/// game's blend of the fill over it, (1 - a) v + a c on the stored values.
fn band_colour(fill: [u8; 4]) -> Color {
    let a = fill[3] as f32 / 255.0;
    let alpha = a.powf(BLEND_POWER);
    if alpha <= 1e-4 {
        return Color::NONE;
    }
    let channel = |c: u8| {
        let aim = (1.0 - a) * BAND_GREY + a * c as f32 / 255.0;
        ((linear(aim) - (1.0 - alpha) * linear(BAND_GREY)) / alpha).clamp(0.0, 1.0)
    };
    Color::linear_rgba(channel(fill[0]), channel(fill[1]), channel(fill[2]), alpha)
}

/// `text` in capitals as towupper makes them (FUN_002eaddd on the first line, FUN_000fa6f0): a-z
/// only, the rest as it is.
pub(super) fn capitals(text: &str) -> String {
    text.chars().map(|c| c.to_ascii_uppercase()).collect()
}

/// The name of the squad at `place` of the front end's squad list (play_match.rs `Rules::squads`):
/// the game's five by their string (`GameSquad::name`: h_1e67edcd "Brute Force", h_1fe71904 "Feral
/// Hunting Pack", h_e2d1145a "Shrike Raiders", h_0eb2be3b "Seer Coven", h_029c1f48 "Ferguson
/// Platoon"), then Reloaded's thirteen by their own (`character_class::RELOADED_SQUADS`). Empty for a
/// place past them.
pub(super) fn squad_name(game: &Game, place: usize) -> String {
    match game.option_squads.get(place) {
        Some(s) => game.strings.get(&s.name).cloned().unwrap_or_default(),
        None => place.checked_sub(game.option_squads.len()).and_then(|i| bf_viewer::bf::character_class::RELOADED_SQUADS.get(i))
            .map_or(String::new(), |s| s.name(&game.strings)),
    }
}

/// The banner's text (see the module notes) for `outcome`, with `limit` whether a team has reached
/// the score limit, `names` the two teams' squads' names and `same` whether both teams play the
/// same squad; `string` gives a string of the string table.
pub(super) fn words(outcome: Outcome, limit: bool, names: [&str; 2], same: bool, string: impl Fn(u32) -> String) -> String {
    let first = match outcome {
        Outcome::Time => string(TIME_IS_UP),
        Outcome::Tie => string(if limit { TIE_ROUND } else { TIE_GAME }),
        Outcome::Won(t) => names[t.min(1)].to_string(),
    };
    let mut text = capitals(&first);
    if let Outcome::Won(t) = outcome {
        if same {
            text.push_str(TEAM_MARKS[t.min(1)]);
        }
        text.push('\n');
        text.push_str(&string(if limit { WINS_THE_GAME } else { WINS_THE_ROUND }));
    }
    text
}

/// The banner up with `text` (`words`): a root over the window (`BANNER_Z`), the band the window's
/// width at the item's y and height (in the HUD's 640 x 480 mapping, `band_colour`), and the
/// text's lines in the item's box of the 4:3 screen (`endmenu::text_item`, the style without its
/// fill, the lines in color-normal). Its root, to despawn as it closes; None when game-options has
/// no such menu or item (nothing shown, the rounds run as ever).
pub(super) fn spawn(commands: &mut Commands, game: &Game, text: &str) -> Option<Entity> {
    let menu = game.menus.menus.get(&MENU)?;
    let item = menu.items.iter().find(|i| i.name == ITEM)?;
    let style = game.menus.styles.get(&item.style).cloned().unwrap_or_default();
    let (root, screen) = endmenu::root(commands, "round banner", BANNER_Z);
    if let Some(fill) = style.fill {
        let top = menu.at.y + item.at.y;
        commands.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(0.0), width: Val::Percent(100.0),
                               top: Val::Percent(top / 4.8), height: Val::Percent(item.size.y / 4.8), ..default() },
                        BackgroundColor(band_colour(fill)), ZIndex(-1), Name::new("round banner band"), ChildOf(root)));
    }
    let colour = style.color.map_or(Color::WHITE, |c| Color::srgba_u8(c[0], c[1], c[2], c[3]));
    endmenu::text_item(commands, screen, menu.at, item, &MenuStyle { fill: None, ..style }, text, Some(vec![colour]), 0.0);
    Some(root)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The string table's words as the takes show them.
    fn string(id: u32) -> String {
        match id {
            TIME_IS_UP => "TIME IS UP",
            TIE_ROUND => "TIE ROUND",
            TIE_GAME => "TIE GAME",
            WINS_THE_GAME => "WINS THE GAME",
            WINS_THE_ROUND => "WINS THE ROUND",
            _ => "",
        }.to_string()
    }

    /// Every banner of the takes (#800 spec §2.1): a round won by either team of the same squad, one
    /// won between two squads, the score limit's round, a tie in the middle of a match and at the
    /// limit, and the time limit whatever the rounds.
    #[test]
    fn the_banners_say_what_the_takes_show() {
        let same = ["Brute Force", "Brute Force"];
        assert_eq!(words(Outcome::Won(0), false, same, true, string), "BRUTE FORCE [1]\nWINS THE ROUND", "take01");
        assert_eq!(words(Outcome::Won(1), false, same, true, string), "BRUTE FORCE [2]\nWINS THE ROUND", "take12");
        assert_eq!(words(Outcome::Won(1), false, ["Brute Force", "Ferguson Platoon"], false, string), "FERGUSON PLATOON\nWINS THE ROUND",
                   "take13: no mark between two squads");
        assert_eq!(words(Outcome::Won(0), true, same, true, string), "BRUTE FORCE [1]\nWINS THE GAME", "take06");
        assert_eq!(words(Outcome::Tie, false, same, true, string), "TIE GAME", "take07: one line");
        assert_eq!(words(Outcome::Tie, true, same, true, string), "TIE ROUND", "take08: at the limit");
        assert_eq!(words(Outcome::Time, false, same, true, string), "TIME IS UP", "take09");
        assert_eq!(words(Outcome::Time, true, same, true, string), "TIME IS UP", "take10: whatever the rounds");
    }

    /// towupper's capitals: a-z only, the rest kept ("GHENT'S CREW", digits, brackets).
    #[test]
    fn capitals_are_a_to_z_only() {
        assert_eq!(capitals("Ghent's Crew [2]"), "GHENT'S CREW [2]");
        assert_eq!(capitals("Señor"), "SEñOR", "only a-z");
    }

    /// The heading font's widths of the takes' lines (#800 spec §2.2: `BRUTE FORCE [1]` 256, `WINS THE
    /// ROUND` 278, `TIME IS UP` 167, `FERGUSON PLATOON` 330 units of the 640 x 480 screen, measured on
    /// the letters' ink, so a few units under the pen's), and its line pitch: 36 (caps 54 px apart at
    /// 1.5 px a unit).
    #[test]
    fn the_heading_font_measures_the_takes_lines() {
        let f = &fonts::HEADING24;
        for (line, ink) in [("BRUTE FORCE [1]", 256.0), ("WINS THE ROUND", 278.0), ("TIME IS UP", 167.0), ("FERGUSON PLATOON", 330.0)] {
            let pen = f.measure(line);
            assert!(pen >= ink - 2.0 && pen <= ink + 8.0, "{line}: the pen's {pen} for {ink} of ink");
        }
        assert_eq!(f.height(), 36.0);
    }

    /// The band's colour comes out as the game's blend of the fill over its fitted grey, and within a
    /// few levels of it over the takes' other backdrops.
    #[test]
    fn the_band_blends_as_the_games_over_its_grey() {
        let fill = [153, 209, 251, 100];
        let c = band_colour(fill).to_linear();
        let gamma = |l: f32| if l <= 0.003_130_8 { l * 12.92 } else { 1.055 * l.powf(1.0 / 2.4) - 0.055 };
        let a = 100.0 / 255.0;
        for (v, worst) in [(BAND_GREY, 0.5), (25.0 / 255.0, 16.0), (102.0 / 255.0, 10.0), (153.0 / 255.0, 16.0)] {
            for (k, got) in [c.red, c.green, c.blue].into_iter().enumerate() {
                let ours = gamma((1.0 - c.alpha) * linear(v) + c.alpha * got) * 255.0;
                let game = ((1.0 - a) * v + a * fill[k] as f32 / 255.0) * 255.0;
                assert!((ours - game).abs() <= worst, "backdrop {:.0}, channel {k}: {ours:.1} for the game's {game:.1}", v * 255.0);
            }
        }
    }
}
