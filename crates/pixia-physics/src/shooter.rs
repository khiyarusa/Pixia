//! Deterministic arena-shooter core (stage 23): fixed-capacity pooled
//! bullets, swept segment-vs-AABB collision, teams/friendly-fire matrix and
//! allocation-free stepping. Shared by the editor runtime and WASM export.
use pixia_ir::Id;

pub const MAX_SHOOTER_BULLETS: usize = 256;
pub const DEFAULT_BULLET_CAPACITY: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Team {
    Player = 1,
    Enemy = 2,
    Neutral = 3,
}

impl Team {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Player),
            2 => Some(Self::Enemy),
            3 => Some(Self::Neutral),
            _ => None,
        }
    }
}

/// Team/layer matrix for friendly-fire rules (stage 23): player bullets only
/// hurt enemies, enemy bullets only hurt the player, and neutral entities are
/// never damaged by bullets.
pub const fn can_damage(attacker: Team, target: Team) -> bool {
    matches!(
        (attacker, target),
        (Team::Player, Team::Enemy) | (Team::Enemy, Team::Player)
    )
}

/// A bullet can hit a target only when the team matrix allows damage and the
/// target is not the shooter itself.
pub const fn bullet_hits(attacker: Team, target_team: Team, _shooter: Id, _target: Id) -> bool {
    can_damage(attacker, target_team)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShooterTarget {
    pub id: Id,
    pub team: Team,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub active: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bullet {
    pub active: bool,
    pub x: f32,
    pub y: f32,
    pub prev_x: f32,
    pub prev_y: f32,
    pub vx: f32,
    pub vy: f32,
    pub damage: f32,
    pub ttl: u32,
    pub team: Team,
    pub owner: Id,
    pub radius: f32,
}

impl Bullet {
    const INACTIVE: Self = Self {
        active: false,
        x: 0.0,
        y: 0.0,
        prev_x: 0.0,
        prev_y: 0.0,
        vx: 0.0,
        vy: 0.0,
        damage: 0.0,
        ttl: 0,
        team: Team::Neutral,
        owner: Id(0),
        radius: 2.0,
    };
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BulletHit {
    pub target: Id,
    /// Index of the bullet slot that hit, for impact effects.
    pub slot: usize,
    pub damage: f32,
    pub team: Team,
    pub x: f32,
    pub y: f32,
}

/// Slab test: earliest t in [0,1] where segment A->B enters AABB. Returns 0
/// when the segment starts inside the box.
#[allow(clippy::too_many_arguments)]
fn segment_aabb_t(
    ax: f32,
    ay: f32,
    bx: f32,
    by: f32,
    min_x: f32,
    min_y: f32,
    max_x: f32,
    max_y: f32,
) -> Option<f32> {
    if ax >= min_x && ax <= max_x && ay >= min_y && ay <= max_y {
        return Some(0.0);
    }
    let dx = bx - ax;
    let dy = by - ay;
    let mut t_min = 0.0_f32;
    let mut t_max = 1.0_f32;
    for (p, d, lo, hi) in [(ax, dx, min_x, max_x), (ay, dy, min_y, max_y)] {
        if d.abs() < 1e-8 {
            if p < lo || p > hi {
                return None;
            }
            continue;
        }
        let inv = 1.0 / d;
        let mut t1 = (lo - p) * inv;
        let mut t2 = (hi - p) * inv;
        if t1 > t2 {
            std::mem::swap(&mut t1, &mut t2);
        }
        if t1 > t_min {
            t_min = t1;
        }
        if t2 < t_max {
            t_max = t2;
        }
        if t_min > t_max {
            return None;
        }
    }
    (t_max >= 0.0 && t_min <= 1.0).then_some(t_min.clamp(0.0, 1.0))
}

/// Fixed-capacity bullet pool. `spawn` reuses freed slots (never grows the
/// backing Vec), `step` clears and refills a preallocated hit list, so the
/// hot tick path performs zero heap allocations.
#[derive(Debug, Clone)]
pub struct BulletPool {
    slots: Vec<Bullet>,
    cursor: usize,
    hits: Vec<BulletHit>,
    capacity: usize,
}

impl Default for BulletPool {
    fn default() -> Self {
        Self::new(DEFAULT_BULLET_CAPACITY)
    }
}

impl BulletPool {
    pub fn new(capacity: usize) -> Self {
        let capacity = capacity.clamp(1, MAX_SHOOTER_BULLETS);
        Self {
            slots: vec![Bullet::INACTIVE; capacity],
            cursor: 0,
            hits: Vec::with_capacity(capacity),
            capacity,
        }
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn active_count(&self) -> usize {
        self.slots.iter().filter(|bullet| bullet.active).count()
    }

    pub fn bullets(&self) -> &[Bullet] {
        &self.slots
    }

    pub fn hits(&self) -> &[BulletHit] {
        &self.hits
    }

    pub fn clear(&mut self) {
        for bullet in &mut self.slots {
            bullet.active = false;
        }
        self.hits.clear();
    }

    /// Requires: finite direction/speed/damage/radius and ttl > 0.
    /// Ensures: returns None when the fixed cap is full; never allocates.
    #[allow(clippy::too_many_arguments)]
    pub fn spawn(
        &mut self,
        owner: Id,
        team: Team,
        x: f32,
        y: f32,
        vx: f32,
        vy: f32,
        damage: f32,
        ttl: u32,
        radius: f32,
    ) -> Option<usize> {
        if !x.is_finite()
            || !y.is_finite()
            || !vx.is_finite()
            || !vy.is_finite()
            || !damage.is_finite()
            || !radius.is_finite()
            || ttl == 0
            || damage <= 0.0
        {
            return None;
        }
        for offset in 0..self.capacity {
            let index = (self.cursor + offset) % self.capacity;
            if !self.slots[index].active {
                self.slots[index] = Bullet {
                    active: true,
                    x,
                    y,
                    prev_x: x,
                    prev_y: y,
                    vx,
                    vy,
                    damage,
                    ttl,
                    team,
                    owner,
                    radius: radius.max(0.0),
                };
                self.cursor = (index + 1) % self.capacity;
                return Some(index);
            }
        }
        None
    }

    /// Advances every active bullet by one 60 Hz tick using swept collision
    /// against `targets`. Requires: targets slice preallocated by caller.
    /// Ensures: hit list is valid until next step; zero heap allocations.
    pub fn step(&mut self, width: f32, height: f32, targets: &[ShooterTarget]) -> &[BulletHit] {
        let Self {
            slots,
            hits,
            capacity,
            ..
        } = self;
        hits.clear();
        for (slot_index, bullet) in slots.iter_mut().enumerate() {
            if !bullet.active {
                continue;
            }
            let px = bullet.x;
            let py = bullet.y;
            let nx = px + bullet.vx / 60.0;
            let ny = py + bullet.vy / 60.0;
            bullet.prev_x = px;
            bullet.prev_y = py;
            let mut best_t = 1.0_f32;
            let mut best: Option<&ShooterTarget> = None;
            for target in targets {
                if !target.active || !bullet_hits(bullet.team, target.team, bullet.owner, target.id)
                {
                    continue;
                }
                if let Some(t) = segment_aabb_t(
                    px,
                    py,
                    nx,
                    ny,
                    target.x - bullet.radius,
                    target.y - bullet.radius,
                    target.x + target.w + bullet.radius,
                    target.y + target.h + bullet.radius,
                ) {
                    if t <= best_t {
                        best_t = t;
                        best = Some(target);
                    }
                }
            }
            if let Some(target) = best {
                let hx = px + (nx - px) * best_t;
                let hy = py + (ny - py) * best_t;
                if hits.len() < *capacity {
                    hits.push(BulletHit {
                        target: target.id,
                        slot: slot_index,
                        damage: bullet.damage,
                        team: bullet.team,
                        x: hx,
                        y: hy,
                    });
                }
                bullet.active = false;
                continue;
            }
            if nx < -bullet.radius
                || ny < -bullet.radius
                || nx > width + bullet.radius
                || ny > height + bullet.radius
            {
                bullet.active = false;
                continue;
            }
            bullet.x = nx;
            bullet.y = ny;
            if bullet.ttl <= 1 {
                bullet.active = false;
            } else {
                bullet.ttl -= 1;
            }
        }
        hits
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn team_matrix_enforces_friendly_fire_rules() {
        let teams = [Team::Player, Team::Enemy, Team::Neutral];
        for attacker in teams {
            for target in teams {
                let expected = matches!(
                    (attacker, target),
                    (Team::Player, Team::Enemy) | (Team::Enemy, Team::Player)
                );
                assert_eq!(can_damage(attacker, target), expected);
            }
        }
        assert!(!bullet_hits(Team::Player, Team::Player, Id(1), Id(1)));
        assert!(bullet_hits(Team::Player, Team::Enemy, Id(1), Id(2)));
    }

    #[test]
    fn bullet_pool_enforces_cap_and_reuses_slots() {
        let mut pool = BulletPool::new(4);
        for index in 0..4 {
            assert!(pool
                .spawn(Id(1), Team::Player, 10.0, 10.0, 60.0, 0.0, 1.0, 10, 2.0)
                .is_some());
            assert_eq!(pool.active_count(), index + 1);
        }
        assert!(pool
            .spawn(Id(1), Team::Player, 10.0, 10.0, 60.0, 0.0, 1.0, 10, 2.0)
            .is_none());
        assert_eq!(pool.active_count(), 4);
        assert_eq!(pool.capacity(), 4);
        for _ in 0..12 {
            pool.step(1000.0, 1000.0, &[]);
        }
        assert_eq!(pool.active_count(), 0);
        assert!(pool
            .spawn(Id(1), Team::Player, 10.0, 10.0, 60.0, 0.0, 1.0, 10, 2.0)
            .is_some());
    }

    #[test]
    fn swept_bullet_never_tunnels_through_small_target() {
        let mut pool = BulletPool::new(8);
        let target = ShooterTarget {
            id: Id(9),
            team: Team::Enemy,
            x: 400.0,
            y: 200.0,
            w: 16.0,
            h: 16.0,
            active: true,
        };
        // 2400 px/s = 40 px per tick, far larger than the 16px target.
        pool.spawn(Id(1), Team::Player, 380.0, 208.0, 2400.0, 0.0, 2.0, 30, 2.0)
            .unwrap();
        let hits = pool.step(2000.0, 1000.0, &[target]);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].target, Id(9));
        assert_eq!(hits[0].damage, 2.0);
        assert_eq!(hits[0].team, Team::Player);
        assert_eq!(pool.active_count(), 0);
    }

    #[test]
    fn bullets_ignore_friendly_teams_and_zero_damage_is_rejected() {
        let mut pool = BulletPool::new(8);
        pool.spawn(Id(1), Team::Player, 100.0, 100.0, 600.0, 0.0, 1.0, 20, 2.0)
            .unwrap();
        let friendly = ShooterTarget {
            id: Id(2),
            team: Team::Player,
            x: 100.0,
            y: 90.0,
            w: 32.0,
            h: 32.0,
            active: true,
        };
        let hits = pool.step(1000.0, 1000.0, &[friendly]);
        assert!(hits.is_empty());
        assert_eq!(pool.active_count(), 1);
        assert!(pool
            .spawn(Id(1), Team::Player, 0.0, 0.0, 1.0, 1.0, 0.0, 10, 1.0)
            .is_none());
        assert!(pool
            .spawn(Id(1), Team::Player, 0.0, 0.0, 1.0, 1.0, 1.0, 0, 1.0)
            .is_none());
    }
}
