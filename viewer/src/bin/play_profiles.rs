//! Player profiles (#744, the saving epic #27; viewer/docs/saves.md § Player profiles, viewer/docs/mission.md
//! § SELECT PROFILE): the profiles a player has, the one in force and its controller options. The profiles'
//! files are play_saves.rs's (`ProfileSave` in `profiles\<name>.toml`, the last profile in `install.toml`'s
//! `GlobalData`); the screens are the campaign path's (play_campaign_menus.rs: SELECT PROFILE, ENTER NAME,
//! PROFILE OPTIONS and their boxes) and the OPTIONS screen's AIMING and Look Sensitivity rows
//! (play_settings_menu.rs). This module is what they share: the list, the choice, a new profile, a delete,
//! and the options' rule.
//!
//! **The game's** (todo/27-saving-progress/leads.md §1.2 and §2; the code map's front end rows): two built-in
//! profiles, DEFAULT and INVERTED (common's profile-default.xmb and profile-inverted.xmb, which differ in
//! AIMING alone), never saved nor deleted, and up to 30 made ones (FUN_0007aa00), each a saved game holding
//! its record. SELECT PROFILE lists the built-ins, the made ones and "New Profile" (FUN_00101a30), opening on
//! the controller's profile or else the last one; A takes the row (FUN_000f55b0); Y is New Profile from any
//! row (0xf66b0); X asks before deleting a made profile (FUN_00101e50, its yes FUN_00101e10) and does
//! nothing on the others. New Profile (FUN_00101d30) names it "PLAYER" and the first free number (0x7e310),
//! or refuses at the limit; ENTER NAME's DONE creates it (FUN_00101ef0 through 0x7dbc0: "Saving..." 1 s),
//! or shows the refusal in a box; PROFILE OPTIONS' A saves its options (FUN_00105110 through 0x7df10:
//! "Saving..." 1 s) and goes on to SELECT CAMPAIGN with it chosen (FUN_000f0780). The pause menu's AIMING
//! (FUN_000f7960) saved a made profile with AIMING flipped, and swapped a built-in for the other built-in.
//! **OPTIONS' PROFILE OPTIONS** (#771) opens SELECT PROFILE too, but its list is filled without the built-ins
//! (0x105e90: FUN_00101a30's second argument 0; todo/settings-epic/ take01b: "New Profile" alone on a disk with
//! no profiles), and its A takes no profile: it edits the row's in PROFILE OPTIONS (FUN_001050a0), which saves
//! it or, on B, drops the changes, and comes back to the list (todo/settings-epic/ take03). It opens on the row
//! last acted on there (`Profiles::list_row`).
//!
//! **Reloaded's**:
//!  * The profile in force is `Profiles::current`, its options `Settings::profile` (play_settings.rs), which
//!    the game's readers take (the mouse look's AIMING; Look Sensitivity's pad factor). At the start it is the
//!    last profile (`GlobalData::last_profile`), else DEFAULT; **the last profile is saved whenever the
//!    profile in force changes** (a choice, a new profile, the OPTIONS screen's built-in swap, a delete of the
//!    one in force): Reloaded's own moment, silent, where the game saved it at JOIN CAMPAIGN's START
//!    (FUN_00102210 through 0x7b5f0), so that a choice made in the front end is the next run's though no
//!    campaign was started (the OPTIONS screen's AIMING was settings.toml's, kept at once, before #744).
//!    START saves it too, with the last campaign, as the game's (#741: play_campaign_saves.rs `played`).
//!  * PROFILE OPTIONS edits `Profiles::edited`, the profile in force or (from OPTIONS' list) another, whose
//!    options are then in force while the page is up, and the profile in force's again once it closes: nothing
//!    but the menus reads them there, and only the edited profile's file is written. Meanwhile nothing is stored
//!    into the profile in force (`options_changed` refuses), and a map or a briefing starting puts its options
//!    back (play_menu.rs `close_menu`, `Profiles::end_edit`): Reloaded's own safety nets, which no way off the
//!    page needs.
//!  * The made profiles are read as Reloaded starts (`Saves::list`, then each `Saves::load_unless_locked`), as
//!    the game enumerated its saved games once at its start (FUN_0007aa00), and kept here; each change is written
//!    through (`Saves::create`, `save`, `delete`). A run without a saves folder (a test run, `BF_SAVES_DIR`
//!    unset) keeps them here alone: its New Profile and Delete Profile work, and nothing is written.
//!  * **The OPTIONS screen's AIMING and Look Sensitivity rows** (its Gameplay tab, in the front end and over the
//!    paused game) change the profile in force (`ProfileParams::options_changed`): on a made profile the change
//!    is saved at once ("Saving...", the game's 0x7df10, once while it shows); on a built-in, AIMING swaps
//!    DEFAULT and INVERTED, silently (the game's pause AIMING said "Updating player profile...", h_1c077b30;
//!    Reloaded's OPTIONS screen is its own, and its changes have always been silent), and Look Sensitivity is
//!    refused with the error sound (a built-in holds DEFAULT's or INVERTED's options alone: Reloaded's own
//!    choice, the game's Look Sensitivity being PROFILE OPTIONS', which it opened for a made profile only).
//!  * Delete Profile of the profile in force leaves DEFAULT in force (the game's controller kept its id of a
//!    profile gone; FUN_00101a30 then selects the last profile or the first row).
//!  * A made profile's stats (#745, play_profile_stats.rs) are two more sections of its file, made with it
//!    (`NewProfile`) and added to after every game the profile in force plays; SELECT PROFILE's panel shows
//!    them.
//!
//! **Test hooks** (viewer/docs/saves.md): `BF_PROFILE_LOG=1` prints the profiles found at the start, the one in
//! force and why, and each choice, new profile, save, delete and swap. `BF_AIM_INVERT=<bool>` (AIMING's hook
//! since #510, a settings key's until #744) is put over the profile in force's AIMING for the run, never
//! saved: it holds through the run's choices of a profile until a profile screen edits AIMING (the OPTIONS
//! screen's row, PROFILE OPTIONS). `BF_SAVES_DIR` (play_saves.rs) is the folder the profiles are read from
//! and written to; a test run without it has none.
//!
//! The plugin adds no system: the profiles change in the menus' own systems (play_menu.rs `input` and
//! `close_menu`, play_pause_settings.rs), so the schedules are the ones Reloaded had without it.

use std::collections::HashMap;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::mission::Console;
use super::profile_stats::NewProfile;
use super::saves::{self, name_held, GlobalData, Kind, ProfileOptions, ProfileSave, Record, Saves, BUILT_INS, MAX_PROFILES};
use super::settings::{Env, Moved, Settings, Value};

/// `BF_PROFILE_LOG`: print the profiles found as Reloaded starts, the one in force, and each change.
pub const LOG_HOOK: &str = "BF_PROFILE_LOG";
/// `BF_AIM_INVERT=<bool>`: AIMING over the profile in force for the run (`Profiles::aim_hook`).
pub const AIM_HOOK: &str = "BF_AIM_INVERT";
/// SELECT PROFILE's built-in rows' words: DEFAULT (h_0a6de845) and INVERTED (h_15a3164e), the two profiles'
/// profile-ids, which are their names' text ids (play_saves.rs `ProfileSave::built_ins`).
pub const S_BUILT_INS: [u32; 2] = [0x0A6D_E845, 0x15A3_164E];
/// "New Profile" (h_e9fd23e1), SELECT PROFILE's last row (FUN_00101a30, 0xf66d8).
pub const S_NEW_PROFILE: u32 = 0xE9FD_23E1;
/// "PLAYER" (h_1e390aaf): a new profile's name, with `%03d` after it (0x7e310).
const S_PLAYER: u32 = 0x1E39_0AAF;
/// "Saving..." (h_07246856, play_mission.rs `S_SAVING`) and how long the status line shows it: 1 s for a new
/// profile's create (0x7dbc0) and a profile's save (0x7df10), take01 18.1 and 23.6 s.
const SAVING_SECS: f32 = 1.0;
/// The rows before the made profiles on SELECT PROFILE: the two built-ins (FUN_00101a30 lists them first
/// when asked, as the campaign path asks; the join page's quadrants hold a made one alone, #787).
pub(crate) const BUILT_IN_ROWS: usize = 2;

/// The run's profiles (a resource, `plugin`): the made ones, the one in force and its hook.
#[derive(Resource, Debug)]
pub struct Profiles {
    /// the made profiles, sorted by name in any case as the store lists them (`Saves::list`), each as its file
    /// holds it (or as this run made it, without a folder)
    made: Vec<ProfileSave>,
    /// the profile in force, as saved (a built-in's record, or a made one's: the same as its entry in `made`);
    /// its options are `Settings::profile`, `aim_hook` over them, except while PROFILE OPTIONS shows another's
    /// (`editing`)
    current: ProfileSave,
    /// the profile PROFILE OPTIONS edits when it isn't the one in force: a row of OPTIONS' list (`edit_row`),
    /// which the game's controller edits and takes for no player (FUN_001050a0); None otherwise
    editing: Option<ProfileSave>,
    /// the row of OPTIONS' list last acted on, which the list opens on again (`list_row`), kept for the run
    /// and never saved; None at the start and after a new name is refused
    acted_on: Option<ListRow>,
    /// `BF_AIM_INVERT`'s AIMING, over every profile in force until a profile screen edits AIMING
    aim_hook: Option<bool>,
    /// `BF_PROFILE_LOG`
    log: bool,
}

/// A row of OPTIONS' list as the run remembers it (`Profiles::acted_on`): the game's controller keeps the row's
/// id in its +4, a made profile's or "New Profile"'s (h_e9fd23e1).
#[derive(Clone, Debug, PartialEq, Eq)]
enum ListRow {
    /// a made profile, by its name
    Made(String),
    /// "New Profile", the last row
    NewProfile,
}

/// Why the profile in force at the start is the one it is (`BF_PROFILE_LOG`).
fn start_reason(global: &GlobalData, found: bool, migrated: bool) -> String {
    match (&global.last_profile, found, migrated) {
        (_, _, true) => "settings.toml's `aim_invert = true` (#744 moved AIMING into the profiles)".into(),
        (Some(name), true, _) => format!("the last profile, {name:?}"),
        (Some(name), false, _) => format!("the last profile, {name:?}, isn't there"),
        (None, _, _) => "no last profile yet".into(),
    }
}

impl Profiles {
    /// The profiles as Reloaded starts: the made ones the saves folder has (each that reads; the store says
    /// the ones that don't, and one another program holds past the retries is left out for the run but not
    /// marked: `Saves::load_unless_locked`, as no defaults take its place), and the one in force: the last
    /// profile (a built-in's name in any case, or a made one's), else DEFAULT. An older build's
    /// settings.toml with `aim_invert = true` (`moved`: its last line
    /// that reads, as a key's last line wins) and no last profile yet gives INVERTED, which is saved as the
    /// last profile; its other moved keys are said and not kept (a built-in can't hold them, and a made
    /// profile has its own). With them, **whether the settings file may drop the moved lines now**
    /// (`settings::drop_moved`): when nothing in them needed carrying (no `aim_invert = true`, or a last
    /// profile there already), or INVERTED was written as the last profile (a saves folder, and the save
    /// went). Otherwise the lines stay in the file for a run that can keep it (#744's review): an install file
    /// that can't be read (the store refuses the save), a run that reads the settings file but has no saves
    /// folder (a `BF_EDITOR_*` run, `BF_SAVES_DIR=none`: the save is Ok and writes nothing), a write that fails.
    fn start(saves: &mut Saves, global: &mut GlobalData, moved: &Moved, aim_hook: Option<bool>, log: bool) -> (Profiles, bool) {
        let made: Vec<ProfileSave> = saves.list(Kind::Profile).names.iter().filter_map(|name| saves.load_unless_locked::<ProfileSave>(name, &()).ok().flatten()).collect();
        let [default, inverted] = ProfileSave::built_ins();
        let wants_inverted = moved.0.iter().filter(|(key, _)| *key == "aim_invert").filter_map(|(_, value)| bool::parse(value).ok()).last() == Some(true);
        let migrated = global.last_profile.is_none() && wants_inverted;
        let found = global.last_profile.as_ref().and_then(|name| find(&made, name));
        let current = if migrated {
            inverted.clone()
        } else {
            found.clone().unwrap_or(default.clone())
        };
        let why = start_reason(global, found.is_some(), migrated);
        if let (Some(name), None) = (&global.last_profile, &found) {
            eprintln!("profiles: the last profile, {name:?}, isn't a built-in nor in the saves folder: DEFAULT is in force");
        }
        for (key, value) in &moved.0 {
            let kept = *key == "aim_invert" && migrated;
            if !kept {
                eprintln!("profiles: settings.toml's `{key} = {value}` isn't kept: a profile's options are its own since #744 \
                           (DEFAULT's and INVERTED's are the game's; a new profile's PROFILE OPTIONS set its own)");
            }
        }
        let profiles = Profiles { made, current, editing: None, acted_on: None, aim_hook, log };
        profiles.note(|| {
            let names: Vec<&str> = profiles.made.iter().map(|p| p.name.as_str()).collect();
            format!("profiles: {} made: {names:?}; in force: {} ({why}){}", names.len(), profiles.current.describe(&()),
                    aim_hook.map_or(String::new(), |a| format!("; {AIM_HOOK}={a} over its AIMING")))
        });
        let mut carried = !migrated;
        if migrated {
            match save_last(saves, global, &profiles.current.name) {
                Ok(()) if saves.folder().is_some() => carried = true,
                Ok(()) => eprintln!("profiles: INVERTED is in force for this run (settings.toml's `aim_invert = true`), but with no saves folder \
                                     it isn't kept as the last profile: settings.toml keeps the line for a run that can"),
                Err(why) => eprintln!("profiles: INVERTED is in force for this run (settings.toml's `aim_invert = true`), but isn't saved as the \
                                       last profile ({why}): settings.toml keeps the line for a later run"),
            }
        }
        (profiles, carried)
    }

    /// Prints a log line (`BF_PROFILE_LOG`), made only when there is a log.
    fn note(&self, text: impl FnOnce() -> String) {
        if self.log {
            println!("{}", text());
        }
    }

    /// The profile in force (its options are `Settings::profile`, but while PROFILE OPTIONS shows another's:
    /// `edited`).
    pub fn current(&self) -> &ProfileSave {
        &self.current
    }

    /// The profile PROFILE OPTIONS shows and saves: the one OPTIONS' list is editing (`ProfileParams::edit_row`),
    /// else the one in force.
    pub fn edited(&self) -> &ProfileSave {
        self.editing.as_ref().unwrap_or(&self.current)
    }

    /// The row (`rows`) of the made profile called `name`, exactly, if there is one.
    pub fn row_of(&self, name: &str) -> Option<usize> {
        self.made.iter().position(|p| p.name == name).map(|k| BUILT_IN_ROWS + k)
    }

    /// The row OPTIONS' list opens on (#771): the row last acted on there (`note_row`) if the list still has
    /// it, else the profile in force's (`current_row`). The game reselects the row of the id in its OPTIONS
    /// controller's +4 as the list is filled (0x105eaa-0x105eb0 into FUN_00102e10), and leaves the list's own
    /// choice if no row has it (FUN_00101a30's: the player's profile, else the last one, which Reloaded has as
    /// the one in force). The controller is static (0x4012b0, its +4 0 at the start), so the id lasts the run.
    /// Read from the code, not filmed.
    pub fn list_row(&self) -> usize {
        match &self.acted_on {
            Some(ListRow::NewProfile) => self.new_profile_row(),
            Some(ListRow::Made(name)) => self.row_of(name).unwrap_or_else(|| self.current_row()),
            None => self.current_row(),
        }
    }

    /// OPTIONS' list acted on row `row`, which it opens on next (`list_row`): its A and Y (FUN_001050a0 writes
    /// the +4 at 0x1050b6; Y selects "New Profile" and is A on it, 0x1064b0), its X on a made profile
    /// (FUN_00101e50), and a new profile made from it (S.vt+0x190 gives ENTER NAME's DONE the new id there).
    /// Nothing for a row that is neither a made profile's nor "New Profile".
    pub fn note_row(&mut self, row: usize) {
        if let Some(p) = self.made_at(row) {
            self.acted_on = Some(ListRow::Made(p.name.clone()));
        } else if row == self.new_profile_row() {
            self.acted_on = Some(ListRow::NewProfile);
        }
    }

    /// A new profile's name refused on OPTIONS' path: no row is remembered (0x7dbc0 sets the id out, the
    /// controller's +4, to none before it looks at the name: 0x7dbe3).
    pub fn forget_row(&mut self) {
        self.acted_on = None;
    }

    /// A map or a briefing starting from the menus (play_menu.rs `close_menu`): the profile in force's saved
    /// options in force, whatever PROFILE OPTIONS left in `Settings::profile` without its A or B (#771). No way off
    /// the page needs it: Reloaded's own safety net.
    pub fn end_edit(&mut self, settings: &mut ResMut<Settings>) {
        self.editing = None;
        let options = self.in_force(self.current.options);
        put(settings, options);
    }

    /// The profile `name` names: a built-in's in any case, or a made one's (its name or its file's stem, in
    /// any case: `find`); None if there is no such profile (#743's RESUME LAST test, S.vt+0x18c).
    pub fn named(&self, name: &str) -> Option<ProfileSave> {
        find(&self.made, name)
    }

    /// The made profiles' names, in SELECT PROFILE's order.
    pub fn made_names(&self) -> Vec<String> {
        self.made.iter().map(|p| p.name.clone()).collect()
    }

    /// A profile's name as SELECT PROFILE and JOIN CAMPAIGN show it: a built-in's in the run's language (its
    /// name's text id, `S_BUILT_INS`), a made one's as typed.
    pub fn shown_name(profile: &ProfileSave, strings: &HashMap<u32, String>) -> String {
        match BUILT_INS.iter().position(|b| *b == profile.name) {
            Some(k) if profile.built_in => strings.get(&S_BUILT_INS[k]).cloned().unwrap_or_else(|| profile.name.clone()),
            _ => profile.name.clone(),
        }
    }

    /// SELECT PROFILE's rows (FUN_00101a30 with the built-ins asked for, as the campaign path asks): DEFAULT,
    /// INVERTED, the made profiles, "New Profile".
    pub fn rows(&self, strings: &HashMap<u32, String>) -> Vec<String> {
        let word = |id: u32| strings.get(&id).cloned().unwrap_or_default();
        let mut rows: Vec<String> = S_BUILT_INS.iter().map(|&id| word(id)).collect();
        rows.extend(self.made.iter().map(|p| p.name.clone()));
        rows.push(word(S_NEW_PROFILE));
        rows
    }

    /// The row of "New Profile" (the last).
    pub fn new_profile_row(&self) -> usize {
        BUILT_IN_ROWS + self.made.len()
    }

    /// The row of the profile in force (FUN_00101a30 selects the controller's profile, else the last one).
    pub fn current_row(&self) -> usize {
        if self.current.built_in {
            return BUILT_INS.iter().position(|b| *b == self.current.name).unwrap_or(0);
        }
        self.made.iter().position(|p| p.name == self.current.name).map_or(0, |k| BUILT_IN_ROWS + k)
    }

    /// The made profile on row `row`, if it is one (Delete Profile's: FUN_00101e50 asks only for one).
    pub fn made_at(&self, row: usize) -> Option<&ProfileSave> {
        row.checked_sub(BUILT_IN_ROWS).and_then(|k| self.made.get(k))
    }

    /// The profile on row `row`: a built-in, a made one, or None for "New Profile".
    fn profile_at(&self, row: usize) -> Option<ProfileSave> {
        match row {
            0 | 1 => Some(ProfileSave::built_ins()[row].clone()),
            _ => self.made_at(row).cloned(),
        }
    }

    /// A new profile's name (0x7e310): "PLAYER" (h_1e390aaf) and the first number from 1 that no made profile
    /// has, `%03d` (the game compares the names exactly, wcscmp); None at the limit (the game's list, the
    /// built-ins with it, at 32: `MAX_PROFILES` made), where New Profile is refused (FUN_00101d30's box,
    /// h_f8b6c887). Reloaded's own: it also passes over a name `held` has (`name_held`: the files of the
    /// profiles' and the campaigns' folders, `Saves::stems_in_use`), so that the default is never refused
    /// (the game looks at its saved profiles alone, so a campaign named PLAYER001 would have the default
    /// refused); those don't count toward the limit.
    pub fn default_name(&self, strings: &HashMap<u32, String>, held: &[String]) -> Option<String> {
        if self.made.len() >= MAX_PROFILES {
            return None;
        }
        let player = strings.get(&S_PLAYER).cloned().unwrap_or_else(|| "PLAYER".into());
        (1..).map(|n| format!("{player}{n:03}")).find(|name| !self.made.iter().any(|p| &p.name == name) && !name_held(held, name))
    }

    /// The options a profile's give in force: its own, `BF_AIM_INVERT`'s AIMING over them while the hook holds.
    fn in_force(&self, options: ProfileOptions) -> ProfileOptions {
        match self.aim_hook {
            Some(aim) => ProfileOptions { aim_invert: aim, ..options },
            None => options,
        }
    }

    /// `profile` as the made list's entry of its name (after a save), if it is one.
    fn update_made(&mut self, profile: &ProfileSave) {
        if let Some(p) = self.made.iter_mut().find(|p| p.name == profile.name) {
            *p = profile.clone();
        }
    }
}

/// The made profile of this name in `made`: by its name, or (a hand-edited install file) its file's name in
/// any case (`saves::file_stem`, as the store finds a file).
fn find(made: &[ProfileSave], name: &str) -> Option<ProfileSave> {
    if let Some(k) = BUILT_INS.iter().position(|b| b.eq_ignore_ascii_case(name.trim())) {
        return Some(ProfileSave::built_ins()[k].clone());
    }
    let stem = saves::file_stem(name).map(|s| s.to_lowercase());
    made.iter().find(|p| p.name == name).or_else(|| made.iter().find(|p| stem.is_some() && saves::file_stem(&p.name).map(|s| s.to_lowercase()) == stem)).cloned()
}

/// Saves `name` as the last profile (the install file's `GlobalData`, 0x7b5f0's record), and only then puts
/// it in `global`, so that a save that fails is tried again at the next change (#744's review). Nothing when
/// it is the last profile already; Ok with no saves folder (the store's), where `global` alone has it.
fn save_last(saves: &mut Saves, global: &mut GlobalData, name: &str) -> Result<(), String> {
    if global.last_profile.as_deref() == Some(name) {
        return Ok(());
    }
    let next = GlobalData { last_profile: Some(name.to_string()), ..global.clone() };
    saves.save(&next, &())?;
    *global = next;
    Ok(())
}

/// Puts the options in force in the settings, only if they differ (so a reader's `is_changed` sees a change
/// only when there is one).
fn put(settings: &mut ResMut<Settings>, options: ProfileOptions) {
    if settings.profile != options {
        settings.profile = options;
    }
}

/// What the profiles' screens reach (one system parameter, so the front end's input system has them once,
/// beside the OPTIONS screen's, which holds it: play_settings_menu.rs `OptionsParams`): the profiles, the
/// saves, the install file's `GlobalData`, the status line and the character cheat SELECT PROFILE's A sets.
#[derive(SystemParam)]
pub struct ProfileParams<'w> {
    /// the run's profiles
    pub profiles: ResMut<'w, Profiles>,
    /// the saves folder
    pub saves: ResMut<'w, Saves>,
    /// the last profile (and campaign: #741)
    pub global: ResMut<'w, GlobalData>,
    /// the status line ("Saving...")
    pub console: ResMut<'w, Console>,
    /// the session's character cheat (#740, play_unlocks.rs: FUN_000f5510's GARNER check on SELECT
    /// PROFILE's A); the versus pages read it from here too (play_menu.rs `input`)
    pub cheat: ResMut<'w, super::unlocks::CharacterCheat>,
}

impl ProfileParams<'_> {
    /// Says "Saving..." on the status line for the game's second (0x7dbc0, 0x7df10).
    fn say_saving(&mut self, strings: &HashMap<u32, String>) {
        let text = strings.get(&super::mission::S_SAVING).cloned().unwrap_or_default();
        self.console.say(&text, SAVING_SECS);
    }

    /// The profile in force is now `profile`: its options in force, and the last profile saved if it changed
    /// (Reloaded's moment: the module notes; `save_last`).
    fn set_current(&mut self, profile: ProfileSave, settings: &mut ResMut<Settings>) {
        let options = self.profiles.in_force(profile.options);
        // (its options are in force from here: no other profile's are being edited)
        self.profiles.editing = None;
        self.profiles.current = profile;
        put(settings, options);
        let name = self.profiles.current.name.clone();
        if let Err(why) = save_last(&mut self.saves, &mut self.global, &name) {
            eprintln!("profiles: the last profile isn't saved: {why}");
        }
    }

    /// SELECT PROFILE's A on row `row` (FUN_000f55b0: the controller's profile is the row's): the profile in
    /// force, the last profile saved. False on "New Profile" (its own flow), and nothing changes.
    pub fn choose(&mut self, row: usize, settings: &mut ResMut<Settings>) -> bool {
        let Some(profile) = self.profiles.profile_at(row) else { return false };
        self.profiles.note(|| format!("profiles: chose {}", profile.describe(&())));
        self.set_current(profile, settings);
        true
    }

    /// RESUME LAST (#743, FUN_000f7560/0xf7140): the install file's last profile made the profile in force,
    /// with its options, if it is on disk (`Profiles::named`); None if there is no last profile or it isn't
    /// there. The game's session has the last profile in force already; Reloaded puts it in force again
    /// (`set_current`, which saves it as the last profile only if it wasn't already).
    pub fn choose_last(&mut self, settings: &mut ResMut<Settings>) -> Option<String> {
        let name = self.global.last_profile.clone()?;
        let profile = self.profiles.named(&name)?;
        self.profiles.note(|| format!("profiles: chose {} (RESUME LAST)", profile.describe(&())));
        let picked = profile.name.clone();
        self.set_current(profile, settings);
        Some(picked)
    }

    /// ENTER NAME's DONE on the campaign's path (FUN_00101ef0): the profile `name` made (`make`), in force and
    /// the last profile.
    pub fn create(&mut self, name: &str, settings: &mut ResMut<Settings>, strings: &HashMap<u32, String>) -> Result<(), String> {
        let profile = self.make(name, strings)?;
        self.set_current(profile, settings);
        Ok(())
    }

    /// The profile `name` made, its file created with DEFAULT's options and its two stats sections at zero
    /// (0x7dbc0 writes `profile`, `coop-playerstats` and `dm-playerstats`: play_profile_stats.rs `NewProfile`,
    /// #745), "Saving..." for a second. Not put in force: the campaign's New Profile does that (`create`), and
    /// OPTIONS' list's edits it like a row's (`edit_profile`, #771). Refused, in the game's words where it has
    /// them: an empty name, a built-in's, a name a made profile or a campaign has (by its file's name), one past
    /// the limit (`saves::name_refusal` for the profiles', then the store's own checks against the disk, the
    /// campaigns' files too: `Saves::create`, #774).
    pub fn make(&mut self, name: &str, strings: &HashMap<u32, String>) -> Result<ProfileSave, String> {
        let names = self.profiles.made_names();
        // (the campaigns' names are the store's to check, their files': a run without a folder keeps none)
        if let Some(words) = saves::name_refusal(Kind::Profile, name, &names, &[]) {
            self.profiles.note(|| format!("profiles: {name:?} isn't made: {words}"));
            return Err(words.to_string());
        }
        let profile = ProfileSave::new(name);
        if let Err(why) = self.saves.create(&NewProfile::new(profile.clone()), &()) {
            self.profiles.note(|| format!("profiles: {name:?} isn't made: {why}"));
            return Err(why);
        }
        self.profiles.note(|| format!("profiles: made {}", profile.describe(&())));
        let made = &mut self.profiles.made;
        made.push(profile.clone());
        made.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then_with(|| a.name.cmp(&b.name)));
        self.say_saving(strings);
        Ok(profile)
    }

    /// PROFILE OPTIONS opens on the profile in force: its own options in force (`BF_AIM_INVERT` is done with:
    /// the page shows, and saves, the profile's AIMING).
    pub fn edit(&mut self, settings: &mut ResMut<Settings>) {
        self.profiles.editing = None;
        self.profiles.aim_hook = None;
        put(settings, self.profiles.current.options);
    }

    /// PROFILE OPTIONS opens on row `row` of SELECT PROFILE, the A of OPTIONS' list (FUN_001050a0, #771):
    /// `edit_profile` of the row's profile. False, and nothing changes, on "New Profile" and past the rows: the
    /// caller opens no page then, so that the profile in force isn't edited by mistake.
    #[must_use]
    pub fn edit_row(&mut self, row: usize, settings: &mut ResMut<Settings>) -> bool {
        let Some(profile) = self.profiles.profile_at(row) else { return false };
        self.edit_profile(profile, settings);
        true
    }

    /// PROFILE OPTIONS opens on `profile` from OPTIONS' list (a row's, `edit_row`, or the one its New Profile
    /// just made): its options shown and saved, the profile in force left as it is (the game's controller edits
    /// the record of the id in its +4 and takes it for no player). The profile in force itself is `edit`.
    pub fn edit_profile(&mut self, profile: ProfileSave, settings: &mut ResMut<Settings>) {
        self.edit(settings);
        let current = &self.profiles.current;
        if profile.name != current.name || profile.built_in != current.built_in {
            self.profiles.note(|| format!("profiles: editing {} ({} stays in force)", profile.describe(&()), self.profiles.current.name));
            put(settings, profile.options);
            self.profiles.editing = Some(profile);
        }
    }

    /// PROFILE OPTIONS' A (FUN_00105110 through 0x7df10): the options shown saved into the profile edited
    /// (`Profiles::edited`), "Saving..." for a second; when that isn't the profile in force (#771), the one in
    /// force's options are in force again, as the page closes. Refused for a built-in (the store's: 0x7df10 never
    /// saves one) and for a file that isn't there or can't be written (the store's reason).
    pub fn accept(&mut self, settings: &mut ResMut<Settings>, strings: &HashMap<u32, String>) -> Result<(), String> {
        let mut profile = self.profiles.edited().clone();
        profile.options = settings.profile;
        if let Err(why) = self.saves.save(&profile, &()) {
            self.profiles.note(|| format!("profiles: {:?}'s options aren't saved: {why}", profile.name));
            return Err(why);
        }
        self.profiles.note(|| format!("profiles: saved {}", profile.describe(&())));
        self.profiles.update_made(&profile);
        if self.profiles.editing.take().is_some() {
            put(settings, self.profiles.in_force(self.profiles.current.options));
        } else {
            self.profiles.current = profile;
        }
        self.say_saving(strings);
        Ok(())
    }

    /// PROFILE OPTIONS' B (0x1060d0: the page's changes dropped): the profile in force's saved options in force
    /// again.
    pub fn revert(&mut self, settings: &mut ResMut<Settings>) {
        self.profiles.editing = None;
        let options = self.profiles.in_force(self.profiles.current.options);
        put(settings, options);
    }

    /// The delete box's A (FUN_00101e10 through S.vt+0x198, FUN_0007e0a0): the made profile on row `row`
    /// deleted, its file with it; DEFAULT in force if it was the one in force. Refused (the store's reason) if
    /// its file can't be deleted; nothing on a row that isn't a made profile.
    pub fn delete(&mut self, row: usize, settings: &mut ResMut<Settings>) -> Result<(), String> {
        let Some(name) = self.profiles.made_at(row).map(|p| p.name.clone()) else { return Ok(()) };
        self.saves.delete(Kind::Profile, &name)?;
        self.profiles.note(|| format!("profiles: deleted {name:?}"));
        self.profiles.made.retain(|p| p.name != name);
        if self.profiles.current.name == name && !self.profiles.current.built_in {
            let [default, _] = ProfileSave::built_ins();
            self.set_current(default, settings);
        }
        Ok(())
    }

    /// The OPTIONS screen's change of the options in force from `before` to `next` (its AIMING and Look
    /// Sensitivity rows, a reset of its Gameplay tab: play_settings_menu.rs `store`), the module notes' rule.
    /// AIMING changed ends `BF_AIM_INVERT`. On a made profile the change goes into its record and is saved
    /// ("Saving...", once while it shows: a held slider's steps don't queue a second each); a save the store
    /// refuses is said and the change stays in force. On a built-in, AIMING alone swaps it for the built-in
    /// of that AIMING (the game's pause AIMING, FUN_000f7960: DEFAULT and INVERTED differ in it alone), whose
    /// options `next` becomes; any other change is refused (false: nothing changes).
    pub fn options_changed(&mut self, before: ProfileOptions, next: &mut ProfileOptions, strings: &HashMap<u32, String>) -> bool {
        let aim = next.aim_invert != before.aim_invert;
        let others = ProfileOptions { aim_invert: before.aim_invert, ..*next } != before;
        if !aim && !others {
            return true;
        }
        // (PROFILE OPTIONS' other profile's options are in force, `edit_profile`: a store into the profile in force
        // would write them into its file. Only that page shows them: Reloaded's own safety net)
        if let Some(edited) = &self.profiles.editing {
            eprintln!("profiles: the change isn't stored: PROFILE OPTIONS still holds {:?}'s options", edited.name);
            return false;
        }
        if self.profiles.current.built_in {
            if others {
                self.profiles.note(|| format!("profiles: {} is built in: its options are the game's, so the change is refused", self.profiles.current.name));
                return false;
            }
            self.profiles.aim_hook = None;
            let [default, inverted] = ProfileSave::built_ins();
            let to = if next.aim_invert { inverted } else { default };
            self.profiles.note(|| format!("profiles: AIMING {}: {} in force for {}", if next.aim_invert { "INVERTED" } else { "STANDARD" }, to.name,
                                          self.profiles.current.name));
            *next = to.options;
            self.profiles.current = to;
            let name = self.profiles.current.name.clone();
            if let Err(why) = save_last(&mut self.saves, &mut self.global, &name) {
                eprintln!("profiles: the last profile isn't saved: {why}");
            }
            return true;
        }
        if aim {
            self.profiles.aim_hook = None;
        }
        let mut profile = self.profiles.current.clone();
        profile.options = ProfileOptions { aim_invert: if aim { next.aim_invert } else { profile.options.aim_invert }, ..*next };
        if !aim {
            // (the hook's AIMING stays in force, and the record keeps its own)
            next.aim_invert = before.aim_invert;
        }
        match self.saves.save(&profile, &()) {
            Ok(()) => {
                self.profiles.note(|| format!("profiles: saved {}", profile.describe(&())));
                let text = strings.get(&super::mission::S_SAVING).cloned().unwrap_or_default();
                self.console.say_once(&text, SAVING_SECS);
            }
            Err(why) => eprintln!("profiles: {:?}'s change isn't saved: {why}", profile.name),
        }
        self.profiles.update_made(&profile);
        self.profiles.current = profile;
        true
    }
}

/// Puts the profiles in the app, after the saves (play_saves.rs `plugin`, whose `Saves` and `GlobalData` it
/// reads) and the settings (whose `Moved` it takes out): the made profiles, the one in force
/// (`Profiles::start`) and its options in `Settings::profile`, `BF_AIM_INVERT` over AIMING; and the settings
/// file's lines of the moved keys dropped once the start has what they said (`settings::drop_moved`). No
/// system.
pub fn plugin(app: &mut App) {
    let env = Env::current();
    let log = env.on(LOG_HOOK);
    let aim_hook = env.get(AIM_HOOK).and_then(|text| match bool::parse(text) {
        Ok(aim) => Some(aim),
        Err(why) => {
            eprintln!("profiles: {AIM_HOOK}={text}: {why}; ignored");
            None
        }
    });
    let world = app.world_mut();
    let moved = world.remove_resource::<Moved>().unwrap_or_default();
    let (profiles, carried) = world.resource_scope(|world, mut saves: Mut<Saves>| {
        let mut global = world.resource_mut::<GlobalData>();
        Profiles::start(&mut saves, &mut global, &moved, aim_hook, log)
    });
    if carried && !moved.0.is_empty() {
        super::settings::drop_moved(world);
    }
    world.resource_mut::<Settings>().profile = profiles.in_force(profiles.current.options);
    world.insert_resource(profiles);
}

#[cfg(test)]
impl Profiles {
    /// The profiles of a run without a folder, with these made ones (in this order) and this one in force (a made
    /// one's name or a built-in's; DEFAULT without one), for this module's tests and the screens' that take them.
    pub(super) fn for_test(made: &[&str], current: Option<&str>) -> Profiles {
        let made: Vec<ProfileSave> = made.iter().map(|n| ProfileSave::new(n)).collect();
        let current = current.and_then(|n| find(&made, n)).unwrap_or_else(|| ProfileSave::built_ins()[0].clone());
        Profiles { made, current, editing: None, acted_on: None, aim_hook: None, log: false }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The profiles of a run without a folder (`Profiles::for_test`).
    fn profiles(made: &[&str], current: Option<&str>) -> Profiles {
        Profiles::for_test(made, current)
    }

    /// The words the string table gives the rows (English).
    fn strings() -> HashMap<u32, String> {
        HashMap::from([(S_BUILT_INS[0], "DEFAULT".into()), (S_BUILT_INS[1], "INVERTED".into()), (S_NEW_PROFILE, "New Profile".into()), (S_PLAYER, "PLAYER".into())])
    }

    /// SELECT PROFILE's rows: the built-ins, the made ones, New Profile; the profile in force's row; a made
    /// profile's row is one, the built-ins' and New Profile's aren't (Delete Profile's test).
    #[test]
    fn the_rows() {
        let p = profiles(&["PLAYER001", "Tex"], Some("Tex"));
        assert_eq!(p.rows(&strings()), ["DEFAULT", "INVERTED", "PLAYER001", "Tex", "New Profile"]);
        assert_eq!((p.current_row(), p.new_profile_row()), (3, 4));
        assert_eq!([0, 1, 2, 3, 4].map(|r| p.made_at(r).is_some()), [false, false, true, true, false]);
        assert_eq!(profiles(&[], None).current_row(), 0);
        let inverted = Profiles { current: ProfileSave::built_ins()[1].clone(), ..profiles(&[], None) };
        assert_eq!(inverted.current_row(), 1);
    }

    /// A new profile's name (0x7e310): PLAYER and the first number no made profile has (compared exactly);
    /// none at the limit; and, Reloaded's own, a name a file holds passed over, without counting toward the
    /// limit.
    #[test]
    fn a_new_profiles_name() {
        assert_eq!(profiles(&[], None).default_name(&strings(), &[]).as_deref(), Some("PLAYER001"));
        assert_eq!(profiles(&["PLAYER001", "PLAYER003"], None).default_name(&strings(), &[]).as_deref(), Some("PLAYER002"));
        assert_eq!(profiles(&["player001"], None).default_name(&strings(), &[]).as_deref(), Some("PLAYER001"), "wcscmp: exact");
        let held = ["player001".to_string(), "PLAYER002".to_string()];
        assert_eq!(profiles(&[], None).default_name(&strings(), &held).as_deref(), Some("PLAYER003"), "a campaign's name, in any case");
        let full: Vec<String> = (1..=MAX_PROFILES).map(|n| format!("P{n}")).collect();
        let names: Vec<&str> = full.iter().map(String::as_str).collect();
        assert_eq!(profiles(&names, None).default_name(&strings(), &[]), None);
        assert_eq!(profiles(&names[1..], None).default_name(&strings(), &held).as_deref(), Some("PLAYER003"), "held names don't count");
    }

    /// The last profile is found by name, a built-in's in any case, a made one's by its file's name in any
    /// case; a name of neither isn't.
    #[test]
    fn the_last_profile_is_found() {
        let made = vec![ProfileSave::new("Tex"), ProfileSave::new("PLAYER001")];
        assert_eq!(find(&made, "inverted").map(|p| (p.name, p.built_in)), Some(("INVERTED".into(), true)));
        assert_eq!(find(&made, "Tex").map(|p| p.name), Some("Tex".into()));
        assert_eq!(find(&made, "player001").map(|p| p.name), Some("PLAYER001".into()));
        assert!(find(&made, "Brutus").is_none());
    }

    /// A fresh folder for a test's files, under the system's temporary one, that goes when the test ends.
    struct Scratch(std::path::PathBuf);

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// Makes the folder (empty) for the test called `name`.
    fn scratch(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("bf_profiles_test_{}_{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }

    /// A test run's saves, in `dir` (or none), and the install file's `GlobalData` as `saves::plugin` reads it.
    fn saves_in(dir: Option<&Scratch>) -> (Saves, GlobalData) {
        let mut vars = vec![("BF_CAPTURE", "c:/caps")];
        let at = dir.map(|d| d.0.to_str().unwrap().to_string());
        if let Some(at) = &at {
            vars.push((saves::DIR_HOOK, at.as_str()));
        }
        let mut saves = Saves::new(&Env::of(&vars, None));
        let global = saves.load::<GlobalData>(saves::INSTALL, &()).ok().flatten().unwrap_or_default();
        (saves, global)
    }

    /// An older settings file's `aim_invert = true` (#744's review): INVERTED in force at the start, and the
    /// lines dropped only when INVERTED was written as the last profile, or when nothing needed carrying (its
    /// last line false, or a last profile there already). Kept when the save is refused (a folder where the
    /// install file is: it can't be read, so it is never written) and when there is no saves folder (the save
    /// is Ok and writes nothing), and then the last profile is tried again at the next choice.
    #[test]
    fn an_older_files_aiming_is_dropped_only_once_it_is_kept() {
        let aim = |values: &[&str]| Moved(values.iter().map(|v| ("aim_invert", v.to_string())).collect());
        // written: dropped
        let dir = scratch("written");
        let (mut saves, mut global) = saves_in(Some(&dir));
        let (p, carried) = Profiles::start(&mut saves, &mut global, &aim(&["true"]), None, false);
        assert_eq!((p.current.name.as_str(), carried, global.last_profile.as_deref()), ("INVERTED", true, Some("INVERTED")));
        assert_eq!(saves_in(Some(&dir)).1.last_profile.as_deref(), Some("INVERTED"), "in the file");
        // refused: kept, INVERTED in force all the same
        let dir = scratch("refused");
        std::fs::create_dir_all(dir.0.join("install.toml")).unwrap();
        let (mut saves, mut global) = saves_in(Some(&dir));
        let (p, carried) = Profiles::start(&mut saves, &mut global, &aim(&["true"]), None, false);
        assert_eq!((p.current.name.as_str(), carried, global.last_profile.as_deref()), ("INVERTED", false, None));
        // no folder: kept
        let (mut saves, mut global) = saves_in(None);
        let (p, carried) = Profiles::start(&mut saves, &mut global, &aim(&["true"]), None, false);
        assert_eq!((p.current.name.as_str(), carried), ("INVERTED", false));
        // nothing to carry: the last line that reads is false, or there is a last profile already
        let dir = scratch("nothing");
        let (mut saves, mut global) = saves_in(Some(&dir));
        let (p, carried) = Profiles::start(&mut saves, &mut global, &aim(&["true", "false", "maybe"]), None, false);
        assert_eq!((p.current.name.as_str(), carried, global.last_profile.as_deref()), ("DEFAULT", true, None));
        let mut global = GlobalData { last_profile: Some("DEFAULT".into()), ..GlobalData::default() };
        let (p, carried) = Profiles::start(&mut saves, &mut global, &aim(&["true"]), None, false);
        assert_eq!((p.current.name.as_str(), carried), ("DEFAULT", true));
        // a last profile that isn't saved is tried again at the next change
        let dir = scratch("again");
        std::fs::create_dir_all(dir.0.join("install.toml")).unwrap();
        let (mut saves, mut global) = saves_in(Some(&dir));
        assert!(save_last(&mut saves, &mut global, "INVERTED").is_err());
        assert_eq!(global.last_profile, None, "not taken: the next change tries again");
    }

    /// The hook's AIMING is over the profile's options in force while it holds.
    #[test]
    fn the_hook_is_over_aiming() {
        let mut p = profiles(&[], None);
        p.aim_hook = Some(true);
        assert!(p.in_force(ProfileOptions::default()).aim_invert);
        p.aim_hook = None;
        assert!(!p.in_force(ProfileOptions::default()).aim_invert);
    }

    /// OPTIONS' list's A (#771): PROFILE OPTIONS on a row edits that profile and leaves the one in force: its A
    /// saves the row's and puts the one in force's options back, its B drops the change; on the row of the
    /// profile in force it is `edit`; "New Profile"'s row edits nothing.
    #[test]
    fn options_list_edits_the_rows_profile() {
        let mut world = World::new();
        world.insert_resource(profiles(&["PLAYER001", "Tex"], Some("PLAYER001")));
        world.insert_resource(Saves::new(&Env::of(&[("BF_CAPTURE", "c:/caps")], None)));
        world.init_resource::<GlobalData>();
        world.init_resource::<Console>();
        world.init_resource::<super::super::unlocks::CharacterCheat>();
        world.init_resource::<Settings>();
        let mut state = bevy::ecs::system::SystemState::<(ProfileParams, ResMut<Settings>)>::new(&mut world);
        let (mut keep, mut settings) = state.get_mut(&mut world);
        let none = HashMap::new();
        let in_force = |keep: &ProfileParams| keep.profiles.current.name.clone();
        // (PLAYER001 is row 2, in force; Tex row 3)
        assert!(keep.edit_row(3, &mut settings));
        assert_eq!((keep.profiles.edited().name.as_str(), in_force(&keep).as_str()), ("Tex", "PLAYER001"));
        settings.profile.aim_invert = true;
        keep.accept(&mut settings, &none).unwrap();
        assert!(keep.profiles.made_at(3).unwrap().options.aim_invert, "saved into Tex");
        assert!(!keep.profiles.made_at(2).unwrap().options.aim_invert);
        assert!(!settings.profile.aim_invert, "PLAYER001's options in force again");
        assert_eq!((keep.profiles.edited().name.as_str(), in_force(&keep).as_str()), ("PLAYER001", "PLAYER001"));
        // B: the change dropped, the record as it was
        assert!(keep.edit_row(3, &mut settings));
        assert!(settings.profile.aim_invert, "Tex's saved options are shown");
        settings.profile.vibration = false;
        keep.revert(&mut settings);
        assert!(!settings.profile.aim_invert && settings.profile.vibration);
        assert!(keep.profiles.made_at(3).unwrap().options.vibration);
        // the row in force: `edit`, whose A updates the one in force
        assert!(keep.edit_row(2, &mut settings));
        assert_eq!(keep.profiles.editing, None);
        settings.profile.aim_invert = true;
        keep.accept(&mut settings, &none).unwrap();
        assert!(keep.profiles.current.options.aim_invert && settings.profile.aim_invert);
        // New Profile's row
        assert!(!keep.edit_row(4, &mut settings));
    }

    /// A world a `ProfileParams` is had from, its saves in `dir`: PLAYER001's and Tex's files made there,
    /// PLAYER001 in force, and no install file.
    fn keep_world(dir: &Scratch) -> World {
        let (mut saves, global) = saves_in(Some(dir));
        for name in ["PLAYER001", "Tex"] {
            saves.create(&ProfileSave::new(name), &()).unwrap();
        }
        let mut world = World::new();
        world.insert_resource(profiles(&["PLAYER001", "Tex"], Some("PLAYER001")));
        world.insert_resource(saves);
        world.insert_resource(global);
        world.init_resource::<Console>();
        world.init_resource::<super::super::unlocks::CharacterCheat>();
        world.init_resource::<Settings>();
        world
    }

    /// The modification time `age` gives a file: a year after 1970, which no write of a test run has.
    fn long_ago() -> std::time::SystemTime {
        std::time::UNIX_EPOCH + std::time::Duration::from_secs(365 * 24 * 3600)
    }

    /// Every file under `dir` (the saves folder, its `profiles` folder too), from it, with `/` between.
    fn files(dir: &std::path::Path) -> Vec<String> {
        let (mut found, mut dirs) = (vec![], vec![dir.to_path_buf()]);
        while let Some(d) = dirs.pop() {
            for path in std::fs::read_dir(&d).unwrap().flatten().map(|e| e.path()) {
                if path.is_dir() {
                    dirs.push(path);
                } else {
                    found.push(path.strip_prefix(dir).unwrap().to_string_lossy().replace('\\', "/"));
                }
            }
        }
        found.sort();
        found
    }

    /// Puts the files' modification times back to `long_ago`, so that a write to any of them shows (`written`).
    fn age(dir: &std::path::Path) {
        for name in files(dir) {
            std::fs::File::options().write(true).open(dir.join(name)).unwrap().set_modified(long_ago()).unwrap();
        }
    }

    /// The files of `dir` written since `age`, the new ones among them.
    fn written(dir: &std::path::Path) -> Vec<String> {
        files(dir).into_iter().filter(|name| std::fs::metadata(dir.join(name)).unwrap().modified().unwrap() != long_ago()).collect()
    }

    /// OPTIONS' list's edit (#771) writes the edited profile's file alone: not the one in force's, and no install
    /// file, the last profile being no choice of this path's. Its B writes nothing.
    #[test]
    fn options_list_writes_the_edited_profiles_file_alone() {
        let dir = scratch("list_writes");
        let mut world = keep_world(&dir);
        age(&dir.0);
        let mut state = bevy::ecs::system::SystemState::<(ProfileParams, ResMut<Settings>)>::new(&mut world);
        let (mut keep, mut settings) = state.get_mut(&mut world);
        assert!(keep.edit_row(3, &mut settings));
        settings.profile.aim_invert = true;
        keep.revert(&mut settings);
        assert!(written(&dir.0).is_empty(), "B writes nothing");
        assert!(keep.edit_row(3, &mut settings));
        settings.profile.aim_invert = true;
        keep.accept(&mut settings, &HashMap::new()).unwrap();
        assert_eq!(written(&dir.0), ["profiles/Tex.toml"]);
        assert!(!dir.0.join("install.toml").exists());
        assert_eq!(keep.global.last_profile, None);
    }

    /// A refused save (the file gone from under the page) keeps the edit: the row's profile still edited, its
    /// options still shown, the one in force as it was. B then drops them.
    #[test]
    fn a_refused_save_keeps_the_edit() {
        let dir = scratch("refused_save");
        let mut world = keep_world(&dir);
        let mut state = bevy::ecs::system::SystemState::<(ProfileParams, ResMut<Settings>)>::new(&mut world);
        let (mut keep, mut settings) = state.get_mut(&mut world);
        assert!(keep.edit_row(3, &mut settings));
        settings.profile.aim_invert = true;
        std::fs::remove_file(dir.0.join("profiles").join("Tex.toml")).unwrap();
        assert!(keep.accept(&mut settings, &HashMap::new()).is_err());
        assert_eq!(keep.profiles.editing.as_ref().map(|p| p.name.as_str()), Some("Tex"));
        assert!(settings.profile.aim_invert, "the page's change is still shown");
        assert_eq!(keep.profiles.current.name, "PLAYER001");
        assert!(!keep.profiles.current.options.aim_invert);
        keep.revert(&mut settings);
        assert!(keep.profiles.editing.is_none() && !settings.profile.aim_invert);
    }

    /// OPTIONS' list's New Profile makes the profile and takes none: the one in force, the last profile and the
    /// install file are as they were, and its page edits it without taking it.
    #[test]
    fn a_profile_made_from_options_is_not_taken() {
        let dir = scratch("made_not_taken");
        let mut world = keep_world(&dir);
        world.resource_mut::<GlobalData>().last_profile = Some("PLAYER001".into());
        age(&dir.0);
        let mut state = bevy::ecs::system::SystemState::<(ProfileParams, ResMut<Settings>)>::new(&mut world);
        let (mut keep, mut settings) = state.get_mut(&mut world);
        let made = keep.make("Hawk", &HashMap::new()).unwrap();
        assert_eq!(keep.profiles.current.name, "PLAYER001");
        assert_eq!(keep.global.last_profile.as_deref(), Some("PLAYER001"));
        assert_eq!(written(&dir.0), ["profiles/Hawk.toml"]);
        assert!(!dir.0.join("install.toml").exists());
        keep.edit_profile(made, &mut settings);
        assert_eq!((keep.profiles.edited().name.as_str(), keep.profiles.current.name.as_str()), ("Hawk", "PLAYER001"));
    }

    /// A new profile can't take a campaign's name, in any case (#774): refused in the game's words, nothing made.
    #[test]
    fn a_campaigns_name_is_taken() {
        let dir = scratch("campaigns_name");
        let mut world = keep_world(&dir);
        std::fs::create_dir_all(dir.0.join("campaigns")).unwrap();
        std::fs::write(dir.0.join("campaigns").join("Camp.toml"), "version = 1\n[campaign]\nname = \"Camp\"\n").unwrap();
        let mut state = bevy::ecs::system::SystemState::<(ProfileParams, ResMut<Settings>)>::new(&mut world);
        let (mut keep, _) = state.get_mut(&mut world);
        for name in ["Camp", "CAMP", "camp"] {
            assert_eq!(keep.make(name, &HashMap::new()), Err("A saved game by that name already exists.".into()), "{name}");
        }
        assert_eq!(keep.profiles.made_names(), ["PLAYER001", "Tex"]);
        assert_eq!(files(&dir.0).iter().filter(|f| f.starts_with("profiles/")).count(), 2);
    }

    /// A profile whose file can't be deleted stays listed and in force (#771).
    #[test]
    fn a_profile_that_cant_be_deleted_stays() {
        let dir = scratch("undeletable");
        let mut world = keep_world(&dir);
        let path = dir.0.join("profiles").join("PLAYER001.toml");
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        let mut state = bevy::ecs::system::SystemState::<(ProfileParams, ResMut<Settings>)>::new(&mut world);
        let (mut keep, mut settings) = state.get_mut(&mut world);
        assert_eq!(keep.delete(2, &mut settings), Err("The profile's save file couldn't be deleted.".into()));
        assert_eq!(keep.profiles.made_names(), ["PLAYER001", "Tex"]);
        assert_eq!(keep.profiles.current.name, "PLAYER001");
    }

    /// A row that isn't a profile's opens nothing; while another profile's options are shown, the OPTIONS
    /// screen's rows store nothing into the one in force; `end_edit` puts its options back, and so does a
    /// choice of a profile.
    #[test]
    fn nothing_reaches_the_one_in_force_while_another_is_edited() {
        let dir = scratch("another_edited");
        let mut world = keep_world(&dir);
        let mut state = bevy::ecs::system::SystemState::<(ProfileParams, ResMut<Settings>)>::new(&mut world);
        let (mut keep, mut settings) = state.get_mut(&mut world);
        assert!(!keep.edit_row(99, &mut settings) && keep.profiles.editing.is_none());
        assert!(keep.edit_row(3, &mut settings));
        age(&dir.0);
        let before = settings.profile;
        let mut next = before;
        next.vibration = !next.vibration;
        assert!(!keep.options_changed(before, &mut next, &HashMap::new()));
        assert!(written(&dir.0).is_empty());
        assert!(keep.profiles.current.options.vibration);
        settings.profile.aim_invert = true;
        keep.profiles.end_edit(&mut settings);
        assert!(keep.profiles.editing.is_none());
        assert_eq!(settings.profile, keep.profiles.current.options);
        // (the one in force's own page too, left without its A or B)
        keep.edit(&mut settings);
        settings.profile.look_sensitivity = 1.0;
        keep.profiles.end_edit(&mut settings);
        assert_eq!(settings.profile, keep.profiles.current.options);
        assert!(keep.edit_row(3, &mut settings));
        assert!(keep.choose(2, &mut settings));
        assert!(keep.profiles.editing.is_none());
    }

    /// OPTIONS' list opens on the row last acted on there, else the one in force's; a profile gone since, or a
    /// refused name, leaves the one in force's.
    #[test]
    fn options_list_opens_on_the_row_last_acted_on() {
        let mut p = profiles(&["PLAYER001", "Tex"], Some("PLAYER001"));
        assert_eq!(p.list_row(), 2, "at first: the one in force's");
        p.note_row(3);
        assert_eq!(p.list_row(), 3);
        p.note_row(4);
        assert_eq!(p.list_row(), 4, "New Profile");
        p.note_row(0);
        p.note_row(99);
        assert_eq!(p.list_row(), 4, "neither a made profile's nor New Profile's: as it was");
        p.note_row(3);
        p.made.retain(|q| q.name != "Tex");
        assert_eq!(p.list_row(), 2, "Tex is gone: the one in force's");
        p.note_row(3);
        p.forget_row();
        assert_eq!(p.list_row(), 2);
    }
}
