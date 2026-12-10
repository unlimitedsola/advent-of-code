//! Signed 2D grid coordinates and cardinal/diagonal direction primitives.

use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

/// Eight cardinal and diagonal unit offsets ordered clockwise starting from [`Dir::Up`].
pub const DIRS8: [Pos; 8] = [
    Pos { r: -1, c: 0 },
    Pos { r: -1, c: 1 },
    Pos { r: 0, c: 1 },
    Pos { r: 1, c: 1 },
    Pos { r: 1, c: 0 },
    Pos { r: 1, c: -1 },
    Pos { r: 0, c: -1 },
    Pos { r: -1, c: -1 },
];

/// A signed 2D grid position `(row, col)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Pos {
    pub r: isize,
    pub c: isize,
}

impl Pos {
    /// The origin position `(0, 0)`.
    pub const ZERO: Self = Self { r: 0, c: 0 };

    /// Converts unsigned `(r, c)` grid indices into a signed [`Pos`].
    ///
    /// # Panics
    ///
    /// Panics if either `r` or `c` exceeds `isize::MAX`.
    #[must_use]
    pub fn from_usize(r: usize, c: usize) -> Self {
        Self {
            r: isize::try_from(r).expect("grid coordinate fits in isize"),
            c: isize::try_from(c).expect("grid coordinate fits in isize"),
        }
    }

    /// Returns the Manhattan distance (`|dr| + |dc|`) between `self` and `other`.
    #[must_use]
    pub const fn manhattan(self, other: Self) -> usize {
        self.r.abs_diff(other.r) + self.c.abs_diff(other.c)
    }

    /// Returns `true` if `self` and `other` are orthogonally adjacent.
    #[must_use]
    pub const fn is_adj4(self, other: Self) -> bool {
        self.manhattan(other) == 1
    }

    /// Advances `self` by `n` steps in direction `dir`.
    #[must_use]
    pub const fn step(self, dir: Dir, n: isize) -> Self {
        let offset = dir.offset();
        Self {
            r: self.r + offset.r * n,
            c: self.c + offset.c * n,
        }
    }

    /// Returns the four orthogonally adjacent positions in [`Dir::ALL`] order.
    #[must_use]
    pub const fn neighbors4(self) -> [Self; 4] {
        let mut out = [Self::ZERO; 4];
        let mut i = 0;
        while i < 4 {
            let d = Dir::ALL[i].offset();
            out[i] = Self {
                r: self.r + d.r,
                c: self.c + d.c,
            };
            i += 1;
        }
        out
    }

    /// Returns the eight orthogonally and diagonally adjacent positions in [`DIRS8`] order.
    #[must_use]
    pub const fn neighbors8(self) -> [Self; 8] {
        let mut out = [Self::ZERO; 8];
        let mut i = 0;
        while i < 8 {
            let d = DIRS8[i];
            out[i] = Self {
                r: self.r + d.r,
                c: self.c + d.c,
            };
            i += 1;
        }
        out
    }
}

impl From<(isize, isize)> for Pos {
    fn from((r, c): (isize, isize)) -> Self {
        Self { r, c }
    }
}

impl Add for Pos {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            r: self.r + rhs.r,
            c: self.c + rhs.c,
        }
    }
}

impl Sub for Pos {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            r: self.r - rhs.r,
            c: self.c - rhs.c,
        }
    }
}

impl AddAssign for Pos {
    fn add_assign(&mut self, rhs: Self) {
        self.r += rhs.r;
        self.c += rhs.c;
    }
}

impl SubAssign for Pos {
    fn sub_assign(&mut self, rhs: Self) {
        self.r -= rhs.r;
        self.c -= rhs.c;
    }
}

impl Neg for Pos {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self {
            r: -self.r,
            c: -self.c,
        }
    }
}

impl Mul<isize> for Pos {
    type Output = Self;

    fn mul(self, rhs: isize) -> Self::Output {
        Self {
            r: self.r * rhs,
            c: self.c * rhs,
        }
    }
}

impl Add<Dir> for Pos {
    type Output = Self;

    fn add(self, rhs: Dir) -> Self::Output {
        self + rhs.offset()
    }
}

impl Sub<Dir> for Pos {
    type Output = Self;

    fn sub(self, rhs: Dir) -> Self::Output {
        self - rhs.offset()
    }
}

impl AddAssign<Dir> for Pos {
    fn add_assign(&mut self, rhs: Dir) {
        *self += rhs.offset();
    }
}

impl SubAssign<Dir> for Pos {
    fn sub_assign(&mut self, rhs: Dir) {
        *self -= rhs.offset();
    }
}

/// The four cardinal grid directions in clockwise order starting from `Up`.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Dir {
    Up = 0,
    Right = 1,
    Down = 2,
    Left = 3,
}

impl Dir {
    /// All four cardinal directions in clockwise order.
    pub const ALL: [Self; 4] = [Self::Up, Self::Right, Self::Down, Self::Left];

    /// Returns the unit [`Pos`] step corresponding to this direction.
    #[must_use]
    pub const fn offset(self) -> Pos {
        match self {
            Self::Up => Pos { r: -1, c: 0 },
            Self::Right => Pos { r: 0, c: 1 },
            Self::Down => Pos { r: 1, c: 0 },
            Self::Left => Pos { r: 0, c: -1 },
        }
    }

    /// Returns the direction rotated 90 degrees clockwise.
    #[must_use]
    pub const fn cw(self) -> Self {
        match self {
            Self::Up => Self::Right,
            Self::Right => Self::Down,
            Self::Down => Self::Left,
            Self::Left => Self::Up,
        }
    }

    /// Returns the direction rotated 90 degrees counter-clockwise.
    #[must_use]
    pub const fn ccw(self) -> Self {
        match self {
            Self::Up => Self::Left,
            Self::Right => Self::Up,
            Self::Down => Self::Right,
            Self::Left => Self::Down,
        }
    }

    /// Returns the opposite (180-degree rotated) direction.
    #[must_use]
    pub const fn opposite(self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Right => Self::Left,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
        }
    }

    /// Returns the `0..4` array index for this direction.
    #[must_use]
    pub const fn index(self) -> usize {
        self as usize
    }

    /// Parses an ASCII direction byte (`^/U/u`, `>/R/r`, `v/V/D/d`, `</L/l`).
    #[must_use]
    pub const fn from_byte(b: u8) -> Option<Self> {
        match b {
            b'^' | b'U' | b'u' => Some(Self::Up),
            b'>' | b'R' | b'r' => Some(Self::Right),
            b'v' | b'V' | b'D' | b'd' => Some(Self::Down),
            b'<' | b'L' | b'l' => Some(Self::Left),
            _ => None,
        }
    }

    /// Parses a direction character (`^/U/u`, `>/R/r`, `v/V/D/d`, `</L/l`).
    #[must_use]
    pub const fn from_char(c: char) -> Option<Self> {
        if c.is_ascii() {
            Self::from_byte(c as u8)
        } else {
            None
        }
    }

    /// Returns the arrow character (`'^'`, `'>'`, `'v'`, `'<'`) for this direction.
    #[must_use]
    pub const fn to_arrow(self) -> char {
        match self {
            Self::Up => '^',
            Self::Right => '>',
            Self::Down => 'v',
            Self::Left => '<',
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pos_arithmetic_and_step() {
        let a = Pos { r: 2, c: -3 };
        let b = Pos::from((-1, 5));

        assert_eq!(a + b, Pos { r: 1, c: 2 });
        assert_eq!(a - b, Pos { r: 3, c: -8 });
        assert_eq!(-a, Pos { r: -2, c: 3 });
        assert_eq!(a * 3, Pos { r: 6, c: -9 });
        assert_eq!(Pos::from_usize(4, 7), Pos { r: 4, c: 7 });

        let mut p = Pos::ZERO;
        p += Pos { r: 1, c: 2 };
        p -= Pos { r: 3, c: 1 };
        assert_eq!(p, Pos { r: -2, c: 1 });

        assert_eq!(a + Dir::Up, Pos { r: 1, c: -3 });
        assert_eq!(a - Dir::Right, Pos { r: 2, c: -4 });
        assert_eq!(a.step(Dir::Down, 4), Pos { r: 6, c: -3 });

        let mut q = a;
        q += Dir::Left;
        assert_eq!(q, Pos { r: 2, c: -4 });
        q -= Dir::Up;
        assert_eq!(q, Pos { r: 3, c: -4 });
    }

    #[test]
    fn manhattan_and_adjacency() {
        let a = Pos { r: -3, c: 4 };
        let b = Pos { r: 2, c: -1 };
        assert_eq!(a.manhattan(b), 10);
        assert_eq!(a.manhattan(a), 0);

        assert!(Pos::ZERO.is_adj4(Pos { r: 0, c: -1 }));
        assert!(!Pos::ZERO.is_adj4(Pos::ZERO));
        assert!(!Pos::ZERO.is_adj4(Pos { r: 1, c: 1 }));
    }

    #[test]
    fn neighbors_order() {
        let p = Pos { r: 10, c: 20 };
        assert_eq!(
            p.neighbors4(),
            [
                Pos { r: 9, c: 20 },
                Pos { r: 10, c: 21 },
                Pos { r: 11, c: 20 },
                Pos { r: 10, c: 19 },
            ]
        );
        assert_eq!(
            p.neighbors8(),
            [
                Pos { r: 9, c: 20 },
                Pos { r: 9, c: 21 },
                Pos { r: 10, c: 21 },
                Pos { r: 11, c: 21 },
                Pos { r: 11, c: 20 },
                Pos { r: 11, c: 19 },
                Pos { r: 10, c: 19 },
                Pos { r: 9, c: 19 },
            ]
        );
    }

    #[test]
    fn dir_rotations_and_indices() {
        assert_eq!(Dir::Up.cw(), Dir::Right);
        assert_eq!(Dir::Right.cw(), Dir::Down);
        assert_eq!(Dir::Down.cw(), Dir::Left);
        assert_eq!(Dir::Left.cw(), Dir::Up);

        for (expected_idx, dir) in Dir::ALL.into_iter().enumerate() {
            assert_eq!(dir.index(), expected_idx);
            assert_eq!(dir.cw().ccw(), dir);
            assert_eq!(dir.ccw().cw(), dir);
            assert_eq!(dir.cw().cw(), dir.opposite());
            assert_eq!(dir.opposite().opposite(), dir);
            assert_eq!(dir.offset() + dir.opposite().offset(), Pos::ZERO);
        }
    }

    #[test]
    fn dir_parsing_and_arrows() {
        for (ch, expected) in [
            ('^', Dir::Up),
            ('U', Dir::Up),
            ('u', Dir::Up),
            ('>', Dir::Right),
            ('R', Dir::Right),
            ('r', Dir::Right),
            ('v', Dir::Down),
            ('V', Dir::Down),
            ('D', Dir::Down),
            ('d', Dir::Down),
            ('<', Dir::Left),
            ('L', Dir::Left),
            ('l', Dir::Left),
        ] {
            assert_eq!(Dir::from_char(ch), Some(expected));
            assert_eq!(Dir::from_byte(ch as u8), Some(expected));
        }

        assert_eq!(Dir::from_char('x'), None);
        assert_eq!(Dir::from_char('↑'), None);
        assert_eq!(Dir::from_byte(b'?'), None);

        assert_eq!(Dir::Up.to_arrow(), '^');
        assert_eq!(Dir::Right.to_arrow(), '>');
        assert_eq!(Dir::Down.to_arrow(), 'v');
        assert_eq!(Dir::Left.to_arrow(), '<');
    }
}
