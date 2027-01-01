//! The first-run setup's look (#801, viewer/docs/setup.md): the panel its pages are drawn on, their lines,
//! buttons and bar, and the fonts. play_setup.rs says what a page shows (`Content`); this draws it on the
//! front end's 640 x 480 screen (play_menu.rs `Ui::screen`, scaled to the window by `fit`), colours the
//! buttons by focus each frame (`paint`), moves the copy page's bar (`show_live`), and reads the mouse
//! (`mouse`).
//!
//! **Reloaded's own drawing, in the front end's look**: the game's fonts and panel pictures are in
//! common.tgz, the file the setup is there to copy, so it draws a panel of the shape of the game's OPTIONS
//! screen (as the menus' xemu footage shows it, menu.md: a light blue title bar with a dark notch at its
//! left, the title in light letters with a dark edge, a dark blue body, a light blue bar down its right and
//! along its bottom, the button legend under it) in plain colours: the front end's blues (menu.md:
//! the selected word's 215 236 251, the descriptions' 153 209 251) and Reloaded's own between them. The
//! text is in Windows' own fonts, from `%WINDIR%\Fonts` (`FONTS`): Bahnschrift for the title (the nearest
//! of Windows' to the game's square title letters), Segoe UI for the rest, its semibold for the buttons;
//! Bevy's default font where a file isn't there (its 95 ASCII letters only: a path's other letters then
//! don't show, as on #762's screen).

use bevy::prelude::*;
use bevy::text::LineBreak;

/// What a line of a page is, which says its size, colour and font (`style`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Look {
    /// the copy page's step ("Step 1 of 3: copying the game's files"), bigger than a sentence
    Lead,
    /// a sentence
    Text,
    /// a point of a list (the welcome page's)
    Bullet,
    /// the chosen disc or folder, in its box
    Field,
    /// the box with nothing chosen yet
    Empty,
    /// a folder, a file or a command on a line of its own
    Path,
    /// a detail, in grey
    Note,
    /// a check that went well: the front end's green (menu.md's INFO 148 198 149)
    Good,
    /// a warning: Reloaded's own amber (#763's screen's 240 200 110)
    Warn,
    /// a refusal: what can't be used, and why (Reloaded's own orange)
    Bad,
}

/// A button of a page: its id (the setup's, and the BF_TEST_SETUP hook's `click:<id>`), its words, whether
/// it can be pressed now (a disabled one is drawn dim, and focus passes it by), in the bottom row whether
/// it sits at the right (the way on) or the left (the way back), and whether it is a tick box.
#[derive(Clone, PartialEq, Debug)]
pub struct Button {
    /// its id
    pub id: &'static str,
    /// its words
    pub label: String,
    /// whether it can be pressed
    pub enabled: bool,
    /// in the bottom row: at the right
    pub right: bool,
    /// a tick box (#770, the last page's Check for new releases), ticked or not: drawn as a button with
    /// its box before its words (`button`), which a press ticks or clears (play_setup.rs `press`)
    pub tick: Option<bool>,
}

impl Button {
    /// A button that can be pressed, at the left of its row.
    pub fn new(id: &'static str, label: impl Into<String>) -> Button {
        Button { id, label: label.into(), enabled: true, right: false, tick: None }
    }

    /// The same, a tick box, ticked or not.
    pub fn tick_box(mut self, ticked: bool) -> Button {
        self.tick = Some(ticked);
        self
    }

    /// The same, at the right of the bottom row.
    pub fn right(mut self) -> Button {
        self.right = true;
        self
    }

    /// The same, pressable or not.
    pub fn enabled(mut self, enabled: bool) -> Button {
        self.enabled = enabled;
        self
    }
}

/// What a page shows (play_setup.rs `Setup::content`): its title, which of the six it is, its lines, the
/// buttons under them (Browse ...), the lines after those, whether it has the copy's bar, and the bottom
/// row's buttons. The panel is drawn again when this changes, so it holds nothing that changes each frame
/// (the bar's: `Live`).
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Content {
    /// the title bar's words
    pub title: String,
    /// the page's place, from 1 (`PAGES` squares in the title bar); 0 for a message that isn't one of the
    /// pages (BF_DATA_DIR's, play_setup.rs `message_of`)
    pub step: usize,
    /// the lines at the top of the body
    pub lines: Vec<(Look, String)>,
    /// the buttons under them
    pub actions: Vec<Button>,
    /// whether the copy's bar and its live lines come next (`Live`)
    pub live: bool,
    /// the lines after the buttons (or the bar)
    pub after: Vec<(Look, String)>,
    /// the bottom row's buttons
    pub nav: Vec<Button>,
    /// whether Esc, Backspace and the pad's B have a button to press on the page (play_setup.rs `BACKS`), so
    /// that the legend says them (`LEGEND`); not on the last page, whose Play is its only way on (#833's
    /// review: the legend said "Esc or (B): back" there, and they did nothing)
    pub back: bool,
}

impl Content {
    /// Every button of the page, the body's first, in the order Tab goes through them.
    pub fn buttons(&self) -> impl Iterator<Item = &Button> {
        self.actions.iter().chain(&self.nav)
    }
}

/// The copy page's lines that change as the copy goes: its step, the bar's share, the file or movie at
/// hand, and the time left.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Live {
    /// the step ("Step 1 of 3: copying the game's files")
    pub step: String,
    /// how far the whole copy is, from 0 to 1
    pub share: f32,
    /// the file, movie or part at hand (import.rs `Progress::line` ...)
    pub detail: String,
    /// the time left ("About 3 minutes left")
    pub left: String,
}

/// How many pages the setup has: the title bar's squares (play_setup.rs `Page`).
pub const PAGES: usize = 6;
/// The panel's place on the 640 x 480 screen: Reloaded's own, wider than the game's OPTIONS panel (68 to
/// 577 of 640 in the reference frames) so a path fits on a line.
const LEFT: f32 = 34.0;
/// The panel's top (640 x 480 units).
const TOP: f32 = 24.0;
/// The panel's width (640 x 480 units).
const WIDTH: f32 = 572.0;
/// Where `waiting_words` start, from the screen's top (units; Reloaded's own: above the boot's pictures,
/// whose block is at y 366).
const WAITING_TOP: f32 = 200.0;
/// The title bar's height (640 x 480 units: the game's is about 49, 50 to 99 in the reference frames).
const TITLE_HEIGHT: f32 = 42.0;
/// The body's least height, so the bottom row stays in one place from page to page (Reloaded's own).
const BODY_HEIGHT: f32 = 306.0;
/// The bar down the body's right (the game's is about 30 wide in the reference frames, narrower here).
const STRIP: f32 = 10.0;
/// The bar under the body.
const FOOT: f32 = 8.0;
/// The space between two lines of the body (640 x 480 units).
const GAP: f32 = 6.0;
/// The body's margin inside the panel.
const PAD: f32 = 16.0;
/// A path's indent under its sentence.
const INDENT: f32 = 12.0;
/// The copy's bar's height.
const BAR_HEIGHT: f32 = 12.0;

/// The title bar's light blue: a mean of the game's bar in the reference frames (from 80 180 230 at its
/// top to 40 140 200), Reloaded's own.
const CYAN: Color = Color::srgb(52.0 / 255.0, 150.0 / 255.0, 205.0 / 255.0);
/// The notch at the title bar's left and the title's edge: the game's dark navy.
const NAVY: Color = Color::srgb(10.0 / 255.0, 28.0 / 255.0, 58.0 / 255.0);
/// The body: a dark blue a little see-through, as the game's lets its movie show (Reloaded's own).
const BODY: Color = Color::srgba(10.0 / 255.0, 30.0 / 255.0, 70.0 / 255.0, 0.92);
/// The window round the screen while the setup is up (play_setup.rs sets it): the darkest of the menu
/// movie's blues, Reloaded's own.
pub const BACKDROP: Color = Color::srgb(6.0 / 255.0, 12.0 / 255.0, 30.0 / 255.0);
/// The title's letters: the selected word's 215 236 251, a little lighter.
const TITLE_TEXT: Color = Color::srgb(232.0 / 255.0, 244.0 / 255.0, 1.0);
/// A sentence: the descriptions' 153 209 251 (menu.md).
const TEXT: Color = Color::srgb(153.0 / 255.0, 209.0 / 255.0, 251.0 / 255.0);
/// The selected word's 215 236 251 (menu.md): the copy's step, a focused button's edge.
const BRIGHT: Color = Color::srgb(215.0 / 255.0, 236.0 / 255.0, 251.0 / 255.0);
/// A detail: #762's screen's grey (120 140 155).
const GREY: Color = Color::srgb(120.0 / 255.0, 140.0 / 255.0, 155.0 / 255.0);
/// A check that went well: the front end's INFO green (148 198 149).
const GOOD: Color = Color::srgb(148.0 / 255.0, 198.0 / 255.0, 149.0 / 255.0);
/// A warning: #763's amber (240 200 110).
const WARN: Color = Color::srgb(240.0 / 255.0, 200.0 / 255.0, 110.0 / 255.0);
/// A refusal: Reloaded's own orange.
const BAD: Color = Color::srgb(250.0 / 255.0, 150.0 / 255.0, 110.0 / 255.0);
/// The field's box and a button's fill: darker than the body.
const WELL: Color = Color::srgba(4.0 / 255.0, 14.0 / 255.0, 34.0 / 255.0, 0.95);
/// A box's and a button's edge: the front end's teal (30 110 150, its items' colour), lighter.
const EDGE: Color = Color::srgb(60.0 / 255.0, 140.0 / 255.0, 190.0 / 255.0);
/// A focused button's fill: the title bar's blue, darker (Reloaded's own).
const FOCUS: Color = Color::srgb(36.0 / 255.0, 112.0 / 255.0, 166.0 / 255.0);
/// A button that can't be pressed: its edge and its words.
const DIM: Color = Color::srgb(70.0 / 255.0, 90.0 / 255.0, 110.0 / 255.0);
/// The copy's bar's empty part: #763's bar's dark blue (35 52 66).
const BAR_TRACK: Color = Color::srgb(35.0 / 255.0, 52.0 / 255.0, 66.0 / 255.0);
/// The squares of the pages to come, in the title bar.
const STEP_AHEAD: Color = Color::srgba(10.0 / 255.0, 40.0 / 255.0, 80.0 / 255.0, 0.8);
/// Reloaded's version under the panel (#765, play_release.rs `VERSION`): where the title has it, its right
/// end and top at play_menu.rs `VERSION_CORNER` on the 640 x 480 screen, in the title's colour for it
/// (play_menu.rs `COPYRIGHT_COLOR`: the descriptions' 153 209 251 at alpha 200) with a black shadow for
/// the title's outline, in the text's font at a detail's size (the title's is the game's body font, in
/// common.tgz, which the setup can't count on).
const VERSION_COLOR: Color = Color::srgba(153.0 / 255.0, 209.0 / 255.0, 251.0 / 255.0, 200.0 / 255.0);
/// The version's size (640 x 480 units): a detail's (`Look::Note`), near the title's 8.5 cap height.
const VERSION_SIZE: f32 = 11.5;

/// The legend under the bottom row (Reloaded's own words, in the place of the game's A Select and B Back
/// under its panels).
const LEGEND: &str = "Enter or (A): choose      Esc or (B): back      Tab, the arrows or the d-pad: move";
/// The legend on a page where Esc and B have nothing to press (`Content::back`): `LEGEND` without them.
const LEGEND_NO_BACK: &str = "Enter or (A): choose      Tab, the arrows or the d-pad: move";
/// Windows' fonts the setup is drawn in, from `%WINDIR%\Fonts` (Windows 10 and 11 have all three):
/// the title's, the text's and the buttons'.
const FONTS: [&str; 3] = ["bahnschrift.ttf", "segoeui.ttf", "seguisb.ttf"];
/// The font of a tick box's tick (#770): Segoe UI Symbol, Windows' own (in Windows 7 and later), which has
/// the check marks the three above don't (their character maps have neither U+2713 nor U+2714).
const TICK_FONT: &str = "seguisym.ttf";
/// The tick: U+2714 HEAVY CHECK MARK, in `TICK_FONT`; an "x" in the buttons' font where that file isn't
/// there. The product owner's of 2026-12-19 (#770, before the release): U+2713 CHECK MARK, the first tick,
/// had a stroke about 1 unit wide, thinner than the label's, and read as a grey line at 640 x 480.
const TICK: &str = "\u{2714}";
/// The tick's font size (640 x 480 units): the product owner's of 2026-12-19 (#770), for some of the box's
/// dark between the tick and its edge (at 15 the tick ran into the edge, and the two read as one shape).
/// The glyph's ink in `TICK_FONT` (uni2714: x 94 to 1546, y -25 to 1516 of its 2048 units an em) is
/// 0.709 em wide and 0.752 em high, so about 9.9 by 10.5 units at 14, about 71% by 75% of `TICK_BOX`: in the
/// 12 units inside the box's 1-unit edge, about 1 clear at its sides and 0.75 above and below, where at
/// 640 x 480 the long arm's tip and the point tint the pixels next to the edge (viewer/docs/setup.md, "The
/// heavier tick"). U+2713 at 12 filled about 60%. The "x" where that font is missing is this size too, about
/// half the box.
const TICK_SIZE: f32 = 14.0;
/// A tick box's box, square (640 x 480 units): Reloaded's own, near the buttons' 13-unit words' height.
const TICK_BOX: f32 = 14.0;

/// The fonts, loaded once (`fonts`): Bevy's default font for one whose file isn't there.
#[derive(Resource, Clone)]
pub struct SetupFonts {
    /// the title's (Bahnschrift)
    title: Handle<Font>,
    /// the text's (Segoe UI)
    body: Handle<Font>,
    /// the buttons' and the step's (Segoe UI Semibold)
    strong: Handle<Font>,
    /// a tick box's tick (Segoe UI Symbol), if its file is there (`TICK_FONT`)
    tick: Option<Handle<Font>>,
    /// whether the text's font is Windows' (it has the bullet; Bevy's has ASCII only)
    pub system: bool,
}

/// The setup's fonts (`SetupFonts`), loaded on the first call.
pub fn fonts(world: &mut World) -> SetupFonts {
    if let Some(fonts) = world.get_resource::<SetupFonts>() {
        return fonts.clone();
    }
    let dir = std::env::var_os("WINDIR").or_else(|| std::env::var_os("SystemRoot")).map(|w| std::path::PathBuf::from(w).join("Fonts"));
    let mut load = |name: &str| -> Option<Handle<Font>> {
        let bytes = std::fs::read(dir.as_ref()?.join(name)).ok()?;
        let font = Font::try_from_bytes(bytes).ok()?;
        Some(world.resource_mut::<Assets<Font>>().add(font))
    };
    let [title, body, strong] = FONTS.map(&mut load);
    let tick = load(TICK_FONT);
    let system = body.is_some();
    if !system {
        println!("setup: Windows' fonts ({}) aren't in %WINDIR%\\Fonts: the setup is drawn in Bevy's own", FONTS.join(", "));
    }
    let fonts = SetupFonts { title: title.unwrap_or_default(), strong: strong.or_else(|| body.clone()).unwrap_or_default(), body: body.unwrap_or_default(), tick,
                             system };
    world.insert_resource(fonts.clone());
    fonts
}

/// A line's look: its font, size (640 x 480 units), colour, indent and where it may break. Paths break at
/// any letter (a path has no spaces to break at), the rest between words, a note inside a word too long
/// for its line (an error's words can hold a path).
fn style(look: Look, fonts: &SetupFonts) -> (Handle<Font>, f32, Color, f32, LineBreak) {
    let (body, strong) = (fonts.body.clone(), fonts.strong.clone());
    match look {
        Look::Lead => (strong, 15.0, BRIGHT, 0.0, LineBreak::WordBoundary),
        Look::Text => (body, 13.0, TEXT, 0.0, LineBreak::WordBoundary),
        Look::Bullet => (body, 13.0, TEXT, INDENT, LineBreak::WordBoundary),
        Look::Field => (body, 12.5, Color::WHITE, 0.0, LineBreak::AnyCharacter),
        Look::Empty => (body, 12.5, GREY, 0.0, LineBreak::WordBoundary),
        Look::Path => (body, 12.0, Color::WHITE, INDENT, LineBreak::AnyCharacter),
        Look::Note => (body, 11.5, GREY, 0.0, LineBreak::WordOrCharacter),
        Look::Good => (strong, 13.0, GOOD, 0.0, LineBreak::WordOrCharacter),
        Look::Warn => (strong, 13.0, WARN, 0.0, LineBreak::WordOrCharacter),
        Look::Bad => (strong, 13.0, BAD, 0.0, LineBreak::WordOrCharacter),
    }
}

/// The page as drawn (`draw`): its root, its buttons (id, node, words), and the copy page's live nodes.
pub struct Drawn {
    /// the panel's root, on the screen
    pub root: Entity,
    /// each button: its id, its node and its words' node
    buttons: Vec<(&'static str, Entity, Entity)>,
    /// the copy page's: the step's words, the bar's full part, the detail's words, the time left's words
    live: Option<[Entity; 4]>,
    /// each button's `Interaction` at the last `mouse`, to see a press or a hover begin
    seen: Vec<Interaction>,
}

/// Spawns a line of text under `parent` (`style`); its entity.
fn line(world: &mut World, parent: Entity, look: Look, text: String, fonts: &SetupFonts) -> Entity {
    let (font, size, colour, indent, breaks) = style(look, fonts);
    let text = match look {
        Look::Bullet => format!("{}  {text}", if fonts.system { "\u{2022}" } else { "-" }),
        _ => text,
    };
    match look {
        Look::Field | Look::Empty => {
            let well = world.spawn((Node {
                width: Val::Percent(100.0), padding: UiRect::axes(Val::Px(8.0), Val::Px(5.0)), border: UiRect::all(Val::Px(1.0)), ..default()
            }, BackgroundColor(WELL), BorderColor(EDGE), ChildOf(parent))).id();
            world.spawn((Text::new(text), TextFont { font, font_size: size, ..default() }, TextColor(colour), TextLayout::new_with_linebreak(breaks), ChildOf(well)));
            well
        }
        _ => world.spawn((Text::new(text), TextFont { font, font_size: size, ..default() }, TextColor(colour), TextLayout::new_with_linebreak(breaks),
                          Node { margin: UiRect::left(Val::Px(indent)), ..default() }, ChildOf(parent))).id(),
    }
}

/// Spawns a button under `row` (`Button`: Bevy's, so the mouse's hover and press come as its
/// `Interaction`); its node and its words' node. `paint` colours it. A tick box (#770) is the same button
/// with its box before its words: a square in the field's dark with the selected word's edge, and the tick
/// in it when ticked (`TICK`; the box and the tick keep their colours, the button round them is painted).
fn button(world: &mut World, row: Entity, b: &Button, fonts: &SetupFonts) -> (Entity, Entity) {
    let node = world.spawn((bevy::prelude::Button, Node {
        min_width: Val::Px(92.0), padding: UiRect::axes(Val::Px(14.0), Val::Px(5.0)), border: UiRect::all(Val::Px(1.0)),
        justify_content: JustifyContent::Center, align_items: AlignItems::Center, column_gap: Val::Px(8.0), ..default()
    }, BackgroundColor(WELL), BorderColor(EDGE), ChildOf(row))).id();
    if let Some(ticked) = b.tick {
        let square = world.spawn((Node {
            width: Val::Px(TICK_BOX), height: Val::Px(TICK_BOX), border: UiRect::all(Val::Px(1.0)), justify_content: JustifyContent::Center,
            align_items: AlignItems::Center, ..default()
        }, BackgroundColor(WELL), BorderColor(BRIGHT), ChildOf(node))).id();
        if ticked {
            let (font, tick) = fonts.tick.clone().map_or_else(|| (fonts.strong.clone(), "x"), |font| (font, TICK));
            world.spawn((Text::new(tick), TextFont { font, font_size: TICK_SIZE, ..default() }, TextColor(BRIGHT), TextLayout::new_with_justify(JustifyText::Center),
                         ChildOf(square)));
        }
    }
    let words = world.spawn((Text::new(b.label.clone()), TextFont { font: fonts.strong.clone(), font_size: 13.0, ..default() }, TextColor(TEXT),
                             ChildOf(node))).id();
    (node, words)
}

/// Draws `content` on `screen` (play_menu.rs `Ui::screen`): the title bar with the page's squares, the
/// body (its lines, its buttons, the copy's bar and live lines, the lines after), the bars down its right
/// and along its bottom, the bottom row's buttons and the legend under them, and Reloaded's version in the
/// screen's corner (`VERSION_COLOR`).
pub fn draw(world: &mut World, screen: Entity, content: &Content) -> Drawn {
    let fonts = fonts(world);
    let root = world.spawn((Node {
        position_type: PositionType::Absolute, left: Val::Px(LEFT), top: Val::Px(TOP), width: Val::Px(WIDTH), flex_direction: FlexDirection::Column, ..default()
    }, ChildOf(screen))).id();
    // (the title bar: the dark notch, the title, the pages' squares at the right)
    let bar = world.spawn((Node {
        height: Val::Px(TITLE_HEIGHT), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::horizontal(Val::Px(10.0)),
        column_gap: Val::Px(10.0), ..default()
    }, BackgroundColor(CYAN), ChildOf(root))).id();
    world.spawn((Node { width: Val::Px(6.0), height: Val::Px(TITLE_HEIGHT - 10.0), ..default() }, BackgroundColor(NAVY), ChildOf(bar)));
    world.spawn((Text::new(content.title.clone()), TextFont { font: fonts.title.clone(), font_size: 23.0, ..default() }, TextColor(TITLE_TEXT),
                 TextShadow { offset: Vec2::splat(1.5), color: NAVY }, Node { flex_grow: 1.0, ..default() }, ChildOf(bar)));
    // (a page of the six: its place; a message, step 0, has none)
    if content.step > 0 {
        world.spawn((Text::new(format!("Step {} of {PAGES}", content.step)), TextFont { font: fonts.strong.clone(), font_size: 11.0, ..default() },
                     TextColor(NAVY), ChildOf(bar)));
        let squares = world.spawn((Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(4.0), ..default() }, ChildOf(bar))).id();
        for i in 1..=PAGES {
            let colour = if i <= content.step { BRIGHT } else { STEP_AHEAD };
            world.spawn((Node { width: Val::Px(8.0), height: Val::Px(8.0), border: UiRect::all(Val::Px(1.0)), ..default() }, BackgroundColor(colour),
                         BorderColor(NAVY), ChildOf(squares)));
        }
    }
    // (the body, and the bar down its right)
    let middle = world.spawn((Node { flex_direction: FlexDirection::Row, min_height: Val::Px(BODY_HEIGHT), ..default() }, ChildOf(root))).id();
    let body = world.spawn((Node {
        flex_grow: 1.0, flex_direction: FlexDirection::Column, row_gap: Val::Px(GAP), padding: UiRect::axes(Val::Px(PAD), Val::Px(PAD - 2.0)), ..default()
    }, BackgroundColor(BODY), ChildOf(middle))).id();
    world.spawn((Node { width: Val::Px(STRIP), ..default() }, BackgroundColor(CYAN), ChildOf(middle)));
    for (look, text) in &content.lines {
        line(world, body, *look, text.clone(), &fonts);
    }
    let mut buttons = Vec::new();
    if !content.actions.is_empty() {
        let row = world.spawn((Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(10.0), margin: UiRect::vertical(Val::Px(4.0)), ..default() },
                               ChildOf(body))).id();
        for b in &content.actions {
            let (node, words) = button(world, row, b, &fonts);
            buttons.push((b.id, node, words));
        }
    }
    let live = content.live.then(|| {
        let step = line(world, body, Look::Lead, String::new(), &fonts);
        let track = world.spawn((Node { width: Val::Percent(100.0), height: Val::Px(BAR_HEIGHT), border: UiRect::all(Val::Px(1.0)), ..default() },
                                 BackgroundColor(BAR_TRACK), BorderColor(EDGE), ChildOf(body))).id();
        let fill = world.spawn((Node { width: Val::Percent(0.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(TEXT), ChildOf(track))).id();
        let detail = line(world, body, Look::Note, String::new(), &fonts);
        let left = line(world, body, Look::Text, String::new(), &fonts);
        [step, fill, detail, left]
    });
    for (look, text) in &content.after {
        line(world, body, *look, text.clone(), &fonts);
    }
    // (the bar under the body meets the one down its right, as the game's panel's do)
    world.spawn((Node { height: Val::Px(FOOT), ..default() }, BackgroundColor(CYAN), ChildOf(root)));
    // (the bottom row: the way back at the left, the way on at the right)
    let row = world.spawn((Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(10.0), margin: UiRect::top(Val::Px(10.0)), ..default() },
                           ChildOf(root))).id();
    let mut spaced = false;
    for b in &content.nav {
        if b.right && !spaced {
            world.spawn((Node { flex_grow: 1.0, ..default() }, ChildOf(row)));
            spaced = true;
        }
        let (node, words) = button(world, row, b, &fonts);
        buttons.push((b.id, node, words));
    }
    world.spawn((Text::new(if content.back { LEGEND } else { LEGEND_NO_BACK }), TextFont { font: fonts.body.clone(), font_size: 10.5, ..default() }, TextColor(GREY),
                 Node { margin: UiRect::top(Val::Px(8.0)), ..default() }, ChildOf(root)));
    // (Reloaded's version in the screen's bottom-right corner, as on the title: placed from the panel's own
    // corner, which the page's root is, so it goes with the page)
    let corner = super::menu::VERSION_CORNER;
    world.spawn((Text::new(super::release::VERSION), TextFont { font: fonts.body.clone(), font_size: VERSION_SIZE, ..default() },
                 TextColor(VERSION_COLOR), TextShadow { offset: Vec2::splat(1.0), color: Color::BLACK },
                 Node { position_type: PositionType::Absolute, right: Val::Px(LEFT + WIDTH - corner.x), top: Val::Px(corner.y - TOP), ..default() },
                 ChildOf(root)));
    let seen = vec![Interaction::None; buttons.len()];
    Drawn { root, buttons, live, seen }
}

/// What the boot screen says while its look for the game's files takes long (#872: a folder on a network
/// share that can't be reached holds it some 21 s; Reloaded's own words), in the setup's fonts, in the middle
/// of the 640 x 480 screen `parent` above the boot's pictures: `folder`, the player's copy's, named when the
/// run knows it. Its node, for the caller to take off.
pub fn waiting_words(world: &mut World, parent: Entity, folder: Option<&std::path::Path>) -> Entity {
    let fonts = fonts(world);
    let root = world.spawn((Node {
        position_type: PositionType::Absolute, left: Val::Px(LEFT), top: Val::Px(WAITING_TOP), width: Val::Px(WIDTH), flex_direction: FlexDirection::Column,
        row_gap: Val::Px(GAP), ..default()
    }, ChildOf(parent))).id();
    line(world, root, Look::Lead, "Looking for the game's files...".into(), &fonts);
    if let Some(folder) = folder {
        line(world, root, Look::Path, bf_viewer::game_dir::shown(folder), &fonts);
    }
    line(world, root, Look::Note, "A folder on a network that can't be reached can take a while to answer.".into(), &fonts);
    root
}

/// Takes the page off the screen.
pub fn remove(world: &mut World, drawn: Drawn) {
    if let Ok(root) = world.get_entity_mut(drawn.root) {
        root.despawn();
    }
}

/// Colours the buttons: the focused one filled (the title bar's blue, its edge the selected word's
/// colour), one pressed with the mouse lighter, one that can't be pressed dim, the rest the field's dark
/// with the teal edge. Only what changed is written.
pub fn paint(world: &mut World, drawn: &Drawn, content: &Content, focus: Option<&str>) {
    for (b, (id, node, words)) in content.buttons().zip(&drawn.buttons) {
        debug_assert_eq!(b.id, *id);
        let pressed = world.get::<Interaction>(*node).is_some_and(|i| *i == Interaction::Pressed);
        let (fill, edge, text) = if !b.enabled {
            (WELL, DIM, DIM)
        } else if pressed {
            (CYAN, BRIGHT, Color::WHITE)
        } else if focus == Some(*id) {
            (FOCUS, BRIGHT, Color::WHITE)
        } else {
            (WELL, EDGE, TEXT)
        };
        if let Some(mut c) = world.get_mut::<BackgroundColor>(*node) {
            if c.0 != fill {
                c.0 = fill;
            }
        }
        if let Some(mut c) = world.get_mut::<BorderColor>(*node) {
            if c.0 != edge {
                c.0 = edge;
            }
        }
        if let Some(mut c) = world.get_mut::<TextColor>(*words) {
            if c.0 != text {
                c.0 = text;
            }
        }
    }
}

/// Puts the copy's progress on its page (`Live`), what changed only.
pub fn show_live(world: &mut World, drawn: &Drawn, live: &Live) {
    let Some([step, fill, detail, left]) = drawn.live else { return };
    for (entity, text) in [(step, &live.step), (detail, &live.detail), (left, &live.left)] {
        if let Some(mut t) = world.get_mut::<Text>(entity) {
            if t.0 != *text {
                t.0 = text.clone();
            }
        }
    }
    if let Some(mut node) = world.get_mut::<Node>(fill) {
        let width = Val::Percent(live.share.clamp(0.0, 1.0) * 100.0);
        if node.width != width {
            node.width = width;
        }
    }
}

/// What the mouse did to the buttons since the last call (Bevy's `Interaction`, which its UI sets from the
/// cursor): the button a click ended on (`heard`: the button is let go of over it, as Windows' own buttons
/// act), and the one the cursor came onto, by id.
pub fn mouse(world: &mut World, drawn: &mut Drawn) -> (Option<&'static str>, Option<&'static str>) {
    let (mut clicked, mut hovered) = (None, None);
    for (i, (id, node, _)) in drawn.buttons.iter().enumerate() {
        let now = world.get::<Interaction>(*node).copied().unwrap_or(Interaction::None);
        let before = std::mem::replace(&mut drawn.seen[i], now);
        match heard(before, now) {
            Some(Heard::Clicked) => clicked = Some(*id),
            Some(Heard::Hovered) => hovered = Some(*id),
            None => {}
        }
    }
    (clicked, hovered)
}

/// What a button's `Interaction` going from `before` to `now` says (`mouse`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Heard {
    /// pressed and let go of over it: a click (#801's review: a button acts on the release, so a Browse
    /// dialog opens after Bevy has seen the button let go of, and the dialog, which takes the mouse while it
    /// is up, can't keep Bevy from seeing the next click)
    Clicked,
    /// the cursor came onto it
    Hovered,
}

/// `mouse`'s rule: Pressed then Hovered (Bevy's UI sets a pressed button back to Hovered when the button is
/// let go of over it, and to None elsewhere) is a click; None then Hovered the cursor coming onto it; the
/// rest nothing (a press beginning is drawn, `paint`, and does nothing yet).
pub fn heard(before: Interaction, now: Interaction) -> Option<Heard> {
    match (before, now) {
        (Interaction::Pressed, Interaction::Hovered) => Some(Heard::Clicked),
        (Interaction::None, Interaction::Hovered) => Some(Heard::Hovered),
        _ => None,
    }
}

/// Forgets the mouse's state of every button (`Interaction` and what `mouse` saw back to None), so a press
/// Bevy saw begin, and whose release a dialog took, leaves no button held (play_setup.rs, as a Browse
/// dialog closes).
pub fn forget_mouse(world: &mut World, drawn: &mut Drawn) {
    for (i, (_, node, _)) in drawn.buttons.iter().enumerate() {
        if let Some(mut interaction) = world.get_mut::<Interaction>(*node) {
            if *interaction != Interaction::None {
                *interaction = Interaction::None;
            }
        }
        drawn.seen[i] = Interaction::None;
    }
}

/// The node of the button `id`, if the page has one (the BF_TEST_SETUP hook's `click:` and `hover:` set
/// its `Interaction` as the mouse would).
pub fn node_of(drawn: &Drawn, id: &str) -> Option<Entity> {
    drawn.buttons.iter().find(|(b, _, _)| *b == id).map(|(_, node, _)| *node)
}
