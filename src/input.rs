/// Input handling with key-held state tracking for smooth continuous movement.

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    MoveForward,
    MoveBackward,
    StrafeLeft,
    StrafeRight,
    TurnLeft,
    TurnRight,
    Fire,
    Use,
    ToggleMap,
    Weapon1,
    Weapon2,
    Weapon3,
    Weapon4,
    Weapon5,
    Weapon6,
    Pause,
    AnyKey,
    Quit,
    MenuUp,
    MenuDown,
    MenuSelect,
    ShowControls,
}

/// Tracks which keys are currently held for smooth per-frame movement.
pub struct InputState {
    held: HashSet<Action>,
    one_shot: HashSet<Action>,
    last_press: HashMap<Action, Instant>,
    has_release_events: bool,
}

/// Timeout for expiring keys on terminals without Release event support.
const KEY_TIMEOUT: Duration = Duration::from_millis(150);

impl InputState {
    pub fn new() -> Self {
        InputState {
            held: HashSet::new(),
            one_shot: HashSet::new(),
            last_press: HashMap::new(),
            has_release_events: false,
        }
    }

    fn is_one_shot(action: Action) -> bool {
        matches!(
            action,
            Action::Fire
                | Action::Use
                | Action::ToggleMap
                | Action::Weapon1
                | Action::Weapon2
                | Action::Weapon3
                | Action::Weapon4
                | Action::Weapon5
                | Action::Weapon6
                | Action::Pause
                | Action::MenuSelect
                | Action::ShowControls
                | Action::MenuUp
                | Action::MenuDown
        )
    }

    /// Drain pending input events, update held state, return currently held actions.
    pub fn poll(&mut self) -> &HashSet<Action> {
        let now = Instant::now();

        while event::poll(Duration::ZERO).unwrap_or(false) {
            if let Ok(Event::Key(KeyEvent {
                code, modifiers, kind, ..
            })) = event::read()
            {
                // Ctrl+C always quits
                if modifiers.contains(KeyModifiers::CONTROL) && code == KeyCode::Char('c') {
                    self.held.insert(Action::Quit);
                    continue;
                }

                let action = match code {
                    KeyCode::Char('w') | KeyCode::Up => Some(Action::MoveForward),
                    KeyCode::Char('s') | KeyCode::Down => Some(Action::MoveBackward),
                    KeyCode::Char('a') => Some(Action::StrafeLeft),
                    KeyCode::Char('d') => Some(Action::StrafeRight),
                    KeyCode::Left => Some(Action::TurnLeft),
                    KeyCode::Right => Some(Action::TurnRight),
                    KeyCode::Char(' ') | KeyCode::Char('f') => Some(Action::Fire),
                    KeyCode::Char('e') => Some(Action::Use),
                    KeyCode::Tab => Some(Action::ToggleMap),
                    KeyCode::Char('1') => Some(Action::Weapon1),
                    KeyCode::Char('2') => Some(Action::Weapon2),
                    KeyCode::Char('3') => Some(Action::Weapon3),
                    KeyCode::Char('4') => Some(Action::Weapon4),
                    KeyCode::Char('5') => Some(Action::Weapon5),
                    KeyCode::Char('6') => Some(Action::Weapon6),
                    KeyCode::Char('p') | KeyCode::Esc => Some(Action::Pause),
                    KeyCode::Char('q') => Some(Action::Quit),
                    KeyCode::Char('h') => Some(Action::ShowControls),
                    KeyCode::Enter => Some(Action::MenuSelect),
                    _ => None,
                };

                // Any key press triggers AnyKey one-shot
                if kind == KeyEventKind::Press {
                    self.one_shot.insert(Action::AnyKey);
                }

                // Dual-action: W/Up also produce MenuUp, S/Down also produce MenuDown
                if kind == KeyEventKind::Press {
                    match code {
                        KeyCode::Char('w') | KeyCode::Up => {
                            self.one_shot.insert(Action::MenuUp);
                        }
                        KeyCode::Char('s') | KeyCode::Down => {
                            self.one_shot.insert(Action::MenuDown);
                        }
                        _ => {}
                    }
                }

                if let Some(action) = action {
                    match kind {
                        KeyEventKind::Press | KeyEventKind::Repeat => {
                            if Self::is_one_shot(action) {
                                if kind == KeyEventKind::Press {
                                    self.one_shot.insert(action);
                                }
                            } else {
                                self.held.insert(action);
                                self.last_press.insert(action, now);
                            }
                        }
                        KeyEventKind::Release => {
                            self.held.remove(&action);
                            self.last_press.remove(&action);
                            self.has_release_events = true;
                        }
                    }
                }
            }
        }

        // For terminals without Release events, expire stale keys
        if !self.has_release_events {
            let last_press = &self.last_press;
            self.held.retain(|action| {
                last_press
                    .get(action)
                    .map_or(false, |t| now.duration_since(*t) < KEY_TIMEOUT)
            });
        }

        &self.held
    }

    /// Drain one-shot actions (Fire, Use, ToggleMap, etc.) — call once per frame after poll().
    pub fn take_one_shot(&mut self) -> HashSet<Action> {
        std::mem::take(&mut self.one_shot)
    }
}
