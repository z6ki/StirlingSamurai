# Stirling Samurai in the browser

A Rust rebuild of the Java game, using the same art, sounds and levels. It plays with a keyboard or on-screen touch buttons.

| Key | Action |
| --- | --- |
| `←` `→` | Move |
| `↑` or `Space` | Jump (hold for higher) |
| `A` | Attack |
| `D` | Block (stops wolf attacks from the front) |
| `P` or `Esc` | Pause or resume |
| `M` | Mute |
| `F` | Full screen |

## Build and run

Needs [Rust](https://rustup.rs).

```sh
./build.sh
python3 -m http.server 8000 --directory dist   # then open http://localhost:8000
```

`dist/` is a complete static site: upload it to any host. Merging to `main` also publishes it through GitHub Pages, once Pages is set to "GitHub Actions" in the repository settings.

## Layout

- `src/level.rs`, `src/world.rs`: the game rules, with no graphics code. `cargo test` checks them, including a run through both levels.
- `src/app/`: loading, controls, drawing and effects, using [macroquad](https://macroquad.rs).
- `static/`: the page, and macroquad's JavaScript loader.
- `assets/`: sounds converted to MP3, two screens reduced in size, and the [Jersey 10](https://fonts.google.com/specimen/Jersey+10) font (Open Font License). Everything else is read from the folders the Java version uses.
