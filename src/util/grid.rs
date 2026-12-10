//! Grid formatting and signed [`Pos`]-indexed access helpers for [`grid::Grid`].

use grid::Grid;

use crate::util::coord::{Dir, Pos};

fn format_grid_with<T>(grid: &Grid<T>, mut to_char: impl FnMut(&T) -> char) -> String {
    if grid.is_empty() {
        return String::new();
    }

    let mut out = String::with_capacity(grid.rows() * (grid.cols() + 1));
    for r in 0..grid.rows() {
        if r > 0 {
            out.push('\n');
        }
        for cell in grid.iter_row(r) {
            out.push(to_char(cell));
        }
    }
    out
}

/// Formats a [`Grid<char>`] as `\n`-separated rows.
#[must_use]
pub fn format_char_grid(grid: &Grid<char>) -> String {
    format_grid_with(grid, |&c| c)
}

/// Formats a [`Grid<u8>`] as `\n`-separated rows, mapping each byte with [`char::from`].
#[must_use]
pub fn format_byte_grid(grid: &Grid<u8>) -> String {
    format_grid_with(grid, |&b| char::from(b))
}

/// Signed [`Pos`] and [`Dir`] ergonomics for [`grid::Grid`].
pub trait GridExt<T> {
    /// Returns a reference to the cell at `pos`, or `None` if out of bounds.
    fn at(&self, pos: Pos) -> Option<&T>;

    /// Returns a mutable reference to the cell at `pos`, or `None` if out of bounds.
    fn at_mut(&mut self, pos: Pos) -> Option<&mut T>;

    /// Returns a reference to the cell at `pos` with toroidal Euclidean wrapping.
    ///
    /// # Panics
    ///
    /// Panics if the grid is empty or its dimensions do not fit in `isize`.
    fn at_wrap(&self, pos: Pos) -> &T;

    /// Returns `true` if `pos` lies within the grid bounds.
    fn in_bounds(&self, pos: Pos) -> bool;

    /// Iterates over all `(Pos, &T)` entries in the grid.
    fn pos_iter<'a>(&'a self) -> impl Iterator<Item = (Pos, &'a T)>
    where
        T: 'a;

    /// Iterates over all in-bounds [`Pos`] coordinates in the grid.
    fn positions(&self) -> impl Iterator<Item = Pos>;

    /// Returns the first [`Pos`] whose cell equals `target`, if any.
    fn find(&self, target: &T) -> Option<Pos>
    where
        T: PartialEq;

    /// Iterates over all [`Pos`] coordinates whose cell equals `target`.
    fn find_all<'a>(&'a self, target: &'a T) -> impl Iterator<Item = Pos> + 'a
    where
        T: PartialEq;

    /// Iterates over in-bounds orthogonal neighbors `(Pos, &T)` of `pos`.
    fn neighbors4<'a>(&'a self, pos: Pos) -> impl Iterator<Item = (Pos, &'a T)>
    where
        T: 'a;

    /// Iterates over in-bounds orthogonal and diagonal neighbors `(Pos, &T)` of `pos`.
    fn neighbors8<'a>(&'a self, pos: Pos) -> impl Iterator<Item = (Pos, &'a T)>
    where
        T: 'a;

    /// Iterates over in-bounds orthogonal neighbors `(Dir, Pos, &T)` of `pos`.
    fn dir_neighbors4<'a>(&'a self, pos: Pos) -> impl Iterator<Item = (Dir, Pos, &'a T)>
    where
        T: 'a;
}

impl<T> GridExt<T> for Grid<T> {
    fn at(&self, pos: Pos) -> Option<&T> {
        self.get(pos.r, pos.c)
    }

    fn at_mut(&mut self, pos: Pos) -> Option<&mut T> {
        self.get_mut(pos.r, pos.c)
    }

    fn at_wrap(&self, pos: Pos) -> &T {
        assert!(!self.is_empty(), "cannot index into an empty grid");
        let rows = isize::try_from(self.rows()).expect("grid rows fit in isize");
        let cols = isize::try_from(self.cols()).expect("grid cols fit in isize");
        let r = usize::try_from(pos.r.rem_euclid(rows))
            .expect("rem_euclid with positive divisor is non-negative");
        let c = usize::try_from(pos.c.rem_euclid(cols))
            .expect("rem_euclid with positive divisor is non-negative");
        &self[(r, c)]
    }

    fn in_bounds(&self, pos: Pos) -> bool {
        usize::try_from(pos.r).is_ok_and(|r| r < self.rows())
            && usize::try_from(pos.c).is_ok_and(|c| c < self.cols())
    }

    fn pos_iter<'a>(&'a self) -> impl Iterator<Item = (Pos, &'a T)>
    where
        T: 'a,
    {
        self.indexed_iter()
            .map(|((r, c), val)| (Pos::from_usize(r, c), val))
    }

    fn positions(&self) -> impl Iterator<Item = Pos> {
        self.pos_iter().map(|(pos, _)| pos)
    }

    fn find(&self, target: &T) -> Option<Pos>
    where
        T: PartialEq,
    {
        self.find_all(target).next()
    }

    fn find_all<'a>(&'a self, target: &'a T) -> impl Iterator<Item = Pos> + 'a
    where
        T: PartialEq,
    {
        self.pos_iter()
            .filter_map(move |(pos, val)| (val == target).then_some(pos))
    }

    fn neighbors4<'a>(&'a self, pos: Pos) -> impl Iterator<Item = (Pos, &'a T)>
    where
        T: 'a,
    {
        pos.neighbors4()
            .into_iter()
            .filter_map(|p| self.at(p).map(|val| (p, val)))
    }

    fn neighbors8<'a>(&'a self, pos: Pos) -> impl Iterator<Item = (Pos, &'a T)>
    where
        T: 'a,
    {
        pos.neighbors8()
            .into_iter()
            .filter_map(|p| self.at(p).map(|val| (p, val)))
    }

    fn dir_neighbors4<'a>(&'a self, pos: Pos) -> impl Iterator<Item = (Dir, Pos, &'a T)>
    where
        T: 'a,
    {
        Dir::ALL.into_iter().filter_map(move |dir| {
            let p = pos + dir;
            self.at(p).map(|val| (dir, p, val))
        })
    }
}

#[cfg(test)]
mod tests {
    use grid::grid;

    use super::*;

    #[test]
    fn format_rectangular_grids() {
        let cg = grid![
            ['a', 'b', 'c', 'd']
            ['e', 'f', 'g', 'h']
            ['i', 'j', 'k', 'l']
        ];
        assert_eq!(format_char_grid(&cg), "abcd\nefgh\nijkl");

        let bg = grid![
            [b'a', b'b', b'c', b'd']
            [b'e', b'f', b'g', b'h']
            [b'i', b'j', b'k', b'l']
        ];
        assert_eq!(format_byte_grid(&bg), "abcd\nefgh\nijkl");
    }

    #[test]
    fn format_byte_grid_handles_non_ascii_bytes() {
        let g = Grid::from_vec(vec![b'A', 0xFF, b'B', b'C'], 2);
        assert_eq!(format_byte_grid(&g), "A\u{ff}\nBC");
    }

    #[test]
    fn empty_grid_handling() {
        let cg: Grid<char> = Grid::new(0, 0);
        assert!(cg.is_empty());
        assert_eq!(cg.size(), (0, 0));
        assert_eq!(format_char_grid(&cg), "");

        let bg: Grid<u8> = Grid::new(0, 0);
        assert!(bg.is_empty());
        assert_eq!(format_byte_grid(&bg), "");

        assert_eq!(cg.at(Pos::ZERO), None);
        assert!(!cg.in_bounds(Pos::ZERO));
        assert_eq!(cg.positions().count(), 0);
    }

    #[test]
    #[should_panic(expected = "empty grid")]
    fn at_wrap_empty_panics() {
        let g: Grid<u8> = Grid::new(0, 0);
        let _ = g.at_wrap(Pos::ZERO);
    }

    #[test]
    fn bounds_indexing_and_mutation() {
        let mut g = grid![
            ['a', 'b', 'c']
            ['d', 'e', 'f']
        ];
        assert!(g.in_bounds(Pos { r: 0, c: 0 }));
        assert!(g.in_bounds(Pos { r: 1, c: 2 }));
        assert!(!g.in_bounds(Pos { r: -1, c: 0 }));
        assert!(!g.in_bounds(Pos { r: 0, c: -1 }));
        assert!(!g.in_bounds(Pos { r: 2, c: 0 }));
        assert!(!g.in_bounds(Pos { r: 0, c: 3 }));

        assert_eq!(g.at(Pos { r: -1, c: 1 }), None);
        assert_eq!(g.at(Pos { r: 1, c: 3 }), None);
        assert_eq!(g.at(Pos { r: 1, c: 1 }), Some(&'e'));

        *g.at_mut(Pos { r: 0, c: 2 }).expect("in bounds") = 'Z';
        assert_eq!(g.at(Pos { r: 0, c: 2 }), Some(&'Z'));
        assert_eq!(g.at_mut(Pos { r: -1, c: 0 }), None);
    }

    #[test]
    fn toroidal_wrapping() {
        let g = grid![
            ['a', 'b', 'c']
            ['d', 'e', 'f']
        ];
        assert_eq!(g.at_wrap(Pos { r: -1, c: -1 }), &'f');
        assert_eq!(g.at_wrap(Pos { r: 2, c: 3 }), &'a');
        assert_eq!(g.at_wrap(Pos { r: -3, c: 7 }), &'e');
    }

    #[test]
    fn find_and_iteration() {
        let g = grid![
            ['a', '.', 'a']
            ['.', '.', 'a']
        ];
        assert_eq!(g.find(&'a'), Some(Pos { r: 0, c: 0 }));
        assert_eq!(g.find(&'x'), None);
        let all_a: Vec<_> = g.find_all(&'a').collect();
        assert_eq!(
            all_a,
            vec![Pos { r: 0, c: 0 }, Pos { r: 0, c: 2 }, Pos { r: 1, c: 2 }]
        );
        assert_eq!(g.positions().count(), 6);
        assert_eq!(g.pos_iter().count(), 6);
    }

    #[test]
    fn neighbor_iterators_corner_edge_interior() {
        let g = grid![
            ['a', 'b', 'c']
            ['d', 'e', 'f']
            ['g', 'h', 'i']
        ];

        let corner4: Vec<_> = g.neighbors4(Pos::ZERO).map(|(p, &v)| (p, v)).collect();
        assert_eq!(
            corner4,
            vec![(Pos { r: 0, c: 1 }, 'b'), (Pos { r: 1, c: 0 }, 'd')]
        );
        let corner8: Vec<_> = g.neighbors8(Pos::ZERO).map(|(p, &v)| (p, v)).collect();
        assert_eq!(
            corner8,
            vec![
                (Pos { r: 0, c: 1 }, 'b'),
                (Pos { r: 1, c: 1 }, 'e'),
                (Pos { r: 1, c: 0 }, 'd'),
            ]
        );

        let edge4: Vec<_> = g
            .dir_neighbors4(Pos { r: 0, c: 1 })
            .map(|(d, p, &v)| (d, p, v))
            .collect();
        assert_eq!(
            edge4,
            vec![
                (Dir::Right, Pos { r: 0, c: 2 }, 'c'),
                (Dir::Down, Pos { r: 1, c: 1 }, 'e'),
                (Dir::Left, Pos { r: 0, c: 0 }, 'a'),
            ]
        );

        let center = Pos { r: 1, c: 1 };
        assert_eq!(g.neighbors4(center).count(), 4);
        assert_eq!(g.neighbors8(center).count(), 8);
    }
}
