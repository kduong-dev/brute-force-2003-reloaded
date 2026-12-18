//! A line of text typed on ENTER NAME's keyboard (#788; viewer/docs/menu.md § HOST SESSION): the
//! keyboard item h_f1eabb1b of game-options' ENTER NAME (h_e37b5c35), its keys, their words and their
//! sounds as the campaign path's ENTER NAME has them (play_campaign_menus.rs `keyboard`, `keys_input`),
//! for a page of Reloaded's own: HOST SESSION's SESSION NAME (play_host_menu.rs), and JOIN SESSION's
//! code (#789). A child of play_menu.rs.
//!
//! The page is ENTER NAME's record drawn as the campaign path draws it (the panel, the typed title,
//! the line under it, the keyboard, the A Enter and B Back legends), with the caller's title and line
//! in place of the data's ENTER NAME (h_f63af33f) and "Enter a name for your campaign" (h_1512715a):
//! the game has no page for a session's name or a code (its string table has no title for either).
//!
//! The text opens standing selected over the field's box, the selection on DONE, as ENTER NAME's
//! default name does (take01 15.0 s), so DONE takes it at once and the first key typed replaces it.
//! The d-pad moves over the keys (round at the edges), A types the key selected (BACK takes the last
//! character, or the whole text while it stands selected; EXTRA ALPHA switches the keys' set; SPACE
//! adds a space; DONE takes the text), and the PC's keyboard types too: its letters, Backspace
//! (BACK), Enter or the pad's START (DONE) and Esc (B), as the map editor menu's rename takes them
//! (play_editor_menu.rs `rename_input`); `BF_MENU_PRESS`'s `type=`, `erase` and `done` drive them in a
//! test. What the text takes is the caller's `Rules`: how long it may be and which characters (a
//! session's name the ones the field can draw, `field_char`; #789's codes letters and digits, the
//! product owner's D3).
//!
//! The field draws in the heading font (ENTER NAME's keyboard style h_0000fa26), which has no
//! apostrophe: the text's apostrophes are drawn as the font's acute accent (`shown`), Reloaded's own
//! choice, since a session's default name has one ("%s's Game ").

use std::collections::HashMap;

use bevy::prelude::*;
use bf_viewer::bf::menus::{GameMenu, ItemKind, Keyboard, MenuItem};

use super::campaign::{self, CampaignMenus};
use super::{play, Asked, Sfx, SND_ERROR, SND_MOVE, SND_SELECT, SND_SLIDE};

/// What a text entry takes (the caller's): its longest, in characters, and each character typed
/// made the one it adds, or refused (None: the error sound).
#[derive(Clone, Copy)]
pub struct Rules {
    /// the most characters the text holds (ENTER NAME's keyboard says 12 for a name, h_1ef5b830; a
    /// page of Reloaded's sets its own)
    pub longest: usize,
    /// a character typed, by a key or the PC's keyboard: the character added, or None (refused)
    pub accept: fn(char) -> Option<char>,
}

/// A character the field can draw (a session's name's rule, Reloaded's own): the field's heading font
/// (the 24-point record, characters 46-223: play_fonts.rs `HEADING24`) has ink on its atlas h_e0afcd52
/// for '.' to '~' and for Latin-1's '¡' (0xA1) to 'ß' (0xDF), EXTRA ALPHA's capitals among them, and
/// moves the pen for a space as for "1". The apostrophe, which it lacks, is taken (a typographic one,
/// ’, made one) and drawn as the acute accent (`shown`). '^' is refused (with a 'c' after it, the text
/// renderer's colour change, FUN_000ccd20's `^cN`), and so is anything else the font would draw as
/// 0x82's box: the dash, the comma, '!', '&' and the like are under 46, the lower-case accented
/// letters over 223.
pub fn field_char(c: char) -> Option<char> {
    match c {
        '^' => None,
        '\u{2019}' => Some('\''),
        ' ' | '\'' | '.'..='~' | '\u{a1}'..='\u{df}' => Some(c),
        _ => None,
    }
}

/// The text as the field draws it (`build`): each apostrophe as the heading font's acute accent ´ (0xB4,
/// a tick at the glyphs' top: the atlas h_e0afcd52's nearest look), where the font, which has none,
/// would draw 0x82's box. Reloaded's own: the game's keyboard types no apostrophe (its keys are letters,
/// digits and EXTRA ALPHA's capitals), but a session's default name has one.
fn shown(text: &str) -> String {
    text.chars().map(|c| if c == '\'' { '\u{b4}' } else { c }).collect()
}

/// The text typed on the keyboard and the keyboard's state: the text, whether it still stands
/// selected (the default it opened on: the first key typed replaces it), the key selected (its index
/// in the keyboard's data) and the EXTRA ALPHA set on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextEntry {
    pub text: String,
    pub fresh: bool,
    pub key: usize,
    pub extra: bool,
}

/// What the keys did this frame (`TextEntry::input`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Entered {
    /// a move, a key typed, or nothing
    Nothing,
    /// B (Esc)
    Back,
    /// DONE (its key's A, Enter, the pad's START): the text is the entry's
    Done,
}

/// ENTER NAME's keyboard item and its data in `menu` (h_e37b5c35's h_f1eabb1b), if it has one.
pub fn keyboard_of(menu: &GameMenu) -> Option<(&MenuItem, &Keyboard)> {
    menu.items.iter().find_map(|i| match &i.kind {
        ItemKind::Keyboard(kb) => Some((i, kb)),
        _ => None,
    })
}

impl TextEntry {
    /// An entry opening on `text`, standing selected, with the selection on the keyboard's DONE and
    /// EXTRA ALPHA off (as play_campaign_menus.rs `start_name` opens ENTER NAME: take01 15.0 s, DONE
    /// lit on PLAYER001).
    pub fn start(text: String, kb: &Keyboard) -> Self {
        let key = kb.keys.iter().position(|k| k.label == campaign::KEY_DONE).unwrap_or(0);
        TextEntry { text, fresh: true, key, extra: false }
    }

    /// The frame's presses on the keyboard `kb` (see the module notes): a direction moves the
    /// selection (the move sound); B is `Entered::Back`; A types the key selected, the PC's keys their
    /// characters (`asked.typed`), Backspace (`asked.erase`) or BACK takes a character (or the whole
    /// text standing selected), each with the select sound, or the error sound when there's nothing
    /// to take, no room left or a character `rules` refuse; EXTRA ALPHA switches the set; DONE (its
    /// key, Enter, START: `asked.done`) is `Entered::Done`, with no sound of its own (the caller's).
    pub fn input(&mut self, commands: &mut Commands, sfx: &Sfx, kb: &Keyboard, asked: &Asked, strings: &HashMap<u32, String>, rules: &Rules)
                 -> Entered {
        if kb.keys.is_empty() {
            return Entered::Nothing;
        }
        if let Some(k) = campaign::key_step(kb, self.key, asked) {
            self.key = k;
            play(commands, sfx, SND_MOVE);
            return Entered::Nothing;
        }
        if asked.back {
            return Entered::Back;
        }
        let mut add = String::new();
        let (mut done, mut erase) = (asked.done, asked.erase);
        if asked.select {
            match kb.keys.get(self.key).map(|k| k.label) {
                Some(campaign::KEY_DONE) => done = true,
                Some(campaign::KEY_BACK) => erase = true,
                Some(campaign::KEY_EXTRA) => {
                    self.extra = !self.extra;
                    play(commands, sfx, SND_SELECT);
                    return Entered::Nothing;
                }
                Some(campaign::KEY_SPACE) => add.push(' '),
                Some(label) => add.push_str(&campaign::key_word(strings, label, self.extra)),
                None => {}
            }
        }
        add.push_str(&asked.typed);
        if erase {
            let sound = if self.erase() { SND_SELECT } else { SND_ERROR };
            play(commands, sfx, sound);
        } else if !add.is_empty() {
            let sound = if self.add(&add, rules) { SND_SELECT } else { SND_ERROR };
            play(commands, sfx, sound);
        } else if done {
            return Entered::Done;
        }
        Entered::Nothing
    }

    /// BACK: the last character taken, or the whole text while it stands selected (as
    /// play_campaign_menus.rs `keys_input` takes ENTER NAME's default name: a guess, no take shows
    /// it). Whether there was anything to take.
    fn erase(&mut self) -> bool {
        let had = !self.text.is_empty();
        if self.fresh {
            self.text.clear();
        } else {
            self.text.pop();
        }
        self.fresh = false;
        had
    }

    /// `typed`'s characters added, each as `rules` make it, up to their longest: a text standing
    /// selected is replaced by the first one taken. Whether all of them were taken (the select sound,
    /// else the error sound); with none taken the text is left as it was.
    fn add(&mut self, typed: &str, rules: &Rules) -> bool {
        let taken: Vec<char> = typed.chars().filter_map(rules.accept).collect();
        if taken.is_empty() {
            return false;
        }
        if self.fresh {
            self.text.clear();
            self.fresh = false;
        }
        let room = rules.longest.saturating_sub(self.text.chars().count());
        self.text.extend(taken.iter().take(room));
        taken.len() == typed.chars().count() && taken.len() <= room
    }

    /// The mouse over key `k` (its index in the data): the key selected; whether it moved (the move
    /// sound is the caller's).
    pub fn point(&mut self, k: usize, kb: &Keyboard) -> bool {
        if k >= kb.keys.len() || k == self.key {
            return false;
        }
        self.key = k;
        true
    }
}

/// Draw the page (see the module notes) from ENTER NAME's record `menu`, in the campaign path's
/// order (`campaign::build`: the pictures, the texts, the keyboard, the legends): its panel, `title`
/// in the typed title's place and style, `line` in the place and style of the data's line under it
/// (fading in), the keyboard with `entry`'s text (as `shown`) and key, and the legends A Enter and B
/// Back; the
/// slide sound when it has just `opened` and an item of the record slides in (none of ENTER NAME's
/// does). Returns each key's box and the legends' items, for the caller's mouse targets.
#[allow(clippy::too_many_arguments)]
pub fn build(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>, sfx: &Sfx, menu: &GameMenu,
             entry: &TextEntry, (title, line): (&str, &str), opened: bool) -> (Vec<(Vec2, Vec2)>, Vec<MenuItem>) {
    let none = |_: u32| None;
    campaign::pictures(commands, screen, cm, menu, menu.at, &none, None);
    let filled = |name: u32| -> Option<Option<String>> {
        let item = menu.items.iter().find(|i| i.name == name)?;
        match item.kind {
            ItemKind::Text(_) if item.style == campaign::STYLE_TYPED => Some(Some(title.to_string())),
            ItemKind::Text(_) => Some(Some(line.to_string())),
            _ => None,
        }
    };
    campaign::texts(commands, screen, cm, strings, menu, menu.at, &[], &filled);
    campaign::keyboard(commands, screen, cm, strings, menu, &shown(&entry.text), entry.fresh, entry.key, entry.extra);
    let keys = keyboard_of(menu).map(|(item, kb)| campaign::key_boxes(kb, menu.at + item.at, item.size)).unwrap_or_default();
    let mut legends = vec![];
    for item in &menu.items {
        if let ItemKind::Legend { button, label } = item.kind {
            campaign::legend(commands, screen, cm, strings, menu.at, item, button, label, true);
            legends.push(item.clone());
        }
    }
    if opened && menu.items.iter().any(|i| i.anims.first() == Some(&campaign::ANIM_SLIDE[0])) {
        play(commands, sfx, SND_SLIDE);
    }
    (keys, legends)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::bf::menus::Key;

    /// ENTER NAME's keyboard as the data lays it out: 36 one-slot keys, then BACK (4 slots), EXTRA
    /// ALPHA (3), SPACE (4) and DONE (3), ten slots a row.
    fn keyboard() -> Keyboard {
        let mut keys: Vec<Key> = (0..36).map(|k| Key { label: 0x100 + k, slot: k, width: 1 }).collect();
        for (label, slot, width) in [(campaign::KEY_BACK, 36, 4), (campaign::KEY_EXTRA, 40, 3), (campaign::KEY_SPACE, 43, 4), (campaign::KEY_DONE, 47, 3)] {
            keys.push(Key { label, slot, width });
        }
        Keyboard { field: 38.0, slot: 40.0, longest: 12, across: 10, rows: 5, keys }
    }

    /// Codes' rules (#789's, D3): letters and digits, upper case, eight at most.
    fn code(c: char) -> Option<char> {
        c.is_ascii_alphanumeric().then(|| c.to_ascii_uppercase())
    }

    /// The entry's presses run in a world (the sounds need commands): the entry after them and what
    /// they did.
    fn press(entry: &TextEntry, asked: Asked, rules: Rules) -> (TextEntry, Entered) {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.insert_resource(Sfx::default());
        let strings: HashMap<u32, String> = (0..36).map(|k| (0x100 + k, format!("{} {}", (b'A' + (k % 26) as u8) as char, "x"))).collect();
        let mut e = entry.clone();
        let out = world.run_system_once(move |mut commands: Commands, sfx: Res<Sfx>| {
            let got = e.input(&mut commands, &sfx, &keyboard(), &asked, &strings, &rules);
            (e.clone(), got)
        }).expect("input");
        out
    }

    /// The text opens standing selected on DONE: DONE takes it at once, the first character typed
    /// replaces it, BACK clears it whole; later ones add and take one at a time.
    #[test]
    fn the_default_stands_selected() {
        let kb = keyboard();
        let rules = Rules { longest: 19, accept: field_char };
        let e = TextEntry::start("Tex's Game".into(), &kb);
        assert_eq!((e.key, e.fresh, e.extra), (kb.keys.len() - 1, true, false));
        assert_eq!(press(&e, Asked { select: true, ..default() }, rules).1, Entered::Done, "DONE takes it");
        assert_eq!(press(&e, Asked { done: true, ..default() }, rules).1, Entered::Done, "Enter / START too");
        let (typed, _) = press(&e, Asked { typed: "LAN".into(), ..default() }, rules);
        assert_eq!((typed.text.as_str(), typed.fresh), ("LAN", false), "typing replaces it");
        let (more, _) = press(&typed, Asked { typed: " 2".into(), ..default() }, rules);
        assert_eq!(more.text, "LAN 2");
        let (less, _) = press(&more, Asked { erase: true, ..default() }, rules);
        assert_eq!(less.text, "LAN ");
        let (cleared, _) = press(&e, Asked { erase: true, ..default() }, rules);
        assert_eq!((cleared.text.as_str(), cleared.fresh), ("", false), "BACK clears the default whole");
        assert_eq!(press(&e, Asked { back: true, ..default() }, rules).1, Entered::Back);
    }

    /// The on-screen keys type their words (EXTRA ALPHA's second set), SPACE a space; the longest is
    /// held (the error sound past it) and a character the rules refuse isn't taken.
    #[test]
    fn keys_type_and_the_rules_hold() {
        let kb = keyboard();
        let rules = Rules { longest: 4, accept: code };
        let mut e = TextEntry { text: String::new(), fresh: false, key: 0, extra: false };
        e = press(&e, Asked { select: true, ..default() }, rules).0;
        assert_eq!(e.text, "A");
        // (the keys' indices: the 36 one-slot keys, then BACK 36, EXTRA ALPHA 37, SPACE 38, DONE 39)
        e.key = 37;
        e = press(&e, Asked { select: true, ..default() }, rules).0;
        assert!(e.extra, "EXTRA ALPHA switches the set");
        e.key = 1;
        e = press(&e, Asked { select: true, ..default() }, rules).0;
        assert_eq!(e.text, "AX", "the key's second word");
        e = press(&e, Asked { typed: "b-c9z".into(), ..default() }, rules).0;
        assert_eq!(e.text, "AXBC", "the dash refused, upper case, four at most");
        e.key = 38;
        let before = e.clone();
        e = press(&e, Asked { select: true, ..default() }, rules).0;
        assert_eq!(e, before, "a code takes no space");
        let rules = Rules { longest: 19, accept: field_char };
        let mut e = TextEntry::start("X".into(), &kb);
        e.key = 38;
        e = press(&e, Asked { select: true, ..default() }, rules).0;
        assert_eq!(e.text, " ", "SPACE replaces the default too");
    }

    /// The d-pad moves over the keys and the mouse points at them; B leaves.
    #[test]
    fn the_keys_move_and_point() {
        let kb = keyboard();
        let rules = Rules { longest: 19, accept: field_char };
        let e = TextEntry::start(String::new(), &kb);
        let (moved, got) = press(&e, Asked { left: true, ..default() }, rules);
        assert_eq!((moved.key, got), (kb.keys.len() - 2, Entered::Nothing), "DONE's left is SPACE");
        let mut e = e;
        assert!(e.point(3, &kb));
        assert!(!e.point(3, &kb), "pointing at the key selected moves nothing");
        assert!(!e.point(99, &kb));
        assert_eq!(e.key, 3);
    }

    /// A session's name takes what the heading font draws and the apostrophe, which the field shows as
    /// the acute accent; the rest is refused, the whole typed run taken but for them (the error sound).
    #[test]
    fn the_field_takes_what_it_draws() {
        for c in ['A', 'z', '0', '.', '~', ' ', '\'', '\u{c9}', '\u{df}', '\u{a1}'] {
            assert_eq!(field_char(c), Some(c), "{c:?} is drawn");
        }
        assert_eq!(field_char('\u{2019}'), Some('\''), "a typographic apostrophe is the apostrophe");
        for c in ['-', ',', '!', '&', '^', '\u{e9}', '\u{20ac}', '\n', '\u{a0}'] {
            assert_eq!(field_char(c), None, "{c:?} is refused");
        }
        assert_eq!(shown("Tex's Game"), "Tex\u{b4}s Game");
        let rules = Rules { longest: 19, accept: field_char };
        let e = TextEntry { text: String::new(), fresh: false, key: 0, extra: false };
        let (typed, _) = press(&e, Asked { typed: "Kev's-LAN!".into(), ..default() }, rules);
        assert_eq!(typed.text, "Kev'sLAN", "the dash and the bang refused");
    }
}
