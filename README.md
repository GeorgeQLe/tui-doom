# tui-doom

A Doom-style first-person shooter that runs in your terminal, written in Rust. It draws a textured 3D view with half-block characters in 24-bit color.

Seven levels, seven enemy types, six weapons, three difficulties, keys, doors, secrets and a boss. All textures, sprites and sounds are generated in code: no original Doom files are included or needed. This is a fan-made game that is not connected with id Software.

**Status:** playable from start to finish by design, but young. There are no prebuilt releases, no saved games, and controls and volume cannot be changed.

## Requirements

- [Rust](https://rustup.rs) (a recent stable version)
- A terminal with 24-bit color, such as Ghostty, kitty, WezTerm, Alacritty or iTerm2. Apple's Terminal app supports it only on recent macOS versions.
- On Linux, the ALSA headers for sound: `sudo apt install libasound2-dev pkg-config`

Release builds have been checked on Linux with and without sound, and on macOS without sound. Windows is untested.

## Install and play

```sh
git clone https://github.com/GeorgeQLe/tui-doom.git
cd tui-doom
cargo run --release
```

Use `--release`: a debug build is much slower. To build without sound (and without ALSA):

```sh
cargo run --release --no-default-features
```

## Controls

| Key | Action |
| --- | --- |
| `W` / `S` or `Up` / `Down` | Move forward / back |
| `A` / `D` | Step left / right |
| `Left` / `Right` | Turn |
| `Space` or `F` | Fire |
| `E` | Open doors, use switches |
| `1` to `6` | Pistol, shotgun, chainsaw, rocket launcher, plasma rifle, BFG |
| `Tab` | Map |
| `P` or `Esc` | Pause menu |
| `H` | Show controls (title screen) |
| `Q` or `Ctrl+C` | Quit (while paused, use the menu) |

## Tips

- A bigger window or a smaller font gives a sharper picture. The size can be changed while playing.
- Moving while turning or firing works best in terminals that report key releases (the kitty keyboard protocol): Ghostty, kitty, WezTerm and recent iTerm2. Elsewhere only the last key held repeats, so movement can stutter.

## Development

```sh
cargo test
cargo run
```

The game loop is in `src/main.rs`, the wall drawing in `src/raycaster.rs` and `src/renderer.rs`, and the levels in `src/map.rs`. Known issues are listed in `tasks/todo.md`.
