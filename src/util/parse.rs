//! Input parsing extension traits for blank-line blocks, strict integer tokens, and grids.

use std::fmt::Debug;
use std::str::FromStr;

use grid::Grid;
use itertools::Itertools;
use num::{PrimInt, Signed, Unsigned};

fn parse_int<T: FromStr>(token: &str) -> T
where
    T::Err: Debug,
{
    token
        .parse()
        .unwrap_or_else(|e| panic!("failed to parse integer {token:?}: {e:?}"))
}

fn collect_n<T, const N: usize>(mut iter: impl Iterator<Item = T>) -> [T; N] {
    let arr = std::array::from_fn(|idx| {
        iter.next()
            .unwrap_or_else(|| panic!("expected {N} integers, found {idx}"))
    });
    assert!(
        iter.next().is_none(),
        "expected {N} integers, found more than {N}"
    );
    arr
}

fn parse_lines<T>(input: &str, mut push_row: impl FnMut(&str, &mut Vec<T>)) -> Grid<T> {
    let mut data = Vec::new();
    let mut cols: Option<usize> = None;

    for (row_idx, line) in input.lines().enumerate() {
        let before = data.len();
        push_row(line, &mut data);
        let width = data.len() - before;
        match cols {
            None => cols = Some(width),
            Some(expected) => assert_eq!(
                width, expected,
                "ragged grid at row {row_idx}: expected {expected} columns, got {width}"
            ),
        }
    }

    Grid::from_vec(data, cols.unwrap_or(0))
}

/// Extension methods on `str` for Advent of Code block, integer token, and grid parsing.
pub trait ParseExt {
    /// Yields blank-line-separated blocks from LF-delimited input without allocating.
    ///
    /// Strips trailing newlines, splits on `"\n\n"`, skips empty blocks, and
    /// preserves spaces within lines.
    fn blocks(&self) -> impl Iterator<Item = &str>;

    /// Splits input into exactly two blank-line-separated blocks.
    ///
    /// # Panics
    ///
    /// Panics if the input contains fewer or more than 2 blocks.
    #[must_use]
    fn split_blocks_2(&self) -> (&str, &str);

    /// Strictly parses the entire string slice as a signed integer `T` via [`FromStr`].
    ///
    /// No whitespace trimming or embedded-token scanning is performed; split
    /// delimiters explicitly before calling this method.
    ///
    /// # Panics
    ///
    /// Panics if `self` is not a valid signed integer representation for `T`
    /// (for example, contains non-digit characters, surrounding whitespace, or
    /// overflows `T`).
    #[must_use]
    fn int<T>(&self) -> T
    where
        T: PrimInt + Signed + FromStr,
        T::Err: Debug;

    /// Strictly parses the entire string slice as an unsigned integer `T` via [`FromStr`].
    ///
    /// No whitespace trimming or embedded-token scanning is performed; split
    /// delimiters explicitly before calling this method.
    ///
    /// # Panics
    ///
    /// Panics if `self` is not a valid unsigned integer representation for `T`
    /// (for example, has a negative sign, non-digit characters, surrounding
    /// whitespace, or overflows `T`).
    #[must_use]
    fn uint<T>(&self) -> T
    where
        T: PrimInt + Unsigned + FromStr,
        T::Err: Debug;

    /// Parses a newline-delimited byte grid into a [`Grid<u8>`].
    ///
    /// Returns an empty `0x0` grid on empty input.
    ///
    /// # Panics
    ///
    /// Panics if rows do not all have the same byte length.
    #[must_use]
    fn byte_grid(&self) -> Grid<u8>;

    /// Parses a newline-delimited character grid into a [`Grid<char>`].
    ///
    /// Returns an empty `0x0` grid on empty input.
    ///
    /// # Panics
    ///
    /// Panics if rows do not all have the same character count.
    #[must_use]
    fn char_grid(&self) -> Grid<char>;

    /// Parses a newline-delimited character grid, mapping each `char` with `f`.
    ///
    /// Returns an empty `0x0` grid on empty input.
    ///
    /// # Panics
    ///
    /// Panics if rows do not all have the same character count.
    #[must_use]
    fn grid_with<T>(&self, f: impl FnMut(char) -> T) -> Grid<T>;
}

impl ParseExt for str {
    fn blocks(&self) -> impl Iterator<Item = &str> {
        self.trim_end_matches('\n')
            .split("\n\n")
            .filter(|b| !b.is_empty())
    }

    fn split_blocks_2(&self) -> (&str, &str) {
        self.blocks()
            .collect_tuple()
            .expect("expected exactly 2 blocks")
    }

    fn int<T>(&self) -> T
    where
        T: PrimInt + Signed + FromStr,
        T::Err: Debug,
    {
        parse_int(self)
    }

    fn uint<T>(&self) -> T
    where
        T: PrimInt + Unsigned + FromStr,
        T::Err: Debug,
    {
        parse_int(self)
    }

    fn byte_grid(&self) -> Grid<u8> {
        parse_lines(self, |line, data| data.extend(line.bytes()))
    }

    fn char_grid(&self) -> Grid<char> {
        self.grid_with(|c| c)
    }

    fn grid_with<T>(&self, mut f: impl FnMut(char) -> T) -> Grid<T> {
        parse_lines(self, |line, data| data.extend(line.chars().map(&mut f)))
    }
}

/// Extension methods on iterators of `&str` (such as `.lines()`, `.split(...)`, or `.blocks()`).
pub trait ParseIterExt<'a>: Iterator<Item = &'a str> + Sized {
    /// Strictly parses each string token in the iterator as a signed integer `T` via [`ParseExt::int`].
    ///
    /// # Panics
    ///
    /// Panics while iterating if any token is not a valid signed integer `T`.
    fn ints<T>(self) -> impl Iterator<Item = T>
    where
        T: PrimInt + Signed + FromStr,
        T::Err: Debug;

    /// Strictly parses each string token in the iterator as an unsigned integer `T` via [`ParseExt::uint`].
    ///
    /// # Panics
    ///
    /// Panics while iterating if any token is not a valid unsigned integer `T`.
    fn uints<T>(self) -> impl Iterator<Item = T>
    where
        T: PrimInt + Unsigned + FromStr,
        T::Err: Debug;

    /// Collects exactly `N` signed integers from the iterator via [`ParseIterExt::ints`].
    ///
    /// # Panics
    ///
    /// Panics if the iterator yields fewer or more than `N` items, or if any
    /// token is not a valid signed integer `T`.
    #[must_use]
    fn ints_n<T, const N: usize>(self) -> [T; N]
    where
        T: PrimInt + Signed + FromStr,
        T::Err: Debug;

    /// Collects exactly `N` unsigned integers from the iterator via [`ParseIterExt::uints`].
    ///
    /// # Panics
    ///
    /// Panics if the iterator yields fewer or more than `N` items, or if any
    /// token is not a valid unsigned integer `T`.
    #[must_use]
    fn uints_n<T, const N: usize>(self) -> [T; N]
    where
        T: PrimInt + Unsigned + FromStr,
        T::Err: Debug;

    /// Parses each string item as a [`Grid<u8>`] via [`ParseExt::byte_grid`].
    ///
    /// # Panics
    ///
    /// Panics when iterating if any grid has ragged rows.
    fn byte_grids(self) -> impl Iterator<Item = Grid<u8>>;

    /// Parses each string item as a [`Grid<char>`] via [`ParseExt::char_grid`].
    ///
    /// # Panics
    ///
    /// Panics when iterating if any grid has ragged rows.
    fn char_grids(self) -> impl Iterator<Item = Grid<char>>;

    /// Parses each string item as a [`Grid<T>`] using `f` via [`ParseExt::grid_with`].
    ///
    /// # Panics
    ///
    /// Panics when iterating if any grid has ragged rows.
    fn grids_with<T>(self, f: impl FnMut(char) -> T) -> impl Iterator<Item = Grid<T>>;
}

impl<'a, I: Iterator<Item = &'a str>> ParseIterExt<'a> for I {
    fn ints<T>(self) -> impl Iterator<Item = T>
    where
        T: PrimInt + Signed + FromStr,
        T::Err: Debug,
    {
        self.map(ParseExt::int)
    }

    fn uints<T>(self) -> impl Iterator<Item = T>
    where
        T: PrimInt + Unsigned + FromStr,
        T::Err: Debug,
    {
        self.map(ParseExt::uint)
    }

    fn ints_n<T, const N: usize>(self) -> [T; N]
    where
        T: PrimInt + Signed + FromStr,
        T::Err: Debug,
    {
        collect_n(self.ints())
    }

    fn uints_n<T, const N: usize>(self) -> [T; N]
    where
        T: PrimInt + Unsigned + FromStr,
        T::Err: Debug,
    {
        collect_n(self.uints())
    }

    fn byte_grids(self) -> impl Iterator<Item = Grid<u8>> {
        self.map(ParseExt::byte_grid)
    }

    fn char_grids(self) -> impl Iterator<Item = Grid<char>> {
        self.map(ParseExt::char_grid)
    }

    fn grids_with<T>(self, mut f: impl FnMut(char) -> T) -> impl Iterator<Item = Grid<T>> {
        self.map(move |s| s.grid_with(&mut f))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_lf_and_spaces() {
        let input = "\n\n  alpha  \n beta \n\n  gamma\n\n";
        assert_eq!(
            input.blocks().collect_vec(),
            vec!["  alpha  \n beta ", "  gamma"]
        );

        // A whitespace-only line is not blank and stays part of the block.
        assert_eq!("a\n   \nb".blocks().collect_vec(), vec!["a\n   \nb"]);
        assert_eq!("single".blocks().collect_vec(), vec!["single"]);
        assert!("".blocks().next().is_none());
        assert!("\n\n".blocks().next().is_none());
    }

    #[test]
    fn split_blocks_2_exact() {
        assert_eq!("one\ntwo\n\nthree".split_blocks_2(), ("one\ntwo", "three"));
    }

    #[test]
    #[should_panic(expected = "expected exactly 2 blocks")]
    fn split_blocks_2_too_few() {
        let _ = "only_one".split_blocks_2();
    }

    #[test]
    #[should_panic(expected = "expected exactly 2 blocks")]
    fn split_blocks_2_too_many() {
        let _ = "a\n\nb\n\nc".split_blocks_2();
    }

    #[test]
    fn strict_int_and_uint_parsing() {
        assert_eq!("-42".int::<i32>(), -42);
        assert_eq!("+17".int::<i32>(), 17);
        assert_eq!("-0".int::<i32>(), 0);
        assert_eq!("0".int::<i32>(), 0);

        assert_eq!("42".uint::<u32>(), 42);
        assert_eq!("0".uint::<u64>(), 0);
    }

    #[test]
    #[should_panic(expected = "failed to parse integer")]
    fn int_rejects_alpha_prefix() {
        let _: i32 = "a42".int();
    }

    #[test]
    #[should_panic(expected = "failed to parse integer")]
    fn int_rejects_embedded_hyphen() {
        let _: i32 = "10-20".int();
    }

    #[test]
    #[should_panic(expected = "failed to parse integer")]
    fn int_rejects_surrounding_whitespace() {
        let _: i32 = " 42 ".int();
    }

    #[test]
    #[should_panic(expected = "failed to parse integer")]
    fn uint_rejects_negative() {
        let _: u32 = "-5".uint();
    }

    #[test]
    #[should_panic(expected = "failed to parse integer")]
    fn uint_rejects_alpha_prefix() {
        let _: u32 = "a42".uint();
    }

    #[test]
    #[should_panic(expected = "failed to parse integer")]
    fn uint_rejects_embedded_hyphen() {
        let _: u32 = "10-20".uint();
    }

    #[test]
    #[should_panic(expected = "failed to parse integer")]
    fn uint_rejects_surrounding_whitespace() {
        let _: u32 = " 42 ".uint();
    }

    #[test]
    fn iter_ext_int_methods() {
        assert_eq!(
            "1\n2\n3".lines().uints::<u32>().collect_vec(),
            vec![1, 2, 3]
        );
        assert_eq!(
            "-1\n+2\n0".lines().ints::<i32>().collect_vec(),
            vec![-1, 2, 0]
        );
        assert_eq!("+17,-161".split(',').ints_n::<i64, 2>(), [17, -161]);
        assert_eq!(
            "10 20 30".split_ascii_whitespace().uints_n::<usize, 3>(),
            [10, 20, 30]
        );
    }

    #[test]
    #[should_panic(expected = "expected 3 integers, found 2")]
    fn ints_n_underflow_panics() {
        let _: [i32; 3] = "1,2".split(',').ints_n();
    }

    #[test]
    #[should_panic(expected = "expected 2 integers, found more than 2")]
    fn uints_n_overflow_panics() {
        let _: [u32; 2] = "10 20 30".split_ascii_whitespace().uints_n();
    }

    #[test]
    #[should_panic(expected = "failed to parse integer")]
    fn iter_ints_invalid_token_panics() {
        let _ = "1,bad,3".split(',').ints::<i32>().collect_vec();
    }

    #[test]
    #[should_panic(expected = "failed to parse integer")]
    fn iter_uints_n_invalid_token_panics() {
        let _: [u32; 2] = "10,-5".split(',').uints_n();
    }

    #[test]
    fn grid_parsing_methods() {
        let raw = "abcd\nefgh\nijkl\n";
        let cg = raw.char_grid();
        assert_eq!(cg.size(), (3, 4));
        assert_eq!(cg[(1, 3)], 'h');

        let bg = raw.byte_grid();
        assert_eq!(bg.size(), (3, 4));
        assert_eq!(bg[(1, 3)], b'h');

        let mapped = "123\n456".grid_with(|c| c.to_digit(10).expect("digit"));
        assert_eq!(mapped.size(), (2, 3));
        assert_eq!(mapped[(1, 2)], 6);
    }

    #[test]
    fn empty_grid_parsing() {
        let cg = "".char_grid();
        assert!(cg.is_empty());
        assert_eq!(cg.size(), (0, 0));

        let bg = "".byte_grid();
        assert!(bg.is_empty());
        assert_eq!(bg.size(), (0, 0));

        let mapped = "".grid_with(|c| c.to_ascii_uppercase());
        assert!(mapped.is_empty());
        assert_eq!(mapped.size(), (0, 0));
    }

    #[test]
    #[should_panic(expected = "ragged grid")]
    fn ragged_char_grid_panics() {
        let _ = "abc\nde".char_grid();
    }

    #[test]
    #[should_panic(expected = "ragged grid")]
    fn ragged_byte_grid_panics() {
        let _ = "abc\ndefg".byte_grid();
    }

    #[test]
    #[should_panic(expected = "ragged grid")]
    fn ragged_grid_with_panics() {
        let _ = "12\n345".grid_with(|c| c);
    }

    #[test]
    fn iter_ext_grid_methods() {
        let input = "ab\ncd\n\nef\ngh\n";
        let bgrids = input.blocks().byte_grids().collect_vec();
        assert_eq!(bgrids.len(), 2);
        assert_eq!(bgrids[0][(1, 1)], b'd');
        assert_eq!(bgrids[1][(0, 1)], b'f');

        let cgrids = input.blocks().char_grids().collect_vec();
        assert_eq!(cgrids.len(), 2);
        assert_eq!(cgrids[0][(1, 0)], 'c');
        assert_eq!(cgrids[1][(1, 1)], 'h');

        let mgrids = "12\n34\n\n56\n78"
            .blocks()
            .grids_with(|c| c.to_digit(10).expect("digit"))
            .collect_vec();
        assert_eq!(mgrids.len(), 2);
        assert_eq!(mgrids[0][(1, 1)], 4);
        assert_eq!(mgrids[1][(0, 0)], 5);
    }
}
