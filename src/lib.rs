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
    CUSTOM_START, Mount, Part, Point, Reading, SAMPLES, Shape, match_percent,
    mount_points, named_target, plate, pointer, polygon_outline, stars,
    wave_of,
};
pub use levels::{LEVELS, Level, start_shape};
