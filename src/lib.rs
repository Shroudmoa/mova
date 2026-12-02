//! MOVA — a small survival arcade game.
//!
//! The crate is split so the simulation can be exercised without a terminal:
//! `game` owns the rules, `renderer` owns every pixel, and the geometry in
//! `solid` carries the one guarantee the map generator has to keep (a single
//! connected floor).

pub mod enemy;
pub mod effects;
pub mod game;
pub mod input;
pub mod pickup;
pub mod player;
pub mod power;
pub mod projectile;
pub mod renderer;
pub mod solid;
