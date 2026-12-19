*Part of [play/](README.md), the former page `play.md`.*

Sounds (`src/bf/audio.rs`) come straight from the game's banks: `sounds-<level>.xmb` maps sound
ids to Xbox ADPCM data in `sounds-<level>.mem`, decoded to 22 kHz WAV in memory. Each character's
archetype names its jump grunt and footstep type (Tex 1, Flint 2, Brutus 3, Hawk 4), and
`world-materials.xmb` gives every surface four footstep variants per type plus landing and slide
sounds. Footsteps fire when a toe comes down into the lowest quarter of its swing in the clip
being played, each one FUN_00119020's request (**Footsteps (#324)**, below: the surface's pick, a
volume by the gait, 2D for the controlled character and at the foot for the others, a random
pitch); in a liquid the step is the liquid's wading step or nothing, by the depth
(FUN_00119020's liquid branch, #5: levels.md, "What a liquid plays"). The footsteps' and the
liquids' sounds are requests with play parameters of their own (`WorldSound`: a position heard
by the library's distances from the listener and dropped beyond its max distance, a volume, a
pitch in octaves played as the speed); `BF_SOUND_LOG` prints each with its kind, volume, a
footstep's gait factor, pitch and distance. A weapon's fire voice (a turret's shot, #566: turrets.md "Turrets 11") is one of them with kind 0, kept
per weapon so that each shot cuts the one before (`play_weapon_voice.rs`); its log line is preceded by
`weapon <slot>: ...` saying what was cut, and a sound no library has reads "no library has this sound". Surface sounds live in level archives: `BF_LEVEL=<name>` (default `e01`) picks the
level; `mp1`'s bank is merged in too, since a mission only carries its own squad's footsteps. They
load after the played map's own data (`load_map`, `load_default_level`) and only fill in what it
lacks: where two levels name something alike the map's is the one found (#338, levels.md "Which
level's data").
On a level, its sound-triggers play their own voices (#223: voice lines, door and gate sounds,
ambience, the music cues; 3D ones by DirectSound's distance law from the camera): see
[triggers.md](../triggers/sound-and-dialog-triggers.md), "Sound- and dialog-triggers", and their `BF_SOUND_LOG` lines
("trigger voice ...").

**The sound classes (#508).** Every voice the demo plays is a `sound_classes::Voice`
(`play_sound_classes.rs`): a class and its own volume, and it plays at **its own volume x its
class's slider x Master**, heard to change in the voices already playing as a slider moves
([settings.md](../settings.md), "What reads the settings now"; the OPTIONS screen's Audio tab,
[menu.md](../menu.md) "OPTIONS").
* **The game's classes** (FUN_0017aa00, in the library loader at 0x17bbe9): a sound's class is its
  entry's `Type` (`SoundBank::sound_type`): `speech` (h_012ed199) 3, `ambient` (h_e34c5f66) 2,
  `music` (h_f92fb2b9) 1, anything else (`sfx` h_04933234, the Type of 11,053 of the 25,349 entries
  of all 61 libraries, splash_screen's included; 13,966 are speech, 190 ambient, 140 music) 0. No
  code path has a class of its own: a footstep, a chatter line, a trigger's voice and a music track are told apart by their entries
  (`voice_class(sounds, id)`), where the demo's sites used to know their own (the music setting
  scaled everything of the level's music bank, beds included). The game keeps one volume per class
  (the sound system's +0x88 sets, +0x8c reads, +0x90 re-volumes every voice) and a voice plays at
  its own x its class's, clamped to 0-1 and cut to whole percents, through a table that is
  20 log10 v dB (0x41f640: a linear amplitude, like bevy's `Volume::Linear`); AUDIO PREFERENCES'
  Sound FX slider sets classes 0, 3 and 2 together, Music class 1, as it moves
  ([code-map/sound.md](../code-map/sound.md), "Sound").
* **The demo's mapping** (the product owner's decisions of 2026-12-06, #508): sfx and ambient play
  under **Sound Effects**, speech under **Speech** (the game's Sound FX covers it; here it has a
  slider of its own, #506's decision 3), music under **Music**, all under **Master** (the demo's
  own: the game has none). **The ambience beds** (the 48 music-bank entries of Type `ambient`, one
  or two in each level's bank) were under Music, as the sound-triggers scaled every track of the
  bank by it and `music_mix` scaled its bed (`AMBIENCE_VOLUME`, the demo's 0.8 share, no game
  source): now they are ambient, class 2, under Sound Effects. **Deathmatch keeps them, and
  `BF_NO_MUSIC` silences the music only** (a sound of Type music, class 1; play_demo_music.rs has
  the two maps' music cues that deathmatch lets through). Defaults are 1 for all four: a voice
  plays at its own volume, as before the sliders.
* **The menus' sounds and the movies** (`SoundClass::Menu`, `Movie`) follow **Master alone**. The
  game's menu sounds (the session's `<global-sounds>` player 0x81200, which plays the front end's
  and the pause menu's move, select, spinner and error sounds), the menu code that plays h_0bb21169
  directly (0xfb06b, 0x10750b, 0x107852), the end screen's own sounds (#761: the count's tick
  h_1395a95e, played looping at 0x1077e8; Y's page scroll h_1dffc5a1 at 0x107a08; an award icon's
  h_064fc497 at 0x109149; [mission.md](../mission.md), "Its sounds") and the menu animations' sounds
  (played at 0x10d151, inferred) are played with the block 0x46d170 (FUN_0017e060), which sets
  the voice's bit 5 (+0x1c): no class volume reaches them (take02: the selection blip peaks at
  0.125-0.127 with Sound FX at 0.5 and at 1.0). The front end's music player plays the default
  block (0x46d100, FUN_00103250), so the menu music is class 1, under Music (take02 47-57 s: it
  comes in and grows with each Music step). A movie's sound (the opening movies, the briefing
  reels; Bink's own mixing, FUN_003590f0) reads no class volume (inferred; Master alone is the
  demo's call). The front end's own sounds play at their library entries' volumes (0.55 to 1.0, #507:
  the error sound has no volume of its own, so it plays at 1.0) and under Master.
* **How** (play_sound_classes.rs): a spawn site puts `Voice::new(class, own)` in the voice's bundle
  and leaves the playback volume alone; an observer sets the volume the sink is made with, and
  `revolume` in `PostUpdate` sets every sink to `own x share` whenever they differ, so a slider moved
  in this frame is in the sinks by its end. A site that fades or moves a voice (the sound-triggers:
  distance and fades; the Minigun's loop; the end screen's tick through its release, `released`,
  #761) writes `Voice::own` instead of the sink. Master is part of
  that product, not bevy's `GlobalVolume`, which is read when a sink is made and which
  `AudioSink::set_volume` replaces. A voice with no `Voice` is a missed site: `untagged` warns,
  once for each. The sites: `play.rs` `play_sounds` (the world's sounds by their entries' classes) and
  `spawn_music` (the picker's and `setup`'s fallback tracks: music or ambient), `play_chatter.rs`,
  `play_minigun.rs`, `play_sound_triggers.rs` `voices`, `play_menu.rs` (the menu music class 1, the
  sounds `Menu`, the opening movies `Movie`), `play_pause_menu.rs`, `play_briefing.rs`,
  `play_editor_screen.rs` (the map editor's screen's menu sounds, `Menu`, #520) and
  `play_endmenu.rs` `play` (the end screen's tick, icons, page scroll, A's and X's press and A's
  select, `Menu`, #761).
* **Not clamped**: the game clamps the product to 0-1; the demo leaves a voice's own volume as it was
  (no library entry has one over 0.98, all 61 libraries; the demo's made-up ones are as before), so
  the product can't exceed it. The game cuts the product to whole percents; the demo doesn't.
* **The law is linear** in the class volume, as the table says (take02's music steps, measured for
  #508): the music's 0.05 steps (take02b's log: 0.05 at 48.03 s to 0.45 at 56.03 s, a step a second)
  heard against the same stretch of the track one loop later (48.409 s: the correlation's peak, at the
  saved class 0.6 from 91.4 s), as the median over the time-frequency bins of the amplitude ratio (2048
  samples at 22050 Hz, so the slider ticks and the movie behind don't count). The nine windows' ratios
  are 0.07, 0.20, 0.28, 0.40, 0.48, 0.60, 0.67, 0.80 and 0.87 for the classes 0.05 to 0.45: a
  straight line through the origin (ratio = 1.96 x class, residuals within 0.02 from the second
  window; the first window holds the first step), a log-log slope of 1.00 (a square, a square root or
  a dB-linear law is out). The line is steeper than 1 / 0.6: the saved pass reads as class 0.51
  where the log says 0.6, which is unexplained (the same ratio at every step says it isn't the
  steps); the shape is the finding, not the scale. The recipe is a script of the scratchpad's, not
  kept in the repo: take02's audio at 22050 Hz, an STFT of both stretches, the median of
  |A| / |B| over the bins above the stretch's median, 100 Hz to 6 kHz.
* **Test hooks.** `BF_SOUND_LOG=1` ends each voice's line, where a site prints one, with how its gain
  was made: "[class ambient (2): own 0.85 x sound_effects 0.80 x master 0.50 = gain 0.34]" (the
  world's sounds, the chatter, the trigger voices, the Minigun's loop, the pause menu's, the front
  end's sounds, its music and its movies, the end screen's ("end screen +0.07 s: sound ...", its
  voices listed in every state as they change: [mission.md](../mission.md), "Test hooks", #761),
  the briefing reels' sounds ("briefing sound: ...") and the
  tracks of `setup`'s fallback mix ("music: ...", "ambience: ..."), which run under `BF_MUTE` too
  when this is set: with `BF_MUTE`, which plays none, the line is the evidence), and prints each
  change of the four sliders ("sound classes: master 0.50, ...") with the
  voices it moved ("trigger voice 3 h_f5862d3f: music 0.0016 -> 0.0008"). `BF_SOUND_PROBE=1`
  starts one silent looping voice of each class (own volume 1) when the app starts and prints each
  one's real sink volume, rodio's, when it first appears and each time it changes
  ("sound probe music: sink volume 0.250"): the live change is checked without hearing anything,
  under `BF_TEST_SETTINGS="sound_effects=0.5@2;music=0.25@3;master=0.5@5"` (a level's clock, or a
  non-capture run in the front end: a front-end capture's clock stands at 0). The settings come
  from `BF_TEST_SETTINGS` or a `BF_SETTINGS` file, never the player's own.

**The hummer's sounds (#639).** A ride in a hummer has an engine, tyre squeals, knocks and the doors ([vehicles.md](vehicles.md),
"Vehicles sound"; `play_vehicle_sound.rs`). **The game has none of it** (its hummers are silent scenery that never move), so every
sound is a stand-in read from the game's libraries and only the knocks follow a rule of the game's:
* **From the game**: the knock rule for physics bodies (0x16a7f0: nothing at 3 m/s or under, intensity min(1, (v - 3) / 37), one of the
  pair's four sounds at the volume intensity + 0.2 and a pitch of +-0.35 octave; [code-map/sound.md](../code-map/sound.md)), the
  pairs' sounds (the world materials' collision tables, `Surface::collisions`: SOLID_METAL for the body, RUBBER for a tyre, the other
  the face's material; a pair the data leaves empty, such as DEFAULT, GRASS or the buildings with SOLID_METAL, is silent), and the three
  waves: the engine h_1f936150 (its wave goes by `seismic_long_mono` in the bank; the data's one craft-engine loop: only e16, e34 and e40 define it), the skid
  h_0ef0b208 (every material's slide sound, in every library) and the door h_1edc357e (`metal_door_1`; not in m03_c's or e16's).
* **Invented** (each says so in its comment): the engine's pitch (2^(0.8 x rev)), volume and fades, the skid's thresholds, volume (6 x
  the level) and repeat (0.5 s) and its quiet for 0.5 s after a body knock (a wall's impact kicks the hummer round, which reads as a
  hard turn), the doors' places (the take-over, the player's own leave), the knocks' 0.25 s gap and what counts as an
  impact. A knock's pick and pitch and a skid's pitch are draws of the hummer sound's own random state, never the shots'. **The game's own lookup of the pairs is likely off** (by the id's place in the file, not the id: 26 of 27 materials would get
  another's pair; the demo uses the data's labels): vehicles.md and the code map's 0x16abb4 say why.
* **From another level**: a hummer map whose libraries lack the engine or the door reads them from another level's archive
  (`Game::load_sounds_from`, at the map's load: the engine from e34's, the door from mp8's; `BF_SOUND_LOG` says "the hummer's engine
  read from e34's libraries"). The decoded waves are byte for byte the originals' (#562's chopper uses the same helper).
* **Under the sliders and the mute**: the engine, skids and knocks are Sound Effects (class sfx, their entries' `Type`), under Master
  (#508), and `BF_MUTE` plays none and leaves the log. Nothing sounds in a cutscene, in the map editor's edit mode or after a death, and a
  pause menu pauses the engine with every other voice.
* **For the product owner to listen to** (agents run muted and never play sound; this is yours to run, without `BF_MUTE`, with
  `BF_SETTINGS=none` so the settings file stays alone; `BF_SOUND_LOG=1` prints what plays, as the logs in vehicles.md's "Verified"):
  ```sh
  cd viewer
  # a drive: the door, the engine idling and rising to the top speed, squeals in a full left lock (4 s to 5 s) and a full right lock
  # (5 s to 6 s) at the top speed, a straight run, squeals in a full brake (8 s), a reverse (the brake held at a stop), let go at
  # 11 s; it rests at (42.95, 17.21, 42.83), on dry ground, where E (the pad's X) gets out (an X press at 14 s, `BF_TEST_VB=6,14.0`, is taken
  # there; Space (A) and `BF_TEST_VB=36` until #826)
  BF_SETTINGS=none BF_MAP=sdm_e10 BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6 BF_TEST_GOTO=14,-26,14,-26 BF_TEST_GO_AT=100 \
    BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_DRIVE="1.5,1,0;4.0,1,-1;5.0,1,1;6.0,1,0;8.0,-1,0;11.0,0,0" cargo run -q --bin bf_play
  # a knock: into the garage's partition at 5.3 m/s (a quiet one, SOLID_METAL on CONCRETE)
  BF_SETTINGS=none BF_MAP=sdm_e10 BF_TEST_GOTO=47.2,-27.8,60,-27.8 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0 \
    BF_TEST_DRIVE="1.5,1,0" cargo run -q --bin bf_play
  # a harder one: up the field's slope and into the pipe at its top (8 m/s, SOLID_METAL on SOLID_METAL, a clank)
  BF_SETTINGS=none BF_MAP=sdm_e10 BF_TEST_MOVE_OBJECT=fv_hummer_0,0,88,-25,-85.4 BF_TEST_GOTO=80,-20,80,-20 BF_TEST_GO_AT=100 \
    BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_DRIVE="1.5,1,0" cargo run -q --bin bf_play
  ```
  By hand: `BF_SETTINGS=none BF_MAP=sdm_e10 cargo run -q --bin bf_play`, walk to the hummer in the garage at (47.6, -31.5), hold the use
  button at it ("Hold [X] to drive the hummer.") to get in, drive with W / S / A / D (or the triggers and the left stick) and get out with E (the pad's X; Space, A, until #826). On the first run, what to
  listen for is whether the engine passes for a hummer's, whether its pitch and volume follow the speed, whether the squeal is loud
  enough over the engine (the gain is a guess) and whether the knocks suit the hits: the numbers are the constants at the head of
  `play_vehicle_sound.rs`. **A hummer's body driven into the ground's DEFAULT, GRASS or MUD, or into a building's wall, makes no
  knock**: the data's collision tables have no sound for SOLID_METAL with them (the tyres still bump); it isn't a fault of the demo.

**The hummer's horn (#645).** A button aboard sounds a horn from the hummer ([vehicles.md](vehicles.md), "Vehicles sound 2";
`play_vehicle_horn.rs`). **The game has no horn** (no sound id, string or button: the survey is `todo/645-hummer-horn/leads.md`), so all of it is the
product owner's choice:
* **The sound** is `alarm_1`, h_f52fb5cd, the data's one horn-like wave (a buzzy two-tone klaxon, "BAAP", 1.062 s, steady for its first 0.55 s,
  an instant start, a tail that dies to nothing): e16 loops it as its base alarm and m08_b and sdm_e34 play it as an alarm, so a player who
  knows those maps will know it. e16 and m08_b have it; the other six hummer maps read it from sdm_e34's libraries at the map's load
  (`HORN_DONORS`; `BF_SOUND_LOG` says "the hummer's horn read from sdm_e34's libraries").
* **A tap toots, a hold repeats**: a press starts a looping voice, letting go fades it out in 0.05 s. A tap is one toot, never shorter than
  0.3 s (`MIN_TOOT`); a hold repeats the wave every 1.062 s, "BAAP ... BAAP ...". **Buttons**: the pad's left-stick click (L3) and the keyboard's H, only
  aboard (neither does anything else there). A Sound Effects slider and Master apply (class sfx); it is heard at full (the ride's eye is
  inside the entry's 15 m); `BF_MUTE` plays none. It stops when you get out, the hummer is wrecked, a cutscene or the map editor takes the game, the Squad Command menu, the objectives menu, a panel or the item list
  opens (the menus that hold the game's clock; so does a `BF_CAPTURE_FREEZE`), or the level ends; **the pause menu doesn't stop it, it pauses it with every voice and it goes on when the game does**;
  in a cutscene, in the editor, in the Squad Command menu and after a death it doesn't sound.
* **Test hook** (the tester's and the PO's): `BF_TEST_HORN=<s>[,<hold s>][;...]` holds the button from the character's clock `s` for `hold` s (0.1 s by default).
* **For the product owner to listen to** (agents run muted; this is yours, without `BF_MUTE`, with `BF_SETTINGS=none` so the settings file stays alone):
  ```sh
  cd viewer
  # in the garage: a tap (2 s), a 0.4 s press (3.5 s), a quick double tap (5.0 s and 5.2 s: one toot), a 3 s hold (7 s: three toots)
  BF_SETTINGS=none BF_MAP=sdm_e10 BF_TEST_GOTO=47.2,-27.8,60,-27.8 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0 \
    BF_TEST_HORN="2.0;3.5,0.4;5.0,0.1;5.2,0.1;7.0,3.0" cargo run -q --bin bf_play
  # the same over the engine of the listening drive above: a 1.5 s hold, a tap and a 3 s hold on the move
  BF_SETTINGS=none BF_MAP=sdm_e10 BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6 BF_TEST_GOTO=14,-26,14,-26 BF_TEST_GO_AT=100 \
    BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_DRIVE="1.5,1,0;4.0,1,-1;5.0,1,1;6.0,1,0;8.0,-1,0;11.0,0,0" \
    BF_TEST_HORN="2.0,1.5;5.0,0.1;7.0,3.0" cargo run -q --bin bf_play
  ```
  By hand: get into the hummer (as above), then tap or hold H, or click the left stick on a pad. What to listen for: whether `alarm_1` passes for a hummer's
  horn (the risk the analyst noted: it is e16's alarm), whether a tap's 0.3 s is the toot you want, whether a hold's repeat every 1.06 s reads as a horn held
  down, whether the 0.05 s fade at the end is clean, and whether the horn's level suits the engine's (the horn is the wave at full, the engine's 0.45 to 0.9): the numbers are the constants at the
  head of `play_vehicle_horn.rs`. Nobody has listened yet.

**The Xbox ADPCM decode (#399).** A block is 36 bytes a channel: a 4-byte header (an i16 sample, a
u8 step index, a 0 byte) and 32 bytes of 4-bit codes, low nibble first; with two channels both
headers come first, then 4-byte runs of codes taking turns. **It gives 64 samples: the header's
sample, which is the block's first, and nibbles 0 to 62; the 64th nibble is padding** and isn't
decoded (`audio::adpcm_decode_mono`, `ADPCM_SAMPLES`; `tools/xwb_tool.py` the same). Until #399 the
decoder gave 65 (the header and all 64 nibbles): every sound played 1.6% long, with one extra
sample per block, the decode of padding, which shows as lines at the multiples of 22050 / 65 =
339 Hz in a track's spectrum (the spectrum bullet). What says 64, and the header rather than the
last nibble:
* **The game's format.** FUN_00183c30 fills the Xbox ADPCM WAVEFORMATEX with a `wSamplesPerBlock`
  of 0x40 (at +0x12) and a bytes a second of (rate >> 6) x 36 x channels (12384 at 22050 Hz mono),
  which counts 64 samples to 36 bytes; the sound system's length (0x17f620) is the file's size over
  it. The sound libraries' `time` agrees: the streamed voice lines' and the music tracks' (559 and
  6 records in the tutorial's) are that number, the in-memory sounds' (140) are the size over 12403,
  which is 22050 x 36 / 64 with the rate kept whole, and so the audio's length at 64 samples a
  block to a part in 10^5. Over every file record of the 61 decoded libraries (24,323 Xbox ADPCM
  records, each a whole number of blocks) the decoded length over `time` is 0.99999 to 1.00000 for
  the 9,840 in-memory records, 0.99846 to 0.99991 for the 14,297 streamed ones (the rate's
  truncation: 0.99846 at 22050 Hz) and 0.99846 for the 186 music records; at 65 samples a block it
  would be 1.0156, 1.0141 to 1.0155 and 1.0141.
* **The last nibble is padding.** In each of 21,020,334 channel-blocks (the music banks' 186 waves,
  the English voice banks' 14,297 lines, the in-memory sounds of the tutorial, e34 and common) the
  64th nibble is 0, where the 63 before it have the full spread of codes (entropy 3.68 bits each).
  The header's reserved byte is 0 in all of them.
* **The step index chains through 63 nibbles.** The next block's header index equals the decoder's
  index after the 63rd nibble in each of 21,005,242 consecutive pairs (after the 64th it is 2% by
  chance): the encoder coded the header's sample and 63 more.
* **The seams.** The mean step into a block's first sample is 1.002 times the mean step inside the
  blocks (30 music waves, 400 voice lines) with the header kept and the last nibble dropped. With
  the header dropped and the 64 nibbles kept it is 1.58 (music) to 1.72 (voice): a sample is
  missing at every seam. Wave by wave (the first 4000 blocks of each of the 186 music waves) the
  header-kept ratio lies between 0.96 and 1.06 and the header-dropped one between 1.1 and 2.0
  (mean 1.77): clear in aggregate and on most waves, not on every one (the test reads the
  tutorial's bank: 1.003 against 1.652). The old 65-sample reading's is 1.03, with the padding's
  decode in it. The
  spectrum agrees: over the first 30 harmonics of the block rate, a track's long-term spectrum has
  the lines +0.8 dB over the floor beside them with the header kept (what the music's own partials
  give) and +4 to +6 dB with the header dropped or the old reading, a buzz.
* **The capture.** take03 of #28 (the tutorial's opening cutscene, from xemu) plays Bratton's four
  lines (script and per-stretch results: `todo/399-adpcm-block/`). Each decoded line was cut into
  2 s stretches; each, resampled by a factor f, was matched against the take's sound (normalised
  cross-correlation of the 300-3400 Hz band): the best f is 1.000 on 12 of the 13 stretches
  (r 0.36-0.81; the other 1.002, r 0.30), where 65 samples a block would give 1.0156 (r there
  0.12-0.27, the noise). The check can tell: the old 65-sample decode of the same lines needs
  f = 64 / 65 = 0.9846 (on 11 of its 14 stretches; 0.985 to 0.991 on the three weakest). The
  take's sound has gaps, which a whole line shows (the "refresher" line, 6.74 s, is found 123 ms
  later 5.6 s into it than at its start, in steps of roughly 10-20 ms, while each stretch between
  them keeps f = 1.000): xemu's audio underruns while the game runs slow (the take's watch log
  has its app clock advance 0.962 s a second), so only the time scale within a stretch can be
  read, not a line's length.
What it leaves alone: `SoundBank::length` is the game's count, so a sound-trigger's FINISHED, the
dialog queue's lines and the faces' visemes (keyed in seconds into the line) are unchanged; the
audio is now 344 x 64 / 22050 = 0.99846 of that count (the byte rate takes the rate's whole 64s):
10 ms in a 6.7 s line, 0.13 s in an 84 s track, the game's own difference. Before #399 the audio
ran 1.4% over it (0.09 s past FINISHED on the 6.75 s "refresher" line). The `voice_end` of a
sound-trigger (play_sound_triggers.rs) still counts the game's length, not the hardware's end of
data. The step's arithmetic is unchanged: the IMA reference's sum (a step's eighth, and its quarter,
half and whole by the code's bits), which fits the game's data better than the formula ffmpeg uses
((2 x code + 1) x step >> 3): on quiet stretches the next header's miss from the decoder's last
sample averages 7.6 with the sum and 11.2 with the formula on the voice lines (7.8 and 12.4 on the
music). ffmpeg reads the banks' tag 0x69 as standard IMA, 65 samples a block, with that formula
(its decode of `xwb_tool.py extract --raw`'s WAVs equals the formula's, header and 64 nibbles, in
all 3.8 million samples tried), so it plays them 1.6% long.
Verified: `cargo test --lib audio` (`a_block_is_the_header_and_63_nibbles`,
`a_stereo_block_is_two_channels_of_64_samples`, `the_real_blocks_keep_the_header_and_drop_the_padding`
(the tutorial's music bank), `a_levels_sounds_play_as_long_as_the_game_counts_them` (all the
tutorial's sounds against `SoundBank::length`)); `BF_MAP=tutorial BF_DUMP_MUSIC=<file.wav>` and
`BF_DUMP_SOUND_IDS=<dir>:e3656325,ea6253b3,028b1cfc,e759c574` give WAVs equal sample for sample to
`xwb_tool.py extract`'s; the tutorial's `BF_SOUND_LOG` / `BF_TRIGGER_LOG` before and after differ
only in the decoded lengths ("it would play, 84.7 s decoded" is now 83.4). Not checked by ear.

Test hooks: `BF_AUTOPILOT=1` plays a scripted run (idle, run, turn, sprint, aimed walk,
backpedal, dodge, standing jump, running jump, aimed fire, weapon switch, firing on the run); `BF_TEST_EXPLOSION=1` sets off the selected grenade type 6 m ahead every 1.5 s; with `BF_TEST_GOTO`, `BF_TEST_THROW=<s>[,<hold s>,...]` holds the grenade button (G) at those times (see **Grenades** for the rest of its hooks); `BF_ANIM_PROBE=<script>,...` prints each character's clips by script name (duration, root motion over a cycle, the clip's own speed h_f9628571, events); `BF_DUMP_TEXTURE=<file>:<hex id>` writes a decoded texture (raw RGBA after a u32 width and height). `BF_AUTOPILOT_SPIN=<rad/s>` makes it look down and turn the camera during the standing fire; with `BF_CAPTURE=<dir>` it saves every frame at a
fixed 15 fps (`BF_CAPTURE_EVERY=<n>`: only every n-th, for a long run at that step whose logs
are what's wanted, #294). `BF_CAPTURE_EARLY=1` captures from the map's first frame instead of after the warm-up and the wait for the character and the LOADING cover (#311, [menu.md](../menu.md) "The level's start behind LOADING"): a capture otherwise starts once the cover is down, and so at the start of the level's fade from black (#266, [mission.md](../mission.md) "A level's start": its first second is the ramp; `BF_NO_FADE=1` leaves the fade out, and since #390 a script's 120 fades too: [cutscenes.md](../cutscenes.md) "The screen fade"). `BF_MUTE=1` silences audio, `BF_SOUND_LOG=1` prints every sound event with its time
and action, `BF_DUMP_SOUND_IDS=<dir>:<id,id..|all>` decodes sound ids to WAV, `BF_DUMP_SOUNDS=<dir>` writes the character's jump and surface sounds as WAV files
and exits. `BF_DUMP_WEAPONS=1` lists every character's weapons as loaded (definition, model parts,
hardpoints, muzzles, fire sounds), then the map's definitions with more than one muzzle, and exits; `BF_DUMP_TYPES=1` (or `all`: every archive) lists the
character types, their motion sets' clips and the placements, and exits
([character-types.md](../character-types.md)); `BF_SHOT_LOG=1` prints each shot's barrel and shot
directions; `BF_FEET_LOG=1` prints, every frame, the controlled character's soles (the posed
model's lowest skinned vertex) and its two foot bones over its ground, whether it moves, and the
overlays playing with their times (a pickup, a use, a reload, a throw: #293's check of the
pickup clips' feet); `BF_LIFT_LOG=1` prints, as each character spawns, how high the demo draws its
pelvis over its soles in the stance's idle (GROUND + `Player::lift_now`) beside the animation data's
`root-height` for that clip, where the game puts the character's root node over its feet
(FUN_0023d4f0), and the same two for each crouch clip (its least and most over the clip's length,
#548: [squad/standing-on-the-floor-and-scopes.md](../squad/standing-on-the-floor-and-scopes.md)). Camera hooks ([camera.md](../camera.md)): `BF_CAMERA_YAW` / `BF_CAMERA_PITCH` set the
start (with `BF_TEST_GOTO`, `BF_CAMERA_PITCH` holds the pitch throughout, e.g. to fire down at
something; held to +-60 degrees), `BF_CAMERA_DISTANCE` sets every character's boom,
`BF_CAMERA_AIM_AT=x,y,z` turns the aim so the crosshair's ray passes through a point (the recipes
here from before #126 aimed with `BF_CAMERA_PITCH` on the old camera: the same pitch now puts the
crosshair elsewhere), `BF_CAMERA_LOG=1` prints the camera, `BF_VIEW_YAW` turns only the rendered
view about the pivot (aim unchanged), `BF_VIEW_AT=<x>,<y>,<z>,<yaw>,<pitch>` draws it from a fixed world pose
(degrees; #498), `BF_START_WEAPON=1` starts with
the second weapon. Captures wait 60 frames for shaders to compile before the clock starts.
