*Part of [squad/](README.md), the former page `squad.md`.*

* **The squad's AI table.** A squadmate's personality (`common/ai/personality.xmb`) is its
  command mode's (#318, **Squad commands** below): FOLLOW's `h_169b2725` by default, WINGMAN's
  `h_ea20a17d` (each character's own `personality-wingman` is empty and inherits it) after Fire
  At Will, GUARD's `h_155e52d6` after Stand Ground, MOVE_OUT's `h_0f69b8b2` after Move To. It
  maps events to goals, with priorities and weights. Its events and goals are numbers. The
  names come from default.xbe's name tables: events at 0x3bdc14 (`EVT_DEAD` = 10, … 96), goals
  at 0x3bce78 (`GOAL_DODGE` = 59, … 134). Without enemies, these are the wingman personality's
  entries. The demo's dive and its near-miss dodge use them in every mode (FOLLOW's own have
  `GOAL_DODGE` 1 : `GOAL_NOOP` 3 for EVT_SHOT_AT; GUARD's take no dodge: not done); a hit's dodge,
  EVT_DAMAGED_BY_PC or EVT_DAMAGED, is by the member's own mode (#471, the rows below;
  [hits-and-deaths.md](hits-and-deaths.md)). The squad's personalities have no knock-down or stun
  for a hit: `default`'s are never reached (the brain starts in FOLLOW and is never in FREEWILL):

  | Event | Goals (weight) | Here |
  |---|---|---|
  | `EVT_GRENADE_NEAR` (pri 28) | `GOAL_DIVE` | dive away from a grenade that lands near |
  | `EVT_SHOT_AT` (20.15) | `GOAL_DODGE` 1, `GOAL_NOOP` 7 | a shot of yours passing within 1.5 m (the distance is a guess): sidestep one time in eight, under the DODGE cooldown (3 s: a burst gives a cartwheel each 3 s at most, #471), in Cover Me and Fire At Will only (Stand Ground and Move To play none) |
  | `EVT_DAMAGED_BY_PC` (15) | FOLLOW `GOAL_DODGE` alone; WINGMAN `GOAL_DODGE` 1, `GOAL_NOOP` 2; GUARD -15 (off); MOVE_OUT none | shot by a squad character, yours or another's (#471): sidestep every time in Cover Me, one time in three in Fire At Will, never in Stand Ground or Move To |
  | `EVT_DAMAGED` (20.2; MOVE_OUT 20) | FOLLOW `GOAL_NOOP` 2, `GOAL_DODGE` 1; WINGMAN `GOAL_DODGE` 1, `GOAL_NOOP` 4; GUARD, MOVE_OUT `GOAL_NOOP` | hit by a hostile it can see, an enemy known (#471): sidestep one time in three in Cover Me, one in five in Fire At Will, never in Stand Ground or Move To |
  | `EVT_TURRET` (95, the name table's EVT_DEBUG3; pri 18.5, decay 86.86) | `GOAL_ATTACK_GUARD` alone (FOLLOW, WINGMAN, GUARD; MOVE_OUT none) | a hostile turret within 50 m whose sight ray is clear, which also allows combat (#540, [play/turrets.md](../play/turrets.md) "Turrets 8"): it stands, turns to the turret and fires at its sphere's centre until it breaks, in Cover Me, Fire At Will and Stand Ground; a member moving out takes it at its point. 18.5 is over `EVT_ENEMY_SEEN`'s 18, so it stands over the fight; of the rows above only the grenade's dive, the near miss's dodge and a hostile's hit (EVT_DAMAGED, 20.2) are taken over it |
  | `EVT_BASE` (1) | `GOAL_WINGMAN_FOLLOW` | the follow (#331) |
  | `EVT_IDLE_VARY_DATA` | `IDLE_VARY_DATA_PAUSE_CROUCH` 15, `…_PAUSE_CAUTIOUS` 12 (equal weights) | holding position, the wingman's (Fire At Will) draw: the first pause kneels (as in the captures), then kneeling and cautious pauses (standing, weapon ready, looking left and right) are drawn, lasting 15 and 12 s |

  The idle draw is the mode's personality's EVT_IDLE_VARY_DATA entry (#318): the table's row is
  the wingman's, not Stand Ground's. FOLLOW's (the default) adds `IDLE_VARY_DATA_PAUSE` (97, a
  plain standing pause) for 6 s, the three equally likely after the first crouch; GUARD's
  (Stand Ground) has `PAUSE_CROUCH` alone: it kneels and stays down. (Before #318 the squad drew
  the wingman's table in every case.) `BF_AI_LOG=1` prints their idle choices ("crouch",
  "cautious", "pause") and dodges.

  **The class squads (#712)**: the classes of the Terrorist Cell, the Kingman Posse, the Mutant Horde, the
  McTavish Clan, The Red Hand and Ghent's Crew take FOLLOW's, FORMATION's, GUARD's and MOVE_OUT's personalities
  from the squad deathmatch types, and for WINGMAN their h_f1f9fd24 ([character-types.md](../character-types.md)
  "Deathmatch classes"). Their combat grant, idle, medkits and fire windows go by these; their hits don't. A
  class member runs a type of its own, so its FREEWILL personality takes a hit (play.rs, the `enemies::damaged`
  branch), which can stun it or knock it down: the two damage rows above aren't its. h_f1f9fd24 changes nine of
  h_ea20a17d's events; in Reloaded the difference shows in Fire At Will's fire windows, 4 s alone where the four
  draw 2 s or 4 s.
