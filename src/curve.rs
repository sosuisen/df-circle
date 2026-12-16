use std::f64::consts::TAU;
use std::fmt::Write;

const LONGEST_STEP: f64 = TAU / 48.;
const DIFFERENCE: f64 = 1e-4;

#[derive(Debug, Clone, Copy)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// Adds the curve between two angles to the path data. The path must already be at its start.
pub fn trace(path: &mut String, curve: impl Fn(f64) -> Point, from: f64, to: f64) {
    let steps = (((to - from).abs() / LONGEST_STEP - 1e-9).ceil() as i32).max(1);
    let step = (to - from) / f64::from(steps);
    let handle = |angle: f64, length: f64| {
        let (point, before, after) = (
            curve(angle),
            curve(angle - DIFFERENCE),
            curve(angle + DIFFERENCE),
        );
        let scale = length / (2. * DIFFERENCE);
        Point {
            x: point.x + (after.x - before.x) * scale,
            y: point.y + (after.y - before.y) * scale,
        }
    };
    for index in 0..steps {
        let start = from + step * f64::from(index);
        let end = start + step;
        let first = handle(start, step / 3.);
        let second = handle(end, -step / 3.);
        let point = curve(end);
        let _ = write!(
            path,
            "C{:.3} {:.3} {:.3} {:.3} {:.3} {:.3}",
            first.x, first.y, second.x, second.y, point.x, point.y,
        );
    }
}

/// Adds a step to the point, with the path command `M` or `L`.
pub fn step_to(path: &mut String, command: char, point: Point) {
    let _ = write!(path, "{command}{:.3} {:.3}", point.x, point.y);
}
