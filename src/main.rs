mod audio;
mod door;
mod entity;
mod game;
mod hud;
mod input;
mod map;
mod menu;
mod particle;
mod player;
mod raycaster;
mod renderer;
mod sprite;
mod stats;
mod textures;
mod weapon;

use crossterm::event::{
    KeyboardEnhancementFlags, PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use crossterm::terminal;
use std::io;
use std::panic;
use std::time::Instant;

fn cleanup_terminal() {
    let mut stdout = io::stdout();
    let _ = crossterm::execute!(stdout, PopKeyboardEnhancementFlags);
    let _ = crossterm::execute!(
        stdout,
        crossterm::cursor::Show,
        crossterm::terminal::LeaveAlternateScreen
    );
    let _ = crossterm::terminal::disable_raw_mode();
}

fn main() {
    let default_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        cleanup_terminal();
        default_hook(info);
    }));

    let mut stdout = io::stdout();
    crossterm::terminal::enable_raw_mode().expect("Failed to enable raw mode");
    crossterm::execute!(
        stdout,
        crossterm::terminal::EnterAlternateScreen,
        crossterm::cursor::Hide
    )
    .expect("Failed to setup terminal");

    let _ = crossterm::execute!(
        stdout,
        PushKeyboardEnhancementFlags(
            KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
                | KeyboardEnhancementFlags::REPORT_EVENT_TYPES
        )
    );

    let texture_set = textures::TextureSet::generate();
    let sprite_sheet = textures::SpriteSheet::generate();
    let audio = audio::Audio::new();

    let (cols, rows) = terminal::size().unwrap_or((80, 24));
    let mut screen = renderer::ScreenBuffer::new(cols as usize, rows as usize);
    let mut input_state = input::InputState::new();
    let target_frame_time = std::time::Duration::from_micros(33_333);

    // App state
    let mut app_state = menu::AppState::TitleScreen;
    let mut title_state = menu::TitleState {
        camera_angle: 0.0,
        blink_timer: 0.0,
    };
    let mut difficulty_selected: usize = 1;
    let mut difficulty = menu::Difficulty::Normal;
    let mut pause_state = menu::PauseMenuState {
        selected: 0,
        show_controls: false,
    };
    let mut show_title_controls = false;

    let total_levels: usize = 7;
    let mut current_level: usize = 0;
    let mut game_stats = stats::GameStats::new();
    let mut particle_system = particle::ParticleSystem::new();
    let mut wall_hits: Vec<raycaster::WallHit> = Vec::new();

    // Game session state (Some when playing)
    let mut game: Option<game::GameState> = None;
    let mut game_map: Option<map::Map> = None;
    let mut barrels: Vec<Barrel> = Vec::new();
    let mut projectiles: Vec<entity::Projectile> = Vec::new();
    let mut prev_mode = game::GameMode::Playing;
    let mut wipe_active = false;
    let mut wipe_progress = 0.0_f64;
    let mut wipe_old_pixels: Vec<(u8, u8, u8)> = Vec::new();
    let mut wipe_column_seeds: Vec<u32> = Vec::new();

    let mut last_frame = Instant::now();
    let mut fps: f64 = 0.0;

    loop {
        let frame_start = Instant::now();
        let dt = last_frame.elapsed().as_secs_f64().min(0.1);
        last_frame = frame_start;

        if let Ok((cols, rows)) = terminal::size() {
            let new_height = (rows as usize).max(3) - 1;
            if cols as usize != screen.width || new_height * 2 != screen.height {
                screen.resize(cols as usize, rows as usize);
            }
        }

        let held = input_state.poll().clone();
        let one_shot = input_state.take_one_shot();

        match app_state {
            menu::AppState::TitleScreen => {
                if held.contains(&input::Action::Quit) {
                    cleanup_terminal();
                    return;
                }
                if one_shot.contains(&input::Action::ShowControls) {
                    show_title_controls = !show_title_controls;
                }
                if show_title_controls {
                    if one_shot.contains(&input::Action::AnyKey)
                        && !one_shot.contains(&input::Action::ShowControls)
                    {
                        show_title_controls = false;
                    }
                    screen.clear();
                    let vh = screen.height;
                    menu::render_controls_overlay(&mut screen, vh);
                } else {
                    title_state.blink_timer += dt;
                    title_state.camera_angle += dt * 0.3;
                    if one_shot.contains(&input::Action::MenuSelect) {
                        app_state = menu::AppState::DifficultySelect;
                        difficulty_selected = 1;
                    }
                    screen.clear();
                    menu::render_title_screen(&mut screen, &title_state);
                }
                screen.flush();
            }

            menu::AppState::DifficultySelect => {
                if held.contains(&input::Action::Quit) {
                    cleanup_terminal();
                    return;
                }
                if one_shot.contains(&input::Action::Pause) {
                    app_state = menu::AppState::TitleScreen;
                } else {
                    if one_shot.contains(&input::Action::MenuUp) {
                        difficulty_selected =
                            if difficulty_selected == 0 { 2 } else { difficulty_selected - 1 };
                    }
                    if one_shot.contains(&input::Action::MenuDown) {
                        difficulty_selected = (difficulty_selected + 1) % 3;
                    }
                    if one_shot.contains(&input::Action::MenuSelect) {
                        difficulty = match difficulty_selected {
                            0 => menu::Difficulty::Easy,
                            1 => menu::Difficulty::Normal,
                            _ => menu::Difficulty::Hard,
                        };
                        current_level = 0;
                        game_stats = stats::GameStats::new();
                        particle_system.clear();
                        projectiles.clear();

                        let gm = map::Map::get_level(current_level);
                        let (sx, sy) = gm.spawn_pos();
                        let (dx, dy) = gm.spawn_dir();
                        let p = player::Player::new(sx, sy, dx, dy);
                        let mut gs = game::GameState::new(
                            p,
                            &gm,
                            difficulty.enemy_hp_mult(),
                            difficulty.enemy_damage_mult(),
                            difficulty.ammo_mult(),
                        );
                        gs.current_level = current_level;
                        barrels = gm
                            .barrel_spawns
                            .iter()
                            .map(|&(x, y)| Barrel::new(x, y))
                            .collect();
                        game_map = Some(gm);
                        game = Some(gs);
                        prev_mode = game::GameMode::Playing;
                        wipe_active = false;
                        app_state = menu::AppState::Playing;
                    }
                }
                if app_state == menu::AppState::DifficultySelect {
                    screen.clear();
                    menu::render_difficulty_screen(&mut screen, difficulty_selected);
                    screen.flush();
                }
            }

            menu::AppState::Playing => {
                // Handle pause menu QuitToMenu in its own scope to avoid borrow conflicts
                {
                    let is_paused = game.as_ref().map_or(false, |gs| gs.mode == game::GameMode::Paused);
                    if is_paused {
                        if let Some(item) = menu::update_pause_menu(&mut pause_state, &one_shot) {
                            if item == menu::PauseMenuItem::QuitToMenu {
                                app_state = menu::AppState::TitleScreen;
                                game = None;
                                game_map = None;
                                pause_state.selected = 0;
                                pause_state.show_controls = false;
                                let elapsed = frame_start.elapsed();
                                if elapsed < target_frame_time {
                                    std::thread::sleep(target_frame_time - elapsed);
                                }
                                continue;
                            }
                            let gs = game.as_mut().unwrap();
                            let gm = game_map.as_mut().unwrap();
                            match item {
                                menu::PauseMenuItem::Resume => {
                                    gs.mode = game::GameMode::Playing;
                                }
                                menu::PauseMenuItem::RestartLevel => {
                                    gs.restart(gm);
                                    barrels = gm
                                        .barrel_spawns
                                        .iter()
                                        .map(|&(x, y)| Barrel::new(x, y))
                                        .collect();
                                    projectiles.clear();
                                    particle_system.clear();
                                    pause_state.selected = 0;
                                    pause_state.show_controls = false;
                                }
                                menu::PauseMenuItem::Controls => {
                                    pause_state.show_controls = true;
                                }
                                menu::PauseMenuItem::QuitToMenu => unreachable!(),
                            }
                        }
                    }
                }

                let gs = game.as_mut().unwrap();
                let gm = game_map.as_mut().unwrap();

                // Quit: only if not paused (paused uses menu)
                if held.contains(&input::Action::Quit) && gs.mode != game::GameMode::Paused {
                    cleanup_terminal();
                    return;
                }

                let viewport_h = screen.height.saturating_sub(hud::HUD_PIXEL_ROWS);

                // Screen wipe
                if wipe_active {
                    wipe_progress += dt / 1.0;
                    if wipe_progress >= 1.0 {
                        wipe_active = false;
                    } else {
                        raycaster::cast_walls(
                            &gs.player,
                            gm,
                            &gs.doors,
                            screen.width,
                            viewport_h,
                            &mut wall_hits,
                        );
                        screen.clear();
                        screen.render_frame(
                            &gs.player,
                            &wall_hits,
                            &texture_set,
                            viewport_h,
                            gs.game_time,
                            gm,
                        );
                        let z_buffer = screen.z_buffer().to_vec();
                        gs.render_overlays(
                            &mut screen,
                            &sprite_sheet,
                            fps,
                            viewport_h,
                            gm,
                            &[],
                            &z_buffer,
                            &game_stats,
                        );
                        screen.render_wipe(&wipe_old_pixels, wipe_progress, &wipe_column_seeds);
                        screen.flush();
                        let elapsed = frame_start.elapsed();
                        if elapsed < target_frame_time {
                            std::thread::sleep(target_frame_time - elapsed);
                        }
                        continue;
                    }
                }

                // Weapon switching
                if gs.mode == game::GameMode::Playing {
                    if one_shot.contains(&input::Action::Weapon1) {
                        gs.weapons.request_switch(weapon::WeaponType::Pistol);
                    }
                    if one_shot.contains(&input::Action::Weapon2) {
                        gs.weapons.request_switch(weapon::WeaponType::Shotgun);
                    }
                    if one_shot.contains(&input::Action::Weapon3) {
                        gs.weapons.request_switch(weapon::WeaponType::Chainsaw);
                    }
                    if one_shot.contains(&input::Action::Weapon4) {
                        gs.weapons.request_switch(weapon::WeaponType::RocketLauncher);
                    }
                    if one_shot.contains(&input::Action::Weapon5) {
                        gs.weapons.request_switch(weapon::WeaponType::PlasmaRifle);
                    }
                    if one_shot.contains(&input::Action::Weapon6) {
                        gs.weapons.request_switch(weapon::WeaponType::BFG);
                    }
                }

                gs.update(&held, &one_shot, dt, gm);

                if prev_mode == game::GameMode::Dead && gs.mode == game::GameMode::Playing {
                    projectiles.clear();
                    barrels = gm
                        .barrel_spawns
                        .iter()
                        .map(|&(x, y)| Barrel::new(x, y))
                        .collect();
                    particle_system.clear();
                }
                prev_mode = gs.mode;

                if gs.mode == game::GameMode::Playing {
                    let new_projs = entity::update_enemies(
                        &mut gs.enemies,
                        &mut gs.player,
                        gm,
                        &gs.doors,
                        dt,
                        gs.damage_mult,
                    );
                    projectiles.extend(new_projs);
                    entity::update_projectiles(
                        &mut projectiles,
                        &mut gs.player,
                        &mut gs.enemies,
                        gm,
                        &gs.doors,
                        dt,
                    );

                    let barrel_explosions =
                        update_barrels(&mut barrels, &mut gs.enemies, &mut gs.player, dt);
                    for (bx, by) in &barrel_explosions {
                        particle_system.spawn_smoke(*bx, *by, 10);
                        audio.play(audio::SoundId::Explosion);
                        gs.trigger_screen_shake(0.3, 0.2);
                    }

                    // Boss phase logic — collect info first, then mutate
                    let mut phase1_spawn = false;
                    let mut phase2_spawn = false;
                    let mut cyber_pos = (0.0, 0.0);
                    for enemy in &gs.enemies {
                        if enemy.enemy_type == entity::EnemyType::Cyberdemon
                            && enemy.state != entity::EnemyState::Dead
                        {
                            cyber_pos = (enemy.x, enemy.y);
                            if enemy.phase >= 1 && !gs.phase_spawns_done[1] {
                                phase1_spawn = true;
                            }
                            if enemy.phase >= 2 && !gs.phase_spawns_done[2] {
                                phase2_spawn = true;
                            }
                        }
                    }
                    if phase1_spawn {
                        gs.phase_spawns_done[1] = true;
                        let positions = [
                            (cyber_pos.0 - 3.0, cyber_pos.1 - 3.0),
                            (cyber_pos.0 + 3.0, cyber_pos.1 - 3.0),
                            (cyber_pos.0 - 3.0, cyber_pos.1 + 3.0),
                            (cyber_pos.0 + 3.0, cyber_pos.1 + 3.0),
                        ];
                        let mut spawns = Vec::new();
                        for (sx, sy) in positions {
                            spawns.push(entity::Enemy::new(
                                sx, sy, entity::EnemyType::LostSoul, gs.hp_mult,
                            ));
                        }
                        gs.enemies.extend(spawns);
                        gs.add_message("LOST SOULS APPEAR", (255, 100, 100));
                    }
                    if phase2_spawn {
                        gs.phase_spawns_done[2] = true;
                        let spawns = vec![
                            entity::Enemy::new(
                                cyber_pos.0 - 4.0, cyber_pos.1, entity::EnemyType::Demon, gs.hp_mult,
                            ),
                            entity::Enemy::new(
                                cyber_pos.0 + 4.0, cyber_pos.1, entity::EnemyType::Demon, gs.hp_mult,
                            ),
                        ];
                        gs.enemies.extend(spawns);
                        gs.add_message("DEMON REINFORCEMENTS", (255, 50, 50));
                    }

                    // Cyberdemon death → open exit
                    let cyberdemon_dead = gs.enemies.iter().any(|e| {
                        e.enemy_type == entity::EnemyType::Cyberdemon
                            && e.state == entity::EnemyState::Dead
                            && !e.kill_counted
                    });
                    if cyberdemon_dead {
                        let all_targets: Vec<(i32, i32)> = gm
                            .switch_targets
                            .iter()
                            .flat_map(|(_, targets)| targets.iter().copied())
                            .collect();
                        for (tx, ty) in all_targets {
                            if gm.get(tx, ty) == map::WallType::ToggleWall {
                                gm.set(tx, ty, map::WallType::Empty);
                            }
                        }
                        gs.add_message("THE EXIT HAS OPENED", (0, 255, 0));
                        gs.trigger_screen_shake(0.5, 0.3);
                        audio.play(audio::SoundId::Explosion);
                    }
                }

                // Level complete transition
                if gs.mode == game::GameMode::LevelComplete && gs.level_complete_timer >= 3.0 {
                    wipe_old_pixels = screen.capture_snapshot();
                    wipe_column_seeds = (0..screen.width)
                        .map(|x| textures::hash_pub(x as u32))
                        .collect();
                    let level_stats = std::mem::replace(
                        &mut gs.stats,
                        stats::LevelStats::new(0, 0, 0, 0.0),
                    );
                    game_stats.finish_level(level_stats);

                    current_level += 1;
                    if current_level >= total_levels {
                        app_state = menu::AppState::Victory;
                        let elapsed = frame_start.elapsed();
                        if elapsed < target_frame_time {
                            std::thread::sleep(target_frame_time - elapsed);
                        }
                        continue;
                    }

                    wipe_active = true;
                    wipe_progress = 0.0;
                    let new_map = map::Map::get_level(current_level);
                    let (sx, sy) = new_map.spawn_pos();
                    let (dx, dy) = new_map.spawn_dir();
                    let p = player::Player::new(sx, sy, dx, dy);
                    let mut new_gs = game::GameState::new(
                        p,
                        &new_map,
                        difficulty.enemy_hp_mult(),
                        difficulty.enemy_damage_mult(),
                        difficulty.ammo_mult(),
                    );
                    new_gs.current_level = current_level;
                    new_gs.stats = stats::LevelStats::new(
                        new_gs.enemies.len(),
                        new_gs.items.len(),
                        new_map.count_secrets(),
                        map::Map::par_time(current_level),
                    );
                    barrels = new_map
                        .barrel_spawns
                        .iter()
                        .map(|&(x, y)| Barrel::new(x, y))
                        .collect();
                    projectiles.clear();
                    particle_system.clear();
                    *gm = new_map;
                    *gs = new_gs;
                    prev_mode = game::GameMode::Playing;
                    continue;
                }

                // Raycast with screen shake
                let (shake_dx, shake_dy) = gs.shake_offset();
                let saved_x = gs.player.x;
                let saved_y = gs.player.y;
                gs.player.x += shake_dx;
                gs.player.y += shake_dy;

                raycaster::cast_walls(
                    &gs.player,
                    gm,
                    &gs.doors,
                    screen.width,
                    viewport_h,
                    &mut wall_hits,
                );
                screen.clear();
                screen.render_frame(
                    &gs.player,
                    &wall_hits,
                    &texture_set,
                    viewport_h,
                    gs.game_time,
                    gm,
                );

                gs.player.x = saved_x;
                gs.player.y = saved_y;

                // Deferred fire
                if gs.fire_pending {
                    gs.fire_pending = false;
                    let z_buf = screen.z_buffer().to_vec();
                    let barrel_positions: Vec<(f64, f64, bool)> = barrels
                        .iter()
                        .map(|b| (b.x, b.y, b.state == BarrelState::Intact))
                        .collect();
                    let fire_result = weapon::fire(
                        &mut gs.weapons,
                        &gs.player,
                        &mut gs.enemies,
                        &barrel_positions,
                        &z_buf,
                        screen.width,
                    );
                    if fire_result.fired {
                        gs.muzzle_flash_timer = 0.1;
                        match gs.weapons.current {
                            weapon::WeaponType::Pistol => {
                                audio.play(audio::SoundId::PistolFire)
                            }
                            weapon::WeaponType::Shotgun => {
                                audio.play(audio::SoundId::ShotgunFire)
                            }
                            weapon::WeaponType::Chainsaw => {
                                audio.play(audio::SoundId::ChainsawBuzz)
                            }
                            weapon::WeaponType::RocketLauncher => {
                                audio.play(audio::SoundId::RocketFire);
                                gs.trigger_screen_shake(0.2, 0.15);
                            }
                            weapon::WeaponType::PlasmaRifle => {
                                audio.play(audio::SoundId::PlasmaFire)
                            }
                            weapon::WeaponType::BFG => {
                                audio.play(audio::SoundId::BFGFire);
                                gs.trigger_screen_shake(0.3, 0.2);
                            }
                        }
                    }
                    for hit in fire_result.barrel_hits {
                        if hit.index < barrels.len() {
                            barrels[hit.index].health -= hit.damage;
                        }
                    }
                    if let Some(proj) = fire_result.player_projectile {
                        projectiles.push(proj);
                    }
                    for event in &fire_result.hit_events {
                        match event.hit_type {
                            weapon::HitType::Enemy => {
                                particle_system.spawn_blood(event.x, event.y, 6);
                                particle_system
                                    .spawn_damage_number(event.x, event.y, event.damage);
                            }
                            weapon::HitType::Wall => {
                                particle_system.spawn_sparks(event.x, event.y, 4);
                            }
                            weapon::HitType::Barrel => {
                                particle_system.spawn_sparks(event.x, event.y, 4);
                            }
                        }
                    }
                }

                // Kill counting
                let mut new_kills = false;
                for enemy in &mut gs.enemies {
                    if enemy.state == entity::EnemyState::Dead && !enemy.kill_counted {
                        enemy.kill_counted = true;
                        gs.stats.kills += 1;
                        new_kills = true;
                    }
                }
                if new_kills {
                    audio.play(audio::SoundId::EnemyDeath);
                }

                if gs.muzzle_flash_timer > 0.0 {
                    gs.muzzle_flash_timer -= dt;
                }

                particle_system.update(dt);

                let instant_fps = if dt > 0.0 { 1.0 / dt } else { 0.0 };
                fps = fps * 0.9 + instant_fps * 0.1;

                let mut extra_sprites = Vec::new();
                for barrel in &barrels {
                    if barrel.state != BarrelState::Destroyed {
                        let (sid, scale) = match barrel.state {
                            BarrelState::Intact => (6, 1.0),
                            BarrelState::Exploding => (10, 1.2),
                            BarrelState::Destroyed => continue,
                        };
                        extra_sprites.push(sprite::SpriteInstance {
                            x: barrel.x,
                            y: barrel.y,
                            texture_id: sid,
                            scale,
                            tint: None,
                        });
                    }
                }
                for proj in &projectiles {
                    if proj.alive {
                        extra_sprites.push(sprite::SpriteInstance {
                            x: proj.x,
                            y: proj.y,
                            texture_id: proj.sprite_id,
                            scale: 0.3,
                            tint: None,
                        });
                    }
                }

                let z_buffer = screen.z_buffer().to_vec();
                particle_system.render(&mut screen, &gs.player, viewport_h, &z_buffer);
                particle_system.render_damage_numbers(&mut screen, &gs.player, viewport_h);

                gs.render_overlays(
                    &mut screen,
                    &sprite_sheet,
                    fps,
                    viewport_h,
                    gm,
                    &extra_sprites,
                    &z_buffer,
                    &game_stats,
                );

                if gs.mode == game::GameMode::Paused {
                    menu::render_pause_menu(&mut screen, viewport_h, &pause_state);
                }

                screen.flush();
            }

            menu::AppState::Victory => {
                if held.contains(&input::Action::Quit)
                    || one_shot.contains(&input::Action::AnyKey)
                {
                    app_state = menu::AppState::TitleScreen;
                    game = None;
                    game_map = None;
                }
                screen.clear();
                hud::render_victory_screen(&mut screen, &game_stats);
                screen.flush();
            }
        }

        let elapsed = frame_start.elapsed();
        if elapsed < target_frame_time {
            std::thread::sleep(target_frame_time - elapsed);
        }
    }
}

// --- Barrel system ---

#[derive(Clone, Copy, PartialEq)]
enum BarrelState {
    Intact,
    Exploding,
    Destroyed,
}

struct Barrel {
    x: f64,
    y: f64,
    health: i32,
    state: BarrelState,
    explode_timer: f64,
}

impl Barrel {
    fn new(x: f64, y: f64) -> Self {
        Barrel {
            x,
            y,
            health: 20,
            state: BarrelState::Intact,
            explode_timer: 0.0,
        }
    }
}

fn update_barrels(
    barrels: &mut Vec<Barrel>,
    enemies: &mut Vec<entity::Enemy>,
    player: &mut player::Player,
    dt: f64,
) -> Vec<(f64, f64)> {
    let mut explosions = Vec::new();
    let barrel_positions: Vec<(f64, f64, bool)> = barrels
        .iter()
        .map(|b| (b.x, b.y, b.state == BarrelState::Intact))
        .collect();

    for i in 0..barrels.len() {
        match barrels[i].state {
            BarrelState::Intact => {}
            BarrelState::Exploding => {
                barrels[i].explode_timer += dt;
                if barrels[i].explode_timer >= 0.15 {
                    let bx = barrels[i].x;
                    let by = barrels[i].y;
                    let radius = 3.0;

                    let pdx = player.x - bx;
                    let pdy = player.y - by;
                    let pdist = (pdx * pdx + pdy * pdy).sqrt();
                    if pdist < radius {
                        player.take_damage(50);
                    }

                    for enemy in enemies.iter_mut() {
                        if enemy.state == entity::EnemyState::Dead {
                            continue;
                        }
                        let edx = enemy.x - bx;
                        let edy = enemy.y - by;
                        let edist = (edx * edx + edy * edy).sqrt();
                        if edist < radius {
                            enemy.health -= 50;
                            enemy.hit_flash = 0.1;
                            if enemy.health <= 0 {
                                enemy.state = entity::EnemyState::Dead;
                            } else {
                                enemy.state = entity::EnemyState::Pain;
                                enemy.timer = 0.0;
                            }
                        }
                    }

                    for j in 0..barrel_positions.len() {
                        if j == i || !barrel_positions[j].2 {
                            continue;
                        }
                        let bdx = barrel_positions[j].0 - bx;
                        let bdy = barrel_positions[j].1 - by;
                        let bdist = (bdx * bdx + bdy * bdy).sqrt();
                        if bdist < radius {
                            barrels[j].health = 0;
                        }
                    }

                    explosions.push((bx, by));
                    barrels[i].state = BarrelState::Destroyed;
                }
            }
            BarrelState::Destroyed => {}
        }

        if barrels[i].state == BarrelState::Intact && barrels[i].health <= 0 {
            barrels[i].state = BarrelState::Exploding;
            barrels[i].explode_timer = 0.0;
        }
    }
    explosions
}
