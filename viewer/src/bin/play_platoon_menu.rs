//! Reloaded's Platoon setup (#908, #1020). A selection is a local draft, never a deathmatch
//! launch or a claim that a network session exists. The panels and controls come from the two versus modes.
use super::{
    multiplayer, play, Asked, Assets2, Item, Look, Menu, Screen, Sfx, ABOUT, SND_ERROR, SND_MOVE,
    SND_SELECT,
};
use bevy::prelude::*;

/// Conquest guide landmarks in metres, east and south from the map centre.
/// Landmarks are only for the fallback diagram. All gallery entries support menu setup.
struct Layout {
    name: &'static str,
    landmarks: Option<[(f32, f32); 7]>,
}

/// Display positions rounded to the nearest metre from the #900 guides and Deadwater Gorge draft 9.
/// These are diagram coordinates, never spawn positions.
const MAPS: &[Layout] = &[
    Layout {
        name: "Temple Bay",
        landmarks: Some([
            (-172., -24.),
            (172., -24.),
            (-134., -140.),
            (0., -150.),
            (0., 2.),
            (134., -140.),
            (0., 134.),
        ]),
    },
    Layout {
        name: "Broken Spire",
        landmarks: Some([
            (0., -176.),
            (0., 176.),
            (-70., -112.),
            (179., -30.),
            (0., 0.),
            (-179., 30.),
            (70., 112.),
        ]),
    },
    Layout {
        name: "Ember Isles",
        landmarks: Some([
            (-161., 2.),
            (161., 2.),
            (-90., -84.),
            (0., -101.),
            (0., 4.),
            (0., 125.),
            (86., 88.),
        ]),
    },
    Layout {
        name: "Long Array",
        landmarks: Some([
            (0., -156.),
            (0., 156.),
            (-122., 2.),
            (75., -88.),
            (0., 0.),
            (-75., 88.),
            (122., -2.),
        ]),
    },
    Layout {
        name: "Shrike Landing",
        landmarks: Some([
            (0., -186.),
            (0., 168.),
            (150., -23.),
            (-150., 21.),
            (-14., -14.),
            (-9., -49.),
            (97., 36.),
        ]),
    },
    // Remaining #1028 texts.json entries, in their gallery order.
    Layout {
        name: "Hollow Vein",
        landmarks: None,
    },
    Layout {
        name: "Cold Drift",
        landmarks: None,
    },
    Layout {
        name: "Canopy",
        landmarks: None,
    },
    Layout {
        name: "Heartwood",
        landmarks: None,
    },
    Layout {
        name: "Deep Relay",
        landmarks: None,
    },
    Layout {
        name: "Blackout",
        landmarks: None,
    },
    Layout {
        name: "Deadwater Gorge",
        landmarks: Some([
            (-335., -335.),
            (335., 335.),
            (-135., -255.),
            (260., -170.),
            (0., 0.),
            (-260., 170.),
            (135., 255.),
        ]),
    },
];

/// A local draft cover and optional briefing from the #1028 map-select mock-up.
#[derive(Default)]
pub(super) struct Card {
    cover: Option<Handle<Image>>,
    briefing: Option<[String; 3]>,
}

/// Look up the map by name. The cover gallery has a different order and six other maps.
fn briefing(texts: &bf_viewer::json::Value, name: &str) -> Option<[String; 3]> {
    let map = texts
        .get("maps")?
        .items()?
        .iter()
        .find(|m| m.get("name").and_then(|v| v.as_str()) == Some(name))?;
    let min = map.get("min")?.as_u32()?;
    let max = map.get("max")?.as_u32()?;
    if min == 0 || min > max {
        return None;
    }
    Some([
        format!("Recommended for {min} - {max} players."),
        format!("Planet: {}", map.get("planet")?.as_str()?),
        map.get("description")?.as_str()?.to_owned(),
    ])
}

/// `BF_PLATOON_COVERS=<folder>`: a local preview's own gallery of #1028's cover drafts, an absolute path.
/// Only read fixed filenames based on the menu catalogue. No pictures are bundled.
pub(super) fn cards(images: &mut Assets<Image>) -> Vec<Card> {
    let Some(path) = std::env::var_os("BF_PLATOON_COVERS") else {
        return Vec::new();
    };
    let dir = std::path::Path::new(&path);
    if !dir.is_absolute() {
        return Vec::new();
    }
    let texts = std::fs::read_to_string(dir.join("texts.json"))
        .ok()
        .and_then(|text| bf_viewer::json::parse(&text).ok());
    MAPS.iter()
        .map(|map| {
            let cover = std::fs::read(dir.join(format!("{}-128.png", map.name)))
                .ok()
                .and_then(|bytes| decode_cover(&bytes))
                .map(|image| images.add(image));
            Card {
                cover,
                briefing: texts.as_ref().and_then(|t| briefing(t, map.name)),
            }
        })
        .collect()
}

/// The menu drafts are upright, unlike the original mission pictures. Reject other sizes
/// before the PNG decoder allocates space for a full image.
fn decode_cover(bytes: &[u8]) -> Option<Image> {
    use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
    if bytes.get(16..24)? != [0, 0, 0, 128, 0, 0, 0, 128] {
        return None;
    }
    Image::from_buffer(
        bytes,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::linear(),
        super::RenderAssetUsages::default(),
    )
    .ok()
}

/// The last page's title for each of `SESSIONS`: what would come next, had the match been built (Reloaded's own words).
const PENDING_TITLES: [&str; 3] = ["PLATOON PREVIEW", "HOST PREVIEW", "JOIN PREVIEW"];

/// Session paths in the same order as the existing versus panels.
const SESSIONS: [&str; 3] = ["Local Play", "Host Session", "Join Session"];
/// Reloaded's callsigns for #908's two to four squads on each team.
const CALLSIGNS: [&str; 4] = ["Alpha", "Bravo", "Charlie", "Delta"];

use super::{
    super::hud::at,
    campaign::{self, CampaignMenus},
};
use bf_viewer::bf::menus::{GameMenu, ItemKind};

/// The squad deathmatch path, stopping at a pending join page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Page {
    Session,
    Map,
    Rules,
    Squad,
    Pending,
}

impl Page {
    /// Back follows the very same path as the versus screens.
    pub(super) fn back(self) -> Screen {
        use Page::*;
        Screen::Platoon(match self {
            Session => return Screen::Multiplayer,
            Map => Session,
            Rules => Map,
            Squad => Rules,
            Pending => Squad,
        })
    }
}

/// Menu-only choices. Join has its own slot preference and no authority over host settings.
#[derive(Clone, Default, PartialEq)]
pub(super) struct Setup {
    session: usize,
    map: usize,
    rule: usize,
    extra: usize,
    empty: bool,
    row: usize,
    slot: [usize; 2],
    roster: usize,
}

impl Setup {
    /// The existing panel order puts Join last.
    fn joining(&self) -> bool {
        self.session == multiplayer::PANEL_JOIN
    }

    /// Join previews the smallest #908 squad list until a host is available.
    fn count(&self) -> usize {
        if self.joining() {
            2
        } else {
            2 + self.extra
        }
    }

    /// Team and callsign of the chosen slot.
    fn squad(&self) -> String {
        let i = self.slot[self.joining() as usize];
        format!(
            "{} / {}",
            if i < self.count() { "Blue" } else { "Red" },
            CALLSIGNS[i % self.count()]
        )
    }

    /// Up/down moves among rows. Left/right turns the selected spinner, A accepts the page.
    fn step(&mut self, page: Page, a: &Asked, n: usize, open: bool) -> Result<Screen, ()> {
        use Page::*;
        if a.back {
            return Ok(page.back());
        }
        let dy = i32::from(a.down) - i32::from(a.up) - a.wheel.signum();
        let dx = i32::from(a.right) - i32::from(a.left);
        let wrap =
            |i: usize, d: i32, len: usize| (i as i32 + d).rem_euclid(len.max(1) as i32) as usize;
        let join = self.joining();
        if a.select || a.start {
            return Ok(Screen::Platoon(match page {
                Session => Map,
                Map => Rules,
                Rules => Squad,
                Squad if open && n > 0 => Pending,
                Squad => return Err(()),
                Pending => return Ok(Screen::Multiplayer),
            }));
        }
        match page {
            Session => self.session = wrap(self.session, dy, 3),
            Map if !join => self.map = wrap(self.map, if dx != 0 { dx } else { dy }, MAPS.len()),
            Rules if !join => {
                self.rule = wrap(self.rule, dy, 3);
                if self.rule == 1 {
                    let old = self.count();
                    self.extra = (self.extra as i32 + dx).clamp(0, 2) as usize;
                    self.slot[0] = self.slot[0] / old * self.count()
                        + (self.slot[0] % old).min(self.count() - 1);
                } else if self.rule == 2 && dx != 0 {
                    self.empty = dx > 0;
                }
            }
            Squad => {
                self.row = wrap(self.row, dy, 2);
                if self.row == 0 {
                    let k = join as usize;
                    self.slot[k] = wrap(self.slot[k], dx, 2 * self.count());
                } else {
                    self.roster = wrap(self.roster, dx, n);
                }
            }
            _ => {}
        }
        Ok(Screen::Platoon(page))
    }
}

/// Hit regions covering the same buttons, spinner arrows and map carousel as versus.
#[derive(Clone, Copy)]
pub(super) enum Target {
    Row(usize),
    Turn(usize, i32),
    Accept,
    Back,
}

/// Hover selects a row. Arrows and carousel neighbours only turn on a click.
pub(super) fn point(s: &mut Setup, page: Page, target: Target, click: bool, a: &mut Asked) {
    if let Target::Row(i) | Target::Turn(i, _) = target {
        match page {
            Page::Session => s.session = i,
            Page::Rules if !s.joining() => s.rule = i,
            Page::Squad => s.row = i,
            _ => {}
        }
    }
    if click {
        match target {
            Target::Turn(_, d) => {
                a.left = d < 0;
                a.right = d > 0;
            }
            Target::Back => a.back = true,
            _ => a.select = true,
        }
    }
}

/// Use the versus audio cues without touching its match or peer state.
pub(super) fn input(
    commands: &mut Commands,
    menu: &mut Menu,
    page: Page,
    a: &Asked,
    assets: &Assets2,
    sfx: &Sfx,
    locked: &dyn Fn(u32) -> bool,
) {
    let s = &mut menu.platoon;
    let open = assets
        .squads
        .get(s.roster)
        .is_some_and(|r| multiplayer::usable(r, locked));
    let before = s.clone();
    match s.step(page, a, assets.squads.len(), open) {
        Ok(next) => {
            if next != menu.screen && !a.back {
                play(commands, sfx, SND_SELECT);
            } else if before != *s {
                play(
                    commands,
                    sfx,
                    if a.left || a.right {
                        super::SND_CHANGE
                    } else {
                        SND_MOVE
                    },
                );
            }
            menu.screen = next;
        }
        Err(()) => play(commands, sfx, SND_ERROR),
    }
}

/// An invisible hit area above an existing menu item.
fn target(c: &mut Commands, screen: Entity, x: f32, y: f32, w: f32, h: f32, t: Target) {
    c.spawn((Button, Item::Platoon(t), at(x, y, w, h), ChildOf(screen)));
}

/// SELECT MISSION's atlas text, fitted to a single line.
fn line(
    c: &mut Commands,
    screen: Entity,
    a: &Assets2,
    x: f32,
    y: f32,
    w: f32,
    cap: f32,
    color: Color,
    word: &str,
) {
    let cap = cap * (w / a.body.width(word, cap).max(1.)).min(1.);
    let e = a.body.text(
        c,
        word,
        cap,
        Look {
            color,
            outline: None,
            typed: false,
        },
        false,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(x),
            top: Val::Px(y),
            ..default()
        },
    );
    c.entity(e).insert(ChildOf(screen));
}

/// Keep the original scale until a marker would touch the edge of the 128-unit box.
/// Leave 5 units for half a marker and two for the frame (Reloaded layout).
fn diagram_scale(points: &[(f32, f32)]) -> f32 {
    let extent = points
        .iter()
        .fold(0_f32, |r, (x, z)| r.max(x.abs()).max(z.abs()));
    0.30_f32.min(57. / extent.max(1.))
}

/// A north-up objective diagram in each of the three 128-unit SELECT MISSION picture boxes.
/// #900 supplies the positions. Blue and red identify the bases. The points start neutral.
fn diagram(c: &mut Commands, screen: Entity, a: &Assets2, x: f32, map: &Layout, d: i32) {
    let y = super::CAROUSEL_Y;
    let mut rect = |x, y, w, h, color| {
        c.spawn((at(x, y, w, h), BackgroundColor(color), ChildOf(screen)));
    };
    if d == 0 {
        rect(x - 2., y - 2., 132., 132., super::OUTLINE);
    }
    rect(x, y, 128., 128., Color::srgb_u8(7, 30, 56));
    for i in 1..8 {
        let t = i as f32 * 16.;
        let grid = Color::srgb_u8(22, 57, 87);
        rect(x + t, y, 0.65, 128., grid);
        rect(x, y + t, 128., 0.65, grid);
    }
    let points = map.landmarks.as_slice().as_flattened();
    if points.is_empty() {
        line(c, screen, a, x + 8., y + 56., 112., 11., ABOUT, map.name);
    }
    let scale = diagram_scale(points);
    for (i, ((east, south), name)) in points
        .iter()
        .zip(["1", "2", "A", "B", "C", "D", "E"])
        .enumerate()
    {
        let (cx, cy) = (x + 64. + east * scale, y + 64. + south * scale);
        let fill = match i {
            0 => Color::srgb_u8(33, 109, 204),
            1 => Color::srgb_u8(182, 51, 41),
            _ => Color::srgb_u8(66, 94, 117),
        };
        c.spawn((
            at(cx - 5., cy - 5., 10., 10.),
            BackgroundColor(fill),
            ChildOf(screen),
        ));
        line(c, screen, a, cx - 2.5, cy - 4.8, 6., 7., Color::WHITE, name);
    }
    target(
        c,
        screen,
        x,
        y,
        128.,
        128.,
        if d == 0 {
            Target::Accept
        } else {
            Target::Turn(0, d)
        },
    );
}

/// Use the game's mission panel, typed title, carousel, arrows and briefing positions.
fn mission(c: &mut Commands, screen: Entity, a: &Assets2, s: &Setup) {
    for (picture, pos, size) in &a.panel {
        c.spawn((
            ImageNode {
                flip_y: true,
                ..ImageNode::new(picture.clone())
            },
            super::Tint::new(super::WHITE.with_alpha(super::PANEL_ALPHA)),
            at(pos.x, pos.y, size.x, size.y),
            ChildOf(screen),
        ));
    }
    let title = a.font.text(
        c,
        "SELECT MISSION",
        a.font.cap,
        Look {
            color: ABOUT,
            outline: None,
            typed: true,
        },
        false,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(90.),
            top: Val::Px(50. + (38. - a.font.height("A", a.font.cap)) * 0.5),
            ..default()
        },
    );
    c.entity(title).insert(ChildOf(screen));
    for (d, x) in (-1..=1i32).zip(super::CAROUSEL_X) {
        let i = (s.map as i32 + d).rem_euclid(MAPS.len() as i32) as usize;
        if let Some(pic) = a.platoon_cards.get(i).and_then(|card| card.cover.as_ref()) {
            let y = super::CAROUSEL_Y;
            if d == 0 {
                c.spawn((
                    at(x - 2., y - 2., 132., 132.),
                    BackgroundColor(super::OUTLINE),
                    ChildOf(screen),
                ));
            }
            c.spawn((
                ImageNode::new(pic.clone()),
                at(x, y, 128., 128.),
                ChildOf(screen),
            ));
            target(
                c,
                screen,
                x,
                y,
                128.,
                128.,
                if d == 0 {
                    Target::Accept
                } else {
                    Target::Turn(0, d)
                },
            );
        } else {
            diagram(c, screen, a, x, &MAPS[i], d);
        }
    }
    if let Some(image) = &a.arrow {
        for (d, x) in [(-1, super::ARROW_X[0]), (1, super::ARROW_X[1])] {
            c.spawn((
                ImageNode {
                    flip_x: d > 0,
                    ..ImageNode::new(image.clone())
                },
                at(
                    x,
                    super::CAROUSEL_Y,
                    super::ARROW_SIZE.x,
                    super::ARROW_SIZE.y,
                ),
                ChildOf(screen),
            ));
            target(
                c,
                screen,
                x,
                super::CAROUSEL_Y,
                super::ARROW_SIZE.x,
                super::ARROW_SIZE.y,
                Target::Turn(0, d),
            );
        }
    }
    let fallback = [
        "Platoon    8 vs 8  -  16 vs 16".into(),
        "Conquest".into(),
        "Hold most of the points to drain the other team's tickets.".into(),
    ];
    let [players, planet, description] = a
        .platoon_cards
        .get(s.map)
        .and_then(|card| card.briefing.as_ref())
        .unwrap_or(&fallback);
    line(
        c,
        screen,
        a,
        74.,
        248.,
        450.,
        super::NAME_CAP,
        ABOUT,
        MAPS[s.map].name,
    );
    line(
        c,
        screen,
        a,
        74.,
        273.,
        450.,
        super::INFO_CAP,
        super::INFO,
        players,
    );
    line(
        c,
        screen,
        a,
        74.,
        298.,
        450.,
        super::INFO_CAP,
        super::INFO,
        planet,
    );
    let node = Node {
        position_type: PositionType::Absolute,
        left: Val::Px(75.),
        top: Val::Px(317.),
        ..default()
    };
    let about = a.body.paragraph(
        c,
        description,
        super::INFO_CAP,
        Look {
            color: super::INFO,
            outline: None,
            typed: false,
        },
        450.,
        node,
    );
    c.entity(about).insert(ChildOf(screen));
}

/// SELECT SQUAD's first picture and lock, with the four names in the second picture box.
fn lineup(
    c: &mut Commands,
    screen: Entity,
    cm: &CampaignMenus,
    menu: &GameMenu,
    a: &Assets2,
    s: &Setup,
    open: bool,
) {
    let Some(r) = a.squads.get(s.roster) else {
        return;
    };
    for (k, id) in multiplayer::I_SQUAD_PICTURES.into_iter().enumerate() {
        let Some(item) = menu.items.iter().find(|it| it.name == id) else {
            continue;
        };
        let pos = menu.at + item.at;
        if k == 0 {
            if let Some(pic) = &r.picture {
                campaign::picture(
                    c,
                    screen,
                    pic,
                    pos + ((item.size - r.picture_size) * 0.5).max(Vec2::ZERO),
                    r.picture_size,
                    if open {
                        Color::WHITE
                    } else {
                        super::host::DISABLED
                    },
                    false,
                    true,
                );
            }
            if !open {
                let lock = GameMenu {
                    items: menu
                        .items
                        .iter()
                        .filter(|i| i.name == multiplayer::I_SQUAD_LOCKS[0])
                        .cloned()
                        .collect(),
                    ..default()
                };
                campaign::pictures(c, screen, cm, &lock, menu.at, &|_| None, None);
            }
        } else {
            for (i, m) in r.members.iter().take(4).enumerate() {
                line(
                    c,
                    screen,
                    a,
                    pos.x,
                    pos.y + 10. + i as f32 * 23.,
                    item.size.x,
                    10.,
                    ABOUT,
                    m,
                );
            }
        }
    }
}

/// Derive Platoon from the native squad panel, deathmatch rules and SELECT SQUAD records.
/// Preserve their button buddies, style records, animation ids and controller legends.
#[allow(clippy::too_many_arguments)]
pub(super) fn build(
    c: &mut Commands,
    screen: Entity,
    cm: &CampaignMenus,
    page: Page,
    s: &Setup,
    a: &Assets2,
    locked: &dyn Fn(u32) -> bool,
    sfx: &Sfx,
    now: f32,
    opened: bool,
) {
    use Page::*;
    if opened {
        play(c, sfx, super::SND_SLIDE);
    }
    let join = s.joining();
    let roster = a.squads.get(s.roster);
    let open = roster.is_some_and(|r| multiplayer::usable(r, locked));
    let (id, title, pick) = match page {
        Session => (multiplayer::MODES[1].panel, "PLATOON TYPE", s.session),
        Rules => (
            multiplayer::MODES[0].rules,
            "PLATOON RULES",
            if join { 0 } else { s.rule },
        ),
        Map if !join => {
            mission(c, screen, a, s);
            if let Some(base) = cm.menus.menus.get(&multiplayer::MODES[1].panel) {
                multiplayer::legends(c, screen, cm, &a.strings, base);
            }
            target(c, screen, 86., 406., 128., 32., Target::Accept);
            target(c, screen, 242., 406., 128., 32., Target::Back);
            return;
        }
        Map => (multiplayer::M_SELECT_SQUAD, "JOIN SESSION", 0),
        Squad => (multiplayer::M_SELECT_SQUAD, "SELECT SQUAD", s.row),
        Pending => (multiplayer::M_SELECT_SQUAD, PENDING_TITLES[s.session], 0),
    };
    let Some(base) = cm.menus.menus.get(&id) else {
        return;
    };
    let mut menu = if page == Rules {
        multiplayer::with_bots(base)
    } else {
        base.clone()
    };
    let labels: &[&str] = match page {
        Session => &["PLATOON", "HOST SESSION", "JOIN SESSION"],
        Rules => &["MODE:", "SQUADS:", "BOTS:"],
        Squad => &["Squad", "Roster"],
        _ => &[],
    };
    let mut button = 0;
    menu.items.retain_mut(|it| {
        if multiplayer::I_SQUAD_LOCKS.contains(&it.name) {
            return false;
        }
        if let ItemKind::Button { text, .. } = &mut it.kind {
            if button >= labels.len() {
                return false;
            }
            *text = button as u32;
            button += 1;
        }
        true
    });
    campaign::pictures(c, screen, cm, &menu, menu.at, &|_| None, None);
    if matches!(page, Squad | Pending) {
        lineup(c, screen, cm, base, a, s, open);
    }
    let hidden = campaign::buttons_worded(c, screen, cm, &menu, pick, now, &|i| {
        labels[i as usize].into()
    });
    let about=[
        "Set up a local Conquest match. Choose a map, rules and squad. Gameplay pending.",
        "Choose the map and rules for a hosted match. Hosting is pending. No session will be created.",
        "Preview squad selection for a host's match. Session discovery and joining are pending.",
    ];
    let filled = |name: u32| -> Option<Option<String>> {
        let it = menu.items.iter().find(|it| it.name == name)?;
        let ItemKind::Text(key) = it.kind else {
            return None;
        };
        if it.style == campaign::STYLE_TYPED {
            return Some(Some(title.into()));
        }
        if name == multiplayer::I_VS || name == multiplayer::I_BOTS_HELP {
            return Some(None);
        }
        let word = match page {
            Session if it.style == multiplayer::STYLE_ABOUT || it.at.x >= 300. => {
                about[pick].into()
            }
            Session => multiplayer::panel_word(&a.strings, key),
            Rules if name == multiplayer::I_RULE_LINE => format!(
                "{}  -  Conquest",
                if join {
                    "Host selects map"
                } else {
                    MAPS[s.map].name
                }
            ),
            Rules if join => {
                "The host chooses the map and rules. Preview your squad preference.".into()
            }
            Rules => [
                "Hold most of the points to drain enemy tickets. Each respawn costs one ticket.",
                "Choose the number of squads per team. Each squad has four places.",
                "Fill unclaimed places with bots.",
            ][pick]
                .into(),
            _ => return Some(None),
        };
        Some(Some(word))
    };
    campaign::texts(c, screen, cm, &a.strings, &menu, menu.at, &hidden, &filled);
    let values = match page {
        Rules => vec![
            "CONQUEST".into(),
            if join {
                "HOST".into()
            } else {
                s.count().to_string()
            },
            if join {
                "HOST"
            } else if s.empty {
                "OFF"
            } else {
                "ON"
            }
            .into(),
        ],
        Squad => vec![s.squad(), roster.map_or("Unavailable", |r| &r.name).into()],
        _ => vec![],
    };
    for (i, it) in menu
        .items
        .iter()
        .filter(|it| matches!(it.kind, ItemKind::Button { .. }))
        .enumerate()
    {
        let pos = menu.at + it.at;
        target(
            c,
            screen,
            pos.x,
            pos.y,
            it.size.x,
            it.size.y,
            Target::Row(i),
        );
    }
    for (i, (spinner, value)) in multiplayer::spinners(&menu)
        .into_iter()
        .zip(values)
        .enumerate()
    {
        let Some(it) = spinner else { continue };
        let editable = page == Squad || (!join && i > 0);
        campaign::spinner(c, screen, cm, menu.at, it, &value, editable && i == pick);
        let pos = menu.at + it.at;
        if editable {
            for (d, x) in [(-1, pos.x), (1, pos.x + it.size.x - 32.)] {
                target(c, screen, x, pos.y, 32., it.size.y, Target::Turn(i, d));
            }
        }
        target(
            c,
            screen,
            pos.x + 32.,
            pos.y,
            it.size.x - 64.,
            it.size.y,
            Target::Row(i),
        );
    }
    match page {
        Map => {
            line(
                c,
                screen,
                a,
                80.,
                145.,
                440.,
                13.,
                ABOUT,
                "Session discovery pending",
            );
            line(
                c,
                screen,
                a,
                80.,
                194.,
                440.,
                11.,
                super::INFO,
                "The host selects the map and rules.",
            );
            line(
                c,
                screen,
                a,
                80.,
                224.,
                440.,
                11.,
                super::INFO,
                "Select to preview a squad without connecting.",
            );
        }
        Squad => {
            line(
                c,
                screen,
                a,
                84.,
                130.,
                292.,
                11.,
                ABOUT,
                if join {
                    "Squad preference"
                } else {
                    MAPS[s.map].name
                },
            );
            if !open {
                line(
                    c,
                    screen,
                    a,
                    80.,
                    326.,
                    300.,
                    10.,
                    super::INFO,
                    "Unlock all members to use this squad.",
                );
            }
        }
        Pending => {
            let rows = [
                SESSIONS[s.session],
                if join {
                    "Host selects map"
                } else {
                    MAPS[s.map].name
                },
                "Conquest",
                &s.squad(),
                roster.map_or("", |r| &r.name),
            ];
            for (i, word) in rows.iter().enumerate() {
                line(
                    c,
                    screen,
                    a,
                    82.,
                    121. + i as f32 * 31.,
                    300.,
                    12.,
                    ABOUT,
                    word,
                );
            }
            line(
                c,
                screen,
                a,
                82.,
                291.,
                300.,
                10.,
                super::INFO,
                if join {
                    "Squad preference only"
                } else if s.empty {
                    "Bots off"
                } else {
                    "Fill with bots"
                },
            );
            line(
                c,
                screen,
                a,
                82.,
                329.,
                300.,
                10.,
                super::INFO,
                [
                    "Conquest gameplay pending",
                    "Hosting pending. No session created.",
                    "Joining pending. No connection.",
                ][s.session],
            );
        }
        _ => {}
    }
    multiplayer::legends(c, screen, cm, &a.strings, &menu);
    target(c, screen, 86., 406., 128., 32., Target::Accept);
    target(c, screen, 242., 406., 128., 32., Target::Back);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Accept advances one page and Back retraces it for each session type.
    #[test]
    fn versus_order() {
        use Page::*;
        for session in 0..3 {
            let mut s = Setup {
                session,
                ..default()
            };
            let a = Asked {
                select: true,
                ..default()
            };
            for (from, to) in [
                (Session, Map),
                (Map, Rules),
                (Rules, Squad),
                (Squad, Pending),
            ] {
                assert_eq!(s.step(from, &a, 5, true), Ok(Screen::Platoon(to)));
                assert_eq!(to.back(), Screen::Platoon(from));
            }
            assert_eq!(s.step(Pending, &a, 5, true), Ok(Screen::Multiplayer));
        }
    }

    /// The two Deadwater Gorge bases were off the card at the original scale. Preserve smaller maps.
    #[test]
    fn large_map_fits_the_mission_card() {
        let gorge = MAPS.iter().find(|m| m.name == "Deadwater Gorge").unwrap();
        let points = gorge.landmarks.unwrap();
        let scale = diagram_scale(&points);
        for (x, z) in points {
            assert!(x.abs().max(z.abs()) * scale <= 57.01);
        }
        assert_eq!(diagram_scale(&MAPS[0].landmarks.unwrap()), 0.30);
    }

    /// All drafts support the full setup preview, independently of diagram availability.
    #[test]
    fn gallery_wraps_and_accepts_every_map() {
        let mut s = Setup::default();
        let accept = Asked {
            select: true,
            ..default()
        };
        let right = Asked {
            right: true,
            ..default()
        };
        let mut seen = std::collections::HashSet::new();
        for _ in 0..MAPS.len() {
            let map = &MAPS[s.map];
            assert!(seen.insert(map.name));
            for session in 0..3 {
                s.session = session;
                for (from, to) in [
                    (Page::Map, Page::Rules),
                    (Page::Rules, Page::Squad),
                    (Page::Squad, Page::Pending),
                ] {
                    assert_eq!(s.step(from, &accept, 5, true), Ok(Screen::Platoon(to)));
                }
                assert_eq!(MAPS[s.map].name, map.name);
            }
            s.session = 0;
            s.step(Page::Map, &right, 5, true).unwrap();
        }
        assert_eq!(s.map, 0);
    }

    /// Join cannot change the host's rules or overwrite a local slot.
    #[test]
    fn host_authority() {
        let mut s = Setup {
            session: multiplayer::PANEL_JOIN,
            rule: 1,
            ..default()
        };
        let a = Asked {
            right: true,
            ..default()
        };
        for page in [Page::Map, Page::Rules, Page::Squad] {
            s.step(page, &a, 5, true).unwrap();
        }
        assert_eq!((s.map, s.extra, s.slot), (0, 0, [0, 1]));
    }

    /// Red Delta falls back to Red Bravo when team sizes shrink.
    #[test]
    fn shrink_and_locks() {
        let mut s = Setup {
            rule: 1,
            extra: 2,
            slot: [7, 0],
            ..default()
        };
        for _ in 0..2 {
            s.step(
                Page::Rules,
                &Asked {
                    left: true,
                    ..default()
                },
                5,
                true,
            )
            .unwrap();
        }
        assert_eq!(s.squad(), "Red / Bravo");
        let a = Asked {
            select: true,
            ..default()
        };
        assert!(s.step(Page::Squad, &a, 5, false).is_err());
        assert!(s.step(Page::Squad, &a, 0, true).is_err());
    }

    /// Carousel neighbours and roster arrows change values without accepting the page.
    #[test]
    fn turns() {
        let mut s = Setup::default();
        for (page, row) in [(Page::Map, 0), (Page::Squad, 1)] {
            let mut a = Asked::default();
            point(&mut s, page, Target::Turn(row, -1), true, &mut a);
            assert_eq!(s.step(page, &a, 5, true), Ok(Screen::Platoon(page)));
        }
        assert_eq!((s.map, s.roster), (MAPS.len() - 1, 4));
    }
}

#[cfg(test)]
mod cover_tests {
    use super::*;

    /// Gallery order, missing metadata and bad images must not redirect a carousel choice.
    #[test]
    fn match_by_name_and_leave_a_fallback() {
        let data = bf_viewer::json::parse(r#"{"maps":[{"name":"Other"},{"name":"Test","planet":"World","min":16,"max":32,"description":"Test map."}]}"#).unwrap();
        let words = briefing(&data, "Test").unwrap();
        assert_eq!(
            words,
            [
                "Recommended for 16 - 32 players.",
                "Planet: World",
                "Test map."
            ]
        );
        assert!(briefing(&data, "Other").is_none());
        assert!(briefing(&data, "Absent").is_none());
        assert!(decode_cover(b"truncated").is_none());
    }
}
