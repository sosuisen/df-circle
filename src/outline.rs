use std::f64::consts::TAU;

use crate::curve::{Point, step_to, trace};
use crate::noise::Noise;
use crate::random::Random;

const LENGTH_SAMPLES: i32 = 720;
const DEEPEST_DENT: f64 = 0.2;
const LONGEST_STEP: f64 = TAU / 48.;
const FINEST_DIVISION: f64 = 8.;

/// The width and the height of a picture.
#[derive(Clone, Copy)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

impl Size {
    pub fn short_side(self) -> f64 {
        self.width.min(self.height)
    }
}

/// A closed curve in the middle of a picture. It is an ellipse when the wobble is 0.
pub struct Outline {
    center: Point,
    radius_x: f64,
    radius_y: f64,
    wobble: f64,
    noise: Noise,
}

/// The distance along an outline for evenly spaced angles.
pub struct Ruler(Vec<f64>);

impl Outline {
    /// Returns an outline that keeps `margin` to the sides of the picture. `wobble` is from 0 to 1.
    pub fn new(size: Size, margin: f64, wobble: f64, random: &mut Random) -> Self {
        let center = Point {
            x: size.width / 2.,
            y: size.height / 2.,
        };
        Self {
            center,
            radius_x: center.x - margin,
            radius_y: center.y - margin,
            wobble,
            noise: Noise::new([2., 3., 4., 5., 6.], random),
        }
    }

    /// Returns the path data of the outline.
    pub fn path(&self) -> String {
        let mut path = String::new();
        step_to(&mut path, 'M', self.position(0., 0.));
        trace(
            &mut path,
            |angle| self.position(angle, 0.),
            &self.stops(0., TAU),
        );
        path.push('Z');
        path
    }

    /// Returns the point at the angle, moved into the outline by `inset`.
    pub fn position(&self, angle: f64, inset: f64) -> Point {
        let dent = self.dent(angle);
        let normal = self.plain_normal(angle);
        let keeps_side = inset < self.short_radius() - dent;
        let moved = |radius: f64, part: f64, normal: f64| {
            let value = (radius - dent) * part - inset * normal;
            if keeps_side && value * part < 0. {
                0.
            } else {
                value
            }
        };
        Point {
            x: self.center.x + moved(self.radius_x, angle.sin(), normal.x),
            y: self.center.y + moved(self.radius_y, -angle.cos(), normal.y),
        }
    }

    /// Returns the point at the angle, moved by `distance` out of the line that lies `inset` inside
    /// the outline.
    pub fn beside(&self, angle: f64, inset: f64, distance: f64) -> Point {
        let point = self.position(angle, inset - distance);
        let (normal, plain) = (self.normal(angle), self.plain_normal(angle));
        Point {
            x: point.x + distance * (normal.x - plain.x),
            y: point.y + distance * (normal.y - plain.y),
        }
    }

    /// Returns the angles from `from` to `to` at which a path along the outline is divided.
    /// They are closer together at the sharp ends of an ellipse.
    pub fn stops(&self, from: f64, to: f64) -> Vec<f64> {
        let stretch = (self.radius_y / self.radius_x).sqrt();
        let division = stretch.max(1. / stretch).min(FINEST_DIVISION);
        let (start, end) = (warp(from, stretch), warp(to, stretch));
        let steps = ((end - start).abs() / LONGEST_STEP * division - 1e-9)
            .ceil()
            .max(1.) as i32;
        let step = (end - start) / f64::from(steps);
        let between = (1..steps).map(|index| warp(start + step * f64::from(index), 1. / stretch));
        std::iter::once(from)
            .chain(between)
            .chain(std::iter::once(to))
            .collect()
    }

    fn normal(&self, angle: f64) -> Point {
        let velocity = self.velocity(angle);
        let speed = velocity.x.hypot(velocity.y);
        Point {
            x: velocity.y / speed,
            y: -velocity.x / speed,
        }
    }

    pub fn ruler(&self) -> Ruler {
        let step = TAU / f64::from(LENGTH_SAMPLES);
        let speed = |sample: i32| {
            let velocity = self.velocity(step * f64::from(sample));
            velocity.x.hypot(velocity.y)
        };
        let mut distances = vec![0.];
        let mut distance = 0.;
        let mut before = speed(0);
        for sample in 1..=LENGTH_SAMPLES {
            let after = speed(sample);
            distance += (before + after) / 2. * step;
            distances.push(distance);
            before = after;
        }
        Ruler(distances)
    }

    fn velocity(&self, angle: f64) -> Point {
        let dent = self.dent(angle);
        let slope = self.deepest_dent() * self.noise.slope(angle) / 2.;
        Point {
            x: (self.radius_x - dent) * angle.cos() - slope * angle.sin(),
            y: (self.radius_y - dent) * angle.sin() + slope * angle.cos(),
        }
    }

    fn plain_normal(&self, angle: f64) -> Point {
        let (x, y) = (self.radius_y * angle.sin(), -self.radius_x * angle.cos());
        let length = x.hypot(y);
        Point {
            x: x / length,
            y: y / length,
        }
    }

    fn dent(&self, angle: f64) -> f64 {
        self.deepest_dent() * (1. + self.noise.value(angle)) / 2.
    }

    fn deepest_dent(&self) -> f64 {
        self.short_radius() * self.wobble * DEEPEST_DENT
    }

    fn short_radius(&self) -> f64 {
        self.radius_x.min(self.radius_y)
    }
}

/// Returns the angle whose tangent is `stretch` times the tangent of `angle`, in the same turn.
fn warp(angle: f64, stretch: f64) -> f64 {
    let (sin, cos) = angle.sin_cos();
    angle + ((stretch - 1.) * sin * cos).atan2(cos * cos + stretch * sin * sin)
}

impl Ruler {
    /// Returns the length of the whole outline.
    pub fn length(&self) -> f64 {
        self.0.last().copied().unwrap_or(0.)
    }

    /// Returns the angle at the distance from the start of the outline.
    pub fn angle_at(&self, distance: f64) -> f64 {
        let last = self.0.len() - 1;
        let next = self
            .0
            .partition_point(|passed| *passed <= distance)
            .clamp(1, last);
        let (before, after) = (self.0[next - 1], self.0[next]);
        let index = (next - 1) as f64 + (distance - before) / (after - before);
        TAU * index / last as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CENTER: f64 = 50.;
    const RADIUS: f64 = 40.;

    fn outline(wobble: f64, seed: u32) -> Outline {
        outline_in(100., 100., wobble, seed)
    }

    fn outline_in(width: f64, height: f64, wobble: f64, seed: u32) -> Outline {
        let size = Size { width, height };
        Outline::new(size, 10., wobble, &mut Random::new(seed))
    }

    fn distances(outline: &Outline) -> Vec<f64> {
        (0..360)
            .map(|degree| {
                let point = outline.position(f64::from(degree).to_radians(), 0.);
                (point.x - CENTER).hypot(point.y - CENTER)
            })
            .collect()
    }

    // ゆらぎが0のとき、シードによらず正円である。
    #[test]
    fn outline_without_wobble_is_a_circle_for_any_seed() {
        for seed in [0, 1, u32::MAX] {
            let outline = outline(0., seed);

            assert!(
                distances(&outline)
                    .iter()
                    .all(|distance| (distance - RADIUS).abs() < 1e-9)
            );
            assert!((outline.ruler().length() - TAU * RADIUS).abs() < 1e-9);
        }
    }

    // ゆらぎが最大のとき、輪郭は元の円の内側にあり、へこみは半径の2割までである。
    #[test]
    fn outline_with_full_wobble_stays_between_the_dent_limit_and_the_circle() {
        for seed in 0..200 {
            let distances = distances(&outline(1., seed));

            assert!(
                distances
                    .iter()
                    .all(|distance| (RADIUS * 0.8 - 1e-9..=RADIUS + 1e-9).contains(distance))
            );
            assert!(distances.iter().any(|distance| *distance < RADIUS - 1.));
        }
    }

    // 輪郭に沿った距離は、細かく分けた折れ線の長さと一致する。
    #[test]
    fn distance_along_the_outline_matches_a_fine_polyline() {
        let outline = outline(1., 42);
        let ruler = outline.ruler();

        for part in [0.1, 0.5, 1.] {
            let distance = ruler.length() * part;
            let end = ruler.angle_at(distance);
            let points: Vec<Point> = (0..=10_000)
                .map(|index| outline.position(end * f64::from(index) / 10_000., 0.))
                .collect();
            let polyline: f64 = points
                .windows(2)
                .map(|pair| (pair[1].x - pair[0].x).hypot(pair[1].y - pair[0].y))
                .sum();

            assert!((distance - polyline).abs() < 0.001);
        }
    }

    // 横長でも縦長でも、ゆらぎが0なら、余白を残して枠いっぱいの楕円である。
    #[test]
    fn outline_in_a_wide_and_a_tall_frame_is_an_ellipse() {
        for (width, height) in [(400., 100.), (100., 400.)] {
            let outline = outline_in(width, height, 0., 1);

            for degree in 0..360 {
                let point = outline.position(f64::from(degree).to_radians(), 0.);
                let x = (point.x - width / 2.) / (width / 2. - 10.);
                let y = (point.y - height / 2.) / (height / 2. - 10.);
                assert!((x.hypot(y) - 1.).abs() < 1e-9);
            }
        }
    }

    // ゆらぎのへこみは、横長の枠でも、短い半径の2割までである。
    #[test]
    fn wobble_of_a_wide_frame_is_limited_by_the_short_radius() {
        for seed in 0..50 {
            let (plain, wobbly) = (
                outline_in(1000., 100., 0., seed),
                outline_in(1000., 100., 1., seed),
            );
            for degree in 0..360 {
                let angle = f64::from(degree).to_radians();
                let (from, to) = (plain.position(angle, 0.), wobbly.position(angle, 0.));
                assert!((to.x - from.x).hypot(to.y - from.y) <= RADIUS * 0.2 + 1e-9);
            }
        }
    }

    // 楕円の内側に入れた線は、とがった端でも、長い軸の反対側へ出ない。
    #[test]
    fn inset_line_of_an_ellipse_does_not_cross_the_long_axis() {
        let outline = outline_in(1000., 100., 0., 1);

        for step in 0..3600 {
            let angle = f64::from(step).to_radians() / 10.;
            let y = outline.position(angle, 20.).y - 50.;
            assert!(y * -angle.cos() >= 0.);
        }
    }

    // 楕円の区切りは、始まりから終わりまで順に並び、とがった端で細かくなる。
    #[test]
    fn stops_of_an_ellipse_are_closer_at_the_sharp_ends() {
        let stops = outline_in(820., 100., 0., 1).stops(0., TAU);
        let gap_after = |angle: f64| {
            let index = stops.partition_point(|stop| *stop <= angle + 1e-9);
            stops[index] - stops[index - 1]
        };

        assert_eq!((stops[0], stops[stops.len() - 1]), (0., TAU));
        assert!(stops.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(gap_after(TAU / 4.) < gap_after(0.) / 5.);
    }
}
