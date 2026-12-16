use std::fmt::Write;

const DIFFERENCE: f64 = 1e-4;

#[derive(Debug, Clone, Copy)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// Adds the curve through the angles of `stops` to the path data. The path must already be at its
/// start.
pub fn trace(path: &mut String, curve: impl Fn(f64) -> Point, stops: &[f64]) {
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
    for ends in stops.windows(2) {
        let (start, end) = (ends[0], ends[1]);
        let step = end - start;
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
