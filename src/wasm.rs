//! What the web page calls. Shapes travel as a kind and its sizes, in the
//! order of the page's sliders (see `Shape::from_params`); waves as one
//! number per degree, 0° to 360°, with NaN where a pointer finds no edge.

use crate::geometry::{
    Mount, Part, Reading, Shape, match_percent as score, named_target,
};
use crate::levels::{LEVELS, start_shape};
use wasm_bindgen::prelude::*;

fn part(
    kind: &str,
    sizes: &[f64],
    axle_x: f64,
    axle_y: f64,
    turn: f64,
) -> Result<Part, JsError> {
    let shape = Shape::from_params(kind, sizes).ok_or_else(|| {
        JsError::new(&format!("not a shape: {kind} {sizes:?}"))
    })?;
    Ok(Part::new(
        shape,
        Mount {
            axle_x,
            axle_y,
            turn,
        },
    ))
}

fn reading(pointer: bool) -> Reading {
    if pointer {
        Reading::Pointer
    } else {
        Reading::Plate
    }
}

fn level(i: usize) -> Result<&'static crate::Level, JsError> {
    LEVELS.get(i).ok_or_else(|| JsError::new("no such level"))
}

/// The outline with the axle at the origin, as x, y, x, y, …
#[wasm_bindgen]
pub fn outline(
    kind: &str,
    sizes: &[f64],
    axle_x: f64,
    axle_y: f64,
    turn: f64,
) -> Result<Vec<f64>, JsError> {
    let pts = part(kind, sizes, axle_x, axle_y, turn)?.outline();
    Ok(pts.into_iter().flat_map(|(x, y)| [x, y]).collect())
}

/// The wave over one turn
#[wasm_bindgen]
pub fn wave(
    kind: &str,
    sizes: &[f64],
    axle_x: f64,
    axle_y: f64,
    turn: f64,
    pointer: bool,
) -> Result<Vec<f64>, JsError> {
    let w = part(kind, sizes, axle_x, axle_y, turn)?.wave(reading(pointer));
    Ok(w.into_iter().map(|v| v.unwrap_or(f64::NAN)).collect())
}

/// How closely a wave follows a target, 0 to 100
#[wasm_bindgen(js_name = matchPercent)]
pub fn match_percent(wave: &[f64], target: &[f64]) -> Result<u32, JsError> {
    if wave.len() != target.len() {
        return Err(JsError::new("wave and target differ in length"));
    }
    let w: Vec<Option<f64>> =
        wave.iter().map(|v| (!v.is_nan()).then_some(*v)).collect();
    Ok(score(&w, target))
}

#[wasm_bindgen]
pub fn stars(percent: u32) -> u8 {
    crate::geometry::stars(percent)
}

/// One of the explorer's ready-made targets (sine1 to sine4, square1,
/// square2), or an empty list for any other name
#[wasm_bindgen(js_name = namedTarget)]
pub fn named_target_wave(name: &str) -> Vec<f64> {
    named_target(name).unwrap_or_default()
}

#[wasm_bindgen(js_name = levelCount)]
pub fn level_count() -> usize {
    LEVELS.len()
}

#[wasm_bindgen(js_name = levelName)]
pub fn level_name(i: usize) -> Result<String, JsError> {
    Ok(level(i)?.name.into())
}

#[wasm_bindgen(js_name = levelBrief)]
pub fn level_brief(i: usize) -> Result<String, JsError> {
    Ok(level(i)?.brief.into())
}

#[wasm_bindgen(js_name = levelHints)]
pub fn level_hints(i: usize) -> Result<Vec<String>, JsError> {
    Ok(level(i)?.hints.iter().map(|h| h.to_string()).collect())
}

/// The kinds of shape the level offers
#[wasm_bindgen(js_name = levelShapes)]
pub fn level_shapes(i: usize) -> Result<Vec<String>, JsError> {
    Ok(level(i)?.shapes.iter().map(|s| s.to_string()).collect())
}

/// Whether the level is read by the pointer (else by the plate)
#[wasm_bindgen(js_name = levelPointer)]
pub fn level_pointer(i: usize) -> Result<bool, JsError> {
    Ok(level(i)?.reading == Reading::Pointer)
}

#[wasm_bindgen(js_name = levelTarget)]
pub fn level_target(i: usize) -> Result<Vec<f64>, JsError> {
    Ok(level(i)?.target())
}

/// A shape's sizes at the start of a puzzle, in slider order
#[wasm_bindgen(js_name = startSizes)]
pub fn start_sizes(kind: &str) -> Result<Vec<f64>, JsError> {
    let shape =
        start_shape(kind).ok_or_else(|| JsError::new("not a shape kind"))?;
    Ok(match shape {
        Shape::Circle { r } => vec![r],
        Shape::Ellipse { a, b } => vec![a, b],
        Shape::Rect { w, h } => vec![w, h],
        Shape::Polygon { sides, r } => vec![sides as f64, r],
        Shape::Reuleaux { width } => vec![width],
        Shape::Stepped { big, small, steps } => vec![big, small, steps as f64],
    })
}

fn points(flat: &[f64]) -> Vec<crate::Point> {
    flat.as_chunks::<2>()
        .0
        .iter()
        .map(|&[x, y]| (x, y))
        .collect()
}

/// Where a flat plate rests on an outline (x, y, x, y, …) turned by
/// `angle` radians: for drawing the turning part between samples
#[wasm_bindgen(js_name = plateAt)]
pub fn plate_at(outline: &[f64], angle: f64) -> f64 {
    crate::geometry::plate(&points(outline), angle)
}

/// The pointer's reading on an outline turned by `angle` radians, or NaN
#[wasm_bindgen(js_name = pointerAt)]
pub fn pointer_at(outline: &[f64], angle: f64) -> f64 {
    crate::geometry::pointer(&points(outline), angle).unwrap_or(f64::NAN)
}

/// A shape the player builds: the outline of the polygon through
/// `corners` (x, y, x, y, … centred on the shape), mounted, as x, y, …
#[wasm_bindgen(js_name = customOutline)]
pub fn custom_outline(
    corners: &[f64],
    axle_x: f64,
    axle_y: f64,
    turn: f64,
) -> Result<Vec<f64>, JsError> {
    let pts = custom(corners, axle_x, axle_y, turn)?;
    Ok(pts.into_iter().flat_map(|(x, y)| [x, y]).collect())
}

/// The wave of a shape the player builds
#[wasm_bindgen(js_name = customWave)]
pub fn custom_wave(
    corners: &[f64],
    axle_x: f64,
    axle_y: f64,
    turn: f64,
    pointer: bool,
) -> Result<Vec<f64>, JsError> {
    let pts = custom(corners, axle_x, axle_y, turn)?;
    let w = crate::geometry::wave_of(&pts, reading(pointer));
    Ok(w.into_iter().map(|v| v.unwrap_or(f64::NAN)).collect())
}

/// Where a player's own shape starts, as x, y, …
#[wasm_bindgen(js_name = customStart)]
pub fn custom_start() -> Vec<f64> {
    crate::geometry::CUSTOM_START
        .iter()
        .flat_map(|&(x, y)| [x, y])
        .collect()
}

fn custom(
    corners: &[f64],
    axle_x: f64,
    axle_y: f64,
    turn: f64,
) -> Result<Vec<crate::Point>, JsError> {
    let outline = crate::geometry::polygon_outline(&points(corners))
        .ok_or_else(|| JsError::new("a shape needs three corners"))?;
    Ok(crate::geometry::mount_points(
        outline,
        Mount {
            axle_x,
            axle_y,
            turn,
        },
    ))
}
