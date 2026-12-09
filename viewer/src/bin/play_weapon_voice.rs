//! A weapon's fire voice (#566): the fire sound the game plays once a shot, the second half of
//! 0x22de10 (0x22df0a-0x22e03d), called from the fire loop FUN_0022f2a0 (0x22f437). A turret's
//! weapon has it: m09's and m14's (h_e2bbcbc5, h_f35e1e0e: h_eb630ca1, h_f06a5d1b, h_f96d6d8d), m03_b's ray
//! turret's (h_fb6e2a46: h_f9abd4cf) and the human turrets' (h_13e090b2: h_01f4cb8d, which no sound
//! library has).
//!
//! **What the game does** (viewer/docs/code-map/weapons-and-projectiles.md, 0x22de10):
//!  * It runs when weapon+0x224 bit 0x20 is set, which FUN_0022b6d0 sets (0x22b74c) when the type's sound
//!    list (data+0xf4, the weapon type's h_e33f08b8; `WeaponDef::fire_sounds`) isn't empty.
//!  * **A weapon has one fire voice** (+0x364): the one before, if kept, is stopped first (the sound
//!    system's +0x2c asks whether it plays, +0x20 stops it; the flag is 1 when it no longer plays, 0 when
//!    it does), so each shot cuts the one before (`WeaponVoices::cut`).
//!  * One entry of the list is picked at random (FUN_00076310: the LCG at 0x46cfd8, a draw modulo the
//!    count; `pick`). The voice is made from the sound libraries (FUN_0017c170: none when no library has
//!    the id, which leaves the weapon with no voice: e05's, e16's and m08_b's h_01f4cb8d), given its
//!    fades 0 and 0.35 (the system's +0x50, FUN_0017f330, with 0 and 0x3eb33333) and played with a
//!    block of play parameters (FUN_0017c110): the weapon's place.
//!  * **Where**: FUN_0022dcc0 says whether the weapon is a local player's (its item controller's slot,
//!    +0x184, or its holder's, is one of the world's seven views, +0xbf0). The two branches fill a
//!    block's place at +0 with its flag +0xc (a point in the world: not a local player's) or at +0x10
//!    with its flag +0x1c (FUN_00040f10, 0x22dfb4-0x22dfd4: `at` None here, played 2D as the controlled
//!    character's own footsteps, whose point is also the block's +0x10: play.rs `WorldSound::at`). The
//!    point is the weapon's place (its vtable +0x40's +0x24..): for a turret, the weapon is the turret
//!    object, so its own place (the demo takes the turret's origin, `Transform::translation`).
//!  * The play block's pitch (the block is at esp+0x10: +0x40 = the constant 0xbdaaaa7e, -0.0833 octave,
//!    with its set byte +0x44, written at 0x22dfe6 / 0x22dfe1) is set only when the holder's weapon set
//!    (the holder's [char+0x2e8]+0x178, whose vtable +0x20 must be true, 0x22dec6) has this weapon as its
//!    current one (+0x198, 0x22decd-0x22dedb): a turret has no holder, so its fire voice has no pitch change.
//!
//! **What the demo does**: `fire_frames` (play_turret_gun.rs) asks `WeaponVoices` for a `FireVoice` for each
//! round (the rounds the fire loop counted, so a zero-delay burst makes one: its earlier shots skip the block,
//! 0x22f3e2-0x22f3fb, as for the gunfire noise). The queue is the resource's, not a `Player`'s: the voice
//! belongs to the turret, and a squad switch swaps the `Player` between the frame that asks and the one
//! that plays. `play_sounds` (play.rs) cuts the slot's voice (a voice asked for earlier in the same frame
//! too: it is dropped before it plays), hears the new one from the listener by its library entry's
//! distances (the library's volume, no volume of its own) and tracks it: the slot is the turret's place in
//! the level's objects, one per weapon, the AI's and a player's session on the same turret sharing it as the
//! game's one weapon object does. The table is forgotten at the map's end. BF_SOUND_LOG prints the cut
//! (`cut_line`) and the voice.
//!
//! **Draw order of a ray turret's shots**: the pick draws from the shared LCG when the round is counted, and
//! a bolt is rolled at its launch just before it (as in the game, where FUN_0022f1d0's shot comes before
//! 0x22f437). The demo deals an instant ray's hits (its roll) later in the frame (play_turret_ray.rs
//! `resolve`), so on m03_b the fire voice's draw comes before the ray's roll where the game's comes after:
//! the sequence of draws differs from the game's, the draws themselves don't.
//!
//! **Not done**: the fades (0 and 0.35: a cut voice ends at once; which of the two is the fade-in and
//! which the fade-out isn't read), the hand guns' use of this routine (the demo's guns play one
//! overlapping sound a round at a volume of their own, play.rs), the second branch's difference for
//! a character's weapon besides the 2D place, and the reverb send (no reverb in the demo).

use super::*;

/// The `kind` a fire voice is logged with: FUN_0017c110 is called directly (no FUN_00179250 request, so
/// no kind of that function's third argument); 0 for BF_SOUND_LOG's column.
pub(super) const KIND_FIRE: u8 = 0;

/// A weapon's fire voice asked for this frame (`WeaponVoices::ask`): the sound, heard by
/// `WorldSound::heard` (its place, None for a local player's weapon, at the library entry's volume),
/// and the slot of the weapon whose voice it replaces.
#[derive(Clone, Copy, Debug)]
pub(super) struct FireVoice {
    /// the weapon's voice slot (+0x364): a turret's place in the level's objects
    pub slot: usize,
    /// the sound as the weapon plays it (kind `KIND_FIRE`, no pitch, no volume of its own)
    pub sound: WorldSound,
}

/// A weapon's kept voice (+0x364).
struct Kept {
    /// its sound id
    id: u32,
    /// the sim time it started at (s)
    start: f32,
    /// its sound's length (s): the voice plays until then (the sound system's +0x64, 0x17f620)
    len: f32,
    /// its playing entity, once spawned (not under BF_MUTE)
    entity: Option<Entity>,
}

/// What a cut found: the voice that was kept, how long it had played, and whether it still did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Cut {
    /// its sound id
    pub id: u32,
    /// the seconds it had played
    pub age: f32,
    /// its length
    pub len: f32,
}

impl Cut {
    /// Whether the voice still played when it was cut: the sound system's +0x2c (0x22df33), here the
    /// sound's length against its age.
    pub fn playing(&self) -> bool {
        self.age < self.len
    }
}

/// The weapons' kept fire voices by slot, the voices asked for and not yet played, and the sound lengths
/// they were made from.
#[derive(Resource, Default)]
pub(super) struct WeaponVoices {
    /// the voices asked for since `play_sounds` last ran, in order
    pending: Vec<FireVoice>,
    /// each weapon's kept voice
    slots: HashMap<usize, Kept>,
    /// a sound's length (s), measured once
    lengths: HashMap<u32, f32>,
}

impl WeaponVoices {
    /// Asks for a weapon's fire voice (`fire_frames`): played by `play_sounds` in the frame's order.
    pub fn ask(&mut self, voice: FireVoice) {
        self.pending.push(voice);
    }

    /// The voices asked for, in order, for `play_sounds` to cut and play.
    pub fn take(&mut self) -> Vec<FireVoice> {
        std::mem::take(&mut self.pending)
    }

    /// Stops the slot's kept voice (0x22df20-0x22df5c: the voice's handle is cleared, the system's +0x20
    /// stops it): its record, or None when the weapon had none. The entity of one still playing is
    /// returned for the caller to despawn.
    pub fn cut(&mut self, slot: usize, now: f32) -> Option<(Cut, Option<Entity>)> {
        let k = self.slots.remove(&slot)?;
        Some((Cut { id: k.id, age: (now - k.start).max(0.0), len: k.len }, k.entity))
    }

    /// Keeps a new voice of sound `id` for `slot` (0x22df8c: the voice's handle into +0x364), started at
    /// sim time `now`.
    pub fn made(&mut self, slot: usize, id: u32, now: f32, len: f32) {
        self.slots.insert(slot, Kept { id, start: now, len, entity: None });
    }

    /// Records the entity that plays the slot's voice.
    pub fn attach(&mut self, slot: usize, entity: Entity) {
        if let Some(k) = self.slots.get_mut(&slot) {
            k.entity = Some(entity);
        }
    }

    /// Sound `id`'s length in seconds (0 when the banks have no sample data for it), measured once.
    pub fn length(&mut self, sounds: &bf_viewer::bf::audio::SoundBank, id: u32) -> f32 {
        *self.lengths.entry(id).or_insert_with(|| sounds.wav(id).map_or(0.0, |w| bf_viewer::bf::audio::wav_secs(&w)))
    }
}

/// The log line for a cut (`Some`: the weapon had a voice kept), the words BF_SOUND_LOG prints before
/// the new voice's own line.
pub(super) fn cut_line(slot: usize, cut: Option<&Cut>) -> String {
    match cut {
        None => format!("  weapon {slot}: no voice kept"),
        Some(c) if c.playing() => format!("  weapon {slot}: stops its voice {:08x} ({:.2} s into its {:.2} s)", c.id, c.age, c.len),
        Some(c) => format!("  weapon {slot}: its voice {:08x} had ended ({:.2} s of {:.2} s)", c.id, c.age, c.len),
    }
}

/// FUN_00076310's pick: one entry of `list` at random, the state `draw` (the LCG's next value, 0x46cfd8)
/// modulo the count; None for an empty list (the empty id: the weapon plays nothing, and the game
/// doesn't draw).
pub(super) fn pick(list: &[u32], draw: impl FnOnce() -> u32) -> Option<u32> {
    (!list.is_empty()).then(|| list[draw() as usize % list.len()])
}

/// Forgets every weapon's voice and what was asked for at a map's end (the turrets' slots are the level's
/// objects: the next map's differ).
fn forget(mut voices: ResMut<WeaponVoices>) {
    *voices = WeaponVoices::default();
}

/// Registers the voices' table.
pub fn plugin(app: &mut App) {
    app.init_resource::<WeaponVoices>().add_systems(OnExit(AppState::Playing), forget);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// FUN_00076310: a draw modulo the count, and nothing (no draw) for an empty list.
    #[test]
    fn pick_is_the_draw_modulo_the_count() {
        let list = [10, 20, 30];
        assert_eq!(pick(&list, || 7), Some(20));
        assert_eq!(pick(&list, || 9), Some(10));
        assert_eq!(pick(&[], || panic!("an empty list draws nothing")), None);
    }

    /// A slot keeps one voice: the next shot's cut finds the one before, playing or ended by its age,
    /// and a second cut finds nothing.
    #[test]
    fn a_weapon_has_one_voice() {
        let mut v = WeaponVoices::default();
        assert!(v.cut(3, 0.0).is_none());
        v.made(3, 0xab, 1.0, 0.5);
        let (c, _) = v.cut(3, 1.2).unwrap();
        assert!(c.playing() && (c.age - 0.2).abs() < 1e-5);
        assert!(v.cut(3, 1.2).is_none());
        v.made(3, 0xab, 1.0, 0.5);
        assert!(!v.cut(3, 1.6).unwrap().0.playing());
        // (another weapon's voice is its own)
        v.made(3, 1, 0.0, 1.0);
        v.made(4, 2, 0.0, 1.0);
        assert_eq!(v.cut(3, 0.1).unwrap().0.id, 1);
        assert_eq!(v.cut(4, 0.1).unwrap().0.id, 2);
    }
}
