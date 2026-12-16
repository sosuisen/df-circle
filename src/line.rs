use std::f64::consts::TAU;
use std::fmt::Write;

use crate::curve::{Point, step_to, trace};
use crate::noise::Noise;
use crate::outline::Outline;
use crate::random::Random;

const THINNEST: f64 = 0.2;
const RANGE_SAMPLES: i32 = 360;
const DASH_PERIOD: f64 = 5.;
const DASH_PART: f64 = 0.6;
const DOT_PERIOD: f64 = 2.;
const MOST_MARKS: f64 = 4000.;

/// A line along an outline. Its width can change on the way.
pub struct Line<'a> {
    outline: &'a Outline,
    inset: f64,
    width: Width,
}

/// The width of a line for each angle.
pub struct Width {
    widest: f64,
    wobble: f64,
    noise: Noise,
    lowest: f64,
    highest: f64,
}

impl Width {
    /// Returns a width that is never above `widest`. `wobble` is from 0 to 1.
    pub fn new(widest: f64, wobble: f64, random: &mut Random) -> Self {
        let noise = Noise::new([3., 4., 5., 7., 9.], random);
        let values = (0..RANGE_SAMPLES)
            .map(|sample| noise.value(TAU * f64::from(sample) / f64::from(RANGE_SAMPLES)));
        let (lowest, highest) = values.fold((1., -1.), |(lowest, highest), value| {
            (value.min(lowest), value.max(highest))
        });
        Self {
            widest,
            wobble,
            noise,
            lowest,
            highest,
        }
    }

    fn at(&self, angle: f64) -> f64 {
        let thinning = (self.noise.value(angle) - self.lowest) / (self.highest - self.lowest);
        self.widest * (1. - self.wobble * (1. - THINNEST) * thinning.clamp(0., 1.))
    }
}

impl<'a> Line<'a> {
    /// Returns a line whose middle is the outline, moved into it by `inset`.
    pub fn new(outline: &'a Outline, inset: f64, width: Width) -> Self {
        Self {
            outline,
            inset,
            width,
        }
    }

    /// Returns the path data of the whole line.
    pub fn solid(&self) -> String {
        let mut path = String::new();
        step_to(&mut path, 'M', self.outer(0.));
        trace(
            &mut path,
            |angle| self.outer(angle),
            &self.outline.stops(0., TAU),
        );
        path.push('Z');
        step_to(&mut path, 'M', self.inner(TAU));
        trace(
            &mut path,
            |angle| self.inner(angle),
            &self.outline.stops(TAU, 0.),
        );
        path.push('Z');
        path
    }

    /// Returns the path data of dashes along the line.
    pub fn dashes(&self) -> String {
        let ruler = self.outline.ruler();
        let (count, period) = fit(ruler.length(), self.width.widest * DASH_PERIOD);
        let mut path = String::new();
        for index in 0..count {
            let start = period * f64::from(index);
            let from = ruler.angle_at(start);
            let to = ruler.angle_at(start + period * DASH_PART);
            step_to(&mut path, 'M', self.outer(from));
            trace(
                &mut path,
                |angle| self.outer(angle),
                &self.outline.stops(from, to),
            );
            step_to(&mut path, 'L', self.inner(to));
            trace(
                &mut path,
                |angle| self.inner(angle),
                &self.outline.stops(to, from),
            );
            path.push('Z');
        }
        path
    }

    /// Returns the path data of dots along the line.
    pub fn dots(&self) -> String {
        let ruler = self.outline.ruler();
        let (count, period) = fit(ruler.length(), self.width.widest * DOT_PERIOD);
        let mut path = String::new();
        for index in 0..count {
            let angle = ruler.angle_at(period * f64::from(index));
            let center = self.outline.position(angle, self.inset);
            let width = self.width.at(angle);
            let radius = width / 2.;
            let left = Point {
                x: center.x - radius,
                y: center.y,
            };
            step_to(&mut path, 'M', left);
            let _ = write!(
                path,
                "a{radius:.3} {radius:.3} 0 1 1 {width:.3} 0a{radius:.3} {radius:.3} 0 1 1 -{width:.3} 0Z"
            );
        }
        path
    }

    fn outer(&self, angle: f64) -> Point {
        self.edge(angle, 0.5)
    }

    fn inner(&self, angle: f64) -> Point {
        self.edge(angle, -0.5)
    }

    fn edge(&self, angle: f64, side: f64) -> Point {
        self.outline
            .beside(angle, self.inset, self.width.at(angle) * side)
    }
}

/// Returns how many periods near `wanted` fit into `length`, and the exact period.
/// There are never more than `MOST_MARKS` periods.
fn fit(length: f64, wanted: f64) -> (i32, f64) {
    let count = (length / wanted).round().clamp(1., MOST_MARKS);
    (count as i32, length / count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outline::Size;

    const CENTER: f64 = 50.;
    const RADIUS: f64 = 40.;

    fn widths(wobble: f64, seed: u32) -> Vec<f64> {
        let width = Width::new(10., wobble, &mut Random::new(seed));
        (0..3600)
            .map(|index| width.at(f64::from(index).to_radians() / 10.))
            .collect()
    }

    fn with_line<T>(widest: f64, wobble: f64, look: impl Fn(&Line) -> T) -> T {
        with_line_in(100., 100., widest, wobble, look)
    }

    fn with_line_in<T>(
        width: f64,
        height: f64,
        widest: f64,
        wobble: f64,
        look: impl Fn(&Line) -> T,
    ) -> T {
        let mut random = Random::new(42);
        let size = Size { width, height };
        let outline = Outline::new(size, 10., wobble, &mut random);
        look(&Line::new(
            &outline,
            0.,
            Width::new(widest, wobble, &mut random),
        ))
    }

    // 太さのゆらぎが0のとき、太さはどこでも指定した値である。
    #[test]
    fn width_without_wobble_is_the_same_everywhere() {
        assert!(widths(0., 1).iter().all(|width| *width == 10.));
    }

    // 太さのゆらぎが最大のとき、太さは指定した値からその2割まで変わる。
    #[test]
    fn width_with_full_wobble_goes_from_the_given_value_to_a_fifth_of_it() {
        for seed in 0..200 {
            let widths = widths(1., seed);
            let thinnest = widths.iter().copied().fold(f64::INFINITY, f64::min);
            let widest = widths.iter().copied().fold(0., f64::max);

            assert!((thinnest - 2.).abs() < 0.01);
            assert!((widest - 10.).abs() < 0.01);
        }
    }

    // 線の外側の縁は、ゆらぎによらず、円の半径に太さの半分を足した範囲に収まる。
    #[test]
    fn outer_edge_stays_inside_the_circle_and_half_the_width() {
        for wobble in [0., 1.] {
            with_line(10., wobble, |line| {
                for degree in 0..360 {
                    let point = line.outer(f64::from(degree).to_radians());
                    let distance = (point.x - CENTER).hypot(point.y - CENTER);
                    assert!(distance <= RADIUS + 5. + 1e-9);
                }
            });
        }
    }

    // 正円の破線と点線は、円周を太さの5倍と2倍の周期で割った数になる。
    #[test]
    fn dashes_and_dots_fit_around_the_circle() {
        for (widest, dashes, dots) in [(0.5, 101, 251), (2., 25, 63), (40., 1, 3)] {
            with_line(widest, 0., |line| {
                assert_eq!(line.dashes().matches('M').count(), dashes);
                assert_eq!(line.dots().matches('M').count(), dots);
            });
        }
    }

    // 楕円でも、線の外側と内側の縁の間は、どこでも指定した太さである。
    #[test]
    fn line_around_an_ellipse_has_the_same_width_everywhere() {
        for (width, height) in [(300., 100.), (100., 300.)] {
            with_line_in(width, height, 10., 0., |line| {
                for degree in 0..360 {
                    let angle = f64::from(degree).to_radians();
                    let (outer, inner) = (line.outer(angle), line.inner(angle));
                    assert!(((outer.x - inner.x).hypot(outer.y - inner.y) - 10.).abs() < 1e-9);
                }
            });
        }
    }

    // 大きな枠の細い線でも、破線と点線の数は4000までである。
    #[test]
    fn dashes_and_dots_stop_at_the_limit_in_a_large_frame() {
        with_line_in(16384., 16384., 0.5, 0., |line| {
            assert_eq!(line.dashes().matches('M').count(), 4000);
            assert_eq!(line.dots().matches('M').count(), 4000);
        });
    }
}
