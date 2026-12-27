//! Our own grouping of a browser's things by kind (#1024: the map editor's scenery list; #1025, the Objects
//! tab, can use the same). The game's data names almost none of its types, so a table in the repository gives
//! each type, by its hash, a group and a name of ours, and says which types are the same thing under a second
//! hash. A table holds type hashes and our words, and nothing of the game's data but the names its files or
//! its developers give a few things, which are kept (the scenery's three ships, "Shrike spaceship", its rear
//! half and "Ship X": the product owner's decision of 2026-12-26).

use std::collections::HashMap;
use std::sync::LazyLock;

/// The map editor's scenery (#1024): scenery_groups.tsv, made by looking at the pieces' pictures (its header
/// says from what and how). Tests hold it to what the levels place (bin play_testscenery.rs).
pub static SCENERY: LazyLock<Table> = LazyLock::new(|| Table::parse(include_str!("scenery_groups.tsv")).expect("scenery_groups.tsv"));

/// The headings every table has; a table's other columns are its tool's own (`Line::column`).
const HEADINGS: [&str; 4] = ["type", "group", "name", "same_as"];

/// A table's line: one type.
#[derive(Debug)]
pub struct Line {
    /// the type, by its name hash (`h_xxxxxxxx` in the file)
    pub key: u32,
    /// the category its row is listed under
    pub group: &'static str,
    /// our name for it
    pub name: &'static str,
    /// the type whose row stands for this one, being the same thing; None for one with a row of its own
    pub same_as: Option<u32>,
    /// the table's other columns, each with its heading
    other: Vec<(&'static str, &'static str)>,
}

impl Line {
    /// The line's value in the column headed `heading`; "" where the table has none.
    pub fn column(&self, heading: &str) -> &'static str {
        self.other.iter().find(|c| c.0 == heading).map_or("", |c| c.1)
    }
}

/// A table, its lines in the order their rows come.
#[derive(Debug)]
pub struct Table {
    /// the lines, in the file's order
    pub lines: Vec<Line>,
    /// each type's line, by its place in `lines`
    by_key: HashMap<u32, usize>,
    /// the types merged into each type's row (`Line::same_as`), in the file's order
    merged: HashMap<u32, Vec<u32>>,
}

/// A type's hash as a table writes it, `h_` and eight hex digits.
fn hash_of(s: &str) -> Option<u32> {
    u32::from_str_radix(s.strip_prefix("h_").filter(|x| x.len() == 8)?, 16).ok()
}

impl Table {
    /// Reads a tab separated table: `#` lines and blank ones are passed over, the first other line is its
    /// headings, among them `type`, `group`, `name` and `same_as`, and each line after them is one type's, a
    /// cell for each heading (its empty last ones may be left out). An error names the line that is wrong: a
    /// heading missing, a line with more cells than headings, a hash that isn't `h_` and eight hex digits, a
    /// type listed twice.
    pub fn parse(text: &'static str) -> Result<Table, String> {
        let mut lines = text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#'));
        let headings: Vec<&str> = lines.next().ok_or("an empty table")?.1.split('\t').collect();
        let [type_at, group_at, name_at, same_at] = HEADINGS.map(|h| headings.iter().position(|&x| x == h));
        let (Some(type_at), Some(group_at), Some(name_at), Some(same_at)) = (type_at, group_at, name_at, same_at) else {
            return Err(format!("the headings lack one of {HEADINGS:?}"));
        };
        let mut table = Table { lines: vec![], by_key: HashMap::new(), merged: HashMap::new() };
        for (n, line) in lines {
            let at = |what: String| format!("line {}: {what}", n + 1);
            let mut cells: Vec<&'static str> = line.split('\t').collect();
            if cells.len() > headings.len() {
                return Err(at(format!("{} columns for {} headings", cells.len(), headings.len())));
            }
            // (the empty last cells left out read as empty: an editor that trims trailing tabs breaks nothing)
            cells.resize(headings.len(), "");
            let key = hash_of(cells[type_at]).ok_or_else(|| at(format!("no hash in {:?}", cells[type_at])))?;
            let same_as = match cells[same_at] {
                "" => None,
                s => Some(hash_of(s).ok_or_else(|| at(format!("no hash in {s:?}")))?),
            };
            let other = headings.iter().zip(&cells).filter(|c| !HEADINGS.contains(c.0)).map(|(&h, &v)| (h, v)).collect();
            if table.by_key.insert(key, table.lines.len()).is_some() {
                return Err(at(format!("h_{key:08x} is listed twice")));
            }
            if let Some(of) = same_as {
                table.merged.entry(of).or_default().push(key);
            }
            table.lines.push(Line { key, group: cells[group_at], name: cells[name_at], same_as, other });
        }
        Ok(table)
    }

    /// Type `key`'s line, None where the table has none.
    pub fn line(&self, key: u32) -> Option<&Line> {
        self.by_key.get(&key).map(|&i| &self.lines[i])
    }

    /// The types whose rows are merged into type `key`'s (`Line::same_as`), in the table's order.
    pub fn merged(&self, key: u32) -> &[u32] {
        self.merged.get(&key).map_or(&[], Vec::as_slice)
    }

    /// The rows of the things there are, `found` by their types: each line with a row of its own, in the
    /// table's order, with the things of its type and then those of the types merged into it; a line with
    /// nothing of either is left out.
    pub fn rows<T: Clone>(&self, found: &HashMap<u32, Vec<T>>) -> Vec<(&Line, Vec<T>)> {
        self.lines.iter().filter(|l| l.same_as.is_none()).filter_map(|l| {
            let things: Vec<T> = std::iter::once(l.key).chain(self.merged(l.key).iter().copied())
                .filter_map(|k| found.get(&k)).flatten().cloned().collect();
            (!things.is_empty()).then_some((l, things))
        }).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeSet, HashSet};

    /// A table of three groups' lines for the rows: h_00000001 has a row and takes h_00000002 (the same thing),
    /// h_00000003 has one, h_00000004 is nowhere. Its other column is `size`.
    const SMALL: &str = "# comment\ntype\tgroup\tname\tsame_as\tsize\n\nh_00000001\tWalls\tA wall\t\t3\n\
                         h_00000002\tWalls\tA wall, twin\th_00000001\t3\nh_00000004\tWalls\tNowhere\t\t2\n\
                         h_00000003\tRocks\tA rock\t\t9.5\n";

    /// A table reads its lines, its comments and blank lines passed over, a double's line naming the type whose
    /// row stands for it, its other columns by their headings.
    #[test]
    fn a_table_reads_its_lines() {
        let t = Table::parse(SMALL).unwrap();
        assert_eq!(t.lines.len(), 4);
        let l = t.line(2).unwrap();
        assert_eq!((l.group, l.name, l.same_as, l.column("size"), l.column("colour")), ("Walls", "A wall, twin", Some(1), "3", ""));
        assert_eq!((t.merged(1), t.merged(3), t.line(7).is_none()), (&[2u32][..], &[][..], true));
    }

    /// The rows come in the table's order, a line with its things and then its doubles' (in the table's order);
    /// a double has no row of its own, and a line with nothing to stand for is left out.
    #[test]
    fn a_row_for_each_thing_that_is_there() {
        let t = Table::parse(SMALL).unwrap();
        let found = HashMap::from([(3, vec![30]), (1, vec![10, 11]), (2, vec![20]), (99, vec![990])]);
        let rows: Vec<(u32, Vec<i32>)> = t.rows(&found).into_iter().map(|(l, v)| (l.key, v)).collect();
        assert_eq!(rows, [(1, vec![10, 11, 20]), (3, vec![30])]);
        // (a row whose own type isn't there stands by its double)
        let only = HashMap::from([(2, vec![20])]);
        assert_eq!(t.rows(&only).into_iter().map(|(l, v)| (l.name, v)).collect::<Vec<_>>(), [("A wall", vec![20])]);
    }

    /// A line may leave out its empty last cells, as an editor that trims trailing tabs leaves them.
    #[test]
    fn a_line_s_missing_last_cells_are_empty() {
        let t = Table::parse("type\tgroup\tname\tsame_as\tsize\nh_00000001\tWalls\tA wall\n").unwrap();
        let l = t.line(1).unwrap();
        assert_eq!((l.group, l.name, l.same_as, l.column("size")), ("Walls", "A wall", None, ""));
    }

    /// What a table mustn't be: no headings, a heading missing, a column too many, no hash, a type twice.
    #[test]
    fn a_wrong_table_says_which_line() {
        let says = |t: &'static str| Table::parse(t).unwrap_err();
        assert_eq!(says("# nothing\n"), "an empty table");
        assert!(says("type\tgroup\tname\nh_00000001\tA\tB\n").starts_with("the headings lack"));
        assert_eq!(says("type\tgroup\tname\tsame_as\nh_00000001\tA\tB\t\tx\n"), "line 2: 5 columns for 4 headings");
        assert_eq!(says("type\tgroup\tname\tsame_as\n0001\tA\tB\t\n"), "line 2: no hash in \"0001\"");
        assert_eq!(says("type\tgroup\tname\tsame_as\nh_00000001\tA\tB\tx\n"), "line 2: no hash in \"x\"");
        assert_eq!(says("type\tgroup\tname\tsame_as\nh_00000001\tA\tB\t\nh_00000001\tA\tC\t\n"), "line 3: h_00000001 is listed twice");
    }

    /// The scenery's table: 14 groups, each a block of the file; a name of its own for each row; a double
    /// merged into a row's type of the same group (no chain of doubles), with a row level and a double none.
    #[test]
    fn the_scenery_table_holds_together() {
        let t = &*SCENERY;
        let mut groups: Vec<&str> = t.lines.iter().map(|l| l.group).collect();
        groups.dedup();
        assert_eq!(groups.len(), groups.iter().collect::<HashSet<_>>().len(), "each group is one block: {groups:?}");
        assert_eq!(groups.len(), 14);
        assert_eq!(groups[0], "Doors and gates");
        let mut names = BTreeSet::new();
        for l in &t.lines {
            assert!(!l.name.is_empty() && !l.group.is_empty(), "h_{:08x}", l.key);
            assert!(l.column("size").parse::<f32>().is_ok_and(|s| s > 0.0), "h_{:08x}: {:?}", l.key, l.column("size"));
            match l.same_as {
                None => {
                    assert!(names.insert(l.name), "two rows called {:?}", l.name);
                    assert!(!l.column("row_level").is_empty(), "h_{:08x} has no row level", l.key);
                }
                Some(of) => {
                    let row = t.line(of).unwrap_or_else(|| panic!("h_{:08x} is the same as h_{of:08x}, which isn't listed", l.key));
                    assert_eq!((row.same_as, row.group), (None, l.group), "h_{:08x}", l.key);
                    assert!(l.column("row_level").is_empty(), "h_{:08x} is a double with a row level", l.key);
                }
            }
        }
        assert_eq!((t.lines.len(), names.len()), (785, 727));
    }
}
