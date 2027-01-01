*Part of [triggers/](README.md), the former page `triggers.md`.*

## Subject relays

#278. The class h_0cb602d0 (its name isn't in the data; vtable 0x395308, parser FUN_002012c0,
handler 0x201310). The multiplayer maps have 716 (mp1-mp4, mp6-mp8 and the seven sdm_ maps):
* 645 keep their binding (h_f49c30af) and send to timers only: 644 hear a spawn-trigger whose
  template is a pickup (394 inventory-objects, 175 weapon-objects, 75 item spawns
  `<h_1d1d4f05>`), the pickups' respawns; one in mp7 nothing sends to;
* 39 keep it and send to routers: mp1-mp8's power-up spot pickers;
* 32 don't keep it: the teleporter pads (plate -> relay -> warp).

The campaign's 122 are its teleporter pads and its AI and destroyer hand-offs; with m04_c's plate
relay to a timer, the levels have 646 relays that keep their binding and send to timers only.

* **What it does** (0x201310). Disabled, its base actions. Enabled, it doesn't read its entries:
  an event with a subject binds that subject to each of its targets (FUN_001fe6c0: the target's
  first object becomes the subject, and the subject hears the target from now on, the old first
  object no longer), goes on to the targets (FUN_001ff0a0), and unless its h_f49c30af is set the
  binding is undone after (FUN_001fea10). An event without a subject goes nowhere.
* **The pickups' respawn.** Each pickup spawn-trigger of a multiplayer map sends its OPERATED (the
  copy as the subject) to a relay with h_f49c30af, whose target is a timer: the timer now hears the
  copy, so the copy's PICKUP_OBJECT, as it's taken, starts the timer (its OPERATE), and its pulse
  (TIMER_PULSE) goes back to the spawn-trigger: OPERATE (a new copy, whose OPERATED binds the
  timer to it) and SPAWN_RESET (armed for the next), and to a second spawn-trigger beside most,
  whose template is the spawn flash's effect object (h_117c1805). The timers stop and reload at
  their pulse (h_f92b0b15). sdm_e34: the STAMINA POWER's h_f069b2c2 -> relay h_f106c777 -> timer
  h_0021e47f, 30 s (#35 take20: back ~31 s after it was taken); its medkits 10 or 45 s, its guns
  20 or 45 s, its ammo and grenades 10 or 20 s, its other power-ups 30, 165 and 180 s. mp1's
  power-ups spawn only on a pulse, through routers and gamevars that pick one of three spots.
* **The teleporter pads.** A plate's ENTER_DETECTOR (the occupant the subject) through a relay
  without h_f49c30af to a warp-trigger: the warp moves its first object, the occupant, and the
  binding is undone. The warp takes the objects it had at its OPERATE (`Act::Warp`), as the game's
  warps in its handler. The game's warp (FUN_00200480) moves the object the relay bound, whatever it
  is called, so the warp finds a character by the name the detectors know it by (play_triggers.rs
  `warp_unit`, with `actor_name`): a named one by the name the triggers give it (a mission's:
  "tex_1" ...), and one no trigger names, every player and bot of a deathmatch or a squad
  deathmatch, by the name of its own the detectors gave it (MADE_UP_UNIT, 0x7f000000, + its squad
  slot, or + 100 + its NPC number), as its plate's occupant list has it. Before #858 the warp knew
  only the triggers' names, so no pad of a multiplayer map warped anyone. Each pad's plate,
  relay or router also sends ENTER_DETECTOR to the pair's plate, whose entry (0 -> 3) disables it,
  and the plates have h_e25d95e3: the one landed on keeps its occupant silently and enables itself
  when it leaves, so nobody is warped straight back. The pads themselves are #236's (not checked
  against footage). How the bots' routes take them is [nav/graph.md](../nav/graph.md#the-teleporter-pads-858-reloadeds-own),
  "The teleporter pads". On a squad deathmatch map a bot isn't counted on a pad's plate, so it is
  not warped and doesn't turn the pair's plate off (Reloaded's own, temporary:
  [the other team's hunt](../brain/bots.md#the-other-team-hunts-in-squad-deathmatch-936-temporary-until-856)).
  - **Verified** (#858, `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, a scratch `BF_SAVES_DIR`,
    `BF_TRIGGER_LOG=1`): see [nav/graph.md](../nav/graph.md#the-teleporter-pads-858-reloadeds-own),
    "The teleporter pads", for the runs: the player warped on every arena with pads (mp1, mp2, mp3,
    mp6, mp7 and mp8; on mp7 and mp1 main's exe logs "isn't in the world to warp"), seven bots on
    mp7 warped 17 times in 3 minutes with main 3d9fd0d7 merged in (12 with 7c1b18f5, 22 before
    #858's review, 14 before main 546043a4), routes over mp1's, mp2's and mp7's pads, and m04_a's
    pad (tex_0's warp at 1.40 s) main's to the frame and to the `state` lines but the entity ids
    (against 6cf0e02e, 607c7309 and 3d9fd0d7).
