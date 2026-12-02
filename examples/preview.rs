//! Renders frames to plain text so the layout can be checked without a TTY.
//!
//! ```text
//! cargo run --example preview -- [cols rows] [steps] [auto|power|over]
//! ```

use mova::game::{Game, Phase};
use mova::input::Input;
use mova::renderer;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let w: u16 = args.first().and_then(|s| s.parse().ok()).unwrap_or(100);
    let h: u16 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(30);
    let steps: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(0);
    let mode = args.get(3).map(String::as_str).unwrap_or("auto");

    let area = Rect::new(0, 0, w, h);
    let mut buf = Buffer::empty(area);
    let mut game = Game::new();

    let (hx, hy) = renderer::view_half(area);
    game.set_view(hx, hy);

    if steps > 0 {
        let mut keys = Input::default();
        for i in 0..steps {
            // A slow figure-eight, so the camera, the pillars and the floor all
            // get exercised instead of the player standing in the plaza.
            keys.left = (i / 40) % 4 == 0 || (i / 40) % 4 == 3;
            keys.right = (i / 40) % 4 == 1 || (i / 40) % 4 == 2;
            keys.up = (i / 60) % 2 == 0;
            keys.down = (i / 60) % 2 == 1;
            keys.dash = i % 90 == 0;
            if mode == "power" {
                keys.overcharge = i == 10;
                keys.virus = i + 15 == steps;
            }
            game.update(1.0 / 120.0, &mut keys);
            keys.clear_edges();
        }
    }

    renderer::render(&mut buf, area, &game);

    let phase = match game.phase {
        Phase::Playing => "playing",
        Phase::Over => "over",
    };
    println!(
        "phase={phase} wave={} enemies={} pickups={} solids={}",
        game.wave,
        game.enemies.len(),
        game.pickups.len(),
        game.solids.solids.len()
    );

    if mode == "over" {
        game.phase = Phase::Over;
        buf.reset();
        renderer::render(&mut buf, area, &game);
    }

    for y in area.y..area.bottom() {
        let mut line = String::with_capacity(area.width as usize);
        for x in area.x..area.right() {
            line.push_str(buf[(x, y)].symbol());
        }
        println!("{}", line.trim_end());
    }
}
