use std::f64::consts::TAU;

use crate::curve::{Point, step_to, trace};
use crate::noise::Noise;
use crate::random::Random;

const LENGTH_SAMPLES: i32 = 720;
const DEEPEST_DENT: f64 = 0.2;

/// A closed curve around a center. It is a circle when the wobble is 0.
pub struct Outline {
    center: f64,
    radius: f64,
    wobble: f64,
    noise: Noise,
}

/// The distance along an outline for evenly spaced angles.
pub struct Ruler(Vec<f64>);

impl Outline {
    /// Returns an outline that stays inside `radius`. `wobble` is from 0 to 1.
    pub fn new(center: f64, radius: f64, wobble: f64, random: &mut Random) -> Self {
        Self {
            center,
            radius,
            wobble,
            noise: Noise::new([2., 3., 4., 5., 6.], random),
        }
    }

    /// Returns the path data of the outline.
    pub fn path(&self) -> String {
        let mut path = String::new();
        step_to(&mut path, 'M', self.position(0., 0.));
        trace(&mut path, |angle| self.position(angle, 0.), 0., TAU);
        path.push('Z');
        path
    }

    /// Returns the point at the angle, moved toward the center by `inset`.
    pub fn position(&self, angle: f64, inset: f64) -> Point {
        let reach = self.reach(angle) - inset;
        Point {
            x: self.center + reach * angle.sin(),
            y: self.center - reach * angle.cos(),
        }
    }

    /// Returns the direction of length 1 that points out of the outline at the angle.
    pub fn normal(&self, angle: f64) -> Point {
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
        let reach = self.reach(angle);
        let slope = -self.radius * self.wobble * DEEPEST_DENT * self.noise.slope(angle) / 2.;
        Point {
            x: slope * angle.sin() + reach * angle.cos(),
            y: reach * angle.sin() - slope * angle.cos(),
        }
    }

    fn reach(&self, angle: f64) -> f64 {
        self.radius * (1. - self.wobble * DEEPEST_DENT * (1. + self.noise.value(angle)) / 2.)
    }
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
        Outline::new(CENTER, RADIUS, wobble, &mut Random::new(seed))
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
}
