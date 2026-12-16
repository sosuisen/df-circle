use std::f64::consts::TAU;
use std::fmt::Write;

use crate::random::Random;

const SEGMENTS: i32 = 48;
const LENGTH_SAMPLES: i32 = 360;
const DEEPEST_DENT: f64 = 0.2;

/// A closed curve around a center. It is a circle when the wobble is 0.
pub struct Outline {
    center: f64,
    radius: f64,
    wobble: f64,
    waves: [Wave; 5],
}

struct Wave {
    frequency: f64,
    amplitude: f64,
    phase: f64,
}

struct Point {
    x: f64,
    y: f64,
}

impl Outline {
    /// Returns an outline that stays inside `radius`. `wobble` is from 0 to 1.
    pub fn new(center: f64, radius: f64, wobble: f64, seed: u32) -> Self {
        let mut random = Random::new(seed);
        let mut waves = [2., 3., 4., 5., 6.].map(|frequency| Wave {
            frequency,
            amplitude: (0.5 + 0.5 * random.next()) / frequency,
            phase: TAU * random.next(),
        });
        let total: f64 = waves.iter().map(|wave| wave.amplitude).sum();
        for wave in &mut waves {
            wave.amplitude /= total;
        }
        Self {
            center,
            radius,
            wobble,
            waves,
        }
    }

    /// Returns the path data of the outline, moved toward the center by `inset`.
    pub fn path(&self, inset: f64) -> String {
        let step = TAU / f64::from(SEGMENTS);
        let start = self.position(0., inset);
        let mut path = format!("M{:.3} {:.3}", start.x, start.y);
        for segment in 0..SEGMENTS {
            let from = step * f64::from(segment);
            let to = step * f64::from((segment + 1) % SEGMENTS);
            let (p0, v0) = (self.position(from, inset), self.velocity(from, inset));
            let (p3, v3) = (self.position(to, inset), self.velocity(to, inset));
            let _ = write!(
                path,
                "C{:.3} {:.3} {:.3} {:.3} {:.3} {:.3}",
                p0.x + v0.x * step / 3.,
                p0.y + v0.y * step / 3.,
                p3.x - v3.x * step / 3.,
                p3.y - v3.y * step / 3.,
                p3.x,
                p3.y,
            );
        }
        path.push('Z');
        path
    }

    /// Returns the length of the outline.
    pub fn length(&self) -> f64 {
        let step = TAU / f64::from(LENGTH_SAMPLES);
        (0..LENGTH_SAMPLES)
            .map(|sample| {
                let velocity = self.velocity(step * f64::from(sample), 0.);
                velocity.x.hypot(velocity.y) * step
            })
            .sum()
    }

    fn position(&self, angle: f64, inset: f64) -> Point {
        let reach = self.reach(angle) - inset;
        Point {
            x: self.center + reach * angle.sin(),
            y: self.center - reach * angle.cos(),
        }
    }

    fn velocity(&self, angle: f64, inset: f64) -> Point {
        let reach = self.reach(angle) - inset;
        let slope = self.reach_slope(angle);
        Point {
            x: slope * angle.sin() + reach * angle.cos(),
            y: reach * angle.sin() - slope * angle.cos(),
        }
    }

    fn reach(&self, angle: f64) -> f64 {
        let wave: f64 = self
            .waves
            .iter()
            .map(|wave| wave.amplitude * (wave.frequency * angle + wave.phase).cos())
            .sum();
        self.radius * (1. - self.wobble * DEEPEST_DENT * (1. + wave) / 2.)
    }

    fn reach_slope(&self, angle: f64) -> f64 {
        let slope: f64 = self
            .waves
            .iter()
            .map(|wave| {
                -wave.amplitude * wave.frequency * (wave.frequency * angle + wave.phase).sin()
            })
            .sum();
        -self.radius * self.wobble * DEEPEST_DENT * slope / 2.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CENTER: f64 = 50.;
    const RADIUS: f64 = 40.;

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
            let outline = Outline::new(CENTER, RADIUS, 0., seed);

            assert!(
                distances(&outline)
                    .iter()
                    .all(|distance| (distance - RADIUS).abs() < 1e-9)
            );
            assert!((outline.length() - TAU * RADIUS).abs() < 1e-9);
        }
    }

    // ゆらぎが最大のとき、輪郭は元の円の内側にあり、へこみは半径の2割までである。
    #[test]
    fn outline_with_full_wobble_stays_between_the_dent_limit_and_the_circle() {
        for seed in 0..200 {
            let distances = distances(&Outline::new(CENTER, RADIUS, 1., seed));

            assert!(
                distances
                    .iter()
                    .all(|distance| (RADIUS * 0.8 - 1e-9..=RADIUS + 1e-9).contains(distance))
            );
            assert!(distances.iter().any(|distance| *distance < RADIUS - 1.));
        }
    }

    // 輪郭の長さは、細かく分けた折れ線の長さと一致する。
    #[test]
    fn length_matches_a_fine_polyline() {
        let outline = Outline::new(CENTER, RADIUS, 1., 42);
        let points: Vec<Point> = (0..=10_000)
            .map(|index| outline.position(TAU * f64::from(index) / 10_000., 0.))
            .collect();
        let polyline: f64 = points
            .windows(2)
            .map(|pair| (pair[1].x - pair[0].x).hypot(pair[1].y - pair[0].y))
            .sum();

        assert!((outline.length() - polyline).abs() < 0.001);
    }
}
