*Part of [nav/](README.md).*

## The AI's drop stop, and e05's ramp (#539)

`src/bin/play.rs`, the ground loop of `update_player` (`ledge_ahead`, `ledge_slide`,
`slide_along`, `stop_log`). Split from #454 (the first ticket of the jump links): e05's Filthy
Mutant "runs in place" on the plain link h_178f663b -> h_1e8856ad (both ordinary points, linked
both ways, each with its own radius 0.3 m, a 26.4 degree rise of 1.95 m over 3.93 m between them,
on one 15 m ramp that is a single object body, z -58 to -73 at x -38.7, whose floor slopes 21.7
degrees) for 5-6 s near (-38.0, -66).

**The stop.** A character the AI steers (a squad member, a level's enemy, a cutscene's walk; not
the controlled one, not one a fall or a slide carries) is kept off a drop by a stand-in the game
doesn't have: the ground within 5 m under points 0.4, 0.8 and 1.2 m ahead along its move, none at
the first or a change over 2.75 m at both the others (FUN_00115b00's numbers, `ledge_ahead`), and
the move is undone (the whole of it until #539, now only its part over the edge, and only when
0.3 of the move or more is along it, below; [steep-ground.md](../maps/steep-ground.md), #264:
without the stop m09_a's followers walked off the start platform down a 72 degree face into the
liquid). The stop has two siblings in the same
place, held whole as before: no floor under the step (since #854 with the ledge grace, as the
controlled character's: a floor within 0.8 x its type's own capsule radius of its middle (#870: Hawk
and Flint 0.24 m, Tex 0.32, Brutus 0.4) and no more than GRACE_DROP (0.1 m, Reloaded's own bound)
under its feet holds it, [brain/bots.md](../brain/bots.md)),
and a liquid that burns ahead. The game's AI has no such
refusal: FUN_00115b00's verdict is thrown away by its only caller, the feelers (FUN_00018c40), which
read the height change only, to tilt their rays; what keeps its characters off a cliff is the
route over the world points, and for an object's floor (a ramp, a platform: a record of kind 2,
which is always a block) the feelers' own tilted rays, which meet the floor under them at an edge and
steer the move square to its heading. A body the push (0x521c0) or its own turning circle takes
to an edge is held by nothing in the game: its capsule leaves the floor (FUN_0012b950's ledge grace
is 0.8 of its radius) and it falls.

**The cause** (the log, `BF_AI_STOP_LOG=1` with `BF_AVOID_LOG=1` and `BF_GOAL_WATCH`). Not a jump
(no jump code runs on plain points), not the 0.3 m radius or the pass test (FUN_00026d80,
FUN_00025870: a character that walks the link alone, or the squad alone up it, doesn't stall), not
slope collision (the floor is one uniform body). A character that is pushed to the ramp's east
edge, which is an open drop of 3.78 m to the corridor below (no curb, blocker or hinter), where the
stop undoes its move every frame, while the move goes on turning:
* **The ascent** (two Filthy Mutants walking to their cover point, `BF_MAP=e05 BF_NO_SQUAD=1
  BF_TEST_GOTO=-36,-64,-36,-64,30.4 BF_TEST_HEALTH=5000
  BF_TRIGGER_FIRE="h_12562104,ENTER_DETECTOR,1.0;h_e8ffb67c,ENTER_DETECTOR,1.0;h_01c340e2,ENTER_DETECTOR,1.0;h_e2463f99,ENTER_DETECTOR,1.0"`,
  Tex stood in the corridor 2.7 m east of the ramp and 3 m under it, so the walk to the cover point
  at (-53.3, -60.9) goes up it with the target behind the move): the first backs up the ramp at the
  back-step's 1.84 m/s facing its target, the second runs at 4.9 m/s behind it, and within 1.5 m of
  it, in the half in front of its move (within 90 degrees of the heading), is pushed off it
  (0x521c0: away from it, 1 over the distance) from 2.6 s. The move turns at most 200 degrees a
  second (FUN_00019af0), which at a run is a turn of radius 1.4 m (4.9 m/s over 3.5 radians a
  second). It swings 0.5 m east in 0.2 s (x -38.56 at 2.8 s, -38.02 at 3.0 s): that 0.54 m is
  measured in the position log, not derived (a turn of radius 1.4 m from the track's heading
  gives only 0.33 m in its first 0.2 s, and the move had been turning since the push began at
  2.6 s), and it is at the edge at (-38.02, -66.52) at 3.0 s. There the feelers,
  tilted down by "the ground -3.78 m ahead", meet the ramp's own floor with all three rays (an
  object: a block) and steer square to the heading, so the move keeps turning (100 degrees in
  0.6 s, from north-east to south) while the stop undoes each of its frames: held from 3.00 to 3.80 s.
  Then the move has to turn back (by 4.0 s it is 1.25 m back down the ramp from the edge), the pace level is at 2,
  a walk, from 4.2 s, and the stuck rule (FUN_000426b0: no step nearer the point than the best,
  which was the distance at the edge, for 2 s) fires at 4.93 s at (-39.0, -66.0); its detour's search
  puts the pace level at 1 for 1 s (FUN_00042280): standing at (-39.04, -66.18) from 5.07 to
  6.13 s. The mutant reaches z -66.9 at 6.67 s, and the upper point's latitude at 7.93 s.
* **The descent** (the squad, `BF_MAP=e05 BF_TEST_NO_HOSTILES=1 BF_TEST_GOTO=-38.7,-73.5,-38.7,-58,38
  "BF_TEST_WARP=0,hawk,-38.7,-76.0,180,38;0,flint,-37.4,-76.0,180,38;0,brutus,-40.0,-76.0,180,38"
  BF_TEST_GO_AT=3`, Tex run down the ramp from the top): a squadmate going down the west half
  (the push log's source, 1.3-1.5 m from Hawk from 5.3 s) sends her, who dashes down behind it, east
  onto the edge. At 6.07 s she stands at (-37.79, -66.99), pushed east into the drop (the source at
  (-39.1, -66.3), 1.48 m: inside the 1.5 m), and held there until the stuck rule ends her route at
  8.00 s ("stuck 2 s short of h_178f663b at (-37.8, -67.0)").

That is the ticket's place and length (near (-38.0, -66), 2-6 s) by the same mechanism: the
character the game would let fall is held on the ledge, its move keeps turning, and the
detour that follows is the game's own rule. What isn't the demo's own is the two characters on one
narrow ramp: the push, the 200 degree turn and the stuck rule are read from the code (FUN_000255d0's
stage 2 at 0x521c0, FUN_00019af0, FUN_000426b0 / FUN_00042280) and the back-step's speed is the
type's.

**The fix.** A drop is a wall to slide along, as a real wall is: the game's sweep leaves a body
pressed into one moving along it (FUN_00153810's response, FUN_00151170: impulses along the contact
normals, no friction). `ledge_slide` takes back only the part of the move that goes over the edge.
`ledge_ahead` refuses a whole arc of directions round the move (its probes reach 1.2 m ahead);
`slide_along` turns the move in steps of 10 degrees each way until the probe is clear, halves the
last step four times (each end of the arc is found to 0.6 degrees), takes the middle of the refused
arc for the edge's normal and keeps the move's part across that. The 10 degree steps alone left the
normal up to 5 degrees off, so a 45 degree move kept up to 7% of itself heading over the edge each
frame, a creep that in time reaches the face; with the halving it is under 1% (the unit test
sweeps every tenth of a degree from -50 to 50). The slid step is not the one `walls` swept, and the
other holds are tested on the original move only, so it goes through them itself:
* it is swept against the walls (`Arena::move_body`, as `walls` sweeps the AI's moves);
* it is kept only where the stop's other holds would let it be: a floor under it (`Arena::floor_at`:
  a step onto the steep face beyond a rim has none, and the ground loop would then have the
  character fall and slide down it, #264), no liquid that burns ahead (`steps_into_burning`), and
  not a drop itself (`ledge_ahead` along the swept step, asked again only when a wall changed it);
* a move straight at the edge or within 17.5 degrees of its normal (under 0.3 of it along the edge:
  the limit, below), an edge all round, or a step none of that leaves is held, the whole move back,
  as before. The "no floor under it" and "a liquid that burns ahead" holds are as they were.

**The limit.** A move with less than 0.3 of itself along the edge (`LEDGE_SLIDE_MIN`, a guess: a
move within 17.5 degrees of the edge's normal, asin 0.3) is held whole, as on main. Without it, a
character walking at an edge toward the point of it nearest a target it can't reach slides a share
of its move that closes every frame (the sine of its angle off the normal), and each tiny step is
a new best for the stuck rule (FUN_000426b0: no margin, so any step nearer than the best restarts
its 2 s). The #539 review modelled it with a script, not the demo (a straight edge, the character
0.4 m from it aimed at a target 4 m below the edge point nearest it, 15 fps): the first stuck comes
after 5.2-5.6 s for a target 2 m past the edge at a run, 27 s for one 5 m past at a walk, 41-51 s
for one 10 m past at a walk and 4-26 s for a take-off point whose landing is straight out, against
2.6, 6.6, 11 and 2.1 s with the limit (the slide ends where the share falls to 0.3, the character
is held there and the rule's 2 s start). The warp onto the route's point takes three stucks in a
row, so the delays add up. The exposure is the jump links' edges (the review counted 43 drop points
on e05, 17 take-offs on m08_b and 17 on m09_b, 54 on sdm_e40). None of this is run in the demo.

The limit has had three values. The first version's was 0.5 (30 degrees off the normal), written
for the tutorial's lava yard (its marines wait at a jump's edge for the stuck rule to put them on
the lower point, and a creep would keep it from firing). The tester's lava yard runs showed those
marines are held by the "no floor under it" hold, never the drop ahead (0 slides in four runs), so
the yard never needed it. And 0.5 made the e05 ascent hang on a rounding: the third slide's move,
(0.274, -0.152), 29 degrees off the normal, keeps 0.500 of itself, to a part in ten thousand, which
one build slid and the next, with the positions rounded another way, held; the held follower lost
the seconds back (the upper point's latitude at 7.9 s, as on main). The second round took the
limit out (with 0.3, 0.15 or none the ascent was the same 4.73 s), and the review found the creep
above. So it is back at 0.3, the value the ascent had been tried with. The shares in the ascent,
read from `BF_AI_STOP_LOG`'s moves with the ramp's east edge along z (a move's share is about
|z| / |move|; the code's own, from its found normal, differs by up to 0.02: for the 3.13 s slide
it was 0.500 where this gives 0.485): every slide up to 4.8 s keeps about 0.40 or more of its move
(the lowest, 0.404 at 3.27 s, is 24 degrees off the normal, 6 degrees clear of the limit); the
three moves of the turn back at the upper point, 5.33-5.47 s, 2 to 12 degrees off the normal
(0.03, 0.15 and 0.22 of the move), are held; and the one before them, 5.27 s, keeps about 0.30
(17.7 degrees; the run slid it, so the code's own share was a hair over the limit), so another
rounding could hold it. It is in the turn back, after the climb of 3.00-4.73 s, and a hold there
was not tried.

**The numbers** (the ascent above, the fourth `BF_GOAL_WATCH` row, 15 fps; main's build `616d82b`
against the fix with its limit of 0.3: a run of this code made with the limit set by a temporary
hook, since taken out, and the second round's build without one gave the same times):

| | main | the fix |
|---|---|---|
| the stop at the edge | holds it every frame for 0.8 s (3.00-3.80 s), then the detour's 1 s stand | 41 stops from 3.00 to 5.73 s: 38 slides and 3 holds (5.33-5.47 s) |
| stands (under 0.3 m/s over 0.2 s) | 3.00-3.67 s and 5.13-6.13 s | about 5.3-5.5 s (the turn back to the upper point) |
| passes z -66.9 | 6.67 s | 3.13 s |
| passes the upper point's latitude (z -69.25) | 7.93 s | 4.73 s |
| reaches the ramp's top (z -73) | 10.0 s | 8.93 s |
| the stuck rule | fires at 4.93 s | does not fire |

(the follower goes by the upper point 0.75 m to its side, outside its 0.3 m radius, so the pass
test, FUN_00025870, doesn't take it and the walk turns back at it: the stand from about 5.3 s, the
game's rule). The descent: Hawk's own point is h_178f663b at 6.07 s by the near walk, where main's gets it
at 8.13 s after the route ended; her move at 6.07 s, (0.153, 0.430), slid to (-37.79, -66.56).

In every other staging checked the stop never slides: 0 drop stops in 12 runs on the tutorial,
e34, sdm_e34, m09_a, e13, e23 and m07_a, and none for the squad's ascent of this ramp, so every
state line is main's ([verified.md](verified.md)). The tutorial's lava yard is held by the "no
floor under it" hold, never the drop ahead: in the 16 s run 220 of those holds, no slide, every
state line main's, and the same route, stuck and put-on lines (the tester's four runs: 220, 187,
181 and 198 holds, no slide). The one other map where the stop slides is m03_a's end cutscene
(`BF_MAP=m03_a BF_SCRIPT=m03_a_end,1`): Brutus at (-109.76, 146.04) slides six times, five by a
tenth of a millimetre and one by 1 cm (12.93 s), and 12 of 500 frames differ, by at most 18/255
over under 180 pixels, the boots of a distant figure at the top of the picture. These runs were
made without a limit, which only turns a slide into a hold: the runs with no slide can't change,
the descent's slide at 6.07 s keeps 0.94 of its move (70 degrees off the normal), and m03_a_end's
1 cm slide, about 0.25 of its move by the log's rounded positions, would now be held (that run
was not repeated with the limit).

**A deathmatch bot's way out** (#869, #933): one whose own walk gets it nowhere for 2.5 s, held by the stop
or by anything else, is put at its route's current point, but not in a frame in which its body gets on by itself
([brain/bots.md](../brain/bots.md#held-at-an-edge-869),
[#970](../brain/bots.md#a-held-body-only-and-the-stuck-count-afresh-after-the-third-stucks-put-970)). Before that, held 0.5 s in a
row by the stop, its way on is tested again from where it stands (#943, play_routes.rs `leave_edge`): walkable, its feelers go off
for 1.5 s and it turns to its point; not walkable, its route is planned again from there
([brain/bots.md](../brain/bots.md#at-an-edge-against-the-walls-and-the-feelers-943)). And one off its own point's level with no
point anywhere near that it can walk to, as in mp6's pit, is put at its own point after 3 s (#942, `relevel`,
[own-point.md](own-point.md)). The campaign's characters have only the stuck rule.

**A deathmatch bot's ground** (#915, Reloaded's own; [brain/bots.md](../brain/bots.md#stuck-at-ledges-and-deck-edges-915)):
the probe is left off only where the bot stands on a slide surface that takes it down (play_nav.rs
`on_slide`), not on any slide-flagged floor or while a slide builds up, so a flat flagged rim (mp1's
platform's) or a flagged trim a step down (mp6's deck's) no longer lets one off; where the frame's test
finds no floor within a step of its feet at the end of its move, its feet climb along the move
(`bot_climb`, a dash up mp6's 60-degree hill; not where the stop slides the move, whose step is swept
from the feet where it stood); a floor under its middle more than a step and no more
than two over its feet, which its body would be in, lifts it onto that floor, and with no floor within a
step of its feet so does one round its middle (`bot_lift`: mp2's overlapping layers of ground at (-49.5,
57.0), where it walked on under the upper one, and its ramp foot, where the grace stood bots under the
floor of a step a little too high); and where the floor under its middle is more than a step down, a
fall, the grace's floor round its middle holds it first (`bot_ground`, FUN_0012b950's rule before a
fall: a crack narrower than the body, mp2's crack 1.8 m deep from (-44.4, -4.3) to (-44.3, -8.3), no
longer takes it in). Since #943 what the stop leaves of its move along an edge keeps to the floor it's on (`keeps_floor`), and one
it holds on a lip beside a floor, its body in that floor's side, is stood on the floor (`stand_on_side`: mp6's deck, 0.6 m over
its lip at (-27.0, 17.7)). Since #942 its edges are `bot_edge`'s: a drop, or a slide surface 0.2 or 0.4 m ahead, or
where its move ends, that takes it down one (`slides_off`: followed to its foot; mp6's 59-degree slide off the deck, which the three
rays read as a slope). The probe is off only where it stood on such a surface, not where its move ends on one; it
and the liquids' test look at its moves up to 2 m a frame (`BOT_MOVE_MOST`: a 15 fps dodge's are 1.0 to 1.36 m), not 1 m; and
where the frame's one test would take it off a slope for a ledge it goes down with it (`bot_descend`)
([brain/bots.md](../brain/bots.md#a-slide-off-a-deck-and-a-place-with-no-way-out-942)). Since #944 the plate of a teleporter pad its route doesn't take next
is an edge to it too (play_routes.rs `plate_ahead`): the move that would take it on is undone, or slid along the plate's
side ([graph.md](graph.md#the-teleporter-pads-858-reloadeds-own), "A bot's straight ways"). The campaign's characters keep the
rules above: the game's grace before a fall is everyone's, and they still fall into such cracks.

**The test hook.** `BF_AI_STOP_LOG=1` (bf_play): each frame the stop undoes a steered
character's move (a drop ahead, no floor under it, a liquid that burns ahead, a teleporter pad's plate ahead): who, where, the move
it made, and the step it was left (`slid to`) or `held`. `stop_log`. With `BF_AVOID_LOG=1` (the
feelers' hits and the push), `BF_GOAL_WATCH` and `BF_ROUTE_LOG=1` it names the cause of a stall at an
edge; a stand-still on a slope with none of its rows is the collision's (`BF_HELD_LOG=1`).

**What isn't known.** The game's own character at the edge isn't filmed: by the code it would be
pushed the same way and not held. Its capsule leaves the floor and it falls 3.78 m (the demo has
that fall too: `Action::JumpFall` in play.rs's ground loop, "walked off a ledge", for a character
that steps onto a floor more than a step lower), and what its route does after is the game's own,
not filmed. The slide is still the demo's stand-in and not the game's rule: dropping the stop
would let that fall happen where #264 kept it from, m09_a's followers walking off the start
platform down a 72 degree face into the liquid, which the game's routes over the world points
prevent and the demo's brains don't all walk yet. So at an open edge the demo's character stays
on the ramp and slides. The cover walk's ratio of speeds,
the leader's 1.84 m/s back-step to the follower's 4.9 m/s run, is the type's, as the code gives it
(`play_cover.rs`: the move against the look, FUN_001195c0; a step backed off takes another 0.8 off the
speed, FUN_0012cb40), not seen on this ramp. The game's push, run at the demo's 15 Hz captures, flips
between the plain direction and the push from frame to frame at the edge of its front half (the
bearing under 90 degrees from the heading; the move, eased, keeps a mean heading between them): the
game's AI runs at 30 Hz, so its rhythm is not the demo's. The level's prisms (FUN_0004cb60), inside
which the game's AI routes round a friend (FUN_00041870) instead of pushing, are unread
([not-done.md](not-done.md)); e05 has none that were found. Untested: a character whose route
leads over a drop (a jump link's edge, not the lava yard's) held there by the old stop until the
stuck rule put it on the next point (#344): with the slide it creeps along the edge toward the
point of it nearest the target first, until the share falls to the limit (the best distance keeps
improving until then), so the rule fires after the 2-11 s of the review's model (above) where it
fired after 2 s; and nothing in the runs reaches one.

**The edge of a created map (#674).** A map made with the map editor's CREATE LEVEL ends at its
ground's edge, with nothing past it ([editor.md](../editor.md), "The edge of a created map"): the
stop's holds keep the AI on it as at any drop (no floor under the step past the edge, `ledge_ahead`
meeting nothing there, the slide along it). A follower whose leader ran off stands at the edge
running in place, and an enemy chasing stops there (`BF_AI_STOP_LOG`: "a drop ahead", "no floor
under it"). One found standing past the edge (a squad put in formation before a map file's ground
came) is put on the ground inside it rather than held there (play_editor_edge.rs `put_on_ground`).

**A hole cut in the editor's ground (#692).** The Cut brush takes cells out of the ground
([editor.md](../editor.md), "Cut and Fill"): the same holds keep the AI at a hole's rim (a follower
whose leader ran in, 104 "a drop ahead" stops and 8 "no floor under it" in the check, and an enemy
chasing, 25). One standing where a hole is cut, with no floor under where it stood nor within the
ledge's grace, isn't held: it falls through (play_editor_edge.rs `falls_through`, the ground loop's
`through`), as the ticket has the NPCs fall through a hole.

## The ledge grace by type (#870)

The grace before a fall (FUN_0012b950 with FUN_00153780: a capsule of 0.8 x the type's radius, type+0x1d4) was 0.8 x
BODY_RADIUS, 0.32 m, for everyone. It is now each character's own (play.rs `ledge_grace_of`, `Player::ledge_grace`,
from its type's `<h_0f7a74c1 radius>`): 0.24 m for Flint and Hawk (radius 0.3, the narrowest), 0.32 for Tex (0.4) and
0.4 for Brutus and the many types of radius 0.5; a type without a radius keeps 0.32. GRACE_DROP stays 0.1 m. The
ground loop (`here`, `floor`, `bot_ground`, `bot_lift`), the editor's `put_on_ground` and `falls_through` and the
bots' tests of their way take the character's own; the arenas' walk graph takes the narrowest
([graph.md](graph.md), "The test"). The unit test is play.rs `the_ledge_grace_is_as_wide_as_the_type_s_radius`; the
checks on sdm_e34's slope, m03_a's end script and in bot matches are in [brain/bots.md](../brain/bots.md) ("The
ledge grace for a character the AI steers" and "The grace's width goes by type").

**A crack in a made map's floor (#720).** The pieces of a made map lie edge to edge, and the slabs of some
don't quite meet: Long Array's corridors are 0.1 to 0.15 m apart over nothing, a floor in Heartwood's building
0.2 to 0.3 m over a 7 m drop. The drop probe is three thin rays, and one that went down such a crack stopped the
walker there for good, though the ledge grace carries its body over. On a made map (`Arena::is_flat`) a probe that
finds a drop is asked again along the way (play.rs `goes_on`): the floor followed every 0.1 m as far as the probe looks,
each within a step of the one before, goes on over up to 0.42 m without any (CRACK: what the grace holds the narrowest
body over, twice 0.24 m, less what its eight points round the middle miss). A real edge has no floor again within that
width, so the stop is where it was. On the game's levels nothing asks it. The floor under the step is the ledge
grace's there too, before a fall (`held_up`), as a deathmatch bot has it. And the feet come down a steep ramp along the
frame's move, 0.12 m at a time, as a bot's do (play.rs `bot_descend`, #942): a dash covers 0.57 m in a frame of 15 a
second, which down 45 degrees is over a step, a fall to the frame's own test.

## The AI sweep's e05_A0 stall (#563): the same ramp, #539's cause, now fixed

#563 was split from #454 (2026-12-08) for the AI sweep's e05_A0 case, a Filthy Mutant at about
(-38.0, -66) for 5-6 s at speed 2-5, moving under 1 m, until the route's stuck rule fired
("stuck 2 s short ... the detour", 13.2 s in the sweep): the plain link h_178f663b -> h_1e8856ad,
which is the ramp above. The sweep's recipe (its `stg.sh`) was not kept, so the case was staged
again by the ascent recipe above (the four spawn triggers fired at 1 s, Tex in the corridor) and by a
grid of other Tex places. The checklist of `todo/454-jump-links/leads.md` §2, by the logs:

* **A ring round the point, the 0.3 m radius, the pass test**: no. A character walking the link
  alone, or the squad alone, passes both points at 2-5 m/s (the ascent: z -66.9 at 3.13 s, the
  upper point's latitude at 4.73 s). The position rows in the stall are a push, not a circle.
* **A hinter band or stair faces taken as walls**: no. The ramp is one body with a uniform 21.7
  degree floor and an open east edge (no curb, blocker or hinter), as #539 found; a mutant climbs
  it every run below. (Plain points never set bit 12 either, so a hinter there would hold the
  game's mutant too, but there is none.)
* **The AI ledge stop on the way up**: yes, and that is the stall the sweep saw. `BF_AI_STOP_LOG`
  and `BF_AVOID_LOG` show the mutant pushed (0x521c0) by a friend on the 4 m wide ramp onto the
  east edge, where the old stop undid every move. #539's `ledge_slide` is the fix.

**Verified** (`BF_MUTE=1 BF_BACKGROUND=1`, e05, `BF_ROUTE_LOG=2 BF_GOAL_WATCH`, 270 frames; the
ascent recipe above): `616d82b` (before #539) logs `stuck 2 s short of h_1e8856ad (-38.7, 35.1,
-69.3) at (-39.0, -66.0), its own point h_178f663b` at 4.93 s; main `d50245f` (with #539) logs no
stuck, and the first mutant runs the ramp at 2.2, 2.3, 4.1, 4.9 m/s at z -64.2, -65.4, -66.7,
-69.2 (3.07-4.07 s). Nothing in this ticket changes the code: the branch's build is main's (150
frames of the same staging, 0 differ; the state logs differ in entity ids only, as between any
two binaries).

**What still holds a mutant there: a crowd** (not fixed, and not a fault of the link). A grid of 12
more stagings per build, on `616d82b` and `d50245f` (Tex stood at (-30, -80), (-20, -65), (-45, -82),
(-33, -52), (-60, -80) and (-25.2, -60); 330 frames, `BF_NO_SQUAD` on and off), found Filthy
Mutants stuck on `d50245f` in four of the six places. Two are on the ramp's line: Tex at (-45, -82)
(20.47 s, "stuck 2 s short of h_1c931bd8 (-39.6, 35.8, -72.1) at (-38.5, -66.2), its own point
h_178f663b", with and without the squad) and Tex at (-60, -80) (22.93 s at (-38.2, -71.3), the
ramp's top; without the squad only; not read further). The others are elsewhere (Tex at (-30, -80):
(13.2, -69.0), 20.67 s; Tex at (-25.2, -60): (-35.5, -63.8), 8.13 s, in the corridor below the
ramp's east side). In the
(-45, -82) run three mutants have reached the ramp's top and stand there (`attack: stands`, at
(-39.4, -68.5), (-38.6, -67.6) and (-40.2, -68.7), 14-16 m from Tex), and the fourth, behind them,
is pushed by them (0x521c0, "pushed off the characters near it", 0.8-2 m) from 3.8 s; from 13.5 s
it works its way up and down the ramp (route entry 1 of 13, 4-5 m off, pace 2-3, speed 1.6-2.2;
the stop slides it along the edge once, at 15.0 s) until the stuck rule fires at 20.47 s; its
detour (the blocking point invalid for one search) takes it past h_1e8856ad at 21.6 s and it goes
on. So the long hold is the push and the stuck rule's own course with three friends standing on a
narrow ramp (both read from the code: FUN_000255d0's stage 2 and FUN_000426b0 / FUN_00042280, in
[the code map](../code-map/ai.md)). This is the likeliest content of the sweep's 5-6 s (its cluster
had 10 characters, the target 25 m off), but the sweep's recipe is gone and the run wasn't matched
to it. How the game's characters share a ramp isn't filmed, so whether its fourth mutant would wait
as long is unknown, and the prisms (FUN_0004cb60), where the game's AI routes round a friend
instead of pushing, are unread ([not-done.md](not-done.md)).
