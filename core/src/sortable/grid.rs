//! The 2D arithmetic of a sortable CSS grid: which row an item is in, which cell a held item is
//! over, where every other item slides to, and which cell an arrow key leads to.
//!
//! Everything is a function of the items' *measured* boxes, never of a column count: a grid that
//! wraps (`repeat(auto-fill, minmax(15rem, 1fr))`) has no fixed number of columns, and the same
//! list shown in a narrower container has a different one. The list's order is the reading order
//! of its items — the DOM order — and a move is the same [`SortableMove`](super::SortableMove)
//! as in one dimension, so the caller's `apply_move` is unchanged.
//!
//! The slots of a list are the boxes it had at the pick-up: an item at index `i` stands in slot
//! `i`, and a preview puts the item that will be at index `i` into slot `i`'s place. Boxes are
//! positions in the list's own layout (`offsetLeft`/`offsetTop`), which a transform does not
//! change, so they can be compared against while everything is sliding.

use super::collapsed_order;

/// A box in the list's own layout: where an item's top-left corner is and how large it is.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn right(&self) -> f64 {
        self.x + self.width
    }

    pub fn bottom(&self) -> f64 {
        self.y + self.height
    }

    pub fn center(&self) -> (f64, f64) {
        (self.x + self.width / 2.0, self.y + self.height / 2.0)
    }

    /// Whether `point` is inside, counting the top and left edges and not the bottom and right —
    /// so cells that touch never both claim a point on the line between them.
    pub fn contains(&self, point: (f64, f64)) -> bool {
        point.0 >= self.x && point.0 < self.right() && point.1 >= self.y && point.1 < self.bottom()
    }
}

/// The four ways an arrow key can lead from one cell to another.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GridDirection {
    Left,
    Right,
    Up,
    Down,
}

/// The visual rows of a list: the indices of `rects`, in order, split wherever the next item
/// starts below the room the current row has.
///
/// An item joins the row it follows when it starts above the *shortest* bottom in that row, which
/// is what keeps rows apart whatever the items' heights: the next row always starts below the
/// bottom of every item in this one, so it is below the shortest too, while an item that is merely
/// shorter, or sits lower in its row because the row centres or ends its items, still starts
/// above it. An item that spans several rows belongs to the row it starts in.
///
/// The indices stay in list order; a row is never reordered by its horizontal position.
pub fn grid_rows(rects: &[Rect]) -> Vec<Vec<usize>> {
    let mut rows: Vec<Vec<usize>> = Vec::new();
    let mut top = 0.0_f64;
    let mut bottom = 0.0_f64;

    for (index, rect) in rects.iter().enumerate() {
        let joins = !rows.is_empty() && rect.y < bottom.max(top + 1.0);
        if joins {
            top = top.min(rect.y);
            bottom = bottom.min(rect.bottom());
            if let Some(row) = rows.last_mut() {
                row.push(index);
            }
        } else {
            top = rect.y;
            bottom = rect.bottom();
            rows.push(vec![index]);
        }
    }

    rows
}

/// The cell `point` is over: the one that contains it, or when it is over none (a gap, the
/// margin, past the end) the cell in the row it is level with that is nearest across.
///
/// A point below the grid is level with the last row and one above it with the first, whatever
/// the distance, so letting go far past the end is the end, and the vacant corner of a short last
/// row is that row's last cell. A point in the gap between two rows is level with the nearer one.
/// `None` only for an empty list. Ties go to the earlier index.
pub fn grid_slot_at(rects: &[Rect], point: (f64, f64)) -> Option<usize> {
    if rects.is_empty() {
        return None;
    }
    if let Some(index) = rects.iter().position(|rect| rect.contains(point)) {
        return Some(index);
    }

    let rows = grid_rows(rects);
    let last = rows.len() - 1;
    let level = |at: usize| {
        let row = &rows[at];
        let top = if at == 0 {
            f64::NEG_INFINITY
        } else {
            row.iter()
                .map(|&i| rects[i].y)
                .fold(f64::INFINITY, f64::min)
        };
        let bottom = if at == last {
            f64::INFINITY
        } else {
            row.iter()
                .map(|&i| rects[i].bottom())
                .fold(f64::NEG_INFINITY, f64::max)
        };
        (top - point.1).max(point.1 - bottom).max(0.0)
    };

    let mut row = 0;
    for at in 1..rows.len() {
        if level(at) < level(row) {
            row = at;
        }
    }

    let across = |index: usize| {
        let rect = &rects[index];
        (rect.x - point.0).max(point.0 - rect.right()).max(0.0)
    };
    let mut best = rows[row][0];
    for &index in &rows[row][1..] {
        if across(index) < across(best) {
            best = index;
        }
    }
    Some(best)
}

/// Where a held block would land: the cell the held middle is over, as the `to` of a
/// [`SortableMove`](super::SortableMove) — an index into the list once the `moved` items have left
/// it, so no further than `rects.len() - moved.len()`.
///
/// `rects` are every item's box at the pick-up, `moved` the indices in hand. Original boxes,
/// deliberately, as in [`drop_index`](super::drop_index): items that have slid out of the way and
/// are then measured where they slid to would decide the drop was somewhere else, and slide back.
/// The held middle is the held item's own middle plus how far the pointer has carried it, so a
/// block let go without moving is dropped where it was picked up.
pub fn grid_drop_index(rects: &[Rect], moved: &[usize], held_center: (f64, f64)) -> usize {
    let held = moved.iter().filter(|&&index| index < rects.len()).count();
    let last = rects.len() - held;
    grid_slot_at(rects, held_center).map_or(0, |slot| slot.min(last))
}

/// How far each item has to slide, in x and y, to show the block at `moved` landing at `to`.
///
/// The slots stay the slots the list had: the item that will be at index `i` is put into slot
/// `i`'s box, so an item that moves forward past the end of a row wraps to the start of the next,
/// and the other way. An item that is itself moving gets the offset to its place in the block; a
/// caller that has it riding the pointer ignores that. `moved` is ascending, and `to` counts the
/// list without the block.
pub fn grid_preview_offsets(rects: &[Rect], moved: &[usize], to: usize) -> Vec<(f64, f64)> {
    let count = rects.len();
    let mut order: Vec<usize> = (0..count).filter(|index| !moved.contains(index)).collect();
    let at = to.min(order.len());
    order.splice(at..at, moved.iter().copied().filter(|&index| index < count));

    slide_into_slots(rects, &order)
}

/// [`grid_preview_offsets`] for a block collapsed into one pile: the items that stay, with
/// `anchor` standing in for the whole block at `to` (counted in the list without the block), close
/// up into the first slots of the list. The other members of the block are not shown and get
/// `(0.0, 0.0)`. A block of one is exactly [`grid_preview_offsets`].
pub fn grid_collapsed_preview_offsets(
    rects: &[Rect],
    moved: &[usize],
    anchor: usize,
    to: usize,
) -> Vec<(f64, f64)> {
    let order = collapsed_order(rects.len(), moved, anchor, to);
    slide_into_slots(rects, &order)
}

fn slide_into_slots(rects: &[Rect], order: &[usize]) -> Vec<(f64, f64)> {
    let mut offsets = vec![(0.0, 0.0); rects.len()];
    for (slot, &index) in order.iter().enumerate() {
        offsets[index] = (
            rects[slot].x - rects[index].x,
            rects[slot].y - rects[index].y,
        );
    }
    offsets
}

/// Where an arrow key leads from the cell at `index`, or `None` when it leads nowhere.
///
/// Left and Right are one step back and forward in the list, which crosses a row's end into the
/// next row — the list is a sequence that happens to wrap. Up and Down go to the row above or
/// below, to the cell in it whose middle is nearest to this cell's middle across, so the column is
/// kept as well as an uneven grid allows and a shorter last row is entered at its end.
pub fn grid_neighbor(rects: &[Rect], index: usize, direction: GridDirection) -> Option<usize> {
    if index >= rects.len() {
        return None;
    }

    match direction {
        GridDirection::Left => index.checked_sub(1),
        GridDirection::Right => (index + 1 < rects.len()).then_some(index + 1),
        GridDirection::Up | GridDirection::Down => {
            let rows = grid_rows(rects);
            let row = rows.iter().position(|row| row.contains(&index))?;
            let target = match direction {
                GridDirection::Up => row.checked_sub(1)?,
                _ => (row + 1 < rows.len()).then_some(row + 1)?,
            };
            let across = rects[index].center().0;
            let mut best: Option<(usize, f64)> = None;
            for &candidate in &rows[target] {
                let gap = (rects[candidate].center().0 - across).abs();
                if best.is_none_or(|(_, nearest)| gap < nearest) {
                    best = Some((candidate, gap));
                }
            }
            best.map(|(candidate, _)| candidate)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sortable::{is_noop, move_block};

    /// `count` cells of `w` by `h` in rows of `cols`, `gap` apart.
    fn lattice(count: usize, cols: usize, w: f64, h: f64, gap: f64) -> Vec<Rect> {
        (0..count)
            .map(|i| {
                Rect::new(
                    (i % cols) as f64 * (w + gap),
                    (i / cols) as f64 * (h + gap),
                    w,
                    h,
                )
            })
            .collect()
    }

    fn rows_of(rects: &[Rect]) -> Vec<Vec<usize>> {
        grid_rows(rects)
    }

    #[test]
    fn rect_edges_and_containment() {
        let r = Rect::new(10.0, 20.0, 30.0, 40.0);
        assert_eq!((r.right(), r.bottom()), (40.0, 60.0));
        assert_eq!(r.center(), (25.0, 40.0));
        assert!(r.contains((10.0, 20.0)));
        assert!(r.contains((39.9, 59.9)));
        assert!(!r.contains((40.0, 30.0)));
        assert!(!r.contains((20.0, 60.0)));
        assert!(!r.contains((9.9, 30.0)));
    }

    #[test]
    fn rows_of_a_wrapped_grid_with_a_short_last_row() {
        let rects = lattice(7, 3, 100.0, 50.0, 10.0);
        assert_eq!(rows_of(&rects), [vec![0, 1, 2], vec![3, 4, 5], vec![6]]);
    }

    #[test]
    fn a_single_column_is_a_row_per_item() {
        let rects = lattice(4, 1, 100.0, 50.0, 10.0);
        assert_eq!(rows_of(&rects), [vec![0], vec![1], vec![2], vec![3]]);
    }

    #[test]
    fn a_single_row_is_one_row() {
        let rects = lattice(5, 5, 100.0, 50.0, 10.0);
        assert_eq!(rows_of(&rects), [vec![0, 1, 2, 3, 4]]);
    }

    #[test]
    fn nothing_has_no_rows_and_one_item_has_one() {
        assert!(rows_of(&[]).is_empty());
        assert_eq!(rows_of(&[Rect::new(0.0, 0.0, 10.0, 10.0)]), [vec![0]]);
    }

    #[test]
    fn rows_touching_with_no_gap_are_still_rows() {
        let rects = lattice(6, 3, 100.0, 50.0, 0.0);
        assert_eq!(rows_of(&rects), [vec![0, 1, 2], vec![3, 4, 5]]);
    }

    #[test]
    fn items_of_uneven_heights_stay_in_their_own_rows() {
        let rects = [
            Rect::new(0.0, 0.0, 100.0, 80.0),
            Rect::new(110.0, 0.0, 100.0, 40.0),
            Rect::new(220.0, 0.0, 100.0, 60.0),
            Rect::new(0.0, 90.0, 100.0, 40.0),
            Rect::new(110.0, 90.0, 100.0, 70.0),
        ];
        assert_eq!(rows_of(&rects), [vec![0, 1, 2], vec![3, 4]]);
    }

    #[test]
    fn a_row_that_centres_its_items_is_still_one_row() {
        let rects = [
            Rect::new(0.0, 0.0, 100.0, 100.0),
            Rect::new(110.0, 30.0, 100.0, 40.0),
            Rect::new(220.0, 10.0, 100.0, 80.0),
            Rect::new(0.0, 110.0, 100.0, 50.0),
        ];
        assert_eq!(rows_of(&rects), [vec![0, 1, 2], vec![3]]);
    }

    #[test]
    fn a_row_that_ends_its_items_is_still_one_row() {
        let rects = [
            Rect::new(0.0, 70.0, 100.0, 30.0),
            Rect::new(110.0, 0.0, 100.0, 100.0),
            Rect::new(0.0, 110.0, 100.0, 30.0),
        ];
        assert_eq!(rows_of(&rects), [vec![0, 1], vec![2]]);
    }

    #[test]
    fn a_tall_item_belongs_to_the_row_it_starts_in() {
        let rects = [
            Rect::new(0.0, 0.0, 100.0, 210.0),
            Rect::new(110.0, 0.0, 100.0, 100.0),
            Rect::new(110.0, 110.0, 100.0, 100.0),
        ];
        assert_eq!(rows_of(&rects), [vec![0, 1], vec![2]]);
    }

    #[test]
    fn fractional_layout_does_not_split_a_row() {
        let rects = [
            Rect::new(0.0, 0.4, 100.0, 50.0),
            Rect::new(110.0, 0.0, 100.0, 50.0),
            Rect::new(220.0, 0.3, 100.0, 50.0),
        ];
        assert_eq!(rows_of(&rects), [vec![0, 1, 2]]);
    }

    #[test]
    fn a_point_inside_a_cell_is_that_cell() {
        let rects = lattice(7, 3, 100.0, 50.0, 10.0);
        for (index, rect) in rects.iter().enumerate() {
            assert_eq!(grid_slot_at(&rects, rect.center()), Some(index));
            assert_eq!(grid_slot_at(&rects, (rect.x, rect.y)), Some(index));
        }
        assert_eq!(grid_slot_at(&[], (0.0, 0.0)), None);
    }

    #[test]
    fn a_point_in_a_gap_is_the_nearest_cell() {
        let rects = lattice(6, 3, 100.0, 50.0, 10.0);
        assert_eq!(grid_slot_at(&rects, (104.0, 25.0)), Some(0));
        assert_eq!(grid_slot_at(&rects, (106.0, 25.0)), Some(1));
        assert_eq!(grid_slot_at(&rects, (50.0, 54.0)), Some(0));
        assert_eq!(grid_slot_at(&rects, (50.0, 56.0)), Some(3));
    }

    #[test]
    fn a_point_outside_the_grid_is_the_nearest_edge_cell() {
        let rects = lattice(6, 3, 100.0, 50.0, 10.0);
        assert_eq!(grid_slot_at(&rects, (-500.0, -500.0)), Some(0));
        assert_eq!(grid_slot_at(&rects, (500.0, -500.0)), Some(2));
        assert_eq!(grid_slot_at(&rects, (-500.0, 500.0)), Some(3));
        assert_eq!(grid_slot_at(&rects, (500.0, 500.0)), Some(5));
        assert_eq!(grid_slot_at(&rects, (120.0, 500.0)), Some(4));
    }

    #[test]
    fn the_empty_corner_of_a_short_last_row_is_a_neighbouring_cell() {
        let rects = lattice(5, 3, 100.0, 50.0, 10.0);
        let corner = (250.0, 85.0);
        assert!(rects.iter().all(|r| !r.contains(corner)));
        assert_eq!(grid_slot_at(&rects, corner), Some(4));
    }

    #[test]
    fn a_point_beyond_the_end_of_a_row_is_that_rows_last_cell() {
        let rects = lattice(9, 3, 100.0, 50.0, 10.0);
        assert_eq!(grid_slot_at(&rects, (900.0, 85.0)), Some(5));
        assert_eq!(grid_slot_at(&rects, (-40.0, 85.0)), Some(3));
        assert_eq!(grid_slot_at(&rects, (900.0, 25.0)), Some(2));
    }

    #[test]
    fn a_point_between_rows_is_level_with_the_nearer_one() {
        let rects = lattice(9, 3, 100.0, 50.0, 10.0);
        assert_eq!(grid_slot_at(&rects, (160.0, 52.0)), Some(1));
        assert_eq!(grid_slot_at(&rects, (160.0, 58.0)), Some(4));
        assert_eq!(grid_slot_at(&rects, (160.0, 112.0)), Some(4));
        assert_eq!(grid_slot_at(&rects, (160.0, 118.0)), Some(7));
    }

    #[test]
    fn the_space_under_a_short_cell_in_its_row_is_that_cell() {
        let rects = [
            Rect::new(0.0, 0.0, 100.0, 100.0),
            Rect::new(110.0, 0.0, 100.0, 40.0),
            Rect::new(0.0, 110.0, 100.0, 40.0),
        ];
        assert_eq!(grid_slot_at(&rects, (160.0, 70.0)), Some(1));
    }

    #[test]
    fn a_tie_goes_to_the_earlier_cell() {
        let rects = lattice(2, 2, 100.0, 50.0, 10.0);
        assert_eq!(grid_slot_at(&rects, (105.0, 25.0)), Some(0));
    }

    #[test]
    fn a_gap_is_split_by_the_edges_not_the_middles() {
        let rects = [
            Rect::new(0.0, 0.0, 300.0, 100.0),
            Rect::new(310.0, 0.0, 20.0, 100.0),
        ];
        assert_eq!(grid_slot_at(&rects, (295.0, 50.0)), Some(0));
        assert_eq!(grid_slot_at(&rects, (304.0, 50.0)), Some(0));
        assert_eq!(grid_slot_at(&rects, (307.0, 50.0)), Some(1));
    }

    #[test]
    fn a_held_item_over_its_own_cell_is_dropped_there() {
        let rects = lattice(7, 3, 100.0, 50.0, 10.0);
        for held in 0..7 {
            assert_eq!(grid_drop_index(&rects, &[held], rects[held].center()), held);
        }
    }

    #[test]
    fn a_drop_follows_the_cell_across_a_wrapped_row() {
        let rects = lattice(9, 3, 100.0, 50.0, 10.0);
        assert_eq!(grid_drop_index(&rects, &[0], rects[8].center()), 8);
        assert_eq!(grid_drop_index(&rects, &[8], rects[0].center()), 0);
        assert_eq!(grid_drop_index(&rects, &[4], rects[2].center()), 2);
        assert_eq!(grid_drop_index(&rects, &[4], rects[6].center()), 6);
    }

    #[test]
    fn a_drop_past_the_end_is_the_end() {
        let rects = lattice(5, 3, 100.0, 50.0, 10.0);
        assert_eq!(grid_drop_index(&rects, &[0], (900.0, 900.0)), 4);
        assert_eq!(grid_drop_index(&rects, &[3], (-900.0, -900.0)), 0);
    }

    #[test]
    fn a_block_is_dropped_no_later_than_the_list_without_it_allows() {
        let rects = lattice(8, 4, 100.0, 50.0, 10.0);
        for (moved, last) in [(vec![1], 7), (vec![1, 5], 6), (vec![0, 3, 6], 5)] {
            assert_eq!(grid_drop_index(&rects, &moved, rects[7].center()), last);
            assert_eq!(grid_drop_index(&rects, &moved, (900.0, 900.0)), last);
            assert_eq!(grid_drop_index(&rects, &moved, (-900.0, -900.0)), 0);
        }
    }

    #[test]
    fn a_block_over_a_cell_in_range_is_dropped_at_that_cell() {
        let rects = lattice(8, 4, 100.0, 50.0, 10.0);
        let moved = [1, 5];
        for slot in 0..=6 {
            assert_eq!(grid_drop_index(&rects, &moved, rects[slot].center()), slot);
        }
    }

    #[test]
    fn a_drop_in_a_single_column_or_row_is_the_one_dimensional_one() {
        let column = lattice(5, 1, 100.0, 50.0, 10.0);
        let row = lattice(5, 5, 100.0, 50.0, 10.0);
        for held in 0..5 {
            for at in 0..5 {
                assert_eq!(grid_drop_index(&column, &[held], column[at].center()), at);
                assert_eq!(grid_drop_index(&row, &[held], row[at].center()), at);
            }
        }
    }

    #[test]
    fn a_drop_with_nothing_to_drop_on_is_zero() {
        assert_eq!(grid_drop_index(&[], &[0], (10.0, 10.0)), 0);
        assert_eq!(grid_drop_index(&[], &[], (10.0, 10.0)), 0);
    }

    #[test]
    fn an_item_moving_forward_slides_the_ones_it_passes_back_one_cell() {
        let rects = lattice(6, 3, 100.0, 50.0, 10.0);
        let offsets = grid_preview_offsets(&rects, &[1], 4);
        assert_eq!(offsets[0], (0.0, 0.0));
        assert_eq!(offsets[2], (-110.0, 0.0));
        assert_eq!(offsets[3], (220.0, -60.0));
        assert_eq!(offsets[4], (-110.0, 0.0));
        assert_eq!(offsets[5], (0.0, 0.0));
        assert_eq!(offsets[1], (0.0, 60.0));
    }

    #[test]
    fn an_item_that_wraps_a_row_slides_to_the_other_end_of_the_next() {
        let rects = lattice(6, 3, 100.0, 50.0, 10.0);
        let offsets = grid_preview_offsets(&rects, &[0], 3);
        assert_eq!(offsets[1], (-110.0, 0.0));
        assert_eq!(offsets[2], (-110.0, 0.0));
        assert_eq!(offsets[3], (220.0, -60.0));
        assert_eq!(offsets[0], (0.0, 60.0));
        assert_eq!(offsets[4], (0.0, 0.0));

        let offsets = grid_preview_offsets(&rects, &[2], 3);
        assert_eq!(offsets[3], (220.0, -60.0));
        assert_eq!(offsets[0], (0.0, 0.0));
    }

    #[test]
    fn an_item_moving_back_across_a_row_slides_the_others_forward() {
        let rects = lattice(6, 3, 100.0, 50.0, 10.0);
        let offsets = grid_preview_offsets(&rects, &[5], 1);
        assert_eq!(offsets[0], (0.0, 0.0));
        assert_eq!(offsets[1], (110.0, 0.0));
        assert_eq!(offsets[2], (-220.0, 60.0));
        assert_eq!(offsets[3], (110.0, 0.0));
        assert_eq!(offsets[4], (110.0, 0.0));
        assert_eq!(offsets[5], (-110.0, -60.0));
    }

    #[test]
    fn a_noop_slides_nothing() {
        let rects = lattice(7, 3, 100.0, 50.0, 10.0);
        for held in 0..7 {
            assert_eq!(
                grid_preview_offsets(&rects, &[held], held),
                vec![(0.0, 0.0); 7]
            );
        }
        assert_eq!(
            grid_preview_offsets(&rects, &[2, 3, 4], 2),
            vec![(0.0, 0.0); 7]
        );
    }

    #[test]
    fn a_noop_by_is_noop_is_a_noop_by_offsets() {
        let rects = lattice(6, 3, 100.0, 50.0, 10.0);
        for moved in [vec![0usize], vec![4], vec![1, 2], vec![0, 2], vec![3, 4, 5]] {
            for to in 0..=(6 - moved.len()) {
                let offsets = grid_preview_offsets(&rects, &moved, to);
                let still = offsets.iter().all(|&o| o == (0.0, 0.0));
                assert_eq!(is_noop(&moved, to), still, "{moved:?} to {to}");
            }
        }
    }

    #[test]
    fn what_the_preview_shows_is_what_the_move_applies() {
        let rects = lattice(10, 4, 100.0, 50.0, 10.0);
        for moved in [
            vec![0usize],
            vec![9],
            vec![3],
            vec![4],
            vec![1, 2],
            vec![0, 5, 9],
            vec![2, 3, 4, 5],
        ] {
            for to in 0..=(10 - moved.len()) {
                let offsets = grid_preview_offsets(&rects, &moved, to);
                let mut applied: Vec<usize> = (0..10).collect();
                move_block(&mut applied, &moved, to);

                let mut shown: Vec<(usize, usize)> = (0..10)
                    .map(|index| {
                        let x = rects[index].x + offsets[index].0;
                        let y = rects[index].y + offsets[index].1;
                        let slot = rects
                            .iter()
                            .position(|r| (r.x, r.y) == (x, y))
                            .expect("every item lands in a slot");
                        (slot, index)
                    })
                    .collect();
                shown.sort_unstable();
                let shown: Vec<usize> = shown.into_iter().map(|(_, index)| index).collect();
                assert_eq!(shown, applied, "{moved:?} to {to}");
            }
        }
    }

    #[test]
    fn every_slot_is_taken_by_exactly_one_item() {
        let rects = lattice(10, 4, 100.0, 50.0, 10.0);
        for moved in [vec![2usize], vec![0, 1], vec![3, 7, 8]] {
            for to in 0..=(10 - moved.len()) {
                let offsets = grid_preview_offsets(&rects, &moved, to);
                let mut places: Vec<(i64, i64)> = (0..10)
                    .map(|i| {
                        (
                            (rects[i].x + offsets[i].0) as i64,
                            (rects[i].y + offsets[i].1) as i64,
                        )
                    })
                    .collect();
                places.sort_unstable();
                places.dedup();
                assert_eq!(places.len(), 10);
            }
        }
    }

    #[test]
    fn uneven_cells_keep_the_slots_they_had() {
        let rects = [
            Rect::new(0.0, 0.0, 100.0, 40.0),
            Rect::new(110.0, 0.0, 200.0, 40.0),
            Rect::new(0.0, 50.0, 150.0, 60.0),
            Rect::new(160.0, 50.0, 80.0, 60.0),
        ];
        let offsets = grid_preview_offsets(&rects, &[0], 2);
        assert_eq!(offsets[1], (-110.0, 0.0));
        assert_eq!(offsets[2], (110.0, -50.0));
        assert_eq!(offsets[0], (0.0, 50.0));
        assert_eq!(offsets[3], (0.0, 0.0));
    }

    #[test]
    fn a_single_row_slides_like_a_horizontal_list() {
        let rects = lattice(5, 5, 100.0, 50.0, 10.0);
        let offsets = grid_preview_offsets(&rects, &[0], 3);
        assert_eq!(
            offsets,
            [
                (330.0, 0.0),
                (-110.0, 0.0),
                (-110.0, 0.0),
                (-110.0, 0.0),
                (0.0, 0.0)
            ]
        );
    }

    #[test]
    fn a_single_column_slides_like_a_vertical_list() {
        let rects = lattice(4, 1, 100.0, 50.0, 10.0);
        let offsets = grid_preview_offsets(&rects, &[3], 0);
        assert_eq!(
            offsets,
            [(0.0, 60.0), (0.0, 60.0), (0.0, 60.0), (0.0, -180.0)]
        );
    }

    #[test]
    fn the_preview_of_an_empty_or_out_of_range_list_does_not_panic() {
        assert!(grid_preview_offsets(&[], &[0], 3).is_empty());
        let rects = lattice(3, 3, 10.0, 10.0, 0.0);
        assert_eq!(grid_preview_offsets(&rects, &[9], 1).len(), 3);
        assert_eq!(grid_preview_offsets(&rects, &[0], 99).len(), 3);
    }

    #[test]
    fn a_block_collapses_into_the_first_slots() {
        let rects = lattice(6, 3, 100.0, 50.0, 10.0);
        let offsets = grid_collapsed_preview_offsets(&rects, &[1, 3], 3, 2);
        assert_eq!(offsets[0], (0.0, 0.0));
        assert_eq!(offsets[1], (0.0, 0.0));
        assert_eq!(offsets[2], (-110.0, 0.0));
        assert_eq!(offsets[3], (220.0, -60.0));
        assert_eq!(offsets[4], (-110.0, 0.0));
        assert_eq!(offsets[5], (-110.0, 0.0));
    }

    #[test]
    fn a_collapsed_block_leaves_one_slot_and_no_other_gap() {
        let rects = lattice(8, 3, 100.0, 50.0, 10.0);
        for (moved, anchor) in [
            (vec![0usize], 0usize),
            (vec![1, 2], 2),
            (vec![1, 4, 6], 4),
            (vec![0, 7], 7),
            (vec![2, 3, 4, 5], 3),
        ] {
            for to in 0..=(8 - moved.len()) {
                let offsets = grid_collapsed_preview_offsets(&rects, &moved, anchor, to);
                let shown = 8 - moved.len() + 1;
                let mut places: Vec<usize> = (0..8)
                    .filter(|i| *i == anchor || !moved.contains(i))
                    .map(|i| {
                        let at = (rects[i].x + offsets[i].0, rects[i].y + offsets[i].1);
                        rects.iter().position(|r| (r.x, r.y) == at).unwrap()
                    })
                    .collect();
                places.sort_unstable();
                assert_eq!(places, (0..shown).collect::<Vec<_>>(), "{moved:?} to {to}");
                assert_eq!(
                    offsets[anchor],
                    (rects[to].x - rects[anchor].x, rects[to].y - rects[anchor].y)
                );
            }
        }
    }

    #[test]
    fn a_collapsed_block_of_one_is_the_plain_preview() {
        let rects = lattice(7, 3, 100.0, 50.0, 10.0);
        for held in 0..7 {
            for to in 0..7 {
                assert_eq!(
                    grid_collapsed_preview_offsets(&rects, &[held], held, to),
                    grid_preview_offsets(&rects, &[held], to),
                    "{held} to {to}"
                );
            }
        }
    }

    #[test]
    fn what_a_collapsed_block_shows_is_what_the_move_applies() {
        let rects = lattice(9, 4, 100.0, 50.0, 10.0);
        for (moved, anchor) in [
            (vec![1usize, 2], 1usize),
            (vec![0, 4, 8], 4),
            (vec![3, 4, 5, 6], 6),
        ] {
            for to in 0..=(9 - moved.len()) {
                let offsets = grid_collapsed_preview_offsets(&rects, &moved, anchor, to);
                let mut applied: Vec<usize> = (0..9).collect();
                move_block(&mut applied, &moved, to);
                applied.retain(|i| *i == anchor || !moved.contains(i));

                let mut shown: Vec<(usize, usize)> = (0..9)
                    .filter(|i| *i == anchor || !moved.contains(i))
                    .map(|i| {
                        let at = (rects[i].x + offsets[i].0, rects[i].y + offsets[i].1);
                        (rects.iter().position(|r| (r.x, r.y) == at).unwrap(), i)
                    })
                    .collect();
                shown.sort_unstable();
                let shown: Vec<usize> = shown.into_iter().map(|(_, i)| i).collect();
                assert_eq!(shown, applied, "{moved:?} to {to}");
            }
        }
    }

    #[test]
    fn left_and_right_are_one_step_through_the_list() {
        let rects = lattice(7, 3, 100.0, 50.0, 10.0);
        assert_eq!(grid_neighbor(&rects, 0, GridDirection::Left), None);
        assert_eq!(grid_neighbor(&rects, 0, GridDirection::Right), Some(1));
        assert_eq!(grid_neighbor(&rects, 2, GridDirection::Right), Some(3));
        assert_eq!(grid_neighbor(&rects, 3, GridDirection::Left), Some(2));
        assert_eq!(grid_neighbor(&rects, 6, GridDirection::Right), None);
    }

    #[test]
    fn up_and_down_keep_the_column() {
        let rects = lattice(9, 3, 100.0, 50.0, 10.0);
        assert_eq!(grid_neighbor(&rects, 1, GridDirection::Down), Some(4));
        assert_eq!(grid_neighbor(&rects, 4, GridDirection::Down), Some(7));
        assert_eq!(grid_neighbor(&rects, 7, GridDirection::Up), Some(4));
        assert_eq!(grid_neighbor(&rects, 2, GridDirection::Down), Some(5));
        assert_eq!(grid_neighbor(&rects, 3, GridDirection::Up), Some(0));
    }

    #[test]
    fn up_and_down_stop_at_the_first_and_last_row() {
        let rects = lattice(9, 3, 100.0, 50.0, 10.0);
        for top in 0..3 {
            assert_eq!(grid_neighbor(&rects, top, GridDirection::Up), None);
        }
        for bottom in 6..9 {
            assert_eq!(grid_neighbor(&rects, bottom, GridDirection::Down), None);
        }
    }

    #[test]
    fn down_into_a_short_last_row_is_its_nearest_cell() {
        let rects = lattice(7, 3, 100.0, 50.0, 10.0);
        assert_eq!(grid_neighbor(&rects, 3, GridDirection::Down), Some(6));
        assert_eq!(grid_neighbor(&rects, 4, GridDirection::Down), Some(6));
        assert_eq!(grid_neighbor(&rects, 5, GridDirection::Down), Some(6));
        assert_eq!(grid_neighbor(&rects, 6, GridDirection::Up), Some(3));

        let rects = lattice(8, 3, 100.0, 50.0, 10.0);
        assert_eq!(grid_neighbor(&rects, 5, GridDirection::Down), Some(7));
        assert_eq!(grid_neighbor(&rects, 4, GridDirection::Down), Some(7));
        assert_eq!(grid_neighbor(&rects, 3, GridDirection::Down), Some(6));
    }

    #[test]
    fn a_single_column_has_no_sideways_but_walks_up_and_down() {
        let rects = lattice(4, 1, 100.0, 50.0, 10.0);
        assert_eq!(grid_neighbor(&rects, 1, GridDirection::Down), Some(2));
        assert_eq!(grid_neighbor(&rects, 1, GridDirection::Up), Some(0));
        assert_eq!(grid_neighbor(&rects, 0, GridDirection::Up), None);
        assert_eq!(grid_neighbor(&rects, 3, GridDirection::Down), None);
    }

    #[test]
    fn a_single_row_has_no_up_or_down() {
        let rects = lattice(4, 4, 100.0, 50.0, 10.0);
        for index in 0..4 {
            assert_eq!(grid_neighbor(&rects, index, GridDirection::Up), None);
            assert_eq!(grid_neighbor(&rects, index, GridDirection::Down), None);
        }
    }

    #[test]
    fn up_and_down_choose_by_the_middle_across_in_an_uneven_grid() {
        let rects = [
            Rect::new(0.0, 0.0, 50.0, 40.0),
            Rect::new(60.0, 0.0, 200.0, 40.0),
            Rect::new(270.0, 0.0, 50.0, 40.0),
            Rect::new(0.0, 50.0, 150.0, 40.0),
            Rect::new(160.0, 50.0, 160.0, 40.0),
        ];
        assert_eq!(grid_neighbor(&rects, 1, GridDirection::Down), Some(4));
        assert_eq!(grid_neighbor(&rects, 0, GridDirection::Down), Some(3));
        assert_eq!(grid_neighbor(&rects, 2, GridDirection::Down), Some(4));
        assert_eq!(grid_neighbor(&rects, 3, GridDirection::Up), Some(0));
        assert_eq!(grid_neighbor(&rects, 4, GridDirection::Up), Some(2));
    }

    #[test]
    fn a_neighbour_of_nothing_is_nothing() {
        let rects = lattice(3, 3, 10.0, 10.0, 0.0);
        for direction in [
            GridDirection::Left,
            GridDirection::Right,
            GridDirection::Up,
            GridDirection::Down,
        ] {
            assert_eq!(grid_neighbor(&rects, 9, direction), None);
            assert_eq!(grid_neighbor(&[], 0, direction), None);
        }
    }

    #[test]
    fn walking_down_then_up_comes_back_in_a_regular_grid() {
        let rects = lattice(12, 4, 100.0, 50.0, 10.0);
        for start in 0..8 {
            let down = grid_neighbor(&rects, start, GridDirection::Down).unwrap();
            assert_eq!(grid_neighbor(&rects, down, GridDirection::Up), Some(start));
        }
    }
}
