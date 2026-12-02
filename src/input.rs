//! Input: raw key state plus a few one-shot actions.

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use std::time::Duration;

/// Continuous (held) state. Re-asserted every frame by the terminal's key repeat.
#[derive(Default, Clone, Copy)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    /// Edge triggered: consumed by the first simulation step that sees it.
    pub dash: bool,
    /// Edge triggered: fires the equipped power.
    pub virus: bool,
    /// Edge triggered: starts an Overcharge.
    pub overcharge: bool,
}

impl Input {
    /// Movement as a unit-ish vector. Length is 1 when a single axis is held,
    /// `sqrt(2)` on the diagonal, which keeps diagonal movement honest.
    #[inline]
    pub fn axis(self) -> (f32, f32) {
        let mut x = f32::from(self.right) - f32::from(self.left);
        let mut y = f32::from(self.down) - f32::from(self.up);
        let len = (x * x + y * y).sqrt();
        if len > 1.0 {
            x /= len;
            y /= len;
        }
        (x, y)
    }

    #[inline]
    pub fn clear_edges(&mut self) {
        self.dash = false;
        self.virus = false;
        self.overcharge = false;
    }
}

pub enum Action {
    None,
    /// Quits the game. Bound to `Q`, `Esc` and `Ctrl-C`.
    Quit,
    /// Restarts the run. Bound to `R` and `Enter`.
    Restart,
}

/// Rolling record of which action keys are down, so auto-repeat from the
/// terminal does not machine-gun the one-shot actions.
#[derive(Default)]
pub struct Repeat {
    quit: f32,
    restart: f32,
}

impl Repeat {
    /// Returns true when the action should fire, i.e. either a fresh press or
    /// the repeat window has elapsed.
    fn allow(slot: &mut f32, down: bool, dt: f32) -> bool {
        if !down {
            *slot = 0.0;
            return false;
        }
        if *slot <= 0.0 {
            *slot = REPEAT_GUARD;
            return true;
        }
        *slot -= dt;
        false
    }
}

/// Debounce for the one-shot action keys. Terminals repeat a held key, and
/// without this the restart and quit actions would machine-gun while a key was
/// held down.
const REPEAT_GUARD: f32 = 0.22;

/// Drains every pending event without blocking. One-shot actions are debounced
/// against key auto-repeat, so holding a key down does not retrigger it.
pub fn poll(dt: f32, rep: &mut Repeat) -> (Input, Action) {
    let mut input = Input::default();
    // Collected raw, then resolved once the frame is drained. A burst of events
    // in one frame should still produce exactly one action, not the last one.
    let mut want_quit = false;
    let mut want_restart = false;

    let key = |k: KeyEvent,
               input: &mut Input,
               quit: &mut bool,
               restart: &mut bool| {
        if k.kind == KeyEventKind::Release {
            // Not all terminals report releases, but honour them when they arrive.
            match k.code {
                KeyCode::Left
                | KeyCode::Char('a')
                | KeyCode::Char('A')
                | KeyCode::Char('h')
                | KeyCode::Char('H') => input.left = false,
                KeyCode::Right
                | KeyCode::Char('d')
                | KeyCode::Char('D')
                | KeyCode::Char('l')
                | KeyCode::Char('L') => input.right = false,
                KeyCode::Up
                | KeyCode::Char('w')
                | KeyCode::Char('W')
                | KeyCode::Char('k')
                | KeyCode::Char('K') => input.up = false,
                KeyCode::Down
                | KeyCode::Char('s')
                | KeyCode::Char('S')
                | KeyCode::Char('j')
                | KeyCode::Char('J') => input.down = false,
                _ => {}
            }
            return;
        }
        match k.code {
            KeyCode::Left
            | KeyCode::Char('a')
            | KeyCode::Char('A')
            | KeyCode::Char('h')
            | KeyCode::Char('H') => input.left = true,
            KeyCode::Right
            | KeyCode::Char('d')
            | KeyCode::Char('D')
            | KeyCode::Char('l')
            | KeyCode::Char('L') => input.right = true,
            KeyCode::Up
            | KeyCode::Char('w')
            | KeyCode::Char('W')
            | KeyCode::Char('k')
            | KeyCode::Char('K') => input.up = true,
            KeyCode::Down
            | KeyCode::Char('s')
            | KeyCode::Char('S')
            | KeyCode::Char('j')
            | KeyCode::Char('J') => input.down = true,
            KeyCode::Char(' ') => input.dash = true,
            KeyCode::Char('e') | KeyCode::Char('E') => input.virus = true,
            KeyCode::Char('b') | KeyCode::Char('B') => input.overcharge = true,
            KeyCode::Char('r') => *restart = true,
            KeyCode::Enter => *restart = true,
            KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => *quit = true,
            _ => {}
        }
    };

    while event::poll(Duration::ZERO).unwrap_or(false) {
        match event::read() {
            Ok(Event::Key(k)) => key(
                k,
                &mut input,
                &mut want_quit,
                &mut want_restart,
            ),
            Ok(_) => {}
            Err(_) => break,
        }
    }

    let action = if Repeat::allow(&mut rep.quit, want_quit, dt) {
        Action::Quit
    } else if Repeat::allow(&mut rep.restart, want_restart, dt) {
        Action::Restart
    } else {
        Action::None
    };

    (input, action)
}
