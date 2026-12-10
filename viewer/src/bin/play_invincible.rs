//! The map editor's invincibility switch for the squad (#618). **Demo-own**: the game has no map
//! editor and no god mode, so nothing here is from the game's data; the key, the button and the
//! hook are the product owner's request, so a level can be play-tested without the squad dying.
//!
//!  - **The switch** (F6, the toolbar's "Invincible (F6)" button, `BF_EDITOR_INVINCIBLE`): off by
//!    default. F6 is the one key left near F5 (every letter is read by the game's controls or the
//!    editor's tools, 1-4 by the squad, and the editor's own keys are letters, `[`, `\`, `/`, `;`,
//!    `'` and the arrows), and it works in edit mode and in play, in a test session (`--edit`,
//!    `--test`, the front end's EDITOR).
//!  - **What it does**: a member of the squad (`Player::in_squad`: the controlled character and the
//!    others, whatever their type) loses no hit points to anything. Everything else about a hit
//!    goes on as it does: blood, the hurt line, the hit reaction, the blast's push, the gas cough,
//!    the red tint. Placed NPCs and turrets are not the squad's and are hurt as before.
//!  - **Where it's held**: hit points go down in one handler (play.rs `take_hit`, which every hit,
//!    blast, fall, liquid and the damage triggers' kills go through: `hurt`, `burn`), and in the
//!    three places that take a part of a tick off without killing (a damage plate, an area's tick,
//!    a gas cloud's tick). They all call `Player::lose_health`, which asks `protects` here.
//!  - **What it doesn't stop**: a deliberate kill of the squad's own: X on the test map, BF_TEST_SUICIDE
//!    and BF_TEST_DIE (`deliberately`), so the death, the death camera, the hand-over and #615's
//!    respawn can still be tested with the switch on.
//!  - **How long it lasts**: the flag is a process-wide static (as the cutscene bit is, play_script.rs
//!    `in_cutscene`), so a fresh squad (F5, the campaign respawn of #615: `fresh_squad` makes new
//!    `Player`s) is covered as the old was, with nothing to carry over. It ends with the editor
//!    session: the front end opening switches it off (`end_session`, called from play_editor.rs
//!    `leave_for_menu`, for `--edit` and `--test` sessions too), and it's never on without a test
//!    session (`testtools::active` gates the switches).
//!
//! Test hook: BF_EDITOR_INVINCIBLE=<s>[,on|off] (on the controlled character's clock, which the
//! stand-in carries on in edit mode): at `s` the switch is set, or flipped with no second word.
//! `0,on` is invincible from the start. BF_TEST_KEYS=<s>,f6 presses the key.

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::ScheduleLabel;
use super::*;
use super::testmap::TestMap;
use super::testtools::{Hook, Script};
use std::sync::atomic::{AtomicBool, Ordering};

/// The switch's key: F6, beside the editor's F5 (every letter key is taken, see the module notes).
pub const KEY: KeyCode = KeyCode::F6;

/// Whether the squad is invincible (see the module notes). A static, not a resource, so the
/// damage handler (`Player::lose_health`) reads it with no extra parameter in its many callers.
static ON: AtomicBool = AtomicBool::new(false);

/// Whether the switch is on.
pub fn on() -> bool {
    ON.load(Ordering::Relaxed)
}

thread_local! {
    /// Set while a deliberate kill is being dealt (`deliberately`): the switch doesn't hold then.
    static KILLING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether a deliberate kill is being dealt (`deliberately`): the test hooks' kills hold no protection, the squad's switch's nor a
/// parked driver's (`vehicles::safe_inside`, #649).
pub fn killing() -> bool {
    KILLING.with(|k| k.get())
}

/// Runs `f`, a deliberate kill of the squad's own (X on the test map, BF_TEST_SUICIDE, BF_TEST_DIE:
/// the product owner's way to test the squad's death, the death camera, the hand-over and #615's
/// respawn), with the switch not holding: the kill takes the hit points as it does with it off.
pub fn deliberately<R>(f: impl FnOnce() -> R) -> R {
    let before = KILLING.with(|k| k.replace(true));
    let r = f();
    KILLING.with(|k| k.set(before));
    r
}

/// Whether `u` keeps its hit points: it's one of the squad (a test map NPC isn't) and the switch
/// is on, and no deliberate kill is being dealt (`deliberately`).
pub fn protects(u: &Player) -> bool {
    holds(on() && !killing(), u)
}

/// `protects` with the switch's state given (so the rule is tested without the process's flag,
/// which the other tests' hits would see).
fn holds(on: bool, u: &Player) -> bool {
    on && u.in_squad()
}

/// The switch's schedule, run each frame after `Update` and before `PostUpdate` (as the selection's
/// is, play_editor_select.rs `SelectUpdate`). A system added to `Update` re-sorts its whole graph in
/// bevy 0.16 (this switch in `Update`, with a `SystemSet` on `screen_input` to order it, moved 299 of
/// 318 systems and the meshes' draw order with them, #618's review; docs/testtools/captures.md), so the switch has its own. Its key press and hooks are still
/// there to read (`just_pressed` holds the whole frame, `Script::now` too); the cost is that it can't
/// be ordered before `edit_input`: the status line shows a frame later.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct InvincibleUpdate;

/// The plugin: the switch's key and hook, in `InvincibleUpdate`.
pub fn plugin(app: &mut App) {
    app.init_schedule(InvincibleUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_before(PostUpdate, InvincibleUpdate);
    app.add_systems(InvincibleUpdate, switch.run_if(super::testtools::active));
}

/// The front end opens: the editor session ends, and the switch with it (see the module notes).
/// Called by play_editor.rs `leave_for_menu`, which runs on entering the menu for every test session
/// (a system of its own there could reorder `OnEnter(Menu)`'s schedule (not measured)).
pub(super) fn end_session() {
    if ON.swap(false, Ordering::Relaxed) && std::env::var("BF_TOOLS_LOG").is_ok() {
        println!("squad invincible: off (the editor session ended)");
    }
}

/// Flips or sets the switch: F6, the toolbar's button (its hook, `Hook::Invincible(None)`) or the
/// hook's own. It says so on the status line (`UsePanel::message`, which the editor's status bar
/// shows in edit mode and the HUD in play) and in BF_COMBAT_LOG.
fn switch(keys: Res<ButtonInput<KeyCode>>, script: Res<Script>, mut status: ResMut<UsePanel>, test: Option<Res<TestMap>>, player: Res<Player>) {
    let mut want = None;
    if keys.just_pressed(KEY) {
        want = Some(!on());
    }
    for hook in &script.now {
        if let Hook::Invincible(set) = hook {
            want = Some(set.unwrap_or(!on()));
        }
    }
    let Some(to) = want else { return };
    if test.is_none() || to == on() {
        return;
    }
    ON.store(to, Ordering::Relaxed);
    status.message = Some((format!("Squad invincible: {}", if to { "on" } else { "off" }), 2.0));
    if std::env::var("BF_COMBAT_LOG").is_ok() || std::env::var("BF_TOOLS_LOG").is_ok() {
        println!("t {:.2}: squad invincible: {}", player.sim_time, if to { "on" } else { "off" });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A squad member is protected while the switch is on, an NPC never, and nobody while it's off;
    /// with it off `lose_health` is the plain subtraction. (The flag itself isn't set here: it's the
    /// process's, and the other tests' hits would see it.)
    #[test]
    fn the_squad_is_protected_only_while_it_is_on() {
        let member = Player::new(0);
        let mut npc = Player::new(0);
        npc.npc = Some(testtools::Npc { id: 1, fight: true, face: 0.0, follow: false });
        assert!(holds(true, &member) && !holds(false, &member));
        assert!(!holds(true, &npc) && !holds(false, &npc));
        let mut u = Player::new(0);
        u.health = 50.0;
        u.lose_health(20.0);
        assert_eq!(u.health, 30.0, "off: the hit counts");
        u.lose_health(100.0);
        assert_eq!(u.health, 0.0, "and stops at 0");
    }
}
