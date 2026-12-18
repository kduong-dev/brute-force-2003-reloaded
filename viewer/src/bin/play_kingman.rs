//! Edward Kingman's skill (CSKILL_KINGMAN 5): his briefcase in the left hand and its drop when he
//! dies (m03_c, "The Lonesome Death of Edward Kingman"; todo/drafts/done/npc-skill-kingman.md).
//!
//! **What the game does** (FUN_0013da10, vtable 0x39cea8; todo/npc-skills/answer.md §3.2):
//!  - The class is passive: no toggle, update, drain or name. Its item holder (+0x68, FUN_0014ac90
//!    at the game-options `<kingman h_0e13b0f0>` hardpoint h_f8474385, the left hand) is filled by
//!    its +0x5c (0x13da90) with the `<kingman h_0f9c133e>` item type, h_f81fabb7: m03_c's
//!    "Kingman's Briefcase" (objecttypes-m03_c.xml 5519), in the holder's left hand.
//!  - At death its +0x70 (0x13db10), run by the ragdoll build and the vaporise (FUN_001252b0),
//!    lets the item go and places it in the world at the hand's position, a pickup: the objective
//!    "Retrieve Edward Kingman's briefcase" (h_0d4a7b37, secondary), whose campaign-gameflag the
//!    walk-over's pickup adds (play_item_pickups.rs `add_pickup_flag`).
//!  - Its game-options block is `<kingman h_0e13b0f0="h_f8474385" h_0f9c133e="h_f81fabb7"/>`
//!    (game-options-en.xml line 175; `KingmanSkill`), and the m03_c Kingman types h_ffdc629e and
//!    h_edd069c5 carry `<combat-skill skill-set="5" h_105c13aa="3" h_f2a2beb9="1.5">` with the
//!    stamina update off.
//!
//! **What Reloaded does**: `Kingman` is the passive `SkillKind`: `holder_item` names the briefcase
//! (`show_case` mounts its model as a child of the character's left-hand joint, the briefcase's
//! own `FOREGRIP` hardpoint h_ea5e02f2 lined up with the hand's h_f8474385, as the item-in-hand
//! holder does and the Molotov Mutant's bottle is), and `died` marks `Skill::dropped` (`drop_case`
//! spawns the briefcase as a late `inventory-object` pickup where the hand was, at the
//! character's last posed model frame, once). The pickup is taken by `item_pickups::take_items`
//! as any mission item.
//! The briefcase is placed by the drop alone: no m03_c level placement has it. The intro Kingman
//! h_ed60285c is removed by a destroyer (Act::Destroy), not killed, so it drops none; the boss
//! copy h_f1d64445, spawned by h_1fa5db0d from the placed character h_e9462022, drops the one the
//! objective asks for.
//!
//! Test hooks: `BF_SKILL_LOG=1` prints the briefcase model loaded, its hardpoint, the attach and
//! the drop; `BF_TEST_GIVE_SKILL=5` gives the controlled character the skill for a test map.
//! `BF_PICKUP_LOG=1` prints the take and `BF_FLAG_LOG=1` the campaign flag write.

use super::*;
use super::pickups::LatePickup;
use super::skills::{Outside, SkillKind, Toggle};
use bf_viewer::bf::character::CombatSkills;
use bf_viewer::bf::hash::h;
use bf_viewer::level_scene::Placed;

/// The Kingman skill-set (CSKILL_KINGMAN, default.xbe's name table 0x3bd814; the factory
/// FUN_0012e590's arm, FUN_0013da10, vtable 0x39cea8).
pub const CSKILL_KINGMAN: i64 = 5;
/// The m03_c Kingman types' stamina cost and recovery (`<combat-skill skill-set="5"
/// h_105c13aa="3" h_f2a2beb9="1.5">`, objecttypes-m03_c.xml lines 64 and 130): passive, so never
/// spent, kept for BF_TEST_GIVE_SKILL=5.
pub const KINGMAN_COST: f32 = 3.0;
pub const KINGMAN_RECOVERY: f32 = 1.5;

/// CSKILL_KINGMAN's skill object: passive. Its holder keeps the briefcase (`holder_item`), and
/// at death its +0x70 marks it to be dropped where the hand was.
struct Kingman {
    /// the item type its holder keeps (settings +0x37c, h_0f9c133e): h_f81fabb7 in game-options-en.xml
    item: u32,
    /// the death drop marked once (the game's +0x70 runs once per death; `step` here calls `died`
    /// on every dead frame, so the mark is kept here and not set again)
    dropped: bool,
}

impl SkillKind for Kingman {
    /// The base class's name (+0x4c is 0x2bf0a0, which returns 0): no HUD name.
    fn name(&self) -> u32 {
        0
    }

    /// The base class's toggle: passive, nothing switches (Toggle::Refused).
    fn toggle(&mut self, _u: &mut Player, _out: &mut Outside) -> Toggle {
        Toggle::Refused
    }

    /// The item type in the holder (vtable +0x134): the game-options block's h_0f9c133e.
    fn holder_item(&self) -> u32 {
        self.item
    }

    /// 0x13db10, the skill's +0x70 at death: the briefcase is let go and placed in the world at
    /// the hand's position. The drop itself needs the world's commands and model, so it is marked
    /// on the character (`Skill::dropped`) for `drop_case` after the skills' frame.
    fn died(&mut self, u: &mut Player) {
        if !self.dropped {
            self.dropped = true;
            u.skill.dropped = true;
        }
    }
}

/// The Kingman skill of a skill-set (`effect_skills::kind`'s arm for CSKILL_KINGMAN), with
/// game-options' `<kingman>` block.
pub fn kind(settings: &CombatSkills) -> Box<dyn SkillKind> {
    Box::new(Kingman { item: settings.kingman.item, dropped: false })
}

/// The briefcase model's parts loaded for this map (`load_case`): its meshes and materials, each
/// with its place in the model's frame, as the Molotov Mutant's bottle is made. The same handles
/// draw the briefcase in Kingman's hand and the dropped pickup.
#[derive(Resource, Default)]
struct Case {
    /// the item type (game-options' h_0f9c133e): what the held and dropped briefcase is
    kind: u32,
    /// each geoset's mesh and material with its part's place in the model's frame
    parts: Vec<(Handle<Mesh>, Handle<StandardMaterial>, Transform)>,
    /// where the left hand holds it (the model's `FOREGRIP`, h_ea5e02f2: the item-in-hand
    /// holder's +0x6c, 0x13da00, names it, docs/code-map/skills-and-stamina.md): the briefcase is
    /// mounted by it, as the Molotov bottle is; None without one (the model's origin at the hand)
    grip: Option<Hardpoint>,
}

/// A briefcase in the left hand of the character `Who` (its model, a child of the hand's joint).
#[derive(Component)]
struct CaseOf(Who);

/// The systems: `load_case` before `show_case`; `show_case` and `drop_case` after the skills'
/// frame (`skills::update_skills` runs `Kingman::died` on the dead frame, whose marker `drop_case`
/// takes in the same frame). Not at the map's start: a map whose Kingman never loads makes no
/// entities (play_molotov_mutant.rs `plugin`'s note on entity ids).
pub fn plugin(app: &mut App) {
    app.add_systems(Update, (load_case.before(show_case),
                             (show_case, drop_case).after(skills::update_skills))
        .run_if(in_state(AppState::Playing)));
}

/// The briefcase's model and materials (`Case`), loaded the first frame of a map on which a
/// character has the Kingman skill (the boss h_ffdc629e spawned by a trigger, the intro h_edd069c5,
/// or a test map's character given skill-set 5): the item's model archetype
/// (`game.object_meshes[h_f81fabb7]` = h_e957126c) as its parts (`WeaponModel::load`), its meshes
/// made as the molotov bottle's are. Its hardpoints are printed with BF_SKILL_LOG. One it can't
/// find is said, and the drop still spawns the pickup (it can be taken even with no model drawn).
fn load_case(mut commands: Commands, mut game: ResMut<GameData>, mut meshes: ResMut<Assets<Mesh>>,
             mut materials: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>,
             mut bindposes: ResMut<Assets<SkinnedMeshInverseBindposes>>, map: Option<Res<CurrentMap>>,
             player: Res<Player>, squad: Res<Squad>, mut loaded_for: Local<Option<(String, u32)>>) {
    let has = |u: &Player| u.skill.data.as_ref().is_some_and(|d| d.skill_set == CSKILL_KINGMAN);
    if !std::iter::once(&*player).chain(squad.0.iter()).any(has) {
        return;
    }
    let name = map.map(|m| m.0.clone()).unwrap_or_default();
    let item = game.0.combat_skills.kingman.item;
    if loaded_for.as_ref().is_some_and(|(m, i)| *m == name && *i == item) {
        return;
    }
    *loaded_for = Some((name, item));
    let mut case = Case { kind: item, ..Default::default() };
    match game.0.object_meshes.get(&item).copied() {
        None => warn!("kingman: the briefcase h_{item:08x} has no model"),
        Some(arch) => match WeaponModel::load(&game.0, arch) {
            Ok(m) => {
                let mut assets = ModelAssets { meshes: &mut meshes, materials: &mut materials, images: &mut images, bindposes: &mut bindposes };
                for p in &m.parts {
                    for (mesh, mat) in bf_viewer::scene::static_meshes(&mut game.0, &p.geosets, &mut assets, true) {
                        case.parts.push((mesh, mat, Transform::from_translation(p.offset).with_rotation(p.rotation)));
                    }
                }
                case.grip = m.hardpoints.get(&weapon::FOREGRIP).copied();
                if std::env::var("BF_SKILL_LOG").is_ok() {
                    for (k, hp) in &m.hardpoints {
                        println!("kingman: the briefcase's hardpoint h_{k:08x} at {:.3} turned {:.3}", hp.point, hp.rot);
                    }
                }
            }
            Err(e) => warn!("kingman: the briefcase's model h_{arch:08x}: {e}"),
        },
    }
    info!("kingman: the briefcase h_{item:08x}: {} meshes", case.parts.len());
    commands.insert_resource(case);
}

/// Whether `u` is a Kingman (skill-set 5) whose holder keeps `item`: the briefcase's visual and
/// drop belong to that skill alone, not to any other skill that might hold the same item type.
fn carries_case(u: &Player, item: u32) -> bool {
    u.skill.data.as_ref().is_some_and(|d| d.skill_set == CSKILL_KINGMAN) && skills::holder_item(u) == item
}

/// The briefcase in each Kingman's left hand: attached to the joint of the character model's
/// hardpoint (game-options' h_0e13b0f0, h_f8474385 = the left hand), the briefcase's own
/// `FOREGRIP` hardpoint (h_ea5e02f2) lined up with it (`Hardpoint::mount`), as the item-in-hand
/// holder (vtable 0x39cfe0, +0x6c = 0x13da00) mounts it and the Molotov Mutant's bottle is
/// (`show_bottle`); taken away when he dies or loses the holder item.
fn show_case(mut commands: Commands, case: Option<Res<Case>>, game: Res<GameData>, player: Res<Player>, squad: Res<Squad>,
             shown: Query<(Entity, &CaseOf)>) {
    let Some(case) = case else { return };
    let holds = |who: Who| std::iter::once(&*player).chain(squad.0.iter())
        .any(|u| u.who() == who && !u.dead && carries_case(u, case.kind));
    for (e, of) in &shown {
        if !holds(of.0) {
            commands.entity(e).despawn();
        }
    }
    let hardpoint = game.0.combat_skills.kingman.hardpoint;
    let now = player.sim_time;
    let log = std::env::var("BF_SKILL_LOG").is_ok();
    for u in std::iter::once(&*player).chain(squad.0.iter()) {
        if u.dead || !carries_case(u, case.kind) || shown.iter().any(|(_, of)| of.0 == u.who()) {
            continue;
        }
        let Some((joint, hp)) = u.loaded.as_ref().and_then(|l| l.model.hardpoints.get(&hardpoint).map(|&(bone, hp)| (l.joints[bone], hp))) else {
            continue;
        };
        let (rotation, translation) = case.grip.map_or((hp.rot, hp.point), |grip| hp.mount(&grip));
        let e = commands.spawn((Transform::from_translation(translation).with_rotation(rotation), Visibility::Inherited,
                                Name::new("Kingman's briefcase"), CaseOf(u.who()), ChildOf(joint))).id();
        for (mesh, mat, at) in &case.parts {
            commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), *at, ChildOf(e)));
        }
        if log {
            println!("t={now:.2} {}: the briefcase h_{:08x} is in the left hand (hardpoint h_{hardpoint:08x})", unit_name(u), case.kind);
        }
    }
}

/// Where the briefcase is dropped from: the hardpoint's point in world space at the character's
/// last posed model frame (`last_world`: the root from `damage::model_root`, the bone's model
/// frame, then the hardpoint's point and turn), or his position 1 m up without a loaded model or
/// hardpoint.
fn hand_at(u: &Player, hardpoint: u32) -> Option<Vec3> {
    let l = u.loaded.as_ref()?;
    let &(bone, hp) = l.model.hardpoints.get(&hardpoint)?;
    let frame = damage::model_root(u) * *u.last_world.get(bone)? * Mat4::from_rotation_translation(hp.rot, hp.point);
    Some(frame.w_axis.truncate())
}

/// The death drop (Kingman's +0x70, 0x13db10): each character whose `Skill::dropped` is marked
/// gets the briefcase as a late `inventory-object` pickup at `hand_at` (a transform with no
/// rotation: `pickups::late_pickups` seats it lying on the ground under that point and gives it a
/// loose body). The marker is cleared; the same handles the hand used draw it (`Case`), so it is
/// the same model even if the entity's model was hidden with the vaporise. The item type is
/// game-options' h_0f9c133e (h_f81fabb7): its `Placed` lets `item_pickups::take_items` take it
/// and its campaign-gameflag write completes the objective. A missing `Case` still makes the
/// pickup root (empty) so the mission can't softlock on a missing model.
fn drop_case(mut commands: Commands, case: Option<Res<Case>>, game: Res<GameData>, mut player: ResMut<Player>, mut squad: ResMut<Squad>) {
    let kind = game.0.combat_skills.kingman.item;
    let hardpoint = game.0.combat_skills.kingman.hardpoint;
    let parts: &[(Handle<Mesh>, Handle<StandardMaterial>, Transform)] = case.as_deref().map_or(&[], |c| &c.parts);
    let log = std::env::var("BF_SKILL_LOG").is_ok();
    for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
        if !u.skill.dropped {
            continue;
        }
        u.skill.dropped = false;
        let at = hand_at(u, hardpoint).unwrap_or_else(|| u.position + Vec3::Y);
        let root = commands.spawn((Transform::from_translation(at), Visibility::default(),
                                   Placed { tag: h("inventory-object"), kind, name: 0 }, LatePickup,
                                   Name::new("Kingman's briefcase"))).id();
        for (mesh, mat, t) in parts {
            commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), *t, ChildOf(root)));
        }
        if log {
            println!("t={:.2} {}: drops the briefcase h_{kind:08x} at {at:.2} (hand hardpoint h_{hardpoint:08x}, {} meshes)",
                     u.sim_time, unit_name(u), parts.len());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::bf::character::SkillData;

    /// The m03_c Kingman type's combat skill passes `own_type_skill` and `Skill::new` makes the
    /// passive Kingman class of it: its holder item is the briefcase (h_f81fabb7) and it has no
    /// name; the death hook marks `Skill::dropped` once, the drop system's request.
    #[test]
    fn the_kingman_skill_is_passive_and_marks_the_drop_at_death() {
        let data = SkillData { skill_set: CSKILL_KINGMAN, cost: 3.0, recovery: 1.5, max_stamina: 100.0,
                               stamina_update: false, ..Default::default() };
        assert!(effect_skills::own_type_skill(Some(&data)).is_some());
        assert!(effect_skills::kind(CSKILL_KINGMAN, &CombatSkills::default()).is_some());
        let mut u = Player::new(0);
        u.skill = skills::Skill::new(Some(&data), &CombatSkills::default());
        assert_eq!(skills::holder_item(&u), 0xF81F_ABB7);
        assert_eq!(u.skill.name(), Some(0));
        let mut kind = u.skill.kind.take().expect("the Kingman class");
        let mut reserve = ammo::Reserve::default();
        let mut out = Outside { reserve: &mut reserve, log: false };
        assert_eq!(kind.toggle(&mut u, &mut out), Toggle::Refused);
        kind.died(&mut u);
        assert!(u.skill.dropped, "the death marks the briefcase for the drop");
        u.skill.dropped = false;
        kind.died(&mut u);
        assert!(!u.skill.dropped, "the drop is marked once");
        u.skill.kind = Some(kind);
    }
}
