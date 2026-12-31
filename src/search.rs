//! Which blocks Motherlode and Lumberjack's Wrath break. No game calls, so it is unit tested.
use std::collections::{HashSet, VecDeque};

pub type Pos = [i32; 3];

pub const VEIN_LIMIT: usize = 64;
pub const TREE_LIMIT: usize = 128;

fn neighbours([x, y, z]: Pos) -> impl Iterator<Item = Pos> {
    (-1..=1).flat_map(move |dx| {
        (-1..=1).flat_map(move |dy| {
            (-1..=1)
                .filter(move |&dz| (dx, dy, dz) != (0, 0, 0))
                .map(move |dz| [x + dx, y + dy, z + dz])
        })
    })
}

/// Connected blocks `matches` accepts, the origin first, at most `limit`.
fn flood(origin: Pos, limit: usize, matches: impl Fn(Pos) -> bool) -> Vec<Pos> {
    let mut found = vec![origin];
    let mut seen = HashSet::from([origin]);
    let mut queue = VecDeque::from([origin]);
    while let Some(at) = queue.pop_front() {
        for next in neighbours(at) {
            if found.len() == limit {
                return found;
            }
            if seen.insert(next) && matches(next) {
                found.push(next);
                queue.push_back(next);
            }
        }
    }
    found
}

pub fn vein(origin: Pos, same_ore: impl Fn(Pos) -> bool) -> Vec<Pos> {
    flood(origin, VEIN_LIMIT, same_ore)
}

/// The logs to fell, the origin first; None when this is not a natural tree.
/// Never goes below the cut. Natural leaves must touch a log, and no log may touch
/// something only a player builds.
pub fn tree(
    origin: Pos,
    same_log: impl Fn(Pos) -> bool,
    natural_leaves: impl Fn(Pos) -> bool,
    built: impl Fn(Pos) -> bool,
) -> Option<Vec<Pos>> {
    let logs = flood(origin, TREE_LIMIT, |p| p[1] >= origin[1] && same_log(p));
    let has_leaves = logs.iter().any(|&log| neighbours(log).any(&natural_leaves));
    let touches_build = logs.iter().any(|&log| neighbours(log).any(&built));
    (has_leaves && !touches_build).then_some(logs)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trunk() -> HashSet<Pos> {
        (0..5).map(|y| [0, y, 0]).collect()
    }

    #[test]
    fn natural_tree_is_felled() {
        let logs = trunk();
        let found = tree([0, 0, 0], |p| logs.contains(&p), |p| p == [1, 4, 0], |_| false);
        assert_eq!(found.map(|f| f.len()), Some(5));
    }

    #[test]
    fn logs_without_natural_leaves_are_kept() {
        let logs = trunk();
        assert!(tree([0, 0, 0], |p| logs.contains(&p), |_| false, |_| false).is_none());
    }

    #[test]
    fn a_tree_touching_a_house_is_kept() {
        let logs = trunk();
        let found = tree([0, 0, 0], |p| logs.contains(&p), |p| p == [1, 4, 0], |p| p == [-1, 0, 0]);
        assert!(found.is_none());
    }

    #[test]
    fn nothing_below_the_cut() {
        let logs = trunk();
        let found = tree([0, 2, 0], |p| logs.contains(&p), |p| p == [1, 4, 0], |_| false);
        assert_eq!(found.map(|f| f.len()), Some(3));
    }

    #[test]
    fn vein_is_capped() {
        assert_eq!(vein([0, 0, 0], |_| true).len(), VEIN_LIMIT);
    }
}

/// The axis (0 x, 1 y, 2 z) along which the eye is furthest from the block's centre:
/// the face being mined.
pub fn facing_axis(eye: [f64; 3], block: Pos) -> usize {
    let off = |i: usize| (eye[i] - f64::from(block[i]) - 0.5).abs();
    (0..3).max_by(|&a, &b| off(a).total_cmp(&off(b))).unwrap_or(1)
}

/// The square of `radius` around `origin`, flat across `axis`, the origin first.
pub fn square(origin: Pos, axis: usize, radius: i32, matches: impl Fn(Pos) -> bool) -> Vec<Pos> {
    let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
    let mut found = vec![origin];
    for i in -radius..=radius {
        for j in -radius..=radius {
            let mut pos = origin;
            pos[a] += i;
            pos[b] += j;
            if pos != origin && matches(pos) {
                found.push(pos);
            }
        }
    }
    found
}
