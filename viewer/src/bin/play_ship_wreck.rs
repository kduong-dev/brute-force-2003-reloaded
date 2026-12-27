//! A ship with rooms brought down (#982): its wreck takes its place. A ship's own module hands that over with the ship (play_ship_kit.rs
//! `Wreck`), and it lies where the ship is then (play_ships.rs `Ship::felled`), on whatever map and whoever put the ship there. Here the ship
//! goes, with everything that is drawn of it, its light on the characters, what it stops and what the game asks about it, and the wreck comes,
//! drawn and solid as the levels' own is. That is all of it: what brings a ship down, the blast that is to hide the change, the fall and what
//! becomes of those aboard are later parts. Until then the test hook does it.
//!
//! Test hook: `BF_TEST_SHIP_WRECK=<s>[,<n>]` (`Falls`).

use super::ship_kit::Kit;
use super::ships::{numbers, settle, Ship, ShipsUpdate, Yard};
use super::*;

/// BF_TEST_SHIP_WRECK=<s>[,<n>]: `s` seconds after it was put on the map each Phoenix is brought down where it is then, and its wreck lies there
/// instead, for pictures; with `n` only the `n`th of them that came (1 for the first). The troop ship has no wreck, and stays.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub(super) struct Falls {
    after: f32,
    which: Option<usize>,
}

impl Falls {
    /// The hook from the environment; None when it isn't set or doesn't read (said).
    fn from_env() -> Option<Falls> {
        let v = std::env::var("BF_TEST_SHIP_WRECK").ok()?;
        let falls = Falls::parse(&v);
        if falls.is_none() {
            eprintln!("BF_TEST_SHIP_WRECK={v:?}: wants <s>[,<n>]: the ships stay");
        }
        falls
    }

    /// `from_env` on a value, so that a test can read it without the environment.
    fn parse(v: &str) -> Option<Falls> {
        match numbers(v)?[..] {
            [after] if after >= 0.0 => Some(Falls { after, which: None }),
            [after, n] if after >= 0.0 && n >= 1.0 && n.fract() == 0.0 => Some(Falls { after, which: Some(n as usize) }),
            _ => None,
        }
    }

    /// Whether it brings down the `n`th ship once that has been there for so long (s).
    fn takes(self, n: usize, age: f32) -> bool {
        age >= self.after && self.which.is_none_or(|w| w == n)
    }
}

/// The change, with its hook, in the ships' own schedule. Without the hook nothing is added.
pub(super) fn plugin(app: &mut App) {
    if let Some(falls) = Falls::from_env() {
        app.insert_resource(falls).add_systems(ShipsUpdate, bring_down.after(settle).run_if(in_state(AppState::Playing).and(any_with_component::<Ship>)));
    }
}

/// Which ships with a wreck are on the map: how many have come, and each one's number among those and how long it has been there (s).
type Seen = (usize, HashMap<Entity, (usize, f32)>);

/// Brings down each ship that has a wreck when its time has come: the ship goes, and the wreck is there.
fn bring_down(mut yard: Yard, falls: Res<Falls>, time: Res<Time>, ships: Query<(Entity, &Ship)>, kits: Query<&Kit>, mut seen: Local<Seen>) {
    let (came, seen) = &mut *seen;
    seen.retain(|ship, _| ships.contains(*ship));
    if seen.is_empty() {
        // (a map played again has others)
        *came = 0;
    }
    for (on, ship) in &ships {
        let Some(wreck) = kits.iter().find(|k| k.model == ship.model).and_then(Kit::ready).and_then(|stock| stock.wreck.as_ref()) else { continue };
        let (number, age) = seen.entry(on).or_insert_with(|| {
            *came += 1;
            (*came, 0.0)
        });
        *age += time.delta_secs();
        if !falls.takes(*number, *age) {
            continue;
        }
        let (at, name) = (ship.felled(wreck), ship.model.name());
        // (what it has besides its entities goes with them: play_ships.rs `cast_off`)
        yard.commands.entity(on).despawn();
        world::Arena::place(&wreck.solid, at.compute_matrix(), GROUND);
        let root = yard.commands.spawn((at, Visibility::default(), Name::new(format!("the wreck of the {name}")))).id();
        yard.draw(&wreck.parts, &[], root);
        println!("{name}: number {number} brought down after {age:.2} s: its wreck lies at {:.2}", at.translation);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The hook reads as its doc says, and takes the ship it is to, or all, once its time has come; a value that doesn't read is none.
    #[test]
    fn the_hook_takes_the_ship_it_names() {
        let took = |v: &str| {
            let falls = Falls::parse(v).expect("a value");
            [(1, 1.9), (1, 2.0), (2, 1.9), (2, 5.0)].map(|(n, age)| falls.takes(n, age))
        };
        assert_eq!((took("2"), took(" 2 , 2")), ([false, true, false, true], [false, false, false, true]));
        for bad in ["", "-1", "2,0", "2,1.5", "2,1,1", "a"] {
            assert_eq!(Falls::parse(bad), None, "{bad:?}");
        }
    }
}
