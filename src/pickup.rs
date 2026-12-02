//! Things worth crossing the floor for.
//!
//! Two kinds, and both are temporary: a Surge lifts the speed cap for a few
//! seconds, and a Heal tops MOVA up. There is no permanent economy; a run is won
//! by surviving as long as it can.

/// Generous on purpose. Walking over something should count as collecting it;
/// pixel-perfect pickup on a scrolling map is just frustration.
pub const PICK_RADIUS: f32 = 2.6;
/// Inside this radius a pickup slides toward MOVA, so grabbing one never comes
/// down to a frame of timing.
pub const MAGNET: f32 = 7.0;
pub const MAGNET_PULL: f32 = 30.0;
/// Vertical bob amplitude, in world units. Enough to read as floating.
pub const BOB: f32 = 0.9;
/// How many are out at once, and the gap between refills. Set against the map
/// area so a roaming run crosses one every few seconds: sparse enough that
/// finding one means something, dense enough that there is always a next.
pub const MAX: usize = 20;
pub const RESPAWN: f32 = 1.2;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A few seconds above the speed cap with the drag turned down. Turns the
    /// floor into a racetrack for as long as it lasts.
    Surge,
    /// One hit point. Only ever spawns while MOVA is actually hurt.
    Heal,
}

impl Kind {
    #[inline]
    pub fn glyph(self) -> char {
        match self {
            Kind::Surge => '*',
            Kind::Heal => '+',
        }
    }
}

#[derive(Clone, Copy)]
pub struct Pickup {
    pub kind: Kind,
    /// Where it sits now, including the bob and any magnet pull.
    pub x: f32,
    pub y: f32,
    /// Home position. The bob is measured from here so a magnet pull slides
    /// the pickup and it drifts back, rather than teleporting each frame.
    pub hx: f32,
    pub hy: f32,
    pub phase: f32,
    /// Counts up since it appeared, for the fade-in.
    pub age: f32,
}

impl Pickup {
    pub fn new(kind: Kind, x: f32, y: f32, phase: f32) -> Self {
        Self {
            kind,
            x,
            y,
            hx: x,
            hy: y,
            phase,
            age: 0.0,
        }
    }

    /// The bob offset for this frame, positive when it rides high.
    #[inline]
    pub fn lift(&self, time: f32) -> f32 {
        (time * 2.0 + self.phase).sin() * BOB
    }

    /// How bright it should read: 0 the instant it appears, 1 after a moment.
    #[inline]
    pub fn settle(&self) -> f32 {
        (self.age / 0.5).clamp(0.0, 1.0)
    }
}
