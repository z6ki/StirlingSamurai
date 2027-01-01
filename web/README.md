# Stirling Samurai in the browser

A Rust rebuild and expansion of the Java game: nine levels with a story, six kinds of enemy, three bosses, three difficulties with their own records, hidden scrolls, ranks and saved progress. It plays with a keyboard, a gamepad or on-screen touch buttons.

| Keys | Gamepad | Action |
| --- | --- | --- |
| `A` `D` or `←` `→` | Stick or D-pad | Run |
| `W`, `↑` or `Space` | A | Jump, and again in the air. Against a wall, kick away from it |
| `J` or `X` | X | Attack. Three quick hits make a combo |
| `Shift` or `Z` | B | Dash through enemies and over gaps |
| `K` or `C` | LB, RB | Block. Just before a hit lands it is a parry |
| `L` or `V` | Y | Throw a star |
| `E` or `B` | LT, RT | Spirit slash, when the bar is full |
| `P` or `Esc` | Start | Pause |
| `M`, `F` | | Mute, full screen |

On a phone, **Full screen** is on the title and pause screens. Android switches with one tap. Safari on iPhone allows full screen for videos only, so there the button shows how to add the game to the Home Screen, where it opens without browser bars. The progress so far goes along in the address that is added.

Every action key can be changed under Settings, Keys.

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
- `src/synth.rs`: the instruments, tunes and sound effects. The game makes them itself while it runs.
- `src/app/`: controls, drawing, effects, menus and saving, using [macroquad](https://macroquad.rs).
- `art/`: characters, scenery, ground and props, all drawn by `tools/art.py` and `tools/figures.py`.
- `assets/`: the [Jersey 10](https://fonts.google.com/specimen/Jersey+10) font.
- `static/`: the page, its icon, and macroquad's JavaScript loader.

## Tests

`cargo test` checks the rules and the sound, and plays the game: one test proves that every coin, scroll, shrine and gate can be reached, another that every level can be won on the two harder settings, and others that no seal can be passed without fighting and that no boss falls too soon.

## Credits

The pictures, music, sounds, levels and story of this version were made for it, and nothing is taken from other games or asset packs. The font is under the SIL Open Font License, and macroquad under MIT or Apache 2.0. The Java version keeps its own older pictures and sounds, which this version does not use.
