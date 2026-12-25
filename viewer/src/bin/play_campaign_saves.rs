//! The campaigns' saves (#741, the saving epic #27's second ticket; viewer/docs/saves.md § Campaigns,
//! viewer/docs/campaign.md, viewer/docs/mission.md): when the game writes a campaign's file, what it puts
//! in its flags first, and the level a saved campaign starts at. The store is play_saves.rs's
//! (`Saves`, `CampaignSave`); the front end's SELECT CAMPAIGN, ENTER NAME and START use these
//! (play_campaign_menus.rs), and so do a zone's end (play_mission.rs) and a mission's (play_endmenu.rs).
//!
//! **The moments**, each the session's own function with its campaign's save (vtable +0x1f0, 0x7ee90)
//! at its heart:
//!  * START on JOIN CAMPAIGN: FUN_00084d50 runs the session's +0x1fc (0x7ede0, `restart`) for the level
//!    START plays, then FUN_00102210 saves the install file's last campaign and profile (0x7b5f0,
//!    `played`: the `GlobalData` resource play_saves.rs's plugin reads once as Reloaded starts, #744);
//!  * a zone's end (the level-over trigger after a zone-trigger asked for the next zone, 0x207fe0 ->
//!    +0x1f4, 0x7ed30, `zone_end`);
//!  * a mission's end (the end screen's success, FUN_00106d10 -> +0x1f8, 0x7ec40, `mission_end`).
//!
//! 0x7ee90 returns false unless the mode is a campaign's and there is a flag tree; it then sets the
//! progress and the zone to resume at in the tree (0x7e9b0, `Campaign::mark_progress`), and only with a
//! current campaign entry (the session's +0x58c: `Campaign::save`, which a run started at a map has not)
//! shows "Saving..." for 1 s and writes the file (FUN_0007f4b0, OPEN_EXISTING, then FUN_0007f2c0). What
//! it returns gates the install file's save that follows at a zone's and a mission's end (FUN_0007ba50,
//! the unlocks, #739: 0x7ed90, 0x7ece3).
//!
//! The squad's state (#231): at a zone's end `play_mission.rs` fills the save-game slots and the squad
//! store (`Campaign::save_squad`: FUN_000816f0 each slot, FUN_00081d10 the store) before `zone_end` saves
//! them, and at a later zone's start `play_flags.rs` `begin_level` keeps and `restore_squad` restores them
//! (FUN_00129080); `play_inventory.rs` `start` restores the store. Not done: FUN_00082980, FUN_00083a50,
//! FUN_00083c20 (the zone's cash, its DNA and its operatives lost into the save game: #496 and later
//! tickets), FUN_000820d0 and FUN_000823b0 (the players' character records) and the session's +0x150 at a
//! mission's first zone (0x7ff50, the players' slots moved off the extra marines): Reloaded has one
//! player and no records of its own for them. The member fields h_f02f13eb / h_10323f44, the stores'
//! shared HUD front pair per member and the per-member inventories (Reloaded has one squad store) aren't
//! modelled.

use bevy::prelude::*;
use bf_viewer::bf::campaign::{Campaign as Missions, Mission};
use bf_viewer::bf::gameflags::GameFlags;

use super::flags::{first_zone, Campaign, RESUME_ZONE};
use super::saves::{name_held, CampaignSave, GlobalData, Saves, MAX_CAMPAIGNS};

/// Puts the campaigns' saves in the app: the list's messages shown (`CampaignSaves`, none yet). The install
/// file's last campaign is the `GlobalData` resource play_saves.rs's plugin reads once as Reloaded starts
/// (#744), which `played` sets and saves. No system: the schedule is the one Reloaded had without it.
pub fn plugin(app: &mut App) {
    app.init_resource::<CampaignSaves>();
}

/// The campaigns' state for the run (a resource, `plugin`): SELECT CAMPAIGN's list's messages already shown.
#[derive(Resource, Default)]
pub struct CampaignSaves {
    /// the list's messages (an unreadable save, more than the limit: `Listing::messages`) shown this run,
    /// in SELECT CAMPAIGN's message box: each once a run, as the game's start queued them once
    /// (session+0x6b8, FUN_0007aa00)
    pub told: Vec<String>,
}

/// START on JOIN CAMPAIGN's FUN_00102210 (the session's +0x1e8 record, then +0x1ec, 0x7b5f0): the campaign
/// started becomes the install file's last campaign (`global-data`'s `last-campaign`) and `profile`, the
/// profile in force's name, its last profile, saved with 0x7b5f0 ("Saving..." for 0.5 s, the caller's
/// status line). FUN_00102210 sets each only when given: with no campaign the last campaign stays. The
/// record saved is a copy of the run's one record (`global`: the store's rule for the install file, a load
/// at every START could mark it on a passing lock and block its saves for the run, saves.md), which takes
/// the values only once the save went, as play_profiles.rs's `save_last` does (#744's review): a save that
/// fails leaves `global` as the file has it. With no saves folder the save is Ok and writes nothing (the
/// store's), and `global` alone has them. Whether it wrote.
pub fn played(global: &mut GlobalData, saves: &mut Saves, campaign: Option<&str>, profile: &str) -> bool {
    let last_campaign = campaign.map(str::to_string).or(global.last_campaign.clone());
    let next = GlobalData { last_campaign, last_profile: Some(profile.to_string()), ..global.clone() };
    if saves.save(&next, &()).is_err() {
        return false;
    }
    *global = next;
    saves.folder().is_some()
}

/// The session's +0x19c (0x7e1f0), New Campaign's name: `word` (h_eedaa81e "CAMP") and the first number
/// from 1, as `%03d` (the format 0x40dc5c), that no campaign in `names` has; None with the game's limit
/// of campaigns there already (`MAX_CAMPAIGNS`: FUN_000f3d40 shows its box then). The game compares
/// names as they are (wcscmp); Reloaded in any case, as Windows finds a file so and the store would
/// refuse a name a file of another case has.
///
/// Reloaded's own: it also passes over a name `held` has (`name_held`: the files of the campaigns' and the
/// profiles' folders, `Saves::stems_in_use`, and the profiles made this run), so that a default is never
/// refused (the game looks at its saved campaigns alone, so a profile named QUICK001 would have its QUICK
/// CAMPAIGN refused every time). Those don't count toward the limit.
pub fn default_name(names: &[String], held: &[String], word: &str) -> Option<String> {
    if names.len() >= MAX_CAMPAIGNS {
        return None;
    }
    (1..).map(|n| format!("{word}{n:03}")).find(|name| !names.iter().any(|t| t.eq_ignore_ascii_case(name)) && !name_held(held, name))
}

/// The level a saved campaign's START plays (FUN_000f4c00): the mission SELECT MISSION gives
/// (`selected`), or, with no such screen (a new campaign's: FUN_000f3fb0 skips it), the mission the
/// save resumes in. A selected mission starts at the zone its flags name (`RESUME_ZONE`) when that
/// zone is one of its own (the mission in progress resumes where it stopped), else at its first
/// zone; without a selected mission the zone the flags name, when one of the campaign's missions has
/// it, else the first mission's first zone (a finished campaign's, whose zone is 0). The level's id
/// (`Mission::id`, the briefing's), the zone's index in it and its archive.
pub fn start_level(missions: &Missions, flags: &GameFlags) -> Option<(u32, usize, String)> {
    start_level_for(missions, flags, None)
}

/// `start_level` with the mission SELECT MISSION took (#742), if any: that mission's zone, never
/// another's.
pub fn start_level_for(missions: &Missions, flags: &GameFlags, selected: Option<&Mission>) -> Option<(u32, usize, String)> {
    let zone = flags.value(&RESUME_ZONE).map_or(0, |v| v.as_int() as u32);
    if let Some(m) = selected {
        if let Some((_, z)) = missions.zone_by_hash(zone).filter(|(rm, _)| rm.id == m.id) {
            let index = m.zones.iter().position(|y| y.file == z.file).unwrap_or(0);
            return Some((m.id, index, z.file.clone()));
        }
        return Some((m.id, 0, m.zones.first()?.file.clone()));
    }
    if let Some((m, z)) = missions.zone_by_hash(zone) {
        let index = m.zones.iter().position(|y| y.file == z.file).unwrap_or(0);
        return Some((m.id, index, z.file.clone()));
    }
    let first = missions.missions.iter().find(|m| m.id != 0 && m.day > 0)?;
    Some((first.id, 0, first.zones.first()?.file.clone()))
}

/// The session's save, 0x7ee90, in a campaign (the callers' mode), for the level asked for
/// (`requested`), the one just played (`previous`) and whether nothing is asked for after the last
/// mission (`last`): nothing without a flag tree; else the progress and the zone to resume at set
/// (`Campaign::mark_progress`, 0x7e9b0), then, with a current campaign (`Campaign::save`), its file
/// written over its defaults (`Saves::save`: OPEN_EXISTING, so a campaign whose file has gone isn't made
/// again). Whether there is a current campaign (the game's "Saving..." for 1 s is queued then, before
/// the write) and whether the file was written (what 0x7ee90 returns: false in a run without a saves
/// folder too, so nothing that follows it saves there either).
fn save(c: &mut Campaign, missions: &Missions, defaults: &GameFlags, saves: &mut Saves, (requested, previous, last): (Option<&str>, &str, bool),
        why: &str) -> (bool, bool) {
    if c.flags.is_empty() {
        return (false, false);
    }
    c.mark_progress(missions, requested, previous, last);
    let Some(name) = c.save.clone() else {
        if log_on() {
            println!("campaign: not saved at {why}: the run has no campaign of its own (a map's run)");
        }
        return (false, false);
    };
    let result = saves.save(&CampaignSave { name: name.clone(), flags: c.flags.clone(), last_character: c.last_character }, defaults);
    let wrote = result.is_ok() && saves.folder().is_some();
    if log_on() {
        match &result {
            Ok(()) if wrote => println!("campaign: {name:?} saved at {why}"),
            Ok(()) => println!("campaign: {name:?} not saved at {why}: the run has no saves folder"),
            Err(e) => println!("campaign: {name:?} not saved at {why}: {e}"),
        }
    }
    (true, wrote)
}

/// The session's +0x1fc (0x7ede0), from START's FUN_00084d50 (and the game's Replay Mission, not yet
/// routed here): nothing for a level no mission has (its +0x6c gives none: 0x7ee0b); else, for the
/// level started (`level`), a later zone of its mission has its extra marines put out first
/// (FUN_00082160, `Campaign::extras_out`; its mission's first zone runs the session's +0x150 instead,
/// the players' slots: not Reloaded's), then the campaign saved (0x7ee90, `save`), after which 0x7ede0
/// queues "Saving Campaign..." for 1 s itself (0x7ee4b-0x7ee6d; Reloaded's caller says it on the status
/// line). Whether there is a current campaign, and whether the file was written.
pub fn restart(c: &mut Campaign, missions: &Missions, defaults: &GameFlags, saves: &mut Saves, level: &str) -> (bool, bool) {
    let mission = missions.mission_of(level);
    if mission.is_none() {
        return (false, false);
    }
    if !first_zone(mission, level) {
        c.extras_out(missions, Some(level));
    }
    save(c, missions, defaults, saves, (Some(level), "", false), "START (0x7ede0, from FUN_00084d50)")
}

/// A zone's end (the session's +0x1f4, 0x7ed30; the level-over trigger runs it after a zone-trigger asked
/// for the next zone, `next`; without one the level asked for is still this zone, `current`): the extra
/// marines of the zone asked for put out (FUN_00082160), then the campaign saved (0x7ee90, `save`).
/// The caller's status line: "Saving..." (1 s) with a current campaign, FUN_0007ba50's "Saving..." (0.5
/// s) when the file was written and the unlocks were too, then "Saving Campaign..." (1 s). Whether there
/// is a current campaign, and whether the file was written.
pub fn zone_end(c: &mut Campaign, missions: &Missions, defaults: &GameFlags, saves: &mut Saves, current: &str, next: Option<&str>) -> (bool, bool) {
    let requested = next.filter(|n| !n.is_empty()).unwrap_or(current);
    c.extras_out(missions, Some(requested));
    save(c, missions, defaults, saves, (Some(requested), current, false), "the zone's end (0x7ed30)")
}

/// A mission's end (the session's +0x1f8, 0x7ec40, from the end screen's success, FUN_00106d10): the
/// mission played (`current`, a zone of it) becomes the level before (+0x64), and the first zone of the
/// next mission (+0x70, 0x84b60: `Missions::next_mission`) is asked for, or after the last mission
/// nothing (then 0x7ee90's `last`: the progress the day after The Anvil's, the zone 0); the extra marines
/// of that zone put out (FUN_00082160), and the campaign saved (0x7ee90, `save`). Whether there is a
/// current campaign, and whether the file was written.
pub fn mission_end(c: &mut Campaign, missions: &Missions, defaults: &GameFlags, saves: &mut Saves, current: &str) -> (bool, bool) {
    let next = missions.mission_of(current).and_then(|(m, _)| missions.next_mission(m)).and_then(|m| m.zones.first()).map(|z| z.file.clone());
    c.extras_out(missions, next.as_deref());
    save(c, missions, defaults, saves, (next.as_deref(), current, next.is_none()), "the mission's end (0x7ec40, from FUN_00106d10)")
}

/// BF_FLAG_LOG is set: the saves' lines go with the flag writes they follow.
fn log_on() -> bool {
    std::env::var("BF_FLAG_LOG").is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::bf::campaign::{Mission, Zone};
    use bf_viewer::bf::hash::h;

    /// The campaign's missions as far as the saves need them: the tutorial (day 1), Rescue Brutus (3, two
    /// zones) and a multiplayer map (-1, no id).
    fn missions() -> Missions {
        let zone = |f: &str, lacks: usize| Zone { file: f.into(), unavailable: vec![1; lacks] };
        Missions {
            squad: vec![h("tex")],
            extras: vec![10, 11, 12],
            missions: vec![
                Mission { id: h("m00"), zones: vec![zone("tutorial", 3)], day: 1, ..Mission::default() },
                Mission { id: h("m01"), zones: vec![zone("m01_a", 3), zone("m01_b", 2)], day: 3, ..Mission::default() },
                Mission { id: 0, zones: vec![zone("mp1", 0)], day: -1, ..Mission::default() },
            ],
            flags_file: "default-gameflags".into(),
            ..Missions::default()
        }
    }

    /// New Campaign's name (0x7e1f0): CAMP001 with nothing saved, the first number free in any case, none
    /// at the limit; and, Reloaded's own, a name held by a file or a profile passed over, without counting
    /// toward the limit.
    #[test]
    fn the_default_name_is_the_first_free() {
        let strings = |s: &[&str]| s.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(default_name(&[], &[], "CAMP").as_deref(), Some("CAMP001"));
        let names = strings(&["camp001", "QUICK001", "CAMP003"]);
        assert_eq!(default_name(&names, &[], "CAMP").as_deref(), Some("CAMP002"));
        let held = strings(&["quick001", "CAMP002", "QUICK002"]);
        assert_eq!(default_name(&[], &held, "QUICK").as_deref(), Some("QUICK003"), "a profile's name, in any case");
        assert_eq!(default_name(&names, &held, "CAMP").as_deref(), Some("CAMP004"));
        let full: Vec<String> = (1..=MAX_CAMPAIGNS).map(|n| format!("X{n}")).collect();
        assert_eq!(default_name(&full, &[], "CAMP"), None);
        assert_eq!(default_name(&full[1..], &held, "CAMP").as_deref(), Some("CAMP001"), "held names don't count toward the limit");
    }

    /// START's level (FUN_000f4c00 without SELECT MISSION): the zone the flags name, m01_b at its index;
    /// else, for 0 or a zone no mission has, the first mission's first zone, never the multiplayer map.
    #[test]
    fn a_saved_campaign_starts_at_its_zone() {
        let m = missions();
        let mut flags = GameFlags::default();
        assert_eq!(start_level(&m, &flags), Some((h("m00"), 0, "tutorial".into())), "no such flag: the tutorial");
        flags = flags_with_resume(h("m01_b"));
        assert_eq!(start_level(&m, &flags), Some((h("m01"), 1, "m01_b".into())));
        flags = flags_with_resume(h("m09_c"));
        assert_eq!(start_level(&m, &flags), Some((h("m00"), 0, "tutorial".into())));
    }

    /// SELECT MISSION's START (#742): the mission selected starts at its first zone; the mission
    /// the save resumes in starts at the zone it stopped at (m01_b), and another selected mission
    /// doesn't take that zone.
    #[test]
    fn a_selected_mission_starts_at_its_own_zone() {
        let m = missions();
        let flags = flags_with_resume(h("m01_b"));
        let m01 = m.missions.iter().find(|x| x.id == h("m01")).unwrap();
        let m00 = m.missions.iter().find(|x| x.id == h("m00")).unwrap();
        assert_eq!(start_level_for(&m, &flags, Some(m01)), Some((h("m01"), 1, "m01_b".into())), "the resumed mission resumes its zone");
        assert_eq!(start_level_for(&m, &flags, Some(m00)), Some((h("m00"), 0, "tutorial".into())), "another mission starts at its first zone");
        let fresh = GameFlags::default();
        assert_eq!(start_level_for(&m, &fresh, Some(m01)), Some((h("m01"), 0, "m01_a".into())));
    }

    /// START's last campaign and profile (`played`, #744's review): saved together, and in the run's record
    /// only once saved, so that neither undoes the other; a refused save (a folder where the install file
    /// is: it can't be read, so it is never written) leaves the record as it was; with no saves folder the
    /// record has them and nothing is written.
    #[test]
    fn the_last_campaign_and_profile_are_kept_once_saved() {
        use super::super::saves::{DIR_HOOK, INSTALL};
        use super::super::settings::Env;
        let dir = std::env::temp_dir().join(format!("bf_campaign_saves_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let saves_in = |at: Option<&std::path::Path>| {
            let mut vars = vec![("BF_CAPTURE", "c:/caps".to_string())];
            if let Some(at) = at {
                vars.push((DIR_HOOK, at.to_str().unwrap().to_string()));
            }
            let vars: Vec<(&str, &str)> = vars.iter().map(|(k, v)| (*k, v.as_str())).collect();
            let mut saves = Saves::new(&Env::of(&vars, None));
            let global = saves.load::<GlobalData>(INSTALL, &()).ok().flatten().unwrap_or_default();
            (saves, global)
        };
        // written: both in the record and in the file, a later START's profile keeping the campaign's line
        std::fs::create_dir_all(&dir).unwrap();
        let (mut saves, mut global) = saves_in(Some(&dir));
        assert!(played(&mut global, &mut saves, Some("CAMP001"), "TEX"));
        assert_eq!((global.last_campaign.as_deref(), global.last_profile.as_deref()), (Some("CAMP001"), Some("TEX")));
        assert!(played(&mut global, &mut saves, Some("CAMP001"), "DEFAULT"));
        let (_, read) = saves_in(Some(&dir));
        assert_eq!((read.last_campaign.as_deref(), read.last_profile.as_deref()), (Some("CAMP001"), Some("DEFAULT")), "in the file");
        // refused: the record as the file has it (none)
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("install.toml")).unwrap();
        let (mut saves, mut global) = saves_in(Some(&dir));
        assert!(!played(&mut global, &mut saves, Some("CAMP001"), "TEX"));
        assert_eq!(global, GlobalData::default());
        let _ = std::fs::remove_dir_all(&dir);
        // no folder: the record has them, nothing written; no campaign keeps the last one (FUN_00102210)
        let (mut saves, mut global) = saves_in(None);
        assert!(!played(&mut global, &mut saves, Some("CAMP002"), "TEX"));
        assert_eq!((global.last_campaign.as_deref(), global.last_profile.as_deref()), (Some("CAMP002"), Some("TEX")));
        assert!(!played(&mut global, &mut saves, None, "DEFAULT"));
        assert_eq!((global.last_campaign.as_deref(), global.last_profile.as_deref()), (Some("CAMP002"), Some("DEFAULT")));
    }

    /// A campaign's own last played character goes into its file at a START/restart save, so
    /// RESUME LAST and SELECT CAMPAIGN read it back.
    #[test]
    fn a_restart_save_keeps_the_last_character() {
        use super::super::saves::DIR_HOOK;
        use super::super::settings::Env;
        let defaults = flags_with_resume(h("m01_b"));
        let dir = std::env::temp_dir().join(format!("bf_campaign_saves_character_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let vars = vec![("BF_CAPTURE", "c:/caps".to_string()), (DIR_HOOK, dir.to_str().unwrap().to_string())];
        let vars: Vec<(&str, &str)> = vars.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let mut saves = Saves::new(&Env::of(&vars, None));
        let mut c = Campaign::default();
        c.flags = defaults.clone();
        c.save = Some("C1".into());
        c.last_character = Some(h("hawk"));
        saves.create(&CampaignSave::new("C1", &defaults), &defaults).unwrap();
        let (entry, wrote) = restart(&mut c, &missions(), &defaults, &mut saves, "m01_b");
        assert!(entry && wrote, "the restart save wrote");
        let back = saves.load::<CampaignSave>("C1", &defaults).unwrap().unwrap();
        assert_eq!(back.last_character, Some(h("hawk")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A flag tree with the campaign's two int flags, the zone to resume at set to `zone`.
    fn flags_with_resume(zone: u32) -> GameFlags {
        use bf_viewer::bf::bxml::{Element, Value};
        let int = |name: u32| Element { name, attrs: vec![(h("default"), Value::Int(0)), (h("value"), Value::Int(0))], ..Default::default() };
        let root = Element { name: h("gameflags"), children: vec![Element {
            name: h("campaign"), children: vec![int(RESUME_ZONE[1]), int(super::super::flags::PROGRESS[1])], ..Default::default()
        }], ..Default::default() };
        let mut flags = GameFlags::from_root(&root);
        flags.write_int(&RESUME_ZONE, zone as i32);
        flags
    }
}
