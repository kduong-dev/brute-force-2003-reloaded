*Part of [squad/](README.md).*

## Riding in the hummer (#561)

When the player gets into a hummer, the squad mates near it get in too, up to its three other seats. They ride while he
drives, are seen and shot at in their seats, and get out with him. A hand-over (the d-pad) to a rider puts the player in that
seat; a Move To gets that rider out (`play_vehicle_riders.rs`; Vehicles 9 of the vehicles epic, #552). Where it runs, the
hooks' recipes and what was checked: [play/vehicles.md, Vehicles 9](../play/vehicles.md#vehicles-9-squad-mates-ride-along-561).

**Invented, all of it.** The real game's AI never rides anything, so nothing here comes from the game and no footage can
show it. Each rule below is the product owner's decision on the ticket (2026-12-10) or, where the ticket left it open, the
simplest that fits the follow (#331), the hand-over and the Squad Command menu (#319).

### What the real game does: nothing like it

* **The lift goals are cut** (todo/vehicles-research leads.md 2.5; [code-map/ai.md](../code-map/ai.md), the row `0x14c95`-`0x14d7c`):
  GOAL_VATOR_CALL (83), GOAL_TK_RIDE (84) and GOAL_PATH_TO_LIFT (85), named in the goal table at 0x3bcf98-0x3bcfb0, have
  records filled by FUN_00012b40 at 0x14c95-0x14d7c that call slots 0x508-0x534 of the goal holder's vtable 0x3a47b8, and
  every one is a stub: start and end 0x2d5e40 (`return 1`), the update 0x280cb0 (`return 1`), the fourth 0x271040
  (`return 0`). No personality entry draws them, and EVT_RIDER_DEST (60, named at 0x3bde6c) has no entry either.
* **Nor are the lifts' other parts used**: the reticule actions RCT_GO_UP, GO_DOWN, STOP and CALL_LIFT (4, 5, 6, 11 of the
  RCT_ table at 0x3bebc4: no code reference; [code-map/other.md](../code-map/other.md)) and the elevator trigger class (vtable
  0x395f68: no instance in any zone, #236; [code-map/levels-and-triggers.md](../code-map/levels-and-triggers.md)).
  What TK stands for is unknown.
* **The one rule for a character on something that moves is the platform carry** (FUN_0011caa0 at 0x11da43-0x11daeb,
  [code-map/characters-and-motion.md](../code-map/characters-and-motion.md)): a character standing on a platform is moved
  with it in x and z. Sitting inside a vehicle is more than that.
* **The hummer has no seat points**: its four hardpoints, 1.24 m up, are 0.32 m apart (leads.md 1.2). The seats' places are
  the demo's, from the hull's box (play_vehicle_ai.rs `seat_points`).

### The demo's rules

| | The demo's choice | Why |
|---|---|---|
| The seats | Four, the whole squad: the driver front left (#558's seat; his body is the one parked beside the hummer, play_vehicles.rs `parks`), one passenger front right in the cab (the driver's seat mirrored), two in the back on the bed's floor, left and right (`Seat`, play_vehicle_ai.rs `seat_points`) | the product owner: the cab has two doors, so the driver and one passenger in it and the other two in the back |
| Who boards | At the moment the player gets in (the prompt's hold or `BF_TEST_VEHICLE_ENTER`): the squad's own mates in FOLLOW or WINGMAN (Cover Me, Fire At Will) that are alive, in the world, not held by a script, a scripted walk or a test hook, not frozen and not in the air, within 12 m (`BOARD_RANGE`) across the ground of the hull's nearest point, their hips within 1.7 m of the door's height, with a clear line from the door's point (the use prompt's own tests, `Vehicle::sees`). Nearest first, slot order on a tie: the front passenger's seat, then the back left, then the back right | the product owner: the mates first. 12 m is FOLLOW's d0 (11.2 m, the hold distance) rounded up, so a mate the follow holds near the player at the door boards and one still running after him from farther doesn't. Stand Ground and Move To keep a mate where its order put it |
| A friendly NPC | For each squad mate who is dead, one friendly NPC may take a seat still free: a character on the driver's team that isn't one of the squad's own (a test map NPC, a level character, one that joined the squad), by the same tests and range, nearest first | the product owner: a seat a dead mate leaves free may go to a friendly NPC nearby; the same range as the mates' |
| Those who stay out | keep their orders: a follower runs after the player's body, which rides beside the hummer (Vehicles 3's `ride_along`) | the follow's leader is the controlled character, unchanged |
| Getting in | at once, in the take-over frame, as the driver does: no walk to the door, no fade | the simplest; the driver gets in the same way |
| Inside | hidden, under a cutscene's camera too (the driver's body, parked beside the hummer, is drawn under one); set at its seat every frame after the drive, its pelvis at the seat's hips (`body_feet`: the body stands, legs through the seat, the demo having no sitting pose), facing the hummer's front. Its AI runs no goal (no move, fire, aim, dodge or dive); the follow lets it go (its route dropped, its cover point given up: "no longer follows" in `BF_FOLLOW_LOG`) and takes it back once it is out; nobody collides with it, it stands on no floor, no hummer runs it over and it steps out of the way of none | no seat geometry or sitting pose to show; a standing body through the roof would look wrong |
| Fire | **not safe** (only the driver is, #649): the AI sees each rider at its seat as it sees the driver and its rays to it pass the hummer (#558's seat, play_vehicle_ai.rs); the AI's shots aimed at a rider pass the hummer and its cargo too (an instant ray and a bolt's sweep), so they meet the rider's body there; blasts, gas and liquids reach it where it sits. No blood decals and no death splash while in a seat (play_fx.rs `spawn_fx`; its hit effects and sounds play): they would land on the hull or under it and hang where the hummer was once it drove on | the product owner |
| The hand-over to a rider | the ride goes on with the player in that seat: the view stays the chase camera, the controls stay off but for A (get out) and the d-pad, and the character left behind stays where it was, the driver at the wheel (his body parked beside the hummer, safe) or a rider in its seat. Only the driver's seat drives: while the player isn't the driver, the AI at the wheel holds the hummer stopped with the handbrake (`ai_driver_controls`, the hook for #665's AI driver) and the horn is silent. A hand-over to a character on foot ends the ride for everyone | the product owner: an AI driver is #665; until then the hummer waits. A passenger's own view (the ticket's other idea) would need a camera of its own |
| Getting out | at every end of the ride (A or `BF_TEST_VEHICLE_LEAVE` from any seat, a hand-over to someone on foot, the hummer's death or its leaving the world, the controlled character's death) everyone gets out with the player: each rider at the door spot `Vehicle::exit_among` gives (the driver's side first, a flooded hummer's last pass among them), passing over the spots the others stand on; beyond the wreck's reach for a destroyed hummer (`exit_wrecked`); where the driver's body stands when no spot has ground. The AI driver's body stays where it is parked, beside the hummer. Each body is drawn again the frame after it gets out, once its root is at the door | the simplest that keeps the squad together; the player's own exit search, so a change to it (#635's tilted hummer) is the riders' too |
| Orders | a Move To (the menu or `BF_TEST_ORDER`) gets that rider out at once and it goes; any other order is kept and acts once it is out. A Move To to the AI driver is kept and logged: an AI driver would drive there (#665) | the ticket: "an order to go somewhere gets the riders out"; the other orders have nothing to do in a seat |
| The hummer's death | the riders are put out beyond the wreck's reach as the player is and take its blast (25 EXPLOSION a second for 1 s within 8 m, Vehicles 7); only the driver is spared | the product owner: riders aren't safe |
| A rider dead in its seat | gets out as a body, set down at a door spot, where its ragdoll falls (none is built in a seat); so does one a script takes hold of or walks, or one that leaves the world | a ragdoll needs ground |
| A flooded hummer (#650) | the riders take the liquid as anyone in it does, and get out by the same passes as the player | as the driver |

**Not done**: an AI driver (#665: driving to the objective's destination or round the enemy when the player switches to a
rider, and a Move To that sends the hummer); enemies riding (no data); riders shooting out of the hummer; a walk to the door
or a sitting pose; a passenger's own view.
