//! camr: a puzzle about shapes that turn on an axle. As a shape turns, a
//! follower riding on it traces a wave; the puzzle is to build the shape
//! that traces a given wave. Mechanically, it is a cam.
//!
//! - [`geometry`]: shapes, mounts, readings, waves, and scoring
//! - [`levels`]: the puzzle levels
//!
//! Built for the web as WebAssembly (`web/`); the functions the page calls
//! are in `wasm.rs`.

pub mod geometry;
pub mod levels;
#[cfg(target_arch = "wasm32")]
mod wasm;

pub use geometry::{
    Mount, Part, Point, Reading, SAMPLES, Shape, match_percent, named_target,
    plate, pointer, stars,
};
pub use levels::{LEVELS, Level, start_shape};
