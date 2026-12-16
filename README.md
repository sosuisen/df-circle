# Circle

[日本語](README.ja.md)

A **drawing function** for [sss-zine](https://github.com/sosuisen/sss-zine).
It draws one circle. In a wide or a tall frame, it is an ellipse. You choose the border and the fill. The shape and the border can wobble, like a drawing by hand.

The name in the menu of the app is 「円」. The labels are in Japanese.

## Fields

| Label | Field | Range | Default | Meaning |
| --- | --- | --- | --- | --- |
| 枠線の種類 | `border_style` | `None`, `Solid`, `Dashed`, `Dotted`, `Double` | `None` | The kind of the border. |
| 枠線の太さ | `border_width` | 0.5 to 6553.6 | 2 | The largest width of the border, in pixels of the sheet. It is never more than 40% of the short side of the frame. The range ends at 40% of the largest frame. |
| 太さのゆらぎ | `width_wobble` | 0 to 1 | 0 | How much thinner the border can become. With 0, the width does not change. With 1, the thinnest part is 20% of the width. |
| 枠線の色 | `border_color` | a color | `000000ff` | The color and the opacity of the border. |
| 塗り | `fill_style` | `None`, `Solid` | `Solid` | Whether the circle has a fill. |
| 塗りの色 | `fill_color` | a color | `ffcc00ff` | The color and the opacity of the fill. |
| 輪郭のゆらぎ | `wobble` | 0 to 1 | 0 | How much the shape differs from a true circle or ellipse. With 0, there is no difference. |
| シード | `seed` | a whole number | a random number | The same seed gives the same wobble. |

- The border and the fill cannot both be `None`. The app then shows an error.
- A `Double` border has two lines. Each line has the width of the border, and the gap has the same width. When the width is more than about a sixth of the short side of the frame, the inner line loses its shape. A wobble makes this start earlier.

## The size of the frame

The figure is drawn again for the size of its frame.

- **A square frame:** The figure is a circle.
- **A wide or a tall frame:** The figure is an ellipse that fills the frame. The border has the same width on every side.
- **A large frame:** The border keeps its width. A dashed or a dotted border gets more dashes or dots. There are at most 4,000 of them. In a larger frame, they are farther apart, and the dashes are longer.
- **A small frame:** The border becomes thinner when it is more than 40% of the short side.
- **The wobble:** The shape bends by at most 10% of the short side. The number of waves around the figure is the same in every frame.

A new figure starts with a frame of 100×100. While you drag a handle, the app stretches the figure. It is drawn again when you let go.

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
