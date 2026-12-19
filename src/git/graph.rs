//! A compact commit graph for the Git log, one column per line of history
//! (`git log --graph`, simplified): `●` is the commit, `│` a line that
//! goes on, and a merge opens a column for its other parent.

use git2::Oid;

/// The columns between commits: each holds the commit it waits for.
#[derive(Debug, Default)]
pub struct Lanes {
    lanes: Vec<Option<Oid>>,
}

impl Lanes {
    /// The graph cell of `commit` (with `parents`, first parent first), and
    /// the columns updated past it. Commits must come children first.
    pub fn row(&mut self, commit: Oid, parents: &[Oid]) -> String {
        let column = match self.lanes.iter().position(|l| *l == Some(commit)) {
            Some(column) => column,
            None => self.free_column(),
        };
        let mut cell: String = self
            .lanes
            .iter()
            .enumerate()
            .map(|(i, lane)| match (i == column, lane) {
                (true, _) => '●',
                (false, Some(_)) => '│',
                (false, None) => ' ',
            })
            .collect();
        // Other columns waiting for this commit end here (branches that
        // forked from it).
        for lane in self.lanes.iter_mut().skip(column + 1) {
            if *lane == Some(commit) {
                *lane = None;
            }
        }
        self.lanes[column] = parents.first().copied();
        for parent in parents.iter().skip(1) {
            if !self.lanes.contains(&Some(*parent)) {
                let free = self.free_column();
                self.lanes[free] = Some(*parent);
            }
        }
        while self.lanes.last() == Some(&None) {
            self.lanes.pop();
        }
        // Every cell of the log has the same width.
        let width = self.lanes.len().max(cell.chars().count());
        let pad = width - cell.chars().count();
        cell.extend(std::iter::repeat_n(' ', pad));
        cell
    }

    fn free_column(&mut self) -> usize {
        match self.lanes.iter().position(Option::is_none) {
            Some(free) => free,
            None => {
                self.lanes.push(None);
                self.lanes.len() - 1
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn oid(n: u8) -> Oid {
        Oid::from_bytes(&[n; 20]).unwrap()
    }

    /// m merges b into a straight line: m ← a ← root, m ← b ← root.
    #[test]
    fn a_merge_opens_a_column_until_its_branch_joins() {
        let mut lanes = Lanes::default();
        let rows = [
            lanes.row(oid(4), &[oid(2), oid(3)]),
            lanes.row(oid(3), &[oid(1)]),
            lanes.row(oid(2), &[oid(1)]),
            lanes.row(oid(1), &[]),
        ];
        assert_eq!(rows, ["● ", "│●", "●│", "●│"]);
    }

    #[test]
    fn a_straight_history_is_one_column() {
        let mut lanes = Lanes::default();
        assert_eq!(lanes.row(oid(2), &[oid(1)]), "●");
        assert_eq!(lanes.row(oid(1), &[]), "●");
    }
}
