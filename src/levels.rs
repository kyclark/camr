//! The puzzle levels. Each target is the wave of a hidden solution, so
//! every level can be solved.

use crate::geometry::{Mount, Part, Reading, SAMPLES, Shape};

pub struct Level {
    pub name: &'static str,
    /// What the player is told
    pub brief: &'static str,
    pub reading: Reading,
    /// The shapes the player may use, by kind
    pub shapes: &'static [&'static str],
    pub solution: Part,
    pub hints: [&'static str; 2],
}

impl Level {
    /// The wave to match
    pub fn target(&self) -> Vec<f64> {
        self.solution
            .wave(self.reading)
            .into_iter()
            .map(|v| v.expect("a solution reads at every angle"))
            .collect()
    }
}

const fn on_centre(shape: Shape) -> Part {
    Part::new(
        shape,
        Mount {
            axle_x: 0.0,
            axle_y: 0.0,
            turn: 0.0,
        },
    )
}

const fn mounted(shape: Shape, axle_x: f64, axle_y: f64, turn: f64) -> Part {
    Part::new(
        shape,
        Mount {
            axle_x,
            axle_y,
            turn,
        },
    )
}

pub static LEVELS: [Level; 12] = [
    Level {
        name: "Flat out",
        brief: "Make a flat line at the right height.",
        reading: Reading::Plate,
        shapes: &["circle"],
        solution: on_centre(Shape::Circle { r: 50.0 }),
        hints: [
            "A circle turning on its centre never rises or falls.",
            "The line sits at the circle's radius.",
        ],
    },
    Level {
        name: "First wave",
        brief: "One smooth rise and fall each turn.",
        reading: Reading::Plate,
        shapes: &["circle"],
        solution: mounted(Shape::Circle { r: 60.0 }, -25.0, 0.0, 0.0),
        hints: [
            "Move the axle off the centre.",
            "The wave swings up and down by as much as the axle is \
             off-centre; its middle is the radius.",
        ],
    },
    Level {
        name: "Late start",
        brief: "The same kind of wave, but its lowest point comes first.",
        reading: Reading::Plate,
        shapes: &["circle"],
        solution: mounted(Shape::Circle { r: 55.0 }, 0.0, 20.0, 0.0),
        hints: [
            "Where the axle sits decides when the peak comes.",
            "Try moving the axle up instead of across.",
        ],
    },
    Level {
        name: "Twice around",
        brief: "Two rises each turn.",
        reading: Reading::Plate,
        shapes: &["circle", "ellipse"],
        solution: mounted(Shape::Ellipse { a: 70.0, b: 45.0 }, 0.0, 0.0, 90.0),
        hints: [
            "Two rises means the shape looks the same after half a turn.",
            "An ellipse: its half width and half height set the top and \
             bottom of the wave.",
        ],
    },
    Level {
        name: "Four arches",
        brief: "Rounded tops, sharp dips, four times a turn.",
        reading: Reading::Plate,
        shapes: &["ellipse", "rect", "polygon"],
        solution: on_centre(Shape::Rect { w: 90.0, h: 90.0 }),
        hints: [
            "Rounded tops come from corners, sharp dips from flat sides.",
            "A square. Its dips are half its side.",
        ],
    },
    Level {
        name: "Uneven dips",
        brief: "Every peak is the same height. The dips are not.",
        reading: Reading::Plate,
        shapes: &["ellipse", "rect"],
        solution: on_centre(Shape::Rect { w: 140.0, h: 70.0 }),
        hints: [
            "Different dips mean different sides.",
            "A rectangle: the dips are half its width and half its height.",
        ],
    },
    Level {
        name: "Three corners",
        brief: "Count the peaks.",
        reading: Reading::Plate,
        shapes: &["ellipse", "polygon", "reuleaux"],
        solution: on_centre(Shape::Polygon { sides: 3, r: 70.0 }),
        hints: [
            "Three corners, three peaks.",
            "A triangle. Its peaks are its radius; its dips are half that.",
        ],
    },
    Level {
        name: "Rounded triangle",
        brief: "Three gentle humps with no sharp dips.",
        reading: Reading::Plate,
        shapes: &["polygon", "reuleaux"],
        solution: on_centre(Shape::Reuleaux { width: 120.0 }),
        hints: [
            "Curved sides make the dips smooth.",
            "The Reuleaux shape: the same width every way, yet its top \
             still wobbles.",
        ],
    },
    Level {
        name: "Lopsided",
        brief: "Four arches, but they lean and differ.",
        reading: Reading::Plate,
        shapes: &["circle", "rect", "polygon"],
        solution: mounted(Shape::Rect { w: 80.0, h: 80.0 }, 20.0, 0.0, 0.0),
        hints: [
            "A shape with four corners, not turning on its centre.",
            "A square with its axle moved across.",
        ],
    },
    Level {
        name: "Snail drop",
        brief: "The pointer reads straight up from the axle. Make it jump.",
        reading: Reading::Pointer,
        shapes: &["circle", "step"],
        solution: on_centre(Shape::Stepped {
            big: 80.0,
            small: 50.0,
            steps: 1,
        }),
        hints: [
            "A smooth edge can only glide; a step makes the pointer drop.",
            "A stepped disc: one big half, one small half.",
        ],
    },
    Level {
        name: "Square, twice",
        brief: "Two jumps up and two down each turn.",
        reading: Reading::Pointer,
        shapes: &["step", "polygon"],
        solution: on_centre(Shape::Stepped {
            big: 75.0,
            small: 45.0,
            steps: 2,
        }),
        hints: [
            "Two big sectors, two small ones.",
            "A stepped disc with two steps.",
        ],
    },
    Level {
        name: "Ramps",
        brief: "Flat top, flat bottom, sloped sides, read by the plate.",
        reading: Reading::Plate,
        shapes: &["ellipse", "rect", "step"],
        solution: on_centre(Shape::Stepped {
            big: 80.0,
            small: 60.0,
            steps: 1,
        }),
        hints: [
            "The plate cannot jump, but it can roll over a step.",
            "A stepped disc again; the plate turns its steps into ramps.",
        ],
    },
];

/// Where each shape starts in a puzzle: never a solution
pub fn start_shape(kind: &str) -> Option<Shape> {
    Some(match kind {
        "circle" => Shape::Circle { r: 40.0 },
        "ellipse" => Shape::Ellipse { a: 50.0, b: 50.0 },
        "rect" => Shape::Rect { w: 60.0, h: 60.0 },
        "polygon" => Shape::Polygon { sides: 5, r: 40.0 },
        "reuleaux" => Shape::Reuleaux { width: 60.0 },
        "step" => Shape::Stepped {
            big: 60.0,
            small: 40.0,
            steps: 1,
        },
        _ => return None,
    })
}

const _: () = assert!(SAMPLES == 360, "levels were designed at 1° steps");

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::{match_percent, stars};

    #[test]
    fn test_every_level_is_solvable() {
        for level in &LEVELS {
            let target = level.target();
            assert_eq!(target.len(), SAMPLES + 1);
            let pct =
                match_percent(&level.solution.wave(level.reading), &target);
            assert_eq!(pct, 100, "{}", level.name);
            assert!(
                level.shapes.contains(&level.solution.shape.kind()),
                "{}: the solution's shape is offered",
                level.name
            );
        }
    }

    #[test]
    fn test_no_level_starts_solved() {
        for level in &LEVELS {
            let target = level.target();
            for kind in level.shapes {
                let start = on_centre(start_shape(kind).unwrap());
                let pct = match_percent(&start.wave(level.reading), &target);
                assert_eq!(
                    stars(pct),
                    0,
                    "{} starts at {pct}% with {kind}",
                    level.name
                );
            }
        }
    }

    // Every level also offers the player's own shape; its start must not
    // already pass
    #[test]
    fn test_custom_start_solves_nothing() {
        use crate::geometry::{
            CUSTOM_START, mount_points, polygon_outline, wave_of,
        };
        let pts = mount_points(
            polygon_outline(&CUSTOM_START).unwrap(),
            Mount::default(),
        );
        for level in &LEVELS {
            let pct =
                match_percent(&wave_of(&pts, level.reading), &level.target());
            assert_eq!(stars(pct), 0, "{} starts at {pct}%", level.name);
        }
    }

    // A player's own square solves "Four arches"
    #[test]
    fn test_custom_can_solve() {
        use crate::geometry::{mount_points, polygon_outline, wave_of};
        let level = LEVELS.iter().find(|l| l.name == "Four arches").unwrap();
        let corners =
            [(45.0, 45.0), (-45.0, 45.0), (-45.0, -45.0), (45.0, -45.0)];
        let pts =
            mount_points(polygon_outline(&corners).unwrap(), Mount::default());
        assert_eq!(
            match_percent(&wave_of(&pts, level.reading), &level.target()),
            100
        );
    }

    // Sliders move in whole millimetres and degrees, within their ranges
    #[test]
    fn test_solutions_are_on_the_sliders() {
        for level in &LEVELS {
            let Mount {
                axle_x,
                axle_y,
                turn,
            } = level.solution.mount;
            for v in [axle_x, axle_y, turn] {
                assert_eq!(v.fract(), 0.0, "{}", level.name);
            }
            assert!(axle_x.abs() <= 50.0 && axle_y.abs() <= 50.0);
            assert!((0.0..360.0).contains(&turn));
        }
    }
}
