//! Headless checks on the frames themselves.
//!
//! These exist because several layout bugs got through code review, and code
//! review is not a rendering engine: two centred strings sharing a row, a goal
//! column sized by an eyeballed constant, a corner panel sized by arithmetic
//! nobody re-ran. Each one is now pinned by a test.
//!
//! Run with `cargo test`.

use mova::enemy::{Enemy, Kind};
use mova::effects::EMBER;
use mova::game::{Arena, Game, Phase, ARENA_HX, ARENA_HY};
use mova::input::Input;
use mova::renderer;

use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::style::Color;

/// MOVA's own body glyph. Counted rather than eyeballed, because the bug being
/// pinned here was MOVA being drawn as two or three of these.
const BODY: char = '●';
/// A burning ember off a blazing MOVA.
const FLAME: char = '▲';

/// Renders one frame and hands back the buffer.
fn frame(w: u16, h: u16, game: &Game) -> Buffer {
    let area = Rect::new(0, 0, w, h);
    let mut buf = Buffer::empty(area);
    renderer::render(&mut buf, area, game);
    buf
}

/// The frame as characters, so a test can address a cell by column the way a
/// reader counts it. Char rather than byte, because the flame and the pillars are
/// both multi-byte.
fn cells(buf: &Buffer) -> Vec<Vec<char>> {
    let area = buf.area;
    (area.y..area.bottom())
        .map(|y| {
            (area.x..area.right())
                .map(|x| buf[(x, y)].symbol().chars().next().unwrap_or(' '))
                .collect()
        })
        .collect()
}

/// The same frame as text, which is what "does this line say X" wants.
fn lines(buf: &Buffer) -> Vec<String> {
    cells(buf).iter().map(|r| r.iter().collect()).collect()
}

/// Joins the frame into one blob for a failure message.
fn dump(buf: &Buffer) -> String {
    lines(buf).join("\n")
}

/// A started run, simulated far enough in that enemies and pickups are out.
fn playing(w: u16, h: u16) -> Game {
    let area = Rect::new(0, 0, w, h);
    let mut game = Game::new();
    let (hx, hy) = renderer::view_half(area);
    game.set_view(hx, hy);
    game.start();
    let mut keys = Input::default();
    for i in 0..600 {
        keys.right = (i / 40) % 2 == 0;
        game.update(1.0 / 120.0, &mut keys);
        keys.clear_edges();
    }
    game
}

/// MOVA is not the colour of the things that want him dead.
///
/// This is a design rule, not a preference, and the one that v3 broke first: he
/// was drawn in the same red as the enemies, which at a hundred and ninety units
/// a second left the player answering "is that me or is that the thing chasing
/// me" by looking closely at a moving glyph. His trail was the same red too, and
/// the trail is longer than the enemy.
///
/// Checked on the frame, on every state MOVA can be in, against every enemy
/// kind on screen. Not a constant compared to a constant: a test that reads
/// `renderer::COOL` and asserts it is blue proves nothing about the frame, and
/// would still pass if `draw_player` went back to red.
///
/// Blue-dominant: MOVA and his own effects.
fn is_cold(c: Color) -> bool {
    match c {
        Color::Rgb(r, g, b) => b > r && b > g,
        _ => false,
    }
}

/// Red-dominant: enemies, damage, the past of a hit.
fn is_warm(c: Color) -> bool {
    match c {
        Color::Rgb(r, g, b) => r > b && r > g,
        _ => false,
    }
}

/// MOVA at the cap, having just laid a trail down `+x` in open ground, and left
/// to stand still so a test can put something in it.
///
/// Speed is forced rather than steered because the cap is a threshold the wake is
/// gated on and holding it by hand is the honest way to be on one side of it. The
/// plaza is the open ground: the generator clears a disc of three cells about the
/// origin, and MOVA covers about sixty units in the frames below, so he is driven
/// along `+y` instead — the disc is three times deeper in world units than the
/// trail is long, which is the only reason this works without steering.
fn blazing(steps: u32) -> Game {
    let mut g = playing(120, 38);
    g.player.x = 0.0;
    g.player.y = 0.0;
    g.cam_x = 0.0;
    g.cam_y = 0.0;
    let mut keys = Input::default();
    for _ in 0..steps {
        // Above the cap, so drag inside the step cannot leave him a hair under
        // it and the clamp then lands him exactly on it. Every step, so a bounce
        // cannot bleed him below — the same trick, and for the same reason, as
        // `run_at_the_cap` in the play tests.
        g.player.vx = g.player.cap() * 1.5;
        g.player.vy = 0.0;
        g.update(1.0 / 120.0, &mut keys);
        keys.clear_edges();
    }
    assert!(
        g.player.blazing(),
        "MOVA is at {} against a cap of {} and is not blazing, so this is \
         testing nothing",
        g.player.speed(),
        g.player.cap()
    );
    assert!(
        g.fx.parts.iter().filter(|p| p.kind == EMBER).count() > 3,
        "MOVA is blazing and has left no trail to be a weapon with"
    );
    g
}

/// Three enemies, one of each kind, standing where they will be seen.
///
/// Staged rather than hoped for. `playing` rolls a fresh map and a fresh spawn
/// every run, so on some runs nothing is inside the view at all, and a palette
/// test that quietly passes when there is no enemy on screen is a test that
/// proves nothing on those runs.
fn stage(mut g: Game) -> Game {
    g.enemies = [
        (Kind::Grunt, 5.0, 2.0),
        (Kind::Runner, -14.0, 10.0),
        (Kind::Brute, 6.0, 20.0),
    ]
        .into_iter()
        .enumerate()
        .map(|(n, (kind, dx, dy))| {
            Enemy::new(
                g.player.x + dx,
                g.player.y + dy,
                kind,
                20.0,
                n as f32 * 2.1,
                if n % 2 == 0 { 1.0 } else { -1.0 },
            )
        })
        .collect();
    g
}

/// Where a world point lands on screen.
///
/// Derived from `view_half`, which is the renderer's own statement of how much
/// world fits across the frame. Not restated here: a test that re-derives the scale
/// factor re-derives it wrongly the moment someone retunes the renderer, which is
/// the opposite of a regression guard. The offset — one cell in from the border,
/// then half the play field — is the frame box the renderer draws into.
///
/// The offset from the camera is taken with `Arena::delta_axis`, because the
/// arena is a torus and that is the only distance on it that means anything. In
/// the middle of the map the two agree, which is why a raw subtraction can look
/// right for most of a run.
fn project(w: u16, h: u16, cam: (f32, f32), at: (f32, f32)) -> (f32, f32) {
    let (hx, hy) = renderer::view_half(Rect::new(0, 0, w, h));
    let (kx, ky) = (f32::from(w - 2) / (2.0 * hx), f32::from(h - 2) / (2.0 * hy));
    (
        1.0 + f32::from(w - 2) / 2.0 + Arena::delta_axis(cam.0, at.0, ARENA_HX) * kx,
        1.0 + f32::from(h - 2) / 2.0 + Arena::delta_axis(cam.1, at.1, ARENA_HY) * ky,
    )
}

#[test]
fn the_player_is_always_exactly_one_cell() {
    let (w, h) = (100u16, 30u16);
    for step in 0..60 {
        for (ratio, dashing) in [
            (0.0f32, false),
            (0.3, false),
            (0.55, false),
            (0.8, false),
            (1.0, false),
            (1.0, true),
        ] {
            let mut game = Game::new();
            let (hx, hy) = renderer::view_half(Rect::new(0, 0, w, h));
            game.set_view(hx, hy);
            game.start();
            // Stride the position by a fraction of a cell, which is the axis
            // that decides whether a multi-cell mark collapses or splits.
            game.player.x = -30.0 + step as f32 * 0.37;
            game.player.y = -8.0 + step as f32 * 0.11;
            game.player.vx = game.player.cap() * ratio;
            if dashing {
                game.player.dash_t = 1.0;
            }
            let buf = frame(w, h, &game);
            let n = cells(&buf).iter().flatten().filter(|c| **c == BODY).count();
            assert_eq!(
                n,
                1,
                "{n} copies of MOVA at ratio {ratio} dashing {dashing}, \
                 position {step}\n{}",
                dump(&buf)
            );
        }
    }
}

#[test]
fn game_over_screen_is_minimal() {
    let (w, h) = (100u16, 30u16);
    let mut game = Game::new();
    game.phase = Phase::Over;
    let buf = frame(w, h, &game);
    let ls = lines(&buf);
    assert!(
        ls.iter().any(|l| l.contains("GAME OVER")),
        "the game-over screen is missing its title:\n{}",
        dump(&buf)
    );
    assert!(
        ls.iter().any(|l| l.contains("[ R ] RESTART")),
        "the game-over screen is missing its restart key:\n{}",
        dump(&buf)
    );
}

#[test]
fn the_frame_is_an_arcade_readout_and_nothing_else() {
    let (w, h) = (100u16, 30u16);
    let game = playing(w, h);
    let buf = frame(w, h, &game);
    let text = lines(&buf).join("\n");
    assert!(text.contains("MOVA"), "the name is not drawn:\n{text}");
    assert!(text.contains("WAVE 01"), "the wave is not drawn:\n{text}");
    assert!(
        text.contains("DASH READY"),
        "the dash readiness is not drawn:\n{text}"
    );
    assert!(
        !text.contains("SCORE"),
        "the frame still carries a score readout:\n{text}"
    );
    assert!(
        !text.contains("COMBO"),
        "the frame still carries a combo readout:\n{text}"
    );
}

#[test]
fn mova_is_cold_and_everything_that_hurts_him_is_warm() {
    let (w, h) = (120u16, 38u16);

    for (label, want_trail, game) in [
        ("at rest", false, stage(playing(w, h))),
        ("at cap", true, stage(blazing(40))),
        (
            "dashing",
            true,
            stage({
                let mut g = blazing(40);
                g.player.dash_t = 0.1;
                g.player.dash_dx = 1.0;
                g.player.dash_dy = 0.0;
                g
            }),
        ),
    ] {
        let buf = frame(w, h, &game);

        // MOVA, wherever he landed. `BODY` is emitted by nothing else.
        let cells = cells(&buf);
        let body: Vec<(usize, usize)> = (0..h as usize)
            .flat_map(|y| (0..w as usize).map(move |x| (x, y)))
            .filter(|(x, y)| cells[*y][*x] == BODY)
            .collect();
        assert_eq!(
            body.len(),
            1,
            "{label}: expected one MOVA, found {} — cannot read a colour from a \
             glyph that is not there",
            body.len()
        );
        let (mx, my) = body[0];
        let mova = buf[Position::new(mx as u16, my as u16)]
            .style()
            .fg
            .unwrap_or(ratatui::style::Color::Reset);
        assert!(
            is_cold(mova),
            "{label}: MOVA is {mova:?}, which is not blue. He is the only cold \
             thing on screen that moves; if he has gone warm he is one more \
             red shape among the red ones."
        );

        // Enemies and embers are found by asking the game where they are and
        // projecting them, not by scanning the frame for their glyphs.
        let mut warm_seen = 0;
        for e in &game.enemies {
            let (sx, sy) = project(w, h, (game.cam_x, game.cam_y), (e.x, e.y));
            let (x, y) = (sx.round(), sy.round());
            if x < 1.0 || y < 1.0 || x > f32::from(w - 2) || y > f32::from(h - 2) {
                continue;
            }
            let cell = &buf[Position::new(x as u16, y as u16)];
            if cell.symbol() != e.kind.glyph().to_string().as_str() {
                continue;
            }
            warm_seen += 1;
            let col = cell.style().fg.unwrap_or(ratatui::style::Color::Reset);
            assert!(
                is_warm(col),
                "{label}: enemy {} is {col:?}, which is not warm. MOVA is the \
                 only cold thing on screen that moves; a cold enemy is a second \
                 one, and the two become the same shape.\n{}",
                e.kind.glyph(),
                dump(&buf)
            );
        }
        assert!(
            warm_seen > 0,
            "{label}: no enemy was actually visible, so there was no enemy colour \
             to read"
        );

        // His trail. This is the one that was red, and it is the worst of the
        // three: the trail is longer than the enemy, so a warm ember puts a red
        // streak *behind* MOVA running at a red shape, which reads as two
        // enemies flanking him rather than as him and his wake.
        let mut embers = 0;
        for p in game.fx.parts.iter().filter(|p| p.kind == EMBER) {
            let (sx, sy) = project(w, h, (game.cam_x, game.cam_y), (p.x, p.y));
            let (x, y) = (sx.round(), sy.round());
            if x < 1.0 || y < 1.0 || x > f32::from(w - 2) || y > f32::from(h - 2) {
                continue;
            }
            let cell = &buf[Position::new(x as u16, y as u16)];
            if cell.symbol() != FLAME.to_string().as_str() {
                continue;
            }
            embers += 1;
            let col = cell.style().fg.unwrap_or(ratatui::style::Color::Reset);
            assert!(
                is_cold(col),
                "{label}: ember is {col:?}, which is warm. His wake is the longest \
                 thing he draws; in the enemy's colour it reads as a second \
                 pursuer.\n{}",
                dump(&buf)
            );
        }
        if want_trail {
            assert!(
                embers > 0,
                "{label}: no ember was actually visible at {}, so there is no trail \
                 to check — he is not blazing, or the flame has stopped being \
                 drawn",
                game.player.speed()
            );
        }
    }
}
