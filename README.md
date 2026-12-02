# MOVA

A very small survival arcade game for the terminal. Move, dodge, and let the gun
do the rest.

```
cargo run --release
```

There is nothing else. No menu, no progression, no score, no save. You start
running immediately, you survive as long as you can, you die, and you press a key
to run it back. If a feature does not make the moment-to-moment combat more
interesting, it does not belong here.

## Controls

| Key | Action |
| --- | --- |
| `W A S D` / arrows | move (momentum, not grid steps) |
| `SPACE` | dash — brief burst of speed, short invulnerability |
| `E` | virus — purge a wide ring around MOVA, then recharge |
| `B` | overcharge — lift the speed cap and cut drag for six seconds |
| `R` / `ENTER` | restart after dying |
| `Q` / `ESC` / `CTRL-C` | quit |

## The loop

You are the `●`. The gun fires on its own at whatever is closest, so all that
matters is where you stand and how fast you are moving when things die.

- **Speed pays.** At the cap MOVA cannot be touched and burns — a tail of `▲`
  embers, a white-hot body — and just under the cap is still just under, so
  holding the line is the whole skill. A dash that slices through a swarm buys a
  nova; a bounce off a wall buys one too.
- **Waves only get worse.** More enemies, faster enemies, tighter spawns.

**Two powers.** `E` lets a virus loose: everything inside a wide ring around
MOVA dies at once, pillars included. `B` overcharges the drive: the cap and drag
lift for six seconds, opening a higher burn tier.

Three hit points. The flash means you got hit.

Die, and the screen goes quiet: `M O V A`, `GAME OVER`, `[ R ] RESTART    [ Q ] QUIT`.
That is the whole game-over state.

## Layout

```
src/
  main.rs        fixed-step loop, terminal setup, teardown
  lib.rs         module list, so tests can drive the game without a terminal
  game.rs        world state, waves, spawning, collision resolution
  solid.rs       map generation and the collision resolve
  pickup.rs      pickup kinds, magnet, bob
  player.rs      movement, dash, surge, the full-speed burn, damage
  power.rs       power charges, names, keys, and the virus tuning
  enemy.rs       the three enemy kinds and how they steer around pillars
  projectile.rs  auto-fire and target selection
  effects.rs     particles, shockwaves, words
  renderer.rs    all drawing, palette, camera, HUD
  input.rs       key state, one-shot actions, and their debounce
tests/
  map.rs         map invariants: connectivity across seeds, determinism, push-out
  play.rs        the run itself: camera, the speed cap, a fresh map per run
  render.rs      frame layout: the arcade readout, one body, and the screens
examples/
  preview.rs     renders frames to plain text, no TTY required
```

The simulation is a plain fixed-step update; `renderer::render` writes into a
buffer and `renderer::draw` is the thin ratatui wrapper around it. The crate is
split into a library and a binary so the tests can drive a real `Game` and check
real frames.

## Checking it

```
cargo test                      # map invariants, the run, and frame layout
cargo run --example preview -- 104 30 600   # a live frame as plain text
```

The preview takes `cols rows steps [mode]`, where mode is `auto` (the running
game), `power` (fires both powers), or `over` (the game-over screen).
