*Part of [brain/](README.md), the former page `brain.md`.*

## The Confed marines

The V-squad's two marines (Stout and Cogburn: trigger_spawn64 and 76, `h_0fa4f510` false, so the
member check keeps them and sets their flags, [triggers.md](../triggers/spawn-triggers.md)) farcast in during
tutorial_farcast_vsquad_short (7.57 / 7.87 s), held by its 119s until it ends; then they follow
Tex with the squad AI's wingman follow (`squad_ai`; since #331 the game's GOAL_WINGMAN_FOLLOW
states, play_follow.rs, [squad.md](../squad/the-follow.md) "The follow": held while Tex is within 11.2 m, a
route to his own point at the dash once he's farther, stopped 9.8 m from him once he stops, a cover
point near him taken when there's one, kneeling or looking about while they hold; their mode
doesn't change until an order changes it, so they join no formation list and follow him; #243,
closed; since #643 the orders reach them, below). The tutorial's
yard (t335test's recipe): they reach 9.5-9.7 m from Tex at 85.7 and 88.9 s (main's formation
places within 8 m of the yard's end at 87.1 and 90.1 s), Cogburn walking to a cover point by him,
both behind him where main's stood in front. They're on the player's team (0,
their placements' alignment-type), see by the sensor above (90 degrees either way of their
facing), fire at what they see with their aim (above), and the Red Hand fire at them. The test map's
NPCs can follow the controlled character the way they do, without a brain (#364,
[testtools.md](../testtools/npcs.md) "Follower": the same follow, no formation list, no squad slot).

**They join Tex's squad, and the d-pad hands control to them** (#265). The game's spawn
(FUN_002099e0 -> FUN_00209900) joins a squad-type copy to the first player's squad through the
player manager (world+0xbec, vtable +0x74 = 0x8d430, then FUN_0008b400 and FUN_0005b9a0), before the
member check, and refuses it only when a living member of the same type is already there. From the
join a marine is a squad member like the four: the HUD's squad list puts it at its type's place
(h_072ab4af: Cogburn 4, the left; Stout 3, the bottom; Gonzales 2, the right: FUN_000c84e0), the
d-pad's direction of that place takes control of it (0xc7e20 reads the squad's count against the
player manager's 0x8d9f0, so the d-pad is live once a marine is in; FUN_0008a720 reads nothing about
the type), and the HUD (portraits, name, bars) follows whoever is controlled. The demo's
`spawn_copy` (play_triggers.rs `join_slot`) does the same: the copy takes the squad slot of its
type's place (`SLOT_ORDER`: Cogburn 2, Stout 0, Gonzales 1, the slots of Hawk, Brutus and Flint
on the main game's list), `npc` None (`Player::joined`), and **keeps its brain**: nobody controls
it, it follows as before (the follower branch of `brain::think`; the brain's `npc` writes are put
back at the dispatch, play.rs). When a player takes it the brain is parked
(`Player::parked`: `orders::taken` puts it there, `orders::released` brings it back as the control
passes on: the game turns the brain off for the controlled character, 0x129430 -> FUN_00129530,
FUN_00018150) and the character is driven like #302's own types on the test map: its type's
camera, weapons, 90 HP and bars, the Orbital Beam, **its type's run (7.8) and dash (8.5)** (a
controlled character of any type has them, `speeds_of`). The join is refused, and the copy stays
an NPC, for a type with a living member in the squad (the controlled character counts) or whose
slot is taken. The memory chip: their placements' `<h_0f77963d/>` is empty, so a death leaves none
(`enemies::State::drops`, play_dna.rs `drop_chips`).

**They take the squad's orders** (#643). The game makes a marine's brain a squad brain like the
four's (the set-up FUN_00016ff0 sets brain+0x3c4 bit 8 and FOLLOW for any type with h_e78efbb2,
0x176b1-0x176f8), the menu's selection reads nothing about the type (FUN_000c8470, FUN_000c8640),
its order goes to each selected member with a brain (FUN_000c1280), and the far hand-over re-orders
each member with a brain that follows the one left (FUN_0005cc20). So in Reloaded a hold on a
marine's place selects it, alone or with the others ("everyone" in Tex's line), and Stand Ground,
Fire At Will, Cover Me and Move To set its command mode as they set the four's (play_orders.rs
`order`, [the menu](../squad/squad-command-menu.md)). The mode is the four's in every part: its
grants of combat from the same events (`orders::update`: a squad mate firing within 20 m, an enemy's
target, a hit or a near miss: `brain::tell_targets` and `brain::attacked` post them to a marine
too), its fire held without allow_combat (`orders::gate`: turned to the target with the gun up), the
grant running out 10 s after its last shot or event (FUN_0001afe0 at 0x1b1f7-0x1b235, for any
squad brain), and the follow distances and lists of FOLLOW and WINGMAN (play_follow.rs). In GUARD
and MOVE_OUT the brain's follower branch runs the four's hold and walk (`orders::order_goal`:
GOAL_IDLE_VARY's kneel where it stands, GOAL_MOVE_OUT's route (at the run while an enemy is in sight,
else the dash, #924) and GUARD with e635ecc6 at the point; EVT_TURRET's goal by the mode's
personality first) in place of its follow; in FOLLOW and WINGMAN it follows as before. A marine left
by the player has its flags set by its mode (FUN_00018230): in FOLLOW it holds fire until an event,
in GUARD it stays where it was left.

Not done here: the game's replacement of a dead same-type member at the join (0x8d430: FUN_001129e0
and FUN_0005bee0; no data needs it); **the Medkit order to a marine** (the menu counts it as taken,
as FUN_000c1280 pushes GOAL_HEAL for any member with a brain, but no heal runs for it: play_heal.rs
is the four's, as is their low-health poll); Toggle Ability is refused for the marines' Orbital Beam
as it was (an attack skill, `orders::toggle_ability`). **Their idle pauses and their turret goal
in FOLLOW and WINGMAN** still come from their wingman personality h_ebe6044c (`Brain::personality`),
where the game's brain in FOLLOW reads its follow one, h_169b2725 (pause 6 s besides the crouch and
the cautious look): changing it would change every tutorial frame from the yard on, so it is left
for a ticket of its own.

**What counting as squad members changes** (#265's review; the details and what was checked are in
[the hand-over page](../squad/hand-over-and-name-label.md)): the marines take the squad's pace
record in FOLLOW (`fast_pace`: a 0.17 s step up the dash's ramp where they had 1.0 s, FUN_00058670
fitting; not compared with main's build, whose log prints no marine's pace); the death camera cuts to
a marine when Tex dies (`next_member`; unfilmed); a hand-over of more than 50 m sets the marine left
to GUARD, and since #643 it stays there (its brain holds by the mode, where #265's followed anyway),
and re-orders a marine following the one left as it does the four; `BF_TEST_ORDER` with `all`
reaches the marines as the menu does. **They stay through the map editor's F5 round trip and a test
session's respawn** (play_editor.rs `leave_world`: they stay in `Squad` as NPCs do, one the player
controls is let go first, and the new squad's leader is a slot of the squad's own, Tex's, never
a marine's), the squad menu's roster replacing a marine whose slot it gives a type of its own.

Their walk to their h_131de144 points: the spawn makes those points their homes (wpoint1380 and
wpoint1006, 0.5 and 0.9 m from their pads), but without a home-point nothing sends them there,
and a wingman follows its leader. take11's watch log agrees: the two stood on their spawn points
to 0.1 m (-16.9, -75.4) and (-21.1, -76.3) from the farcast (29.3 s) until Tex moved off at
156.9 s, set off 1.6-2.2 s after him and kept 8-40 m behind him in bursts of a run, and stopped
9-10 m behind him when he stopped. The demo's wingman follow (#331) sets them off when Tex is
beyond d0, 11.2 m from them: 1.16-1.23 s (Stout) and 1.92-1.99 s (Cogburn) after his first step,
against take11's about 1.5 and 2.1 s (its watch log samples every 0.54 s), so within the take's
sampling and without its ~0.15 s reaction (the #243 check, 2026-11-09). The script's 105 walks to those points
(0.26 s) name the marines before they're spawned and do nothing ([cutscenes.md](../cutscenes.md)).
