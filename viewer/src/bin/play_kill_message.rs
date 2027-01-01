//! The deathmatch's kill message (#886; viewer/docs/play/kill-message.md): "<killer> killed
//! <victim>." on the victim's HUD, and the victim's name rising in the killer's cash display. Written
//! from the code (viewer/docs/code-map/hud.md: FUN_000cb470, 0xcb220, FUN_000b1b80, FUN_000b1cc0;
//! characters-and-motion.md: FUN_00125f40; damage-and-combat.md: FUN_0010f920 / FUN_0010f940); the
//! takes (todo/886-kill-message) measured the look. The game has no feed of every kill: a death the
//! player neither suffered nor caused shows nothing.
//!
//!  * **The line** (FUN_000cb470, run by the first hint line's update 0xcb220 outside a mission): the
//!    hint lines' first widget, reused. While the slot's character is dead it reads "%s killed %s."
//!    (h_104c8adb), at the hint line's place and in its look (body 14, pale blue, the dark shadow),
//!    steady (no blink, no fade), else it is hidden. So it is up from the frame of the death and goes
//!    in one frame with the next squad member (squad deathmatch) or the respawn (deathmatch), stays
//!    through a round's banner when the squad is wiped, and darkens under the match's end fade. The
//!    victim's name is his player slot's: the profile's. The killer's is the killing record's player
//!    slot's (+0x1c) where it has one, else the killer object's type's display name (+0x14), and with
//!    neither there is no line: a fall, a liquid, a Molotov's fire (its cloud is nobody's in the
//!    game too, #916), `BF_TEST_DIE` and the Molotov Mutant's own burst name nobody, however recent
//!    the last hit (CBT_DEAD alone writes the two handles, from the killing record: 0x115ff6 /
//!    0x116008). Reloaded's one exception (#885): a Molotov Mutant's Self-Destruct that met a hostile
//!    mutant's makes his death that one's kill (play_molotov_mutant.rs `credit` names him in the
//!    record), so the line names him.
//!  * **The name** (FUN_00125f40's end block, outside a mission): the killer's view shows the
//!    victim's name rising from the cash popup's place (play_cash_display.rs). With a slot in the
//!    record that slot's view alone, green; else, with an attacking character, the views of every
//!    player slot in his squad, pale blue. No test of killer against victim (an own-hand kill names
//!    the player to himself) or of the victim's side (a squad member's kill of an enemy shows it).
//!    Reloaded has the one view, the player's: a deathmatch's bot's kill shows nothing.
//!
//! In Reloaded's model a deathmatch's bots are each a slot (play_slots.rs), so they are named as
//! their slot is (`Slot::display_name`, #887): the game has no bots. The record's player slot is the
//! player's (`Player::killer_slot`, `damage::Hit::slot`).
//!
//! Log: BF_KILL_LOG=1 prints each death, what it shows, each line as it comes and goes with its
//! place, and (play_cash_display.rs) each name's widget and place.

use std::collections::HashMap;

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::ScheduleLabel;

use super::briefing::FontAtlas;
use super::triggers::hints;
use super::*;

/// "%s killed %s." (string-table h_104c8adb; its one user in default.xbe is FUN_000cb470, at
/// 0xcb515): the killer's name, then the victim's, neither upper-cased.
const S_KILLED: u32 = 0x104C_8ADB;
/// "Turret" (string-table h_1e0e7531), the name the turret types' records carry: the line's killer
/// for a turret's bolt with no player's slot. FUN_000cb470 takes the killer object's type's display
/// name; that the object a turret's bolt names (FUN_0022bac0) has this one is inferred, not read.
/// No multiplayer map has a turret (only one put down in the map editor could).
const S_TURRET: u32 = 0x1E0E_7531;
/// The line's place in the draw order: the hint lines' (play_hints.rs `HINT_Z`), over the HUD and
/// under the match's end fade (play_mission.rs `FADE_Z`).
const LINE_Z: i32 = 1;

/// The level's characters as the last frame had them: whether each was dead (as play_flags.rs
/// `deaths` keeps them), so a character found dead that was seen alive has died since.
#[derive(Resource, Default)]
struct Seen {
    /// the level this belongs to (`Campaign::serial`); another starts it again
    level: u32,
    /// each character's `dead` at the last frame
    dead: HashMap<Who, bool>,
}

/// The line's node and what it shows now.
#[derive(Resource, Default)]
struct Line {
    /// the level this belongs to (`Campaign::serial`); another's nodes are gone (`end_play`)
    level: u32,
    /// the line's node, under its own HUD root, made at the level's first line
    node: Option<Entity>,
    /// the text shown, None while the line is hidden
    text: Option<String>,
    /// the player's clock (`Player::sim_time`) as the line came, for the log
    since: f32,
}

/// Whether the player's view shows the name of one who died (FUN_00125f40's end block), and in which
/// colour: `Some(true)` for his own kill, green (the record's slot is his, `slot`, or the attacker
/// `by` is his character `me`, which a test hook's hit names without the slot), `Some(false)` for a
/// kill by another character of his squad (`squad_mate`, `damage::same_squad`), pale blue, and None
/// for anyone else's and for a death with no attacking character.
fn popup(slot: bool, by: Option<Who>, squad_mate: bool, me: Who) -> Option<bool> {
    if slot || by == Some(me) {
        return Some(true);
    }
    by.is_some_and(|_| squad_mate).then_some(false)
}

/// The name the line gives the killer (FUN_000cb470), in the order it takes them: the record's
/// player slot's (+0x1c: a deathmatch's bot by its own slot's `slot_name`, else, where the record
/// carries the player's slot `slot`, the `profile`'s), else the attacking character's (`by`, its
/// type's display name), else a turret's (`turret`); None with no killer at all, and no line.
fn killer_name(slot_name: Option<String>, slot: bool, profile: &str, by: Option<String>, turret: Option<String>) -> Option<String> {
    slot_name.or_else(|| slot.then(|| profile.to_string())).or(by).or(turret)
}

/// `template` ("%s killed %s.") with the two names in its two places, in order; a name holding "%s"
/// stays as it is.
fn line_text(template: &str, killer: &str, victim: &str) -> String {
    let mut parts = template.splitn(3, "%s");
    let (a, b, c) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    format!("{a}{killer}{b}{victim}{c}")
}

/// The player's own character and the other characters of the level, without the map editor's
/// stand-in, which is no character.
fn everyone<'a>(player: &'a Player, squad: &'a Squad) -> impl Iterator<Item = &'a Player> {
    std::iter::once(player).chain(squad.0.iter()).filter(|u| !u.stand_in)
}

/// What the death of `who` is called: its slot's name in a deathmatch of slots
/// (`Slot::display_name`), the `profile`'s for the character the player controls, else the
/// character's type's display name (`display_name`); None when nobody in the level is `who`.
fn name_of(who: Who, player: &Player, squad: &Squad, slots: &slots::Slots, profile: &str, game: &Game) -> Option<String> {
    if let Some(k) = slots.of(who) {
        return Some(slots.list[k].display_name(profile));
    }
    if who == player.who() {
        return Some(profile.to_string());
    }
    squad.0.iter().find(|u| u.who() == who).map(|u| display_name(u, game))
}

/// The frame's deaths told to the cash display: in a multiplayer match, the victim's name for the
/// player's own kill or his squad's (FUN_00125f40's end block; `popup`), in the schedule before the
/// display's so it takes it in the death's frame. A death made after this one (a hummer's run-in,
/// in `VehicleUpdate`) is told the next frame, as its cash would be.
#[allow(clippy::too_many_arguments)]
fn tell(campaign: Res<flags::Campaign>, map: Res<CurrentMap>, game: Res<GameData>, player: Res<Player>, squad: Res<Squad>,
        slots: Res<slots::Slots>, profiles: Res<profiles::Profiles>, mut seen: ResMut<Seen>, mut names: ResMut<cash_display::KillNames>) {
    if seen.level != campaign.serial {
        *seen = Seen { level: campaign.serial, ..default() };
    }
    if !damage::multiplayer_map(&game.0, &map.0) {
        return;
    }
    let mut died = vec![];
    for u in everyone(&player, &squad) {
        // (one first seen dead counts: a level starts with nobody dead)
        if !seen.dead.insert(u.who(), u.dead).unwrap_or(false) && u.dead {
            died.push((u.who(), u.killer, u.killer_slot));
        }
    }
    if died.is_empty() {
        return;
    }
    let log = std::env::var("BF_KILL_LOG").is_ok();
    let profile = profiles::Profiles::shown_name(profiles.current(), &game.0.strings);
    let me = player.who();
    for (victim, by, slot) in died {
        let squad_mate = by.is_some_and(|w| everyone(&player, &squad).any(|u| u.who() == w && damage::same_squad(w, u.team, me, player.team)));
        let own = popup(slot, by, squad_mate, me);
        let name = name_of(victim, &player, &squad, &slots, &profile, &game.0);
        if log {
            let by = by.map_or_else(|| "nobody".to_string(), |w| who_name(w, &game.0));
            println!("kill message: t={:.2}: {} died, killed by {by}{}: {}", player.sim_time, who_name(victim, &game.0),
                     if slot { " (the player's slot)" } else { "" },
                     match own {
                         Some(true) => "the player sees the name, green",
                         Some(false) => "the player sees the name, pale blue (his squad's kill)",
                         None => "no name for the player",
                     });
        }
        if let (Some(own), Some(text)) = (own, name) {
            names.0.push(cash_display::KillName { text, own });
        }
    }
}

/// The line's nodes: a window and the 4:3 screen as the HUD's other roots have, a `HudRoot` (the
/// HUD's fade, hide and turret hide take it), and in it the line, which the cells go under.
fn make_node(commands: &mut Commands, hidden: &hud::HudHidden) -> Entity {
    let window = commands.spawn((hud::HudRoot, Name::new("kill line"), GlobalZIndex(LINE_Z),
                                 if hidden.any() { Visibility::Hidden } else { Visibility::Inherited },
                                 Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0),
                                        justify_content: JustifyContent::Center, ..default() })).id();
    let screen = commands.spawn((Node { height: Val::Percent(100.0), aspect_ratio: Some(4.0 / 3.0), ..default() }, ChildOf(window))).id();
    commands.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Percent(100.0),
                           height: Val::Percent(100.0), ..default() }, Visibility::Inherited, ChildOf(screen))).id()
}

/// The line as the frame has it (FUN_000cb470): up while the player's character is dead and the
/// record named a killer, else hidden. Outside a multiplayer match nothing, and nothing with the HUD
/// off for the level (`hud::HudOff`).
#[allow(clippy::too_many_arguments)]
fn line(mut commands: Commands, campaign: Res<flags::Campaign>, map: Res<CurrentMap>, game: Res<GameData>, player: Res<Player>,
        squad: Res<Squad>, slots: Res<slots::Slots>, profiles: Res<profiles::Profiles>, hidden: Res<hud::HudHidden>, off: Res<hud::HudOff>,
        font: Option<Res<FontAtlas>>, mut shown: ResMut<Line>, mut nodes: Query<&mut Visibility>) {
    if shown.level != campaign.serial {
        *shown = Line { level: campaign.serial, ..default() };
    }
    let dead = player.dead && !player.stand_in && !off.0 && damage::multiplayer_map(&game.0, &map.0);
    let want = dead.then(|| {
        let strings = &game.0.strings;
        let profile = profiles::Profiles::shown_name(profiles.current(), strings);
        let slot_name = player.killer.and_then(|w| slots.of(w)).map(|k| slots.list[k].display_name(&profile));
        let by = player.killer.and_then(|w| name_of(w, &player, &squad, &slots, &profile, &game.0));
        let turret = player.killer_turret.then(|| strings.get(&S_TURRET).cloned().unwrap_or_else(|| "Turret".into()));
        killer_name(slot_name, player.killer_slot, &profile, by, turret).map(|killer| {
            let template = strings.get(&S_KILLED).cloned().unwrap_or_else(|| "%s killed %s.".into());
            line_text(&template, &killer, &profile)
        })
    }).flatten();
    // (a node the level's end took is made again)
    if shown.node.is_some_and(|n| !nodes.contains(n)) {
        (shown.node, shown.text) = (None, None);
    }
    if want == shown.text {
        return;
    }
    let log = std::env::var("BF_KILL_LOG").is_ok();
    match &want {
        Some(text) => {
            let Some(font) = font else { return };
            let at = hints::first_line_corner(game.0.hud_safe) + Vec2::X * hints::GLYPH_GAP;
            let node = shown.node.unwrap_or_else(|| make_node(&mut commands, &hidden));
            shown.node = Some(node);
            commands.entity(node).despawn_related::<Children>();
            hints::spawn_cells(&mut commands, node, hints::text_line(text).0, at, &None, &font.0);
            if let Ok(mut v) = nodes.get_mut(node) {
                *v = Visibility::Inherited;
            }
            shown.since = player.sim_time;
            if log {
                println!("kill message: t={:.2}: line {text:?} at ({}, {})", player.sim_time, at.x, at.y);
            }
        }
        None => {
            if let Some(mut v) = shown.node.and_then(|n| nodes.get_mut(n).ok()) {
                *v = Visibility::Hidden;
            }
            if log {
                println!("kill message: t={:.2}: line gone after {:.2} s", player.sim_time, player.sim_time - shown.since);
            }
        }
    }
    shown.text = want;
}

/// The names' schedule: right before the cash display's (`CashUpdate`, itself after the turrets'),
/// so a name is in the pool's queue in the frame of the death. A schedule of its own, so the others
/// keep their order (`BF_SCHEDULE_DUMP`, play_determinism.rs; testtools/captures.md).
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct KillNamesUpdate;

/// The line's schedule: after the score board's (`ScoreUpdate`), the frame's last, so a death made
/// in any schedule (a hummer's run-in in `VehicleUpdate` too, after the cash display's) has its line
/// in the frame. A schedule of its own, as `KillNamesUpdate`.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct KillLineUpdate;

/// The kill message's resources, schedules and systems (added after the cash display's and the score
/// board's plugins, whose schedules these go before and after).
pub fn plugin(app: &mut App) {
    app.init_resource::<Seen>().init_resource::<Line>();
    app.init_schedule(KillNamesUpdate);
    app.init_schedule(KillLineUpdate);
    let mut order = app.world_mut().resource_mut::<MainScheduleOrder>();
    order.insert_before(cash_display::CashUpdate, KillNamesUpdate);
    order.insert_after(score_board::ScoreUpdate, KillLineUpdate);
    app.add_systems(KillNamesUpdate, tell.run_if(in_state(AppState::Playing)));
    app.add_systems(KillLineUpdate, line.run_if(in_state(AppState::Playing)));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The player sees a victim's name for his own kill (the record's slot, or the attacker his
    /// character) in green and for another character of his squad's in pale blue; an enemy's, a
    /// bot's and a death with no attacker show nothing.
    #[test]
    fn the_name_goes_to_the_killer_or_his_squad() {
        let (me, mate, foe) = (Who::Squad(0), Who::Squad(1), Who::Npc(4, 0));
        assert_eq!(popup(true, Some(me), true, me), Some(true));
        assert_eq!(popup(true, None, false, me), Some(true), "the player's turret: no character, his slot");
        assert_eq!(popup(true, Some(mate), true, me), Some(true), "a grenade of his, thrown before a switch");
        assert_eq!(popup(false, Some(me), true, me), Some(true), "a test hook's hit by his character");
        assert_eq!(popup(false, Some(mate), true, me), Some(false), "a squad mate's kill");
        assert_eq!(popup(false, Some(foe), false, me), None, "another squad's, and a deathmatch's bot's");
        assert_eq!(popup(false, None, false, me), None, "a fall or a liquid");
    }

    /// The killer's name is the record's slot's where it has one (a deathmatch's bot's slot's, else
    /// the player's), else the character's, else a turret's; nobody gives no line.
    #[test]
    fn the_killer_is_named_by_his_slot_first() {
        let s = |x: &str| Some(x.to_string());
        assert_eq!(killer_name(s("Flint"), false, "PLAYER", s("Shrike Soldier"), None), s("Flint"));
        assert_eq!(killer_name(None, true, "PLAYER", s("Hawk"), None), s("PLAYER"));
        assert_eq!(killer_name(None, false, "PLAYER", s("Hawk"), None), s("Hawk"), "an AI's: its type's");
        assert_eq!(killer_name(None, false, "PLAYER", None, s("Turret")), s("Turret"));
        assert_eq!(killer_name(None, false, "PLAYER", None, None), None);
    }

    /// The line's text is the string's two places filled in order.
    #[test]
    fn the_line_fills_the_two_places_in_order() {
        assert_eq!(line_text("%s killed %s.", "Flint", "PLAYER"), "Flint killed PLAYER.");
        assert_eq!(line_text("%s killed %s.", "%s", "PLAYER"), "%s killed PLAYER.");
    }
}
