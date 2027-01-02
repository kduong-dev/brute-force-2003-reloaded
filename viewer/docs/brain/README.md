# The level's characters: their brains (`src/bin/play_brain.rs`, #227)

*This folder was the page `brain.md`, split into one file per section (#393): the sections are listed under **Sections** at the end of this page, and `../brain.md` is now a pointer to them.*

What a character a level's spawn-trigger makes does on its own: the Red Hand's patrols, their
walk home, their sight and alert, their fight and aim, and the Confed marines following Tex.
It's the tutorial's step 8 (#28) and the first slices of #26 (the AI): the goals on routes and
the pursuit (#336), the cover (#384, "Cover" below), the fallback from a target too close (#383,
"The fallback" below), ATTACK_VARY's strafes, crouches and dodges and the fire on the move (#385,
"ATTACK_VARY's behaviours" below), the goals run over the attack goal with its start again after
them (#385, #405: EVT_SHOT_AT's dodge, the hit reactions), the grenade throw (#386, "The AI's grenade
throw" below), the goals that send a skill's toggle (#374: GOAL_ATTACK_MOLOTOV and
GOAL_ATTACK_SM_GROUNDSHAKE, [NPC skills](../skills/npc-skills.md)), the goals a level's ai-triggers push
over the brain's own (#428: e23's Supermutant bowling its Rollers, "Scripted goals" below) and the ones that walk to a
world point or move the home (#655: m01_a's escort, GOAL_ATTACK, ATTACK_VARY and IDLE at a point, HOME_POINT_SET and
CLEAR, "Scripted goals at a point" below), the calls for
help an attack goal's start or a death makes to the friends within 15 m and the goals they draw (#388,
"Calling for help" below), the contact identified and the alert state that follows it, with the pace ramp's fast
settings it gives, and GOAL_ALERT, the alert personality's run to an alert point and its alarms (#389, #434: "GOAL_ALERT"
below), and what a brain hears: a gun's rounds, the characters' moves and a grenade's blast as noises, the hearing rule
that delivers them, and the GOAL_INVESTIGATE or INVESTIGATE_GUARD they draw (#387: "Hearing" below), and GOAL_HIDE and
GOAL_HIDE_SLOPPY with the event 93 an attack goal posts about a target it can neither reach with its gun nor approach
(#453, part H of #26: "GOAL_HIDE" below), and what the level's scripts ask of a brain's event queue, the filters of
event-triggers and the exit events of scripted goals (#450: "Event-trigger filters" below), and what a calm enemy does between
fights, GOAL_IDLE_VARY's pauses, look-arounds, crouches and walks home and about, and the idle clips that open the muzzle line
(#620: "GOAL_IDLE_VARY" below), and when any AI fires at all: the attack check's burst gate, its windows and pauses
by the goal that runs, for the brains, the squad and the riders alike (#569: "The attack check's burst gate" below).
A deathmatch's bots run the same brain since #854, Reloaded's own (the game's deathmatch has no AI), with no home:
[bots.md](bots.md), with the fixes they needed, a brainless NPC's route kept from
frame to frame (but a squad type's, which no drive walks) and the ledge grace for every character the AI steers; since #809
each bot aims at a level of its own (its accuracy, FUN_00024ae0, at STANDARD, HARD or BRUTAL), and since #810 a calm bot
hunts the nearest hostile (since #939 round a wall he's behind, or not at all for 15 s), or roams to a start point when
there's no one to hunt; since #951 it stands at a point that sees him till it knows him, knows whoever hits it at once and
fights him or goes after him, and passes over the noises of whom it hunts; since #928 a bot sees, and finds its
lines of fire, through the world's pair table on the game's schedule ([pair-table.md](pair-table.md)); and since #914 a
bot that has stood 5 s in a fight with a target it can't fire at closes in on it, on a route with no budget; since #931 it
switches between its two guns by the squad's weapon poll. Since #936 a squad deathmatch's other team has a
bot's brain too, and hunts you (Reloaded's own, **temporary until #856**: [bots.md](bots.md#the-other-team-hunts-in-squad-deathmatch-936-temporary-until-856)).
The squad's own AI (`squad_ai`, [squad.md](../squad/README.md)) and the
test map's NPCs ([testtools.md](../testtools/npcs.md)) keep their own moves (since #569 their fire goes through the
burst gate as the brains' does); the hit reactions, death and blood
are [enemies.md](../enemies.md)'s.

Everything is read from default.xbe's AI: the brain at char+0x830, its goal machine
FUN_000377b0 and the goal table it calls (FUN_00012b40 fills a 0x40-byte record per goal id with
its start, end and update, each a member function of the goal holder's vtable 0x3a47b8); every
function cited is in [code-map.md](../code-map/ai.md), "AI" and "Levels and triggers". The sight rules
are #197's answer (`todo/197-ai-sight/answer.md`). The personalities are
`common/ai/personality.xmb` (`bf/personality.rs`). Since #336 the goals walk the level's
routes ("Its goals on routes" below; `src/bin/play_goals.rs`, [nav.md](../nav/enemies-on-routes.md) "The enemies on
routes").

A brain also has a command mode (brain+0x58, the PCMD_ table 0x3bd210: FREEWILL, FOLLOW, GUARD,
WINGMAN, MOVE_OUT ...), which picks the personality it runs from its type's `<ai>`; the squad's
orders set it (#318: `play_brain.rs`'s `Command`, run for the squad's AI by `play_orders.rs`,
[squad.md](../squad/command-modes.md) **Squad commands**). The level characters below keep the personality they
spawn with; the marines' mode isn't read yet.

**Sections**

* [The spawn: its home](spawn-home.md)
* [Its base goal](base-goal.md)
* [Patrol](patrol.md)
* [Sight and contacts](sight-and-contacts.md)
* [Alert and the fight](alert-and-the-fight.md)
* [Aim](aim.md)
* [The Confed marines](confed-marines.md)
* [Its goals on routes (#336)](goals-on-routes.md)
* [Cover (#384)](cover.md)
* [The fallback: a target too close (#383)](fallback.md)
* [ATTACK_VARY's behaviours (#385)](vary.md)
* [The attack check's burst gate: when an AI fires (#569)](burst-gate.md)
* [The goals run over the attack goal and its start again (#385, #405)](restarts.md)
* [The AI's grenade throw (#386)](throw.md)
* [Calling for help (#388)](calling-for-help.md)
* [GOAL_ALERT, and the contact identified (#389, #434)](alert.md)
* [Hearing (#387)](hearing.md)
* [GOAL_HIDE, GOAL_HIDE_SLOPPY and event 93: an unreachable target (#453)](hide.md)
* [Scripted goals: an ai-trigger's list on the brain (#428)](scripted-goals.md)
* [Scripted goals at a point: m01_a's escort (#655)](scripted-points.md)
* [Event-trigger filters and scripted-goal exits (#450)](event-filters.md)
* [GOAL_IDLE_VARY: a calm enemy's pauses, look-arounds, crouches and walks (#620)](idle-vary.md)
* [A deathmatch bot's brain (#854)](bots.md), its name (#887), its hunt and roam (#810), its way round a wall its
  target is behind (#939), what a hit makes it do and what it passes over (#951), its difficulty (#809), what it does held at one spot by anything (#1057), its way out of a
  hold at an edge (#869) or a wall (#933), its routes' ground at ledges and deck edges (#915), its close-in on a target it
  can't fire at (#914), its guns (#931), and the other team's hunt in squad deathmatch (#936, temporary until #856)
* [The world's pair table: a deathmatch bot's sight on the game's schedule (#928)](pair-table.md)
* [Held by a script](held-by-a-script.md)
* [Test hooks](test-hooks.md)
* [Verified](verified.md)
* [Not done](not-done.md)
