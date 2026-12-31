# Stirling Samurai in the browser

A Rust rebuild and expansion of the Java game: six levels, seven kinds of enemy, two bosses, three difficulties, hidden scrolls, ranks and saved progress. It plays with a keyboard, a gamepad or on-screen touch buttons.

| Key | Gamepad | Action |
| --- | --- | --- |
| `←` `→` | Stick or D-pad | Run |
| `↑`, `Space` or `Z` | A | Jump, and again in the air. Against a wall, kick away from it |
| `A` or `X` | X | Attack. Three quick hits make a combo |
| `Shift` or `Q` | B | Dash through enemies and over gaps |
| `D` or `C` | LB, RB | Block. Just before a hit lands it is a parry |
| `S` | Y | Throw a star |
| `W` | LT, RT | Spirit slash, when the bar is full |
| `P` or `Esc` | Start | Pause |
| `M`, `F` | | Mute, full screen |

## Build and run

Needs [Rust](https://rustup.rs).

```sh
./build.sh
python3 -m http.server 8000 --directory dist   # then open http://localhost:8000
```

`dist/` is a complete static site: upload it to any host. Merging to `main` also publishes it through GitHub Pages, once Pages is set to "GitHub Actions" in the repository settings.

## Layout

- `src/level.rs` and `levels/`: the maps, as text files. The key to the symbols is at the top of `level.rs`.
- `src/world.rs`, `body.rs`, `player.rs`, `foes.rs`: the rules, with no graphics code.
- `src/synth.rs`: the instruments, tunes and most sound effects, played by the program itself when it starts.
- `src/app/`: controls, drawing, effects, menus and saving, using [macroquad](https://macroquad.rs).
- `art/`: scenery, props and enemy outfits, drawn by `tools/art.py`. The samurai, wolves, ground and first two backgrounds come from the folders the Java version uses.
- `assets/`: the recorded sounds as MP3, and the [Jersey 10](https://fonts.google.com/specimen/Jersey+10) font (Open Font License).
- `static/`: the page, and macroquad's JavaScript loader.

## Tests

`cargo test` checks the rules and the sound, and plays the game: one test proves that every coin, scroll, shrine and gate can be reached, another that every level can be won against its enemies on the two harder settings.
