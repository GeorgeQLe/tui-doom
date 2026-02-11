#![allow(dead_code)]
/// Menu system: title screen, difficulty select, pause menu, controls overlay.

use crate::hud::draw_text;
use crate::input::Action;
use crate::renderer::ScreenBuffer;
use std::collections::HashSet;

// ---------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
pub enum AppState {
    TitleScreen,
    DifficultySelect,
    Playing,
    Victory,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Difficulty {
    Easy,
    Normal,
    Hard,
}

impl Difficulty {
    pub fn enemy_hp_mult(&self) -> f64 {
        match self {
            Difficulty::Easy => 0.5,
            Difficulty::Normal => 1.0,
            Difficulty::Hard => 1.5,
        }
    }

    pub fn enemy_damage_mult(&self) -> f64 {
        match self {
            Difficulty::Easy => 0.5,
            Difficulty::Normal => 1.0,
            Difficulty::Hard => 1.5,
        }
    }

    pub fn ammo_mult(&self) -> f64 {
        match self {
            Difficulty::Easy => 1.5,
            Difficulty::Normal => 1.0,
            Difficulty::Hard => 0.6,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum PauseMenuItem {
    Resume,
    RestartLevel,
    Controls,
    QuitToMenu,
}

impl PauseMenuItem {
    pub const ALL: [PauseMenuItem; 4] = [
        PauseMenuItem::Resume,
        PauseMenuItem::RestartLevel,
        PauseMenuItem::Controls,
        PauseMenuItem::QuitToMenu,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            PauseMenuItem::Resume => "RESUME",
            PauseMenuItem::RestartLevel => "RESTART LEVEL",
            PauseMenuItem::Controls => "CONTROLS",
            PauseMenuItem::QuitToMenu => "QUIT TO MENU",
        }
    }
}

pub struct TitleState {
    pub camera_angle: f64,
    pub blink_timer: f64,
}

impl TitleState {
    pub fn new() -> Self {
        TitleState {
            camera_angle: 0.0,
            blink_timer: 0.0,
        }
    }
}

pub struct PauseMenuState {
    pub selected: usize,
    pub show_controls: bool,
}

impl PauseMenuState {
    pub fn new() -> Self {
        PauseMenuState {
            selected: 0,
            show_controls: false,
        }
    }
}

// ---------------------------------------------------------------------------
// Big block-letter font for the title logo
// ---------------------------------------------------------------------------

/// Each letter is defined as a grid of 1s in an 8-wide x 12-tall bitmap.
/// Stored as 12 rows of u8, where the top 8 bits represent columns.
fn big_letter(ch: char) -> [u8; 12] {
    match ch {
        'T' => [
            0b1111_1111,
            0b1111_1111,
            0b0001_1000,
            0b0001_1000,
            0b0001_1000,
            0b0001_1000,
            0b0001_1000,
            0b0001_1000,
            0b0001_1000,
            0b0001_1000,
            0b0001_1000,
            0b0001_1000,
        ],
        'U' => [
            0b1100_0011,
            0b1100_0011,
            0b1100_0011,
            0b1100_0011,
            0b1100_0011,
            0b1100_0011,
            0b1100_0011,
            0b1100_0011,
            0b1100_0011,
            0b1100_0011,
            0b0111_1110,
            0b0011_1100,
        ],
        'I' => [
            0b1111_1111,
            0b1111_1111,
            0b0001_1000,
            0b0001_1000,
            0b0001_1000,
            0b0001_1000,
            0b0001_1000,
            0b0001_1000,
            0b0001_1000,
            0b0001_1000,
            0b1111_1111,
            0b1111_1111,
        ],
        'D' => [
            0b1111_1100,
            0b1111_1110,
            0b1100_0111,
            0b1100_0011,
            0b1100_0011,
            0b1100_0011,
            0b1100_0011,
            0b1100_0011,
            0b1100_0011,
            0b1100_0111,
            0b1111_1110,
            0b1111_1100,
        ],
        'O' => [
            0b0011_1100,
            0b0111_1110,
            0b1110_0111,
            0b1100_0011,
            0b1100_0011,
            0b1100_0011,
            0b1100_0011,
            0b1100_0011,
            0b1100_0011,
            0b1110_0111,
            0b0111_1110,
            0b0011_1100,
        ],
        'M' => [
            0b1100_0011,
            0b1110_0111,
            0b1111_1111,
            0b1111_1111,
            0b1101_1011,
            0b1100_0011,
            0b1100_0011,
            0b1100_0011,
            0b1100_0011,
            0b1100_0011,
            0b1100_0011,
            0b1100_0011,
        ],
        '-' => [
            0b0000_0000,
            0b0000_0000,
            0b0000_0000,
            0b0000_0000,
            0b0000_0000,
            0b1111_1111,
            0b1111_1111,
            0b0000_0000,
            0b0000_0000,
            0b0000_0000,
            0b0000_0000,
            0b0000_0000,
        ],
        _ => [0; 12],
    }
}

/// Draw a single big letter at pixel position (px, py) with the given color.
fn draw_big_letter(screen: &mut ScreenBuffer, px: usize, py: usize, ch: char, color: (u8, u8, u8)) {
    let glyph = big_letter(ch);
    for row in 0..12 {
        let bits = glyph[row];
        for col in 0..8 {
            if (bits >> (7 - col)) & 1 != 0 {
                screen.set_pixel(px + col, py + row, color);
            }
        }
    }
}

/// Draw the "TUI-DOOM" logo centered at the given vertical position.
fn draw_title_logo(screen: &mut ScreenBuffer, center_y: usize) {
    let letters = ['T', 'U', 'I', '-', 'D', 'O', 'O', 'M'];
    let letter_w: usize = 8;
    let spacing: usize = 2;
    let total_w = letters.len() * letter_w + (letters.len() - 1) * spacing;
    let start_x = screen.width.saturating_sub(total_w) / 2;

    for (i, &ch) in letters.iter().enumerate() {
        let x = start_x + i * (letter_w + spacing);
        // Gradient color: red at left, orange at right
        let t = i as f64 / (letters.len() - 1) as f64;
        let r = 255;
        let g = (80.0 + t * 120.0) as u8; // 80 -> 200
        let b = (20.0 + t * 20.0) as u8;  // 20 -> 40
        draw_big_letter(screen, x, center_y, ch, (r, g, b));
    }
}

// ---------------------------------------------------------------------------
// Render functions
// ---------------------------------------------------------------------------

pub fn render_title_screen(screen: &mut ScreenBuffer, title_state: &TitleState) {
    let w = screen.width;
    let h = screen.height;

    // Fill screen with black
    for y in 0..h {
        for x in 0..w {
            screen.set_pixel(x, y, (0, 0, 0));
        }
    }

    // Draw large "TUI-DOOM" block-letter logo centered at ~1/3 height
    let logo_y = h / 3;
    draw_title_logo(screen, logo_y.saturating_sub(6));

    // "A TERMINAL RAYCASTER" subtitle in gray, below the logo
    let subtitle = "A TERMINAL RAYCASTER";
    let sub_w = subtitle.len() * 4;
    let sub_x = w.saturating_sub(sub_w) / 2;
    let sub_y = logo_y + 16;
    draw_text(screen, sub_x, sub_y, subtitle, (120, 120, 120));

    // Blinking "PRESS ENTER TO START" at ~2/3 height
    let blink_visible = (title_state.blink_timer * 3.0).sin() > 0.0;
    if blink_visible {
        let prompt = "PRESS ENTER TO START";
        let prompt_w = prompt.len() * 4;
        let prompt_x = w.saturating_sub(prompt_w) / 2;
        let prompt_y = h * 2 / 3;
        draw_text(screen, prompt_x, prompt_y, prompt, (255, 255, 255));
    }

    // Bottom: "H - CONTROLS  Q - QUIT" in dim gray
    let bottom = "H - CONTROLS  Q - QUIT";
    let bottom_w = bottom.len() * 4;
    let bottom_x = w.saturating_sub(bottom_w) / 2;
    let bottom_y = h.saturating_sub(8);
    draw_text(screen, bottom_x, bottom_y, bottom, (80, 80, 80));
}

pub fn render_difficulty_screen(screen: &mut ScreenBuffer, selected: usize) {
    let w = screen.width;
    let h = screen.height;

    // Black background
    for y in 0..h {
        for x in 0..w {
            screen.set_pixel(x, y, (0, 0, 0));
        }
    }

    // Title "SELECT DIFFICULTY" near top
    let title = "SELECT DIFFICULTY";
    let title_w = title.len() * 4;
    let title_x = w.saturating_sub(title_w) / 2;
    let title_y = h / 5;
    draw_text(screen, title_x, title_y, title, (255, 200, 50));

    // Three difficulty options vertically centered
    let options: [(&str, &str); 3] = [
        ("EASY", "HALF DAMAGE TAKEN"),
        ("NORMAL", "STANDARD COMBAT"),
        ("HARD", "BRUTAL ENEMIES"),
    ];

    let center_y = h / 2;
    let option_spacing = 16; // vertical spacing between options
    let block_height = (options.len() - 1) * option_spacing;
    let start_y = center_y.saturating_sub(block_height / 2);

    for (i, (name, desc)) in options.iter().enumerate() {
        let y = start_y + i * option_spacing;
        let is_selected = i == selected;

        // Build display string with selection indicator
        let display = if is_selected {
            format!("> {}", name)
        } else {
            format!("  {}", name)
        };

        let color = if is_selected {
            (255, 255, 50) // yellow highlight
        } else {
            (180, 180, 180) // gray
        };

        let text_w = display.len() * 4;
        let text_x = w.saturating_sub(text_w) / 2;
        draw_text(screen, text_x, y, &display, color);

        // Description below each option
        let desc_color = if is_selected {
            (200, 200, 100)
        } else {
            (100, 100, 100)
        };
        let desc_w = desc.len() * 4;
        let desc_x = w.saturating_sub(desc_w) / 2;
        draw_text(screen, desc_x, y + 7, desc, desc_color);
    }

    // Bottom instructions
    let bottom = "ENTER - SELECT  ESC - BACK";
    let bottom_w = bottom.len() * 4;
    let bottom_x = w.saturating_sub(bottom_w) / 2;
    let bottom_y = h.saturating_sub(8);
    draw_text(screen, bottom_x, bottom_y, bottom, (80, 80, 80));
}

pub fn render_pause_menu(
    screen: &mut ScreenBuffer,
    viewport_h: usize,
    pause_state: &PauseMenuState,
) {
    // If showing controls overlay, render that instead
    if pause_state.show_controls {
        render_controls_overlay(screen, viewport_h);
        return;
    }

    // Dim the background
    screen.dim_viewport(viewport_h, 0.5);

    let w = screen.width;

    // "PAUSED" title centered
    let title = "PAUSED";
    let title_w = title.len() * 4;
    let title_x = w.saturating_sub(title_w) / 2;
    let title_y = viewport_h / 4;
    draw_text(screen, title_x, title_y, title, (255, 255, 255));

    // Draw the 4 PauseMenuItem options vertically
    let items = &PauseMenuItem::ALL;
    let item_spacing = 10;
    let block_height = (items.len() - 1) * item_spacing;
    let center_y = viewport_h / 2;
    let start_y = center_y.saturating_sub(block_height / 2);

    for (i, item) in items.iter().enumerate() {
        let y = start_y + i * item_spacing;
        let is_selected = i == pause_state.selected;

        let label = item.label();
        let display = if is_selected {
            format!("> {}", label)
        } else {
            format!("  {}", label)
        };

        let color = if is_selected {
            (255, 255, 50) // yellow highlight
        } else {
            (180, 180, 180) // gray
        };

        let text_w = display.len() * 4;
        let text_x = w.saturating_sub(text_w) / 2;
        draw_text(screen, text_x, y, &display, color);
    }
}

pub fn render_controls_overlay(screen: &mut ScreenBuffer, viewport_h: usize) {
    // Dim background
    screen.dim_viewport(viewport_h, 0.6);

    let w = screen.width;

    // "CONTROLS" title
    let title = "CONTROLS";
    let title_w = title.len() * 4;
    let title_x = w.saturating_sub(title_w) / 2;
    let title_y = viewport_h / 6;
    draw_text(screen, title_x, title_y, title, (255, 255, 255));

    // Keybinding list
    let bindings: &[&str] = &[
        "WASD - MOVE",
        "ARROWS - TURN",
        "SPACE - FIRE",
        "E - USE/OPEN",
        "1-6 - WEAPONS",
        "TAB - MAP",
        "P/ESC - PAUSE",
        "Q - QUIT",
    ];

    let line_spacing = 8;
    let block_height = (bindings.len() - 1) * line_spacing;
    let center_y = viewport_h / 2;
    let start_y = center_y.saturating_sub(block_height / 2);

    for (i, &line) in bindings.iter().enumerate() {
        let y = start_y + i * line_spacing;
        let line_w = line.len() * 4;
        let line_x = w.saturating_sub(line_w) / 2;
        draw_text(screen, line_x, y, line, (200, 200, 200));
    }

    // "PRESS ANY KEY TO CLOSE" at bottom
    let footer = "PRESS ANY KEY TO CLOSE";
    let footer_w = footer.len() * 4;
    let footer_x = w.saturating_sub(footer_w) / 2;
    let footer_y = viewport_h.saturating_sub(12);
    draw_text(screen, footer_x, footer_y, footer, (120, 120, 120));
}

// ---------------------------------------------------------------------------
// Update functions
// ---------------------------------------------------------------------------

pub fn update_title(
    title_state: &mut TitleState,
    one_shot: &HashSet<Action>,
    dt: f64,
) -> Option<AppState> {
    // Update timers
    title_state.blink_timer += dt;
    title_state.camera_angle += dt * 0.3;

    // Enter -> go to difficulty select
    if one_shot.contains(&Action::MenuSelect) {
        return Some(AppState::DifficultySelect);
    }

    // Quit is handled by caller; return None to signal no state change
    None
}

pub fn update_difficulty_select(
    selected: &mut usize,
    one_shot: &HashSet<Action>,
) -> Option<Difficulty> {
    let max_index = 2; // 3 options: 0, 1, 2

    if one_shot.contains(&Action::MenuUp) {
        if *selected == 0 {
            *selected = max_index;
        } else {
            *selected -= 1;
        }
    }

    if one_shot.contains(&Action::MenuDown) {
        if *selected >= max_index {
            *selected = 0;
        } else {
            *selected += 1;
        }
    }

    if one_shot.contains(&Action::MenuSelect) {
        let difficulty = match *selected {
            0 => Difficulty::Easy,
            1 => Difficulty::Normal,
            _ => Difficulty::Hard,
        };
        return Some(difficulty);
    }

    // Esc -> go back (caller should transition to TitleScreen)
    if one_shot.contains(&Action::Pause) {
        // Return None; the caller checks for Pause action separately
        // to transition back to TitleScreen
        return None;
    }

    None
}

pub fn update_pause_menu(
    pause_state: &mut PauseMenuState,
    one_shot: &HashSet<Action>,
) -> Option<PauseMenuItem> {
    // If showing controls, any key press closes the controls overlay
    if pause_state.show_controls {
        if one_shot.contains(&Action::AnyKey) {
            pause_state.show_controls = false;
        }
        return None;
    }

    let item_count = PauseMenuItem::ALL.len();

    // H key toggles controls overlay
    if one_shot.contains(&Action::ShowControls) {
        pause_state.show_controls = true;
        return None;
    }

    // Navigate up
    if one_shot.contains(&Action::MenuUp) {
        if pause_state.selected == 0 {
            pause_state.selected = item_count - 1;
        } else {
            pause_state.selected -= 1;
        }
    }

    // Navigate down
    if one_shot.contains(&Action::MenuDown) {
        if pause_state.selected >= item_count - 1 {
            pause_state.selected = 0;
        } else {
            pause_state.selected += 1;
        }
    }

    // Select
    if one_shot.contains(&Action::MenuSelect) {
        let item = PauseMenuItem::ALL[pause_state.selected];
        // If selecting the Controls item, show controls instead
        if item == PauseMenuItem::Controls {
            pause_state.show_controls = true;
            return None;
        }
        return Some(item);
    }

    // Esc -> resume
    if one_shot.contains(&Action::Pause) {
        return Some(PauseMenuItem::Resume);
    }

    None
}
