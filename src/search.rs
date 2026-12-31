//! Which blocks Motherlode and Lumberjack's Wrath break. No game calls, so it is unit tested.
use std::collections::{HashSet, VecDeque};

pub type Pos = [i32; 3];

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

pub fn vein(origin: Pos, limit: usize, same_ore: impl Fn(Pos) -> bool) -> Vec<Pos> {
    flood(origin, limit, same_ore)
}

/// The logs to fell, the origin first; None when this is not a natural tree.
/// Never goes below the cut. Natural leaves must touch a log, and no log may touch
/// something only a player builds.
pub fn tree(
    origin: Pos,
    limit: usize,
    same_log: impl Fn(Pos) -> bool,
    natural_leaves: impl Fn(Pos) -> bool,
    built: impl Fn(Pos) -> bool,
) -> Option<Vec<Pos>> {
    let logs = flood(origin, limit, |p| p[1] >= origin[1] && same_log(p));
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
        let found = tree([0, 0, 0], 128, |p| logs.contains(&p), |p| p == [1, 4, 0], |_| false);
        assert_eq!(found.map(|f| f.len()), Some(5));
    }

    #[test]
    fn logs_without_natural_leaves_are_kept() {
        let logs = trunk();
        assert!(tree([0, 0, 0], 128, |p| logs.contains(&p), |_| false, |_| false).is_none());
    }

    #[test]
    fn a_tree_touching_a_house_is_kept() {
        let logs = trunk();
        let found = tree([0, 0, 0], 128, |p| logs.contains(&p), |p| p == [1, 4, 0], |p| p == [-1, 0, 0]);
        assert!(found.is_none());
    }

    #[test]
    fn nothing_below_the_cut() {
        let logs = trunk();
        let found = tree([0, 2, 0], 128, |p| logs.contains(&p), |p| p == [1, 4, 0], |_| false);
        assert_eq!(found.map(|f| f.len()), Some(3));
    }

    #[test]
    fn leaves_of_a_neighbouring_tree_are_left() {
        // A row of leaves from our log at x=0 towards another log at x=5.
        let distance = |p: Pos| {
            (p[1] == 0 && p[2] == 0 && (1..5).contains(&p[0])).then(|| p[0].min(5 - p[0]) as u32)
        };
        assert_eq!(foliage(&[[0, 0, 0]], distance), vec![[1, 0, 0], [2, 0, 0]]);
    }

    #[test]
    fn roots_under_the_trunk_are_taken() {
        let found = roots(&[[0, 0, 0]], [0, 0, 0], |p| p[0] == 0 && p[2] == 0 && p[1] < 0 && p[1] > -4);
        assert_eq!(found.len(), 3);
    }

    #[test]
    fn vein_is_capped() {
        assert_eq!(vein([0, 0, 0], 64, |_| true).len(), 64);
    }
}

pub const FOLIAGE_LIMIT: usize = 768;

/// The felled tree's own leaves. `distance` is a natural leaf's steps to its nearest log, None
/// for anything else. A leaf closer to some other log than to these belongs to another tree.
pub fn foliage(logs: &[Pos], distance: impl Fn(Pos) -> Option<u32>) -> Vec<Pos> {
    let mut found = Vec::new();
    let mut seen: HashSet<Pos> = logs.iter().copied().collect();
    let mut edge: Vec<Pos> = logs.to_vec();
    // Vanilla leaves reach at most 6 blocks from a log.
    for depth in 1..=6 {
        let mut next = Vec::new();
        for [x, y, z] in edge {
            let around = [
                [x + 1, y, z], [x - 1, y, z], [x, y + 1, z],
                [x, y - 1, z], [x, y, z + 1], [x, y, z - 1],
            ];
            for pos in around {
                if found.len() < FOLIAGE_LIMIT
                    && seen.insert(pos)
                    && distance(pos).is_some_and(|d| d >= depth)
                {
                    found.push(pos);
                    next.push(pos);
                }
            }
        }
        edge = next;
    }
    found
}

/// Roots hanging under and around a trunk, kept close so a neighbour's are left.
pub fn roots(logs: &[Pos], origin: Pos, is_root: impl Fn(Pos) -> bool) -> Vec<Pos> {
    let near = |p: Pos| (p[0] - origin[0]).abs() <= 5 && (p[2] - origin[2]).abs() <= 5;
    let mut found = Vec::new();
    let mut seen: HashSet<Pos> = logs.iter().copied().collect();
    let mut queue: VecDeque<Pos> = logs.iter().copied().collect();
    while let Some(at) = queue.pop_front() {
        for pos in neighbours(at) {
            if found.len() < FOLIAGE_LIMIT && near(pos) && seen.insert(pos) && is_root(pos) {
                found.push(pos);
                queue.push_back(pos);
            }
        }
    }
    found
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
