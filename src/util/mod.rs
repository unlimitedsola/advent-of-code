//! Reusable Advent of Code utilities for coordinates, grids, parsing, and search.

pub mod coord;
pub mod grid;
pub mod parse;
pub mod search;

pub use coord::{DIRS8, Dir, Pos};
pub use grid::{GridExt, format_byte_grid, format_char_grid};
pub use parse::{ParseExt, ParseIterExt};
pub use search::{bfs_distances, flood_fill};
