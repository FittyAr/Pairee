//! The items of the Attributes dialog the cursor moves over: the read-only
//! flag, then the permission check boxes (owner, group and others by read,
//! write and execute, then setuid, setgid and sticky), each a mode bit.

/// Rows of the dialog's items: the read-only flag, then the boxes.
pub const ROWS: usize = 5;

/// Row of the read-only flag.
pub const READONLY_ROW: usize = 0;

/// Mode bit of each box, by row (owner, group, others, special) and column.
const BITS: [[u32; 3]; 4] = [
    [0o400, 0o200, 0o100],
    [0o040, 0o020, 0o010],
    [0o004, 0o002, 0o001],
    [0o4000, 0o2000, 0o1000],
];

/// The focused item: a row, and a column within it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AttrFocus {
    pub row: usize,
    pub col: usize,
}

impl AttrFocus {
    pub fn new(row: usize, col: usize) -> Self {
        Self { row, col }
    }

    /// The mode bit of the focused box (`None` on the read-only flag).
    pub fn bit(self) -> Option<u32> {
        bit_at(self.row, self.col)
    }

    /// The next row up or down (wrapping), keeping the column where it can.
    /// `with_boxes` is false where the mode has no meaning (Windows).
    pub fn step_row(self, down: bool, with_boxes: bool) -> Self {
        let rows = if with_boxes { ROWS } else { 1 };
        let row = if down {
            (self.row + 1) % rows
        } else {
            (self.row + rows - 1) % rows
        };
        Self {
            row,
            col: self.col.min(columns(row) - 1),
        }
    }

    /// The next column left or right, stopping at the ends of the row.
    pub fn step_col(self, right: bool) -> Self {
        let last = columns(self.row) - 1;
        let col = if right {
            (self.col + 1).min(last)
        } else {
            self.col.saturating_sub(1)
        };
        Self { col, ..self }
    }

    /// The next item in reading order (Tab), wrapping.
    pub fn next(self, with_boxes: bool) -> Self {
        if self.col + 1 < columns(self.row) {
            Self::new(self.row, self.col + 1)
        } else {
            Self::new(self.step_row(true, with_boxes).row, 0)
        }
    }

    /// The previous item in reading order (Shift+Tab), wrapping.
    pub fn prev(self, with_boxes: bool) -> Self {
        if self.col > 0 {
            Self::new(self.row, self.col - 1)
        } else {
            let row = self.step_row(false, with_boxes).row;
            Self::new(row, columns(row) - 1)
        }
    }

    /// The arrow presses that take the focus from here to `to` (rows
    /// first, then columns), for a click on an item.
    pub fn path_to(self, to: Self) -> Vec<crossterm::event::KeyCode> {
        use crossterm::event::KeyCode;
        let vertical = if to.row >= self.row {
            vec![KeyCode::Down; to.row - self.row]
        } else {
            vec![KeyCode::Up; self.row - to.row]
        };
        let col = self.col.min(columns(to.row) - 1);
        let horizontal = if to.col >= col {
            vec![KeyCode::Right; to.col - col]
        } else {
            vec![KeyCode::Left; col - to.col]
        };
        vertical.into_iter().chain(horizontal).collect()
    }
}

/// Items in `row`.
pub fn columns(row: usize) -> usize {
    if row == READONLY_ROW { 1 } else { 3 }
}

/// The mode bit of the box at `row` / `col`.
pub fn bit_at(row: usize, col: usize) -> Option<u32> {
    BITS.get(row.checked_sub(1)?)?.get(col).copied()
}

/// The mode as the octal field shows it: three digits, four with a
/// special bit.
pub fn mode_text(mode: u32) -> String {
    if mode & 0o7000 == 0 {
        format!("{:03o}", mode & 0o777)
    } else {
        format!("{:04o}", mode & 0o7777)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyCode;

    #[test]
    fn every_box_is_one_mode_bit() {
        let mut all = 0;
        for row in 1..ROWS {
            for col in 0..3 {
                let bit = bit_at(row, col).unwrap();
                assert_eq!(all & bit, 0);
                all |= bit;
            }
        }
        assert_eq!(all, 0o7777);
        assert_eq!(bit_at(READONLY_ROW, 0), None);
        assert_eq!(mode_text(0o644), "644");
        assert_eq!(mode_text(0o4755), "4755");
    }

    #[test]
    fn the_focus_moves_by_rows_and_columns() {
        let focus = AttrFocus::default();
        assert_eq!(focus.step_row(true, true), AttrFocus::new(1, 0));
        assert_eq!(focus.step_row(false, true), AttrFocus::new(4, 0));
        assert_eq!(focus.step_row(true, false), focus, "no boxes on Windows");
        let owner_x = AttrFocus::new(1, 2);
        assert_eq!(owner_x.step_col(true), owner_x);
        assert_eq!(owner_x.step_row(false, true), AttrFocus::new(0, 0));
        assert_eq!(owner_x.next(true), AttrFocus::new(2, 0));
        assert_eq!(AttrFocus::new(1, 0).prev(true), AttrFocus::new(0, 0));
        assert_eq!(AttrFocus::new(0, 0).prev(true), AttrFocus::new(4, 2));
    }

    #[test]
    fn a_path_reaches_any_item() {
        let from = AttrFocus::new(3, 2);
        for row in 0..ROWS {
            for col in 0..columns(row) {
                let to = AttrFocus::new(row, col);
                let mut at = from;
                for key in from.path_to(to) {
                    at = match key {
                        KeyCode::Down => at.step_row(true, true),
                        KeyCode::Up => at.step_row(false, true),
                        KeyCode::Right => at.step_col(true),
                        _ => at.step_col(false),
                    };
                }
                assert_eq!(at, to);
            }
        }
    }
}
