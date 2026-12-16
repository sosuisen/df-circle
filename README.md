# Circle

[日本語](README.ja.md)

A **drawing function** for [sss-zine](https://github.com/sosuisen/sss-zine).
It draws one circle. You choose the border and the fill. The shape and the border can wobble, like a drawing by hand.

The name in the menu of the app is 「円」. The labels are in Japanese.

## Fields

| Label | Field | Range | Default | Meaning |
| --- | --- | --- | --- | --- |
| 枠線の種類 | `border_style` | `None`, `Solid`, `Dashed`, `Dotted`, `Double` | `None` | The kind of the border. |
| 枠線の太さ | `border_width` | 0.5 to 40 | 2 | The largest width of the border, in percent of the size of the figure. |
| 太さのゆらぎ | `width_wobble` | 0 to 1 | 0 | How much thinner the border can become. With 0, the width does not change. With 1, the thinnest part is 20% of the width. |
| 枠線の色 | `border_color` | a color | `000000ff` | The color and the opacity of the border. |
| 塗り | `fill_style` | `None`, `Solid` | `Solid` | Whether the circle has a fill. |
| 塗りの色 | `fill_color` | a color | `ffcc00ff` | The color and the opacity of the fill. |
| 輪郭のゆらぎ | `wobble` | 0 to 1 | 0 | How much the shape differs from a true circle. With 0, it is a true circle. |
| シード | `seed` | a whole number | a random number | The same seed gives the same wobble. |

- The border and the fill cannot both be `None`. The app then shows an error.
- A `Double` border has two lines. Each line has the width of the border, and the gap has the same width. Above a width of 16, the inner line loses its shape. A wobble makes this start earlier.

The app stretches the figure to its frame. In a wide or a tall frame, the circle becomes an ellipse. The border stretches in the same way.

## Build and install

You need [Rust](https://rustup.rs/), installed with rustup.

```
cargo preview           # open a window that draws the circle
cargo test              # run the tests
cargo wasm              # build and check dist/df-circle.wasm
./install.sh            # macOS and Linux: copy the plugin file into the app
.\install.ps1           # Windows: copy the plugin file into the app
```

Start sss-zine again after you copy the file.

The rules of a drawing function are in [docs/rules.md](docs/rules.md).

## License

MIT. See [LICENSE](LICENSE).
