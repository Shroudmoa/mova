//! Screen-space feedback: particles, shockwaves and the words a moment earns.

/// Particle kind for an ember off MOVA's trail.
pub const EMBER: u8 = 3;

/// Particle kind for the static a power leaves in the air.
pub const GLITCH: u8 = 4;

/// Particle kind for a scuff a power leaves on the floor.
pub const MARK: u8 = 5;

/// How long an ember lives, in seconds.
///
/// A constant rather than an argument because it is half of what decides how long
/// the flame tail is — the tail is a distance, and distance is speed times
/// lifetime. [`crate::player::Player::EMBER_GAP`] is the other half, and together
/// the two set how many embers are alive at any speed.
pub const EMBER_LIFE: f32 = 0.30;

/// A debris or spark particle. `kind` picks the ramp the renderer cools through.
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub max_life: f32,
    /// 0 = kill debris, 1 = dash trail, 2 = spark from taking a hit,
    /// 3 = ember off a MOVA at full speed, 4 = a glitch thrown by a power,
    /// 5 = a short-lived mark on the floor.
    pub kind: u8,
}

/// An expanding circle drawn on the floor.
pub struct Ring {
    pub x: f32,
    pub y: f32,
    pub life: f32,
    pub max_life: f32,
    /// Radius in world units at the moment it dies.
    pub r: f32,
    /// Whose shockwave this is. MOVA's rings are drawn in his colour and his
    /// victims' in theirs, because a ring is the widest thing on screen when it
    /// is at its best and it is almost always within a body's width of the thing
    /// that made it. One colour for both meant the single clearest read on the
    /// arena — something just went off *here* — was ambiguous.
    pub mine: bool,
}

impl Ring {
    /// Current radius and how opaque it should read.
    #[inline]
    pub fn extent(&self) -> (f32, f32) {
        let t = 1.0 - (self.life / self.max_life).clamp(0.0, 1.0);
        (self.r * t, 1.0 - t)
    }
}

/// A word that rises off the floor: what a power did, or what a repair did.
pub struct Note {
    pub x: f32,
    pub y: f32,
    pub text: &'static str,
    pub kind: PopKind,
    pub life: f32,
}

/// What a feedback word says.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PopKind {
    Kill,
    Ram,
    Surge,
    Heal,
    Power,
}

/// A word popup. Purely cosmetic; carries a flavour word rather than a number,
/// because there is nothing left on the scoreboard to be rewarded for it.
pub struct Pop {
    pub x: f32,
    pub y: f32,
    pub kind: PopKind,
    pub life: f32,
}

pub struct Fx {
    pub parts: Vec<Particle>,
    pub pops: Vec<Pop>,
    pub rings: Vec<Ring>,
    pub notes: Vec<Note>,
}

impl Fx {
    pub fn new() -> Self {
        Self {
            parts: Vec::with_capacity(256),
            pops: Vec::with_capacity(16),
            rings: Vec::with_capacity(12),
            notes: Vec::with_capacity(8),
        }
    }

    pub fn clear(&mut self) {
        self.parts.clear();
        self.pops.clear();
        self.rings.clear();
        self.notes.clear();
    }

    /// Spawns a shockwave. `big` is for rams and anything else that should
    /// visibly shove the world around. `mine` is who set it off, and only
    /// decides the colour — see [`Ring::mine`].
    pub fn ring(&mut self, x: f32, y: f32, big: bool, mine: bool) {
        if self.rings.len() >= 12 {
            return;
        }
        let life = if big { 0.42 } else { 0.26 };
        self.rings.push(Ring {
            x,
            y,
            life,
            max_life: life,
            r: if big { 16.0 } else { 8.0 },
            mine,
        });
    }

    /// A shockwave with an explicit reach, for effects wider than a body.
    pub fn wave(&mut self, x: f32, y: f32, r: f32, mine: bool) {
        if self.rings.len() >= 12 {
            return;
        }
        let life = 0.5;
        self.rings.push(Ring {
            x,
            y,
            life,
            max_life: life,
            r,
            mine,
        });
    }

    #[inline]
    pub fn particle(&mut self, x: f32, y: f32, vx: f32, vy: f32, life: f32, kind: u8) {
        if self.parts.len() < 512 {
            self.parts.push(Particle {
                x,
                y,
                vx,
                vy,
                life,
                max_life: life,
                kind,
            });
        }
    }

    /// A burning ember. Only the speed cap makes these, so the lifetime is
    /// fixed rather than chosen per ember: long enough to cool through the whole
    /// ramp, short enough that the body stays the brightest thing on screen.
    /// Velocity is passed in rather than assumed, because the only thing that
    /// makes an ember is the direction MOVA was travelling and they should all
    /// be going the same way.
    #[inline]
    pub fn ember(&mut self, x: f32, y: f32, vx: f32, vy: f32) {
        self.particle(x, y, vx, vy, EMBER_LIFE, EMBER);
    }

    /// A brief scuff on the floor where a power landed. Stationary on purpose:
    /// the point is to mark ground that was affected, not to add more debris.
    #[inline]
    pub fn mark(&mut self, x: f32, y: f32, life: f32) {
        self.particle(x, y, 0.0, 0.0, life, MARK);
    }

    #[inline]
    pub fn pop(&mut self, x: f32, y: f32, kind: PopKind) {
        if self.pops.len() < 16 {
            self.pops.push(Pop {
                x,
                y,
                kind,
                life: 0.85,
            });
        }
    }

    /// A text popup that is not a score. Used for pickups and powers, where the
    /// word is the whole message.
    #[inline]
    pub fn note(&mut self, x: f32, y: f32, text: &'static str, kind: PopKind) {
        if self.notes.len() < 8 {
            self.notes.push(Note {
                x,
                y,
                text,
                kind,
                life: 1.5,
            });
        }
    }

    /// Enemies always come apart into the same handful of dots.
    pub fn burst(&mut self, x: f32, y: f32, speed: f32) {
        for i in 0..6 {
            let a = i as f32 * (std::f32::consts::TAU / 6.0) + 0.4;
            let s = speed * (0.55 + 0.45 * ((i * 7) % 5) as f32 / 4.0);
            self.particle(x, y, a.cos() * s, a.sin() * s * 0.55, 0.34, 0);
        }
    }

    pub fn update(&mut self, dt: f32) {
        let mut i = 0;
        while i < self.parts.len() {
            let p = &mut self.parts[i];
            p.life -= dt;
            if p.life <= 0.0 {
                self.parts.swap_remove(i);
                continue;
            }
            // Debris keeps drifting, trail sparks do not. Embers drift a little
            // and then stop, so a tail stays a tail instead of washing backwards
            // across the arena.
            match p.kind {
                1 => {}
                3 => {
                    p.x += p.vx * dt;
                    p.y += p.vy * dt;
                    p.vx *= 1.0 - 6.0 * dt;
                    p.vy *= 1.0 - 6.0 * dt;
                }
                _ => {
                    p.x += p.vx * dt;
                    p.y += p.vy * dt;
                    p.vx *= 1.0 - 5.0 * dt;
                    p.vy *= 1.0 - 5.0 * dt;
                }
            }
            i += 1;
        }

        let mut i = 0;
        while i < self.pops.len() {
            self.pops[i].life -= dt;
            if self.pops[i].life <= 0.0 {
                self.pops.swap_remove(i);
                continue;
            }
            self.pops[i].y += 9.0 * dt;
            i += 1;
        }

        let mut i = 0;
        while i < self.rings.len() {
            self.rings[i].life -= dt;
            if self.rings[i].life <= 0.0 {
                self.rings.swap_remove(i);
            } else {
                i += 1;
            }
        }

        let mut i = 0;
        while i < self.notes.len() {
            self.notes[i].life -= dt;
            if self.notes[i].life <= 0.0 {
                self.notes.swap_remove(i);
                continue;
            }
            // Notes drift up and hold still, unlike popups which fall.
            self.notes[i].y += 3.5 * dt;
            i += 1;
        }
    }
}

impl Default for Fx {
    fn default() -> Self {
        Self::new()
    }
}
