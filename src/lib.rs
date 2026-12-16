//! A drawing function that draws a circle with a border and a fill.

mod outline;
mod random;

use drawing_function_sdk::{Arguments, Choice, Color, Draw, Invalid, Seed, export};

use outline::Outline;

#[derive(Arguments)]
#[drawing_function(
    name = "円",
    description = "円を描きます。枠線と塗りを選べます。",
    plugin_version = 1
)]
pub struct Circle {
    #[field(label = "枠線の種類", default = BorderStyle::None)]
    border_style: BorderStyle,
    #[field(label = "枠線の太さ", min = 0.5, max = 40.0, default = 2.0)]
    border_width: f64,
    #[field(label = "枠線の色", default = "000000ff")]
    border_color: Color,
    #[field(label = "塗り", default = FillStyle::Solid)]
    fill_style: FillStyle,
    #[field(label = "塗りの色", default = "ffcc00ff")]
    fill_color: Color,
    #[field(label = "ゆらぎ", min = 0.0, max = 1.0, default = 0.0)]
    wobble: f64,
    #[field(label = "シード")]
    seed: Seed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Choice)]
enum BorderStyle {
    #[label("なし")]
    None,
    #[label("通常")]
    Solid,
    #[label("破線")]
    Dashed,
    #[label("点線")]
    Dotted,
    #[label("二重線")]
    Double,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Choice)]
enum FillStyle {
    #[label("なし")]
    None,
    #[label("あり")]
    Solid,
}

const SIZE: f64 = 100.;
const CENTER: f64 = SIZE / 2.;
const OUTER_RADIUS: f64 = 48.;
const DOT_LENGTH: f64 = 0.01;
const NOTHING_TO_DRAW: &str =
    "枠線の種類と塗りの両方を「なし」にはできません。どちらかを選んでください。";

impl Draw for Circle {
    fn draw(&self) -> Result<String, Invalid> {
        if self.border_style == BorderStyle::None && self.fill_style == FillStyle::None {
            return Err(Invalid::field(Self::FIELD.border_style, NOTHING_TO_DRAW)
                .and(Invalid::field(Self::FIELD.fill_style, NOTHING_TO_DRAW)));
        }

        let outline = Outline::new(CENTER, self.radius(), self.wobble, self.seed.0);
        let fill = self.fill(&outline);
        let border = self.border(&outline);
        Ok(format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{SIZE}" height="{SIZE}" viewBox="0 0 {SIZE} {SIZE}">{fill}{border}</svg>"#
        ))
    }
}

impl Circle {
    fn radius(&self) -> f64 {
        match self.border_style {
            BorderStyle::None => OUTER_RADIUS,
            _ => OUTER_RADIUS - self.border_width / 2.,
        }
    }

    fn fill(&self, outline: &Outline) -> String {
        match self.fill_style {
            FillStyle::None => String::new(),
            FillStyle::Solid => format!(
                r#"<path d="{}" {}/>"#,
                outline.path(0.),
                paint("fill", self.fill_color)
            ),
        }
    }

    fn border(&self, outline: &Outline) -> String {
        let width = self.border_width;
        match self.border_style {
            BorderStyle::None => String::new(),
            BorderStyle::Solid => self.line(&outline.path(0.), ""),
            BorderStyle::Dashed => {
                let period = fitted_period(outline.length(), width * 5.);
                let dash = period * 0.6;
                let gap = period - dash;
                self.line(
                    &outline.path(0.),
                    &format!(r#" stroke-dasharray="{dash:.5} {gap:.5}""#),
                )
            }
            BorderStyle::Dotted => {
                let gap = fitted_period(outline.length(), width * 2.) - DOT_LENGTH;
                self.line(
                    &outline.path(0.),
                    &format!(r#" stroke-linecap="round" stroke-dasharray="{DOT_LENGTH} {gap:.5}""#),
                )
            }
            BorderStyle::Double => {
                self.line(&outline.path(0.), "") + &self.line(&outline.path(width * 2.), "")
            }
        }
    }

    fn line(&self, path: &str, attributes: &str) -> String {
        format!(
            r#"<path d="{path}" fill="none" {} stroke-width="{:.3}"{attributes}/>"#,
            paint("stroke", self.border_color),
            self.border_width
        )
    }
}

/// Returns the period nearest to `wanted` that fits a whole number of times into `length`.
fn fitted_period(length: f64, wanted: f64) -> f64 {
    length / (length / wanted).round().max(1.)
}

fn paint(attribute: &str, color: Color) -> String {
    let Color {
        red,
        green,
        blue,
        opacity,
    } = color;
    format!(
        r##"{attribute}="#{red:02x}{green:02x}{blue:02x}" {attribute}-opacity="{:.3}""##,
        f64::from(opacity) / 255.
    )
}

export!(Circle);

#[cfg(test)]
mod tests {
    use super::*;

    const BORDER_STYLES: [BorderStyle; 5] = [
        BorderStyle::None,
        BorderStyle::Solid,
        BorderStyle::Dashed,
        BorderStyle::Dotted,
        BorderStyle::Double,
    ];

    fn circle() -> Circle {
        Circle {
            border_style: BorderStyle::Solid,
            border_width: 2.,
            border_color: Color::parse("000000ff").unwrap(),
            fill_style: FillStyle::Solid,
            fill_color: Color::parse("ffcc00ff").unwrap(),
            wobble: 0.,
            seed: Seed(1),
        }
    }

    fn dash_array(svg: &str) -> Vec<f64> {
        let (_, rest) = svg.split_once(r#"stroke-dasharray=""#).unwrap();
        let (values, _) = rest.split_once('"').unwrap();
        values
            .split(' ')
            .map(|value| value.parse().unwrap())
            .collect()
    }

    // 枠線の種類ごとに、決まった数の線が描かれる。
    #[test]
    fn each_border_style_draws_its_number_of_lines() {
        for (border_style, lines) in BORDER_STYLES.into_iter().zip([0, 1, 1, 1, 2]) {
            let svg = Circle {
                border_style,
                ..circle()
            }
            .draw()
            .unwrap();

            assert_eq!(svg.matches("stroke-width=").count(), lines);
            assert_eq!(svg.matches("<path").count(), lines + 1);
        }
    }

    // 塗りが「なし」のとき、枠線だけが描かれる。
    #[test]
    fn circle_without_fill_draws_only_the_border() {
        let svg = Circle {
            fill_style: FillStyle::None,
            ..circle()
        }
        .draw()
        .unwrap();

        assert_eq!(svg.matches("<path").count(), 1);
        assert!(!svg.contains("#ffcc00"));
    }

    // 枠線と塗りの色と不透明度が、SVGに反映される。
    #[test]
    fn colors_and_opacities_appear_in_the_picture() {
        let svg = Circle {
            border_color: Color::parse("ff000080").unwrap(),
            fill_color: Color::parse("00ff0000").unwrap(),
            ..circle()
        }
        .draw()
        .unwrap();

        assert!(svg.contains(r##"stroke="#ff0000" stroke-opacity="0.502""##));
        assert!(svg.contains(r##"fill="#00ff00" fill-opacity="0.000""##));
    }

    // 枠線も塗りも「なし」のとき、両方のフィールドの検証エラーになる。
    #[test]
    fn circle_without_border_and_fill_is_an_error_of_both_fields() {
        let invalid = Circle {
            border_style: BorderStyle::None,
            fill_style: FillStyle::None,
            ..circle()
        }
        .draw()
        .unwrap_err();

        let names: Vec<&str> = invalid
            .errors()
            .iter()
            .map(|error| error.name.as_str())
            .collect();
        assert_eq!(names, ["border_style", "fill_style"]);
    }

    // 同じ値からは同じSVGができ、ゆらぎがあるとシードごとに違うSVGになる。
    #[test]
    fn same_values_give_the_same_picture_and_another_seed_gives_another() {
        let wobbly = |seed| {
            Circle {
                wobble: 1.,
                seed: Seed(seed),
                ..circle()
            }
            .draw()
            .unwrap()
        };

        assert_eq!(wobbly(42), wobbly(42));
        assert_ne!(wobbly(42), wobbly(43));
    }

    // 破線と点線の周期は、どの太さとゆらぎでも、輪郭の長さをちょうど割り切る。
    #[test]
    fn dashes_and_dots_fit_the_outline_for_every_width_and_wobble() {
        for border_style in [BorderStyle::Dashed, BorderStyle::Dotted] {
            for border_width in [0.5, 2., 40.] {
                for wobble in [0., 1.] {
                    let circle = Circle {
                        border_style,
                        border_width,
                        wobble,
                        ..circle()
                    };
                    let length = Outline::new(CENTER, circle.radius(), wobble, 1).length();
                    let dashes = dash_array(&circle.draw().unwrap());

                    let count = length / dashes.iter().sum::<f64>();
                    assert!(count.round() >= 1.);
                    assert!((count - count.round()).abs() < 0.01);
                    assert!(dashes.iter().all(|value| *value > 0.));
                }
            }
        }
    }

    // 範囲の端の値をどう組み合わせても、無限大やNaNのない小さなSVGになる。
    #[test]
    fn every_mix_of_extreme_values_gives_a_small_finite_picture() {
        for border_style in BORDER_STYLES {
            for border_width in [0.5, 40.] {
                for wobble in [0., 1.] {
                    for seed in [0, u32::MAX] {
                        let svg = Circle {
                            border_style,
                            border_width,
                            wobble,
                            seed: Seed(seed),
                            ..circle()
                        }
                        .draw()
                        .unwrap();

                        assert!(!svg.contains("inf") && !svg.contains("NaN"));
                        assert!(svg.len() < 20_000);
                    }
                }
            }
        }
    }
}
