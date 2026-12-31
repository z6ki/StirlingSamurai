# 🥷 Stirling Samurai – 2D Platformer Game

**CSCU9N6 – Games Development Assignment**  
**Original:** Java, Eclipse  
**Browser version:** Rust and WebAssembly, in [`web/`](web/README.md)  

---

## 🎮 About the Game

**Stirling Samurai** is a Java-based 2D platformer where the player controls a samurai warrior who must survive enemy attacks, collect coins, avoid hazards, and complete two action-filled levels.

The project demonstrates core game development concepts including sprite animation, enemy behaviour, collision detection, tile maps, health and scoring systems, sound effects, background music, and parallax scrolling.

---

## 🧩 Game Features

- Animated player and enemy sprites
- Wolf enemy behaviour with health system
- Collision detection for tiles, fire, rocks, enemies, coins, and hearts
- Two playable levels with level transition
- Coins and hearts for scoring and health recovery
- Rock and fire hazards
- Jump, block, and attack mechanics
- Game states: Start, Pause, Game Over, and Victory
- Sound effects and MIDI background music
- Parallax scrolling backgrounds
- Debug mode and fullscreen toggle

---

## 🎮 Controls

| Key | Action |
| --- | --- |
| `↑` UP | Jump |
| `→` RIGHT | Move Right |
| `←` LEFT | Move Left |
| `A` | Attack |
| `D` | Block |
| `P` | Pause / Resume |
| `F` | Toggle Fullscreen |
| `ESC` | Exit |
| `Mouse Click` | Start / Restart Game |
| `B` | Toggle Debug Mode |

---

## 📂 Project Structure

```text
StirlingSamurai/
├── src/
│   ├── Game.java
│   └── game2D/
│       ├── Animation.java
│       ├── GameCore.java
│       ├── Sound.java
│       ├── Sprite.java
│       ├── Tile.java
│       ├── TileMap.java
│       └── Velocity.java
├── Background/
│   ├── 1.png
│   ├── 2.png
│   ├── far2.png
│   ├── GameOver.png
│   ├── middle2.png
│   ├── near3.png
│   ├── pause.png
│   ├── StartScreen.png
│   └── victory.png
├── Enemy/
│   ├── R_Attack.png
│   ├── R_Dead.png
│   ├── R_Hurt.png
│   ├── R_Idle.png
│   ├── R_Run.png
│   ├── W_Attack.png
│   ├── W_Dead.png
│   ├── W_Hurt.png
│   ├── W_Idle.png
│   └── W_Walk.png
├── images/
│   ├── Attack.png
│   ├── birds.png
│   ├── Dead.png
│   ├── fire1.png
│   ├── g_coins1.png
│   ├── heart.png
│   ├── Hurt.png
│   ├── Idle.png
│   ├── Jump.png
│   ├── Protection.png
│   ├── rock.png
│   ├── Run.png
│   └── Walk.png
├── maps/
│   ├── g_coins1.png
│   ├── map.txt
│   ├── map_2.txt
│   ├── Tile_12.png
│   ├── Tile_14.png
│   ├── Tile_15.png
│   ├── Tile_17.png
│   ├── Tile_28.png
│   └── Tile_43.png
├── sounds/
│   ├── arabNight.mid
│   ├── caw.wav
│   ├── coin_recieved.wav
│   ├── death.wav
│   ├── hurt.wav
│   ├── jumping.wav
│   ├── sword.wav
│   └── wolf.wav
├── .classpath
├── .project
├── .settings/
├── bin/
└── README.md
```

---

## 🔊 Audio & Music

- Background music: `arabNight.mid`
- Sword sound: `sword.wav`
- Hurt sound: `hurt.wav`
- Coin collect sound: `coin_recieved.wav`
- Death sound: `death.wav`
- Jump sound: `jumping.wav`
- Enemy / ambient sounds: `caw.wav`, `wolf.wav`

---

## ⚙️ How to Run

1. Install **Java**.
2. Open the project in **Eclipse**.
3. Make sure the following folders are present in the project root:
   - `Background/`
   - `Enemy/`
   - `images/`
   - `maps/`
   - `sounds/`
4. Run `Game.java`.
5. Play the game.

---

## 🧪 Known Issues

- Animation overlap may happen during rapid enemy collisions.
- Rock behaviour may occasionally reset awkwardly.
- Repeated inputs can cause short animation flicker.

---

## 🔮 Future Improvements

- More enemy types and boss fights
- Main menu and level selection
- Save and load system
- Power-ups and inventory system
- Improved UI and polish

---

## 🏅 Credits

Developed by **Mohamed Zaki**.

This project was created for academic coursework. Game assets and audio are used for educational purposes only.

---

## 📝 License

This project is part of **CSCU9N6 – Games Development** coursework.

It is intended for academic and non-commercial use only.
