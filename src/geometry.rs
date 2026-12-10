//! Shapes, how they are mounted on an axle, and the waves they trace.

use std::f64::consts::{FRAC_PI_2, TAU};

/// A point in millimetres, y up
pub type Point = (f64, f64);

/// Waves are sampled once per degree, 0° through 360° inclusive
pub const SAMPLES: usize = 360;

/// A shape, centred on the origin. Sizes are in millimetres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Circle {
        r: f64,
    },
    /// Half width `a`, half height `b`
    Ellipse {
        a: f64,
        b: f64,
    },
    Rect {
        w: f64,
        h: f64,
    },
    /// A regular polygon with a corner straight up
    Polygon {
        sides: u32,
        r: f64,
    },
    /// A Reuleaux triangle: the same width in every direction
    Reuleaux {
        width: f64,
    },
    /// Sectors alternating `big` and `small` radius, joined by straight
    /// radial steps; `steps` big sectors in all
    Stepped {
        big: f64,
        small: f64,
        steps: u32,
    },
}

impl Shape {
    /// The short name the web page uses: circle, ellipse, rect, polygon,
    /// reuleaux, step
    pub fn kind(&self) -> &'static str {
        match self {
            Shape::Circle { .. } => "circle",
            Shape::Ellipse { .. } => "ellipse",
            Shape::Rect { .. } => "rect",
            Shape::Polygon { .. } => "polygon",
            Shape::Reuleaux { .. } => "reuleaux",
            Shape::Stepped { .. } => "step",
        }
    }

    /// A shape from its kind and its sizes, in the order the page's
    /// sliders give them. `None` for an unknown kind, missing sizes, or
    /// sizes that make no shape.
    pub fn from_params(kind: &str, p: &[f64]) -> Option<Shape> {
        let ok = |v: f64| v.is_finite() && v > 0.0;
        let count = |v: f64, lo: u32, hi: u32| {
            let n = v.round();
            (n >= lo as f64 && n <= hi as f64).then_some(n as u32)
        };
        let shape = match (kind, p) {
            ("circle", [r, ..]) => Shape::Circle { r: *r },
            ("ellipse", [a, b, ..]) => Shape::Ellipse { a: *a, b: *b },
            ("rect", [w, h, ..]) => Shape::Rect { w: *w, h: *h },
            ("polygon", [n, r, ..]) => Shape::Polygon {
                sides: count(*n, 3, 64)?,
                r: *r,
            },
            ("reuleaux", [w, ..]) => Shape::Reuleaux { width: *w },
            ("step", [big, small, n, ..]) => Shape::Stepped {
                big: *big,
                small: *small,
                steps: count(*n, 1, 32)?,
            },
            _ => return None,
        };
        let sizes_ok = match shape {
            Shape::Circle { r } => ok(r),
            Shape::Ellipse { a, b } => ok(a) && ok(b),
            Shape::Rect { w, h } => ok(w) && ok(h),
            Shape::Polygon { r, .. } => ok(r),
            Shape::Reuleaux { width } => ok(width),
            Shape::Stepped { big, small, .. } => ok(big) && ok(small),
        };
        sizes_ok.then_some(shape)
    }

    /// The outline, anticlockwise, as points along every edge
    pub fn outline(&self) -> Vec<Point> {
        let n = SAMPLES;
        let mut pts = Vec::with_capacity(n + 64);
        let edge = |a: Point, b: Point, k: usize, pts: &mut Vec<Point>| {
            for i in 0..k {
                let t = i as f64 / k as f64;
                pts.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
            }
        };
        match *self {
            Shape::Circle { r } => {
                for i in 0..n {
                    let a = i as f64 * TAU / n as f64;
                    pts.push((r * a.cos(), r * a.sin()));
                }
            }
            Shape::Ellipse { a, b } => {
                for i in 0..n {
                    let t = i as f64 * TAU / n as f64;
                    pts.push((a * t.cos(), b * t.sin()));
                }
            }
            Shape::Rect { w, h } => {
                let (x, y) = (w / 2.0, h / 2.0);
                let c = [(x, y), (-x, y), (-x, -y), (x, -y)];
                for i in 0..4 {
                    edge(c[i], c[(i + 1) % 4], 90, &mut pts);
                }
            }
            Shape::Polygon { sides, r } => {
                let k = sides as usize;
                let c: Vec<Point> = (0..k)
                    .map(|i| {
                        let a = FRAC_PI_2 + i as f64 * TAU / k as f64;
                        (r * a.cos(), r * a.sin())
                    })
                    .collect();
                for i in 0..k {
                    edge(c[i], c[(i + 1) % k], n.div_ceil(k), &mut pts);
                }
            }
            Shape::Reuleaux { width } => {
                let big = width / 3f64.sqrt();
                let v: Vec<Point> = (0..3)
                    .map(|i| {
                        let a = FRAC_PI_2 + i as f64 * TAU / 3.0;
                        (big * a.cos(), big * a.sin())
                    })
                    .collect();
                // Each arc is centred on one corner and joins the other two
                for i in 0..3 {
                    let (c, a1, a2) = (v[i], v[(i + 1) % 3], v[(i + 2) % 3]);
                    let s = (a1.1 - c.1).atan2(a1.0 - c.0);
                    let mut e = (a2.1 - c.1).atan2(a2.0 - c.0);
                    if e < s {
                        e += TAU;
                    }
                    for k in 0..120 {
                        let a = s + (e - s) * k as f64 / 120.0;
                        pts.push((
                            c.0 + width * a.cos(),
                            c.1 + width * a.sin(),
                        ));
                    }
                }
            }
            Shape::Stepped { big, small, steps } => {
                let k = steps as usize * 2;
                let span = TAU / k as f64;
                for j in 0..k {
                    let (rad, next) = if j % 2 == 0 {
                        (big, small)
                    } else {
                        (small, big)
                    };
                    for i in 0..40 {
                        let a = (j as f64 + i as f64 / 40.0) * span;
                        pts.push((rad * a.cos(), rad * a.sin()));
                    }
                    let a1 = (j + 1) as f64 * span;
                    for i in 0..15 {
                        let d = rad + (next - rad) * i as f64 / 15.0;
                        pts.push((d * a1.cos(), d * a1.sin()));
                    }
                }
            }
        }
        pts
    }
}

/// Where the axle goes, and how the shape is turned before it starts
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mount {
    /// The axle's place relative to the shape's centre, in millimetres
    pub axle_x: f64,
    pub axle_y: f64,
    /// The shape's starting turn, in degrees anticlockwise
    pub turn: f64,
}

/// How the wave is read off the turning shape
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading {
    /// A flat plate resting on the highest point, like a cam follower
    Plate,
    /// A pointer reading the edge straight above the axle
    Pointer,
}

/// A shape on its axle
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub shape: Shape,
    pub mount: Mount,
}

impl Part {
    pub const fn new(shape: Shape, mount: Mount) -> Part {
        Part { shape, mount }
    }

    /// The outline with the axle at the origin
    pub fn outline(&self) -> Vec<Point> {
        mount_points(self.shape.outline(), self.mount)
    }

    /// The wave over one turn, one value per degree from 0° to 360°.
    /// `None` where a pointer finds no edge (the axle is outside the
    /// shape).
    pub fn wave(&self, reading: Reading) -> Vec<Option<f64>> {
        wave_of(&self.outline(), reading)
    }
}

/// Turns an outline (centred on its shape) to its start angle and moves it
/// so the axle is at the origin
pub fn mount_points(pts: Vec<Point>, mount: Mount) -> Vec<Point> {
    let Mount {
        axle_x,
        axle_y,
        turn,
    } = mount;
    let (s, c) = turn.to_radians().sin_cos();
    pts.into_iter()
        .map(|(x, y)| (x * c - y * s - axle_x, x * s + y * c - axle_y))
        .collect()
}

/// The wave of an outline (axle at the origin) over one turn
pub fn wave_of(pts: &[Point], reading: Reading) -> Vec<Option<f64>> {
    (0..=SAMPLES)
        .map(|i| {
            let a = (i as f64).to_radians();
            match reading {
                Reading::Plate => Some(plate(pts, a)),
                Reading::Pointer => pointer(pts, a),
            }
        })
        .collect()
}

/// The outline of a shape the player builds: a polygon through `corners`
/// in order, as points along its edges. `None` for fewer than three
/// corners or a corner that is not a number.
pub fn polygon_outline(corners: &[Point]) -> Option<Vec<Point>> {
    if corners.len() < 3
        || corners
            .iter()
            .any(|(x, y)| !x.is_finite() || !y.is_finite())
    {
        return None;
    }
    const PER_EDGE: usize = 30;
    let mut pts = Vec::with_capacity(corners.len() * PER_EDGE);
    for (i, &(ax, ay)) in corners.iter().enumerate() {
        let (bx, by) = corners[(i + 1) % corners.len()];
        for k in 0..PER_EDGE {
            let t = k as f64 / PER_EDGE as f64;
            pts.push((ax + (bx - ax) * t, ay + (by - ay) * t));
        }
    }
    Some(pts)
}

/// Where a player's own shape starts: a lopsided quadrilateral, which
/// solves no level
pub const CUSTOM_START: [Point; 4] =
    [(60.0, 0.0), (0.0, 50.0), (-45.0, 0.0), (0.0, -35.0)];

/// The height of the highest point of `pts` once turned anticlockwise by
/// `angle` radians about the origin: where a flat plate rests
pub fn plate(pts: &[Point], angle: f64) -> f64 {
    let (s, c) = angle.sin_cos();
    pts.iter()
        .map(|&(x, y)| x * s + y * c)
        .fold(f64::NEG_INFINITY, f64::max)
}

/// The distance from the origin straight up to the outline once turned by
/// `angle`: the farthest crossing, or `None` if the line misses it
pub fn pointer(pts: &[Point], angle: f64) -> Option<f64> {
    // Straight up after turning is this direction before turning
    let (dx, dy) = angle.sin_cos();
    let mut best: Option<f64> = None;
    for i in 0..pts.len() {
        let (ax, ay) = pts[i];
        let (bx, by) = pts[(i + 1) % pts.len()];
        let (ex, ey) = (bx - ax, by - ay);
        let den = dx * ey - dy * ex;
        if den.abs() < 1e-12 {
            continue;
        }
        let u = (ax * ey - ay * ex) / den;
        let v = (ax * dy - ay * dx) / den;
        if u >= 0.0 && (0.0..=1.0).contains(&v) && best.is_none_or(|b| u > b) {
            best = Some(u);
        }
    }
    best
}

/// How closely `wave` follows `target`, from 0 to 100: one minus the
/// root-mean-square difference over the target's half swing (at least
/// 5 mm, so a flat target can be scored). Any missing reading scores 0.
pub fn match_percent(wave: &[Option<f64>], target: &[f64]) -> u32 {
    assert_eq!(wave.len(), target.len(), "wave and target lengths");
    if wave.iter().any(Option::is_none) || target.is_empty() {
        return 0;
    }
    let (lo, hi) = target
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &g| {
            (lo.min(g), hi.max(g))
        });
    let sum: f64 = wave
        .iter()
        .zip(target)
        .map(|(v, g)| (v.unwrap() - g).powi(2))
        .sum();
    let rms = (sum / target.len() as f64).sqrt();
    let swing = ((hi - lo) / 2.0).max(5.0);
    (100.0 * (1.0 - rms / swing)).round().max(0.0) as u32
}

/// Stars for a match: a level is solved at 95%
pub fn stars(percent: u32) -> u8 {
    match percent {
        99.. => 3,
        97..=98 => 2,
        95..=96 => 1,
        _ => 0,
    }
}

/// The explorer's ready-made targets, by name: sine1 to sine4 (a sine once
/// to four times a turn) and square1, square2
pub fn named_target(name: &str) -> Option<Vec<f64>> {
    let f: fn(f64) -> f64 = match name {
        "sine1" => |t| 60.0 + 25.0 * t.sin(),
        "sine2" => |t| 55.0 + 15.0 * (2.0 * t).cos(),
        "sine3" => |t| 55.0 + 8.5 * (3.0 * t).cos(),
        "sine4" => |t| 60.0 - 10.0 * (4.0 * t).cos(),
        "square1" => |t| square(t, 1),
        "square2" => |t| square(t, 2),
        _ => return None,
    };
    Some((0..=SAMPLES).map(|i| f((i as f64).to_radians())).collect())
}

/// High (80) where a pointer meets a big sector of a stepped disc with
/// `n` steps, low (40) elsewhere
fn square(t: f64, n: u32) -> f64 {
    let a = (90.0 - t.to_degrees()).rem_euclid(360.0);
    if ((a / (180.0 / n as f64)).floor() as u32).is_multiple_of(2) {
        80.0
    } else {
        40.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(shape: Shape, axle_x: f64, axle_y: f64, turn: f64) -> Part {
        Part::new(
            shape,
            Mount {
                axle_x,
                axle_y,
                turn,
            },
        )
    }

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    #[test]
    fn test_centred_circle_is_flat() {
        let w =
            part(Shape::Circle { r: 60.0 }, 0.0, 0.0, 0.0).wave(Reading::Plate);
        assert_eq!(w.len(), SAMPLES + 1);
        assert!(w.iter().all(|v| close(v.unwrap(), 60.0, 1e-9)));
    }

    #[test]
    fn test_off_centre_circle_is_a_sine() {
        let w = part(Shape::Circle { r: 60.0 }, -25.0, 0.0, 0.0)
            .wave(Reading::Plate);
        for (i, v) in w.iter().enumerate() {
            let want = 60.0 + 25.0 * (i as f64).to_radians().sin();
            assert!(close(v.unwrap(), want, 0.05), "{i}°: {v:?} vs {want}");
        }
        let sine = named_target("sine1").unwrap();
        assert_eq!(match_percent(&w, &sine), 100);
    }

    #[test]
    fn test_shapes_against_targets() {
        let score = |p: Part, r, t| {
            match_percent(&p.wave(r), &named_target(t).unwrap())
        };
        let ellipse = part(Shape::Ellipse { a: 70.0, b: 40.0 }, 0.0, 0.0, 90.0);
        assert_eq!(score(ellipse, Reading::Plate, "sine2"), 92);
        let reuleaux = part(Shape::Reuleaux { width: 110.0 }, 0.0, 0.0, 0.0);
        assert_eq!(score(reuleaux, Reading::Plate, "sine3"), 97);
        let step = Shape::Stepped {
            big: 80.0,
            small: 40.0,
            steps: 1,
        };
        assert_eq!(
            score(part(step, 0.0, 0.0, 0.0), Reading::Pointer, "square1"),
            100
        );
        assert_eq!(
            score(part(step, 0.0, 0.0, 0.0), Reading::Plate, "square1"),
            17
        );
        let two = Shape::Stepped {
            big: 80.0,
            small: 40.0,
            steps: 2,
        };
        assert_eq!(
            score(part(two, 0.0, 0.0, 0.0), Reading::Pointer, "square2"),
            100
        );
    }

    #[test]
    fn test_square_and_rectangle() {
        let w = part(Shape::Rect { w: 100.0, h: 100.0 }, 0.0, 0.0, 0.0)
            .wave(Reading::Plate);
        assert!(close(w[0].unwrap(), 50.0, 1e-9)); // a flat side up
        assert!(close(w[45].unwrap(), 50.0 * 2f64.sqrt(), 1e-9)); // a corner
        let w = part(Shape::Rect { w: 130.0, h: 60.0 }, 0.0, 0.0, 0.0)
            .wave(Reading::Plate);
        assert!(close(w[0].unwrap(), 30.0, 1e-9)); // the long side up
        assert!(close(w[90].unwrap(), 65.0, 1e-9)); // the short side up
    }

    // A plate rolls over a step: it can never jump
    #[test]
    fn test_plate_ramps_over_steps() {
        let p = part(
            Shape::Stepped {
                big: 80.0,
                small: 40.0,
                steps: 1,
            },
            0.0,
            0.0,
            0.0,
        );
        let plate = p.wave(Reading::Plate);
        let ptr = p.wave(Reading::Pointer);
        // Arcs are drawn as straight segments, so readings between their
        // corners sit a little inside the true circle
        assert!(close(ptr[89].unwrap(), 80.0, 0.1));
        assert!(close(ptr[91].unwrap(), 40.0, 0.1));
        assert!(close(plate[91].unwrap(), 80.0, 0.1));
        assert!(close(plate[120].unwrap(), 69.3, 0.1));
        let biggest_step = plate
            .windows(2)
            .map(|w| (w[1].unwrap() - w[0].unwrap()).abs())
            .fold(0.0, f64::max);
        assert!(biggest_step < 1.5, "{biggest_step}");
    }

    #[test]
    fn test_pointer_misses_outside() {
        let w = part(Shape::Circle { r: 20.0 }, 50.0, 0.0, 0.0)
            .wave(Reading::Pointer);
        assert!(w.iter().any(Option::is_none));
        assert!(w.iter().any(Option::is_some));
        assert_eq!(match_percent(&w, &[60.0; SAMPLES + 1]), 0);
    }

    #[test]
    fn test_from_params() {
        assert_eq!(
            Shape::from_params("ellipse", &[70.0, 40.0]),
            Some(Shape::Ellipse { a: 70.0, b: 40.0 })
        );
        assert_eq!(
            Shape::from_params("step", &[80.0, 40.0, 2.0]),
            Some(Shape::Stepped {
                big: 80.0,
                small: 40.0,
                steps: 2
            })
        );
        assert_eq!(Shape::from_params("circle", &[]), None);
        assert_eq!(Shape::from_params("circle", &[-1.0]), None);
        assert_eq!(Shape::from_params("polygon", &[2.0, 50.0]), None);
        assert_eq!(Shape::from_params("blob", &[1.0]), None);
        assert_eq!(Shape::Circle { r: 1.0 }.kind(), "circle");
    }

    #[test]
    fn test_custom_square_matches_rect() {
        let corners =
            [(45.0, 45.0), (-45.0, 45.0), (-45.0, -45.0), (45.0, -45.0)];
        let mine = wave_of(
            &mount_points(polygon_outline(&corners).unwrap(), Mount::default()),
            Reading::Plate,
        );
        let rect = part(Shape::Rect { w: 90.0, h: 90.0 }, 0.0, 0.0, 0.0)
            .wave(Reading::Plate);
        for (a, b) in mine.iter().zip(&rect) {
            assert!(close(a.unwrap(), b.unwrap(), 1e-9));
        }
    }

    // A dent shows to the pointer; the plate rides over it
    #[test]
    fn test_custom_dent() {
        let corners = [
            (50.0, 0.0),
            (50.0, 50.0),
            (0.0, 10.0), // the dent, straight up from the axle
            (-50.0, 50.0),
            (-50.0, 0.0),
            (-50.0, -50.0),
            (50.0, -50.0),
        ];
        let pts = polygon_outline(&corners).unwrap();
        assert!(close(pointer(&pts, 0.0).unwrap(), 10.0, 1e-9));
        assert!(close(plate(&pts, 0.0), 50.0, 1e-9));
    }

    #[test]
    fn test_custom_needs_three_corners() {
        assert!(polygon_outline(&[(0.0, 0.0), (1.0, 1.0)]).is_none());
        assert!(
            polygon_outline(&[(0.0, 0.0), (1.0, 1.0), (f64::NAN, 0.0)])
                .is_none()
        );
        assert!(polygon_outline(&CUSTOM_START).is_some());
    }

    #[test]
    fn test_stars() {
        assert_eq!(
            [100, 99, 98, 97, 96, 95, 94, 0].map(stars),
            [3, 3, 2, 2, 1, 1, 0, 0]
        );
    }
}
