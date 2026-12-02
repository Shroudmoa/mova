//! MOVA — a very small survival arcade game.

use std::time::{Duration, Instant};

use mova::game::{Game, Phase};
use mova::input::{self, Action, Repeat};
use mova::renderer;

/// Simulation runs at a fixed step so the game feels identical everywhere.
const STEP: f32 = 1.0 / 120.0;
/// Frame budget. The loop sleeps the remainder instead of spinning.
const FRAME: Duration = Duration::from_micros(16_666);
/// Longest delta we will ever simulate in one go, so a stall cannot teleport
/// anything through a wall.
const MAX_DT: f32 = 0.25;

fn main() -> std::io::Result<()> {
    let mut term = ratatui::init();
    term.hide_cursor()?;
    let mut game = Game::new();
    let mut repeat = Repeat::default();

    let mut last = Instant::now();
    let mut acc = 0.0f32;
    let result = loop {
        let now = Instant::now();
        let dt = (now - last).as_secs_f32().min(MAX_DT);
        last = now;
        acc += dt;

        let (mut keys, action) = input::poll(dt, &mut repeat);
        match action {
            Action::Quit => break Ok(()),
            Action::Restart => {
                if game.phase == Phase::Over {
                    game.start();
                }
            }
            Action::None => {}
        }

        // A dead run keeps rendering its last frame; nothing is simulated
        // behind the game-over screen.
        if game.phase == Phase::Over {
            keys.clear_edges();
        }

        if game.phase == Phase::Playing {
            while acc >= STEP {
                game.update(STEP, &mut keys);
                keys.clear_edges();
                acc -= STEP;
            }
        }

        term.draw(|f| {
            let area = f.area();
            let (hx, hy) = renderer::view_half(area);
            game.set_view(hx, hy);
            renderer::draw(f, &game);
        })?;

        sleep_frame(last);
    };

    ratatui::restore();
    result
}

fn sleep_frame(last: Instant) {
    let spent = last.elapsed();
    if spent < FRAME {
        std::thread::sleep(FRAME - spent);
    }
}
