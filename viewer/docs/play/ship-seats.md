*Part of [play/](README.md).*

## Sitting in the large ships (#982, #983)

Every chair that stands in the Atlas ([troop-ship.md](../maps/troop-ship.md)) and in the Phoenix ([phoenix.md](../maps/phoenix.md)) is a seat. The
player sits down in it with the use button and gets up with it, on the ground and in the air, and goes along with the ship meanwhile. With the
first-person view on (P, [first-person.md](first-person.md)) he sees from his own eyes there, at the controls too. **Reloaded's own**, all of it:
nobody sits down in the game. Flying the ships is on [vehicles.md](vehicles.md#large-aircraft), and the seats of the hummer and the choppers are on
[squad/riding.md](../squad/riding.md).

### The seats

Nineteen: the lists are `phoenix::props::SEATS` and `troop_ship::props::SEATS`, and the furniture is put down by them, so that a chair that is moved
there takes its seat along. The places are the middle of the chair's foot in the ship's own frame (x to the right, the nose at -z; m). Bunks aren't
seats.

| The Phoenix | Seat | x, z | Faces |
|---|---|---|---|
| 0 | the pilot's: the controls | -0.95, -8.7 | the nose |
| 1 | the copilot's | 0.95, -8.7 | the nose |
| 2, 3 | cabin, front left and right | -2.2 and 2.2, -6.1 | the nose |
| 4, 5 | cabin, middle left and right | -2.2 and 2.2, -4.65 | the nose |
| 6, 7 | cabin, rear left and right | -2.2 and 2.2, -3.2 | the nose |

| The Atlas | Seat | x, z | Faces |
|---|---|---|---|
| 0 | the pilot's: the controls | 0, -10.7 | the nose |
| 1, 2 | cockpit, front left and right | -1.4 and 1.4, -9.15 | the nose |
| 3, 4 | cockpit, rear left and right | -1.4 and 1.4, -7.9 | the nose |
| 5 | the gunner's, in the room in the nose | 0, -17.4 | the nose |
| 6, 7 | gunner's room, front and rear left | -3.27, -16.15 and -14.95 | to the right |
| 8, 9 | gunner's room, front and rear right | 3.27, -16.15 and -14.95 | to the left |
| 10 | crew room, at the stations | 1.15, 4.5 | to the right |

No seat but the pilot's has any controls, and the gunner's and the copilot's no guns.

### The rules

* **Sitting down**: E (the pad's X) held for 0.3 s at a free seat, with the prompt "Hold [X] to sit down." and its ring. It is the nearest free seat
  he can get to (`play_ship_seats.rs` `pick`): up to 1.25 m from the middle of its chair, on its deck or a step under it, with no wall and nothing
  higher than a chair in between. The pilot's seat is offered up to 1.9 m off, as before, and only while no other seat is nearer, so beside the
  copilot's seat it is that one.
* **A seat that is taken** has no prompt, but for the pilot's.
* **Taking over the controls** (the product owner, 2027-01-01; until then a ship that a change of character had left hovering could be flown by nobody
  but the one at her controls). At the pilot's seat the same hold takes them from whoever of the player's side has them: "Hold [X] to take the
  controls from Tex." He is in the nearest free seat at once, the copilot's first, or stands beside his own if there is none that he fits, and the ship
  goes on as he had her: she hovers on or stays on the ground. Who sits in another seat gets up first. Nobody takes them from another player (there is
  one now; the rule is written for more) or from an enemy. Where the pilot has neither a seat nor room to stand he keeps them, and the player reads "No
  room for the pilot to get up." (`gives_way`, `displace`.)
* **Getting up**: a press of E (X). He stands where he sat down from, or else at the nearest place round the chair where nothing solid is, nobody
  stands and a way leads on (`ship_rooms::seats` `beside`). He looks on the way he looked in his seat, unless the wall behind him would put the third
  person's camera in his neck there (below). With no such place he stays in his seat and reads "No room to get up." How to get up is on the screen for the
  first 5 s. The press does nothing else, and the one that sat him down neither.
* **In the seat** he looks round with the mouse or the right stick. He can't shoot, throw, use a skill or an item, or switch guns there, and his hands
  lie on his thighs.
* **The pilot** sits in his chair, and is drawn there. He flies as before (hold E, G for the legs, R for the ramp). Press E to leave the controls: he
  stands beside his chair, looking ahead, and a ship that leans is level for it at once. In the air she falls then, as before. Where there is no room to
  stand he keeps the controls, and she flies on leaning as she did (`way_out`, `Arena::with_object_at`).
* **A change of character** leaves the other one sitting. A passenger just stays. The pilot stays at the controls too: on the ground nothing happens,
  and in the air the ship slows down and hovers where she is with her engines on. As soon as the player is him again he has the controls, if nobody has
  taken them from him meanwhile.
* **Orders**: a squad mate who is told to move somewhere gets up first, and in the air only once the ship stands on the ground. Nobody sits down by
  himself, and nobody finds his own way aboard.
* **Who can't**: the Fire Hound, the Shrike Hound and the Shadoon have no seated pose. At every free seat, the pilot's too, they read "Fire Hound cannot
  sit.", without the button and with the red ring (the product owner, 2027-01-01). That is the form in which the game refuses somebody a gun ("%s cannot
  pick up %s.", h_0ff85d29, [weapon-pickups.md](../pickups/weapon-pickups.md)), with our own words, as it has none about sitting. Who is refused a gun
  there also says something; in the game's data none of these three has that line, so they are silent here as they are at a gun. So they can't fly these
  two ships either, which they could until then, drawn nowhere.
* **Harm**: whoever sits can be seen, shot and hurt as those who stand aboard, and since 2027-01-01 (the product owner) the one who flies can too. The AI sees him in
  his seat and aims at him there, and the hull and the windows stop for him what they stop for the others. From straight behind a chair, or from a step lower, its
  back hides who sits in it from the AI, which looks for the middle of his head: that is 1.2 m over the deck, and the back 1.32. Who dies in his seat falls beside
  it. A ship whose pilot dies in the air falls, as when he leaves the controls, until somebody takes his seat. For that the seat's prompt goes before the one of a
  gun that lies there while she falls, as the dead pilot's does (`goes_first`). Everywhere else the gun's goes first. When the ship is shot down he falls with those
  aboard from where his seat was, a squad mate as the player. A new round, another map and the map editor end it all.
* **The dead stay aboard**: whoever dies in her, in a seat or on his feet, goes along with the ship as she flies, leans and lands, and falls to her deck as in
  one that stands. So do his gun, his memory chip and whatever else lies loose in her, and the blood and the bullet holes on her. Her walls and her ceilings hold
  what falls in her rooms, so a gun let go of in a cockpit lies on its deck. What falls out of her is left behind, and when she is shot down all of it falls.

### How it is drawn

A sitter is posed as the riders of the choppers are (play_vehicle_seated.rs, play_vehicle_cab_pose.rs): by the body's own hips, knees and feet, on the
chair of the chopper's cockpit, which is the ships' too. His feet stand on the deck as far ahead as the seat has room for his toes (`Seat::toes`:
the pedals of the Phoenix's pilots are 0.68 m before the hips, the step before the front two in the cabin 0.78).

**The third person's camera** turns round a point over his seat, as high as his head is when he stands there, or 0.45 m under a low ceiling
(`play_ship_seats.rs` `pivot`): round his own head the chair's back would fill the picture. Many of the seats have a wall at their back or beside them,
so as he sits down the camera turns to the nearest heading with room for the whole of its distance, as it does at a change of character and beside a
chopper (play.rs `clear_follow_yaw`). He can turn it from there. As he gets up it turns again only where a wall leaves it less than half of that distance, which
is then the 0.4 m that the game's own test ends at (`looks_on`): beside the rear two chairs of the Atlas's gunner's room, on their side to the tail. At every
other seat it has half of it or more.

### The view with his own eyes (#1002)

* **The same view as in the hummer and the chopper** ([there](vehicles.md#vehicles-the-view-from-the-seats-1002)), by the same code
  (play_vehicle_eyes.rs, play_first_person.rs): the eyes at a fixed place over the seat, the head cut out of the body and the rest left as it sits, the
  look up to 100 degrees to either side, 63 down and 52 up from the way the chair faces. P switches it in the seat. What P last said holds on: who
  walked aboard in first person sits down in it and gets up in it, looking the way he looked.
* **It is fixed to the ship**, as in the chopper: the cabin stands still, and the horizon tilts. In the third person the follow camera stays upright,
  turns with the ship's heading and moves with her.
* **Where the eyes are**: a body's own, measured on its pose, within 1.3 to 1.6 m over the deck. At the windscreens (the Phoenix's two front seats, the
  Atlas's pilot) it is 1.45 to 1.52, a fit: lower, and the consoles hide the ground from Hawk; higher, and the roof hides the sky. In the Phoenix a pilot
  sees the ground over the consoles before him, whose tops are at the foot of the picture: 19 degrees under the horizon for Hawk, 23 for Tex, 26 for Brutus;
  and the sky to 13 to 17 over it. Her windows were made taller for that ([phoenix.md](../maps/phoenix.md), "Against the design"): with the design's he had a
  strip of 20 degrees between two walls. In the Atlas, over her nose, he sees from 9 to 10 under the horizon to 16 to 12 over it.
* **Nobody fades before him.** On foot a squad mate nearer to the camera than the player's own body is see-through (play_camera.rs `body_alpha`). That goes by
  the follow camera, which stays at the pilot's back, so for whoever flies a ship it is off (play_stealth.rs `fade_bodies`), as in a vehicle: without that
  the copilot was half gone.
* **The pilot's look**: with the modern controls the mouse and the right stick aim the ship, so he looks round while he holds the free look (V, or the
  right stick pressed), as from outside, but no further than his neck turns (`Pilot::hold_look`). With Classic Flight, where neither does anything
  else, they look round at once, and the look comes back to the front as in the chopper.
* **The pilot's HUD** (#1036) is on the windscreen: the speed, the height over the ground, the heading and the horizon, in the light and the letters of the
  chopper's ([vehicles.md](vehicles.md#vehicles-the-pilots-hud-1036), "On a large ship's windscreen"). The throttle and the keys are under it, as from
  outside. His health and his stamina stay over it, in their corner, as he can be hit; his gun's panel and the radar give way to it.
* **No crosshair** in any seat.

Until then the pilots' seats had no view of their own: with the first-person view on, the picture was the chase view from behind the ship, the same as
with it off, and the pilot wasn't drawn.

### Where it runs

* `viewer/src/ship_rooms/seats.rs`: where a seat is, who can sit down there and where he stands who gets up. `viewer/src/bin/play_ship_seats.rs`: who sits
  where, the prompt and the button (`offer`, before the characters step), who makes room for the player (`displace`), keeping each in his seat
  after the ship has moved (`keep`) and the picture from his eyes (`view`), both in `ShipsUpdate`. `play_ship_flight.rs`: the pilot's seat and the
  hovering (`station`, `hover`).
* The target ring is moved by the guns' turn (play_weapon_pickups.rs `ring`), before the seats are looked at, so it had closed again there for want of a target
  and was never drawn at a seat. `ring_on` has it go on from how it was drawn last. The ramp's switch has none, as before.
* `viewer/src/bin/play_ship_cargo.rs` `carry`, in `ShipsUpdate` between the ships' moves and `keep`: what lies in each ship goes along with how far her frame has
  moved since the last frame, a place and a turn. It has a dead one's body (`Ragdoll::carry`), the camera over him if he is the player, each loose gun and thing with
  its speed (`Body::carried`) and the marks on her (play_fx.rs `OnObject`). What is in her rooms goes along (play_ship_gear.rs `aboard`), and what lies no more than
  3 m over a floor of hers, as those in a jump do. Who lives goes along by other ways: on his feet as before, in a seat with the seat.
* **Loose things in her rooms** (play_pickups.rs `Meets`, play_ships.rs `indoors`): everywhere else a loose thing meets floors only, looked for from 0.5 m over
  each of its corners. In a cockpit 2.3 m high that found the roof, and the dead pilot's guns lay on it. In a ship's room the look starts no higher than half way
  up to the ceiling, the thing's middle is stopped by the walls and the ceiling, and past a wall its corners find the deck of this room, not what is behind it.
* **A ship in the air has walls and ceilings too** (arena.rs `ray_of`). The looks at one ship's faces left out what the arena can move, which she is from when
  somebody takes her controls until she stands anew after a landing. So there was nothing round those in her meanwhile: they jumped through her ceilings, and a
  grenade or a muzzle went through her walls. They meet her where she is now, which the light of her rooms on loose things and the camera's look for a low ceiling go
  by as well.
* `offer` and the test hook (`seat_them`) are calls from `station`, which has its turn once the panels, the consoles and the lying guns have had theirs, and
  before the characters step: in a schedule of its own, `UseOffers` (play_weapon_pickups.rs), that stands between them without being in `Update`. With one
  system more in `Update` about a third of the others changed places with each other, and with the two piped on to one that is there others did
  ([captures.md](../testtools/captures.md)). `BF_SCHEDULE_DUMP=1` gives every schedule the systems it had, in their order, but for `ShipsUpdate`, where `hover`,
  `carry`, `keep`, `view` and the pilot's HUD are new. There `follow_the_suns` comes after `coast` now and not before it: the two have nothing in common.
* A sitter counts as a vehicle's rider for the AI, the shots and the HUD (play_vehicle_riders.rs `rides`). The one who flies counts as the one who has the
  controls (play_vehicles.rs `parks`); what is fired or spreads meets him in his seat as it does the others, since that is where his body is (`met`).
* Round every chair stand walls that only hold people ([blockers](../maps/blockers-and-hinters.md)). On the game's levels the AI's looks and everybody's shots pass
  those. **On a map made on the flat floor they don't yet** (the test floor, and every map made with the editor's CREATE LEVEL): an enemy there sees nobody who sits
  or flies in a ship, and hits nobody, until #700 is in, whose rays leave such walls out on that floor too (play.rs `shot_ray`).

### Test hook

`BF_TEST_SHIP_SIT=<seat>[,<seat>...][@<s>]`: 1 s (or `<s>`) after the start the player sits down in the first of these seats of the first ship on the map,
from wherever he is, and the free members of the squad in the next ones, in the squad's order; a `-` for a seat leaves that one standing. The player in
seat 0 has the controls. `BF_VEHICLE_LOG=1` says who sits down, gets up and is put out of a seat, and why, and, in each frame in which a ship moves, who and what lies in
her and where. To see them:

```sh
BF_MAP=flat BF_PHOENIX=60,0 BF_TEST_FULL_SQUAD=1 BF_TEST_SHIP_SIT=2,3,4,5 cargo run --bin bf_play
BF_MAP=flat BF_TROOP_SHIP=60,0 BF_FIRST_PERSON=1 BF_TEST_SHIP_SIT=0 cargo run --bin bf_play
```

Looking round from the pilot's eyes with the modern controls takes V, which only the test tools' keys hold: `BF_TEST_KEYS="4,v,3"
BF_TEST_MOUSE="4.2,-40,10,1.5"` with `-- --test`.

### Verified

At 15 frames a second in captures (`BF_CAPTURE`), on flat with `BF_PHOENIX=60,0` or `BF_TROOP_SHIP=60,0` but where another map is named.

* **Each seat with the button** (`BF_TEST_SHIP_WALK=<x>,<z>,<y>` beside it, `"BF_TEST_USE=2.5,0.6;6,0.3"`; the pilots' also `BF_TEST_VB=6,6`): all nineteen
  have their prompt, he sits at 2.80 s, is up again at 6.07 s on the spot he sat down from, and has the prompt again. In the third person he is in
  the picture as he sits, from a clear place, in every one.
* **The places** (`cargo test --lib each_seat_can_be_taken_and_left`, with the player's files), in both ships on level ground and leaning as far as one may
  to the front, the back and a side: each seat can be got to on foot; from every place one can sit down from he gets up there again; with others
  standing there and all round the chair he gets a place of his own that one gets to on foot too and can walk on from, until there is none
  left. Every chair is in the lists, and the room for the toes is the one drawn.
* **People in them**: Hawk, Flint, Tex and Brutus with their backs at the chairs' and their feet on the floor, and nobody's knees in anything.
* **A flight with four aboard** the Phoenix over sdm_e40 (`BF_PHOENIX=-8,148,180`, `BF_TEST_PILOT`): in the turn the pilot has his copilot and the one
  behind him in their seats. Handed on at speed to the one in the cabin's rear seat (`BF_TEST_COMMAND`), the player has the others before him, who stay
  in theirs as the ship slows down, levels and hovers.
* **The view ahead** by Hawk, Tex and Brutus from the seats at the windscreens, in the cabin, the cockpit, the gunner's room and the crew room, straight
  ahead, down, up and at 100 degrees to both sides: nothing of a body or the ship fills or cuts it. At the ends Brutus's shoulder armour takes
  about a fifth, as in the hummer.
* **Flown and landed in first person** over sdm_e40: the ground, the horizon and the rocks are in the windscreen at take-off, in the turn, which tilts
  the horizon, and down to the landing, in both ships. Over the Atlas's nose the ground comes in sight some way ahead only, and nothing of it
  right under her.
* **Leaving the controls** in the air at 10.75 m/s, in both views: he stands behind his seat looking ahead, falls with the ship and is aboard when she
  touches down.
* **A change of character** in the air: the ship stops within 26 m and hovers at the height she had, and has her pilot back at once when the player is
  him again. An order to Move To gets a mate up, in the air after the landing. A wreck in the air and a death in the seat put them out of it.
* **The round's end** of a squad deathmatch (`BF_MATCH=5,3,0,0,1 BF_MATCH_ROUND=6`) with the player at the controls in the air and three mates seated: he is
  released as before, and all four stand at their start points in the next round.
* **Placed by the map editor** turned 30 degrees: the same.
* **The rest of the game**: the hummer, the attack chopper, a change of character in that and the transport chopper, each driven or flown in both views, on foot and
  with the squad in both, P on the run, and both Shrikes flown: 2,940 pictures against the build from before the seats, the same to the pixel but for 49 of a Shrike
  flown with the first-person view on, where a mate who stood at the follow camera was see-through and is whole now ("Nobody fades before him"). Once more with the
  rules below, against the build without any of this: the same again, but for the choppers' pilots' own bars
  ([there](vehicles.md#vehicles-whoever-is-at-the-controls-can-be-hurt)).

With the ship at 20,0 and, where squad mates are in it, `BF_TEST_FULL_SQUAD=1`:

* **Taking over**, in both ships. Parked (`BF_TEST_SHIP_SIT=-,0 BF_TEST_SHIP_WALK=-.95,-7.65,-2.3 BF_TEST_USE=2.5,0.6`; in the Atlas he walks to `0,-9.6,8.8`) and in
  the hover that a change of character leaves her in (`BF_TEST_SHIP_SIT=0 BF_TEST_WARP="1.5,brutus,19.05,-7.65,,3.3"
  BF_TEST_PILOT="2,1,0,0;5,0,0,0;6,0,0.6,0;11.5,0,0.5,0.4" BF_TEST_COMMAND=7:brutus BF_TEST_USE=9,0.6`): 0.3 s into the hold the player has the controls and the one
  who had them is in seat 1. She stays where she hovers, and flies on.
* **Catching her**: the relieved pilot is killed at 95.5 m (`BF_TEST_HURT=tex,2000,18`). The one behind him takes the empty seat 0.6 s later and has her at 94.1 m.
* **Who can't sit** (`BF_TEST_SQUAD_SLOT="1,me,fire hound"`, `shrike hound`, `shadoon`, with `-- --test`), at a cabin seat and at the pilot's: the line and the red
  ring, and a hold does nothing.
* **An enemy aboard** on sdm_e40 (`BF_MAP=sdm_e40 BF_START=6 BF_PHOENIX=-8,148,180 BF_TEST_SHIP_SIT=0 BF_TEST_NPC=3,flint,enemy,fight,-6.1,156.9,31.4,180
  BF_TEST_PILOT=6,1,0,0 BF_COMBAT_LOG=1`, with `-- --test`; with `BF_TROOP_SHIP=-8,148,180` she is put at `-6.2,159.1,36.8,180`) hits the pilot of either ship on the
  ground and as he climbs, for 19 to 27 at a time. He dies of it 48 m up, and the ship falls with him in it. A passenger (`BF_TEST_SHIP_SIT=2`, she at
  `-8.6,154.4,30.5,0`) loses hit for hit what the Atlas's pilot does. The pilot's bars fall with the view from his eyes on too. On the flat floor she sees nobody in his
  seat yet ([above](#where-it-runs)).
* **Dead in flight**: the pilot in a climb (`BF_TEST_SHIP_SIT=0,1 BF_TEST_PILOT=2,1,0,0 BF_TEST_DIE=8`), the relieved one while she drifts to her hover, and a
  passenger in a turn, in both ships. The body, the guns and the blood stay in the cockpit or the cabin through it all, and lie still on the deck once she is down.
  Before, they hung in the air where he died.
* **The Phoenix shot down** (`BF_TEST_SHIP_WRECK=12`, which counts from the program's start) under mates who sit and mates who stand, on the ground and at 24 m: they
  fall with the player and at his speed, and the fall hurts them as it hurts him. Who lies dead in her falls too, and his gun. Before, the mates hung where their
  seats had been.
* **The camera after getting up**, at all nineteen seats, by the hook and by walking there: as it was at each but the Atlas's 7 and 9 (and 6 from its side to the
  tail), where it was 0.4 m from his face and now turns 30 degrees, to its whole 3.9 m.
* **No room to get up**: mates stand on the three places round the Phoenix's pilot
  (`BF_TEST_WARP="3.93,brutus,19.05,-7.8,,3.3;3.93,flint,18.02,-7.83,,3.3;3.93,hawk,20.08,-7.83,,3.3" BF_TEST_VB=6,4`): he reads the line and keeps the controls. Not
  looked at in a turn: that the ship doesn't level for it then is the unit test `he_gets_up_in_the_ship_as_she_will_be`.
* **Unit tests**: in play_ship_seats.rs the hold and the press, the nearest free seat, a pilot left in his seat and taken up again, his place in a turned ship and
  beside his chair in one that leans, the hook; whose controls are the player's to take, where their pilot goes, who can't sit, the ring, a pilot who is hit as his
  copilot is, and the camera that turns from a wall. In play_ship_flight.rs the free look's ends and the seat of a falling ship before a gun. In play_ship_cargo.rs,
  play_ragdoll.rs, play_camera.rs and play_pickups.rs what goes along with a ship, and a gun that is let go of in a low room. In play.rs whoever's floor has gone.
  In arena.rs the looks at one object that moves.

### Guessed, not done, found

* **Reloaded's own**, all of it, and the product owner's to change: the rules above, the reach, the height of the eyes at the windscreens (a fit by eye).
* **Not done**: keys to change seats and a diagram of them (#1040), mates who find their own way aboard, anything to do at the gunner's, the copilot's
  and the crew's seats. Grenades, Sentry mines and Rollers aren't taken along by a ship that moves, and a body on the ramp stays where it is as that folds.
* **Known**: in a ship that comes down fast those who stand aboard are taken along a frame late (`Arena::carry`), so at 15 frames a second one who stands
  on the step behind the Phoenix's pilots can end with his feet in it. It was so before, and a step at 60 frames a second is a quarter of that. What falls
  out of her in flight drops straight down, without her speed. In a ship that leans 17 degrees or more a gun on the deck may creep until she is level.
* **On a map made on the flat floor**, those in a ship's seats are seen and hit once #700 is in ([above](#where-it-runs)). A hummer placed there hides its driver even
  then: on a level the looks and the shots at him pass its hull (#558, #561), and there they don't, as no map on that floor had a hummer when that was written
  (play_vehicle_ai.rs `clear_past`, play_shots.rs `hit_normal_past`). With such walls left out as #700 does it, an enemy 14 m from him still fired no shot in 17 s;
  with the hull left out too, 22 hit him. That is for a ticket of its own. The change is written, to go on top of #700's: `flat-floor-hummer.patch`, kept with this
  work's notes and not in the repository.
