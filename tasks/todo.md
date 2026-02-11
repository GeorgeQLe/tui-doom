# TUI-DOOM Codebase Audit

## Context
Comprehensive audit of the tui-doom codebase to identify bugs, code quality issues, footguns, tech debt, and performance problems. Findings are organized by severity.

---

## BUGS

### B1. Cyberdemon phase thresholds ignore difficulty HP multiplier
**`src/entity.rs:222-230`** | Severity: **High**

Phase transitions use hardcoded HP values (660/330) based on base HP of 1000. But enemy HP is scaled by `hp_mult` at construction (line 102). On Hard (1.5x), Cyberdemon has 1500 HP, so phase 1 triggers at 44% HP instead of 66% — making the boss *easier* on harder difficulties.

**Fix:** Store `max_health` on Enemy, use percentage: `enemy.health as f64 / enemy.max_health as f64`

### B2. Camera determinant unguarded — potential NaN/Inf
**`src/sprite.rs:42-43`, `src/weapon.rs:292-293`** | Severity: **Medium**

```rust
let inv_det = 1.0 / (player.plane_x * player.dir_y - player.dir_x * player.plane_y);
```
No guard against zero determinant. If the camera plane degenerates (e.g., during initialization or a math glitch), all sprite positions and hitscan calculations produce NaN/Inf. Sprites render at garbage positions; shots miss everything.

**Fix:** Add `if det.abs() < 1e-10 { return; }` guard before division.

### B3. Ray exhaustion uses stale wall_type
**`src/raycaster.rs:62-89`** | Severity: **Low**

If the 128-step DDA loop exits without hitting a solid wall, `wall_type` retains whatever the last passable tile was. Combined with `perp_dist` being very large, this renders a thin sliver of wrong wall type at max distance. Unlikely with current maps but could cause visual glitches on large open areas.

**Fix:** Set `wall_type = WallType::Brick` after loop if no solid wall was found (or track `hit` bool).

### B4. Splash damage rounds to 0 at edge of radius
**`src/entity.rs:552-554`** | Severity: **Low**

```rust
let falloff = 1.0 - edist / radius;
let splash_dmg = (damage as f64 * falloff) as i32;
```
When `edist` is close to `radius`, falloff approaches 0 and `splash_dmg` truncates to 0. An enemy just inside the blast radius takes no damage.

**Fix:** `let splash_dmg = ((damage as f64 * falloff) as i32).max(1);`

---

## FOOTGUNS

### F1. `unreachable!()` for RocketLauncher/BFG in hitscan match
**`src/weapon.rs:284`** | Severity: **Medium**

These weapon types are handled by early returns above (lines 199-256), so the `unreachable!()` is safe *today*. But if someone refactors those early returns into the match, this panics at runtime with no compile-time safety net.

**Fix:** Replace with a proper no-op return or restructure into a single match.

### F2. `wipe_progress += dt / 1.0` — pointless division
**`src/main.rs:~265`** | Severity: **Trivial**

Dividing by 1.0 is a no-op. Either remove the division or replace with a named constant for wipe duration.

---

## CODE QUALITY

### Q1. Scattered session state in main.rs
**`src/main.rs:88-99`** | Severity: **Medium**

Eight separate `let mut` variables hold game session state (`game`, `game_map`, `barrels`, `projectiles`, `wipe_active`, etc.) instead of a single session struct. This makes it easy to forget resetting one when starting a new game.

### Q2. Duplicate hitscan collision loops
**`src/weapon.rs:347-425`** | Severity: **Medium**

Enemy hit detection (lines 347-385) and barrel hit detection (lines 388-424) are near-identical loops with minor differences. ~40 lines of duplication.

### Q3. Duplicate Cyberdemon projectile spawn code
**`src/entity.rs:339-386`** | Severity: **Low**

Three nearly identical rocket spawn blocks (left spread, right spread, single) differing only in angle calculation. Should be a helper function.

### Q4. Duplicate `COLLISION_MARGIN` constant
**`src/entity.rs:181`, `src/player.rs` (separate definition)** | Severity: **Low**

Same `const COLLISION_MARGIN: f64 = 0.2` defined independently in two files. If one changes, the other won't.

### Q5. Magic numbers throughout
Severity: **Low** (widespread)

Examples:
- Enemy stats: `(60, 1.5, 8.0, 12.0, 12, 0, 7)` — `entity.rs:89`
- Weapon cooldowns: `0.8`, `3.0` — `weapon.rs:204,234`
- AI timers: `0.5`, `5.0` — `entity.rs:236,280`
- Phase rocket spread: `0.1` radians — `entity.rs:338`
- LOS check interval: `0.5` — `entity.rs:236`
- Charge speed: `6.0` — `entity.rs:294`

**Fix:** Extract to named constants at module level.

### Q6. `phase: u8` field on all enemies, only used by Cyberdemon
**`src/entity.rs:45`** | Severity: **Trivial**

Wastes 1 byte per non-Cyberdemon enemy. Not a real problem, but conceptually it's type pollution.

---

## PERFORMANCE

### P1. Vec allocations per weapon fire
**`src/weapon.rs:296-322`** | Severity: **Medium**

Every weapon fire creates and sorts two `Vec<(usize, f64)>` (one for enemies, one for barrels). Shotgun fire with 50 enemies = 2 allocations + 2 sorts per trigger pull. These could be pre-allocated buffers reused across fires.

### P2. barrel_positions Vec rebuilt every frame
**`src/main.rs`** | Severity: **Low**

`barrel_positions: Vec<(f64, f64, bool)>` is `collect()`ed from barrels every frame for entity collision checks. Could pass barrel slice directly or cache.

### P3. Fog calculated per-pixel in render loop
**`src/renderer.rs`** | Severity: **Low**

`fog_factor(dist)` called once per screen column during wall rendering. The function itself is cheap (a clamp + division), so this is minor unless profiling shows it as a hotspot.

---

## TECH DEBT

### T1. No centralized configuration
Weapon stats, enemy stats, AI parameters, rendering constants are all inline in their respective modules. A single constants/config module would make balance tuning much easier.

### T2. No unified projectile spawning
Player projectiles created in `weapon.rs`, Cyberdemon rockets in `entity.rs`, barrel explosions in `main.rs`. Three separate code paths for the same concept.

### T3. Texture fallback for special wall types
**`src/textures.rs`** | Lava, Slime, Switch, and ToggleWall all fall back to Brick texture. If these are visible in-game, they're visually indistinguishable from regular walls.

---

## THINGS THAT ARE FINE

The audit also found several areas of strong practice worth noting:
- **Zero `unsafe` blocks** — entire codebase is safe Rust
- **Zero TODO/FIXME/HACK comments** — no known deferred issues
- **Excellent bounds checking** — array access consistently guarded with `.clamp()`, range checks, or `.get().unwrap_or()`
- **Terminal startup errors** properly handled with `.expect()` / `.unwrap_or()`
- **Feature-gated audio** — clean separation with `#[cfg(feature = "audio")]`
- **DDA raycaster division-by-zero** correctly guarded (lines 39-48)

---

## Recommended Fix Priority

| # | Issue | Effort | Impact |
|---|-------|--------|--------|
| B1 | Cyberdemon phase thresholds | Small | Gameplay correctness on Hard |
| B2 | Camera determinant guard | Small | Crash prevention |
| Q2 | Deduplicate hitscan loops | Medium | Maintainability |
| Q1 | Session state struct | Medium | Maintainability |
| P1 | Pre-allocate hitscan buffers | Small | Performance |
| Q5 | Extract magic numbers | Medium | Readability/tuning |
| B4 | Splash min damage | Trivial | Edge case fix |
| Q3 | Deduplicate rocket spawns | Small | Maintainability |
