//! Stage 23 allocation test: the pooled bullet hot path must not allocate.
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use pixia_ir::Id;
use pixia_physics::{BulletPool, ShooterTarget, Team};

struct CountingAlloc;

thread_local! {
    static ARMED: Cell<bool> = const { Cell::new(false) };
    static COUNT: Cell<usize> = const { Cell::new(0) };
}

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let armed = ARMED.try_with(|flag| flag.get()).unwrap_or(false);
        if armed {
            let _ = COUNT.try_with(|count| count.set(count.get() + 1));
        }
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let armed = ARMED.try_with(|flag| flag.get()).unwrap_or(false);
        if armed {
            let _ = COUNT.try_with(|count| count.set(count.get() + 1));
        }
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOC: CountingAlloc = CountingAlloc;

#[test]
fn bullet_pool_spawn_and_step_do_not_allocate() {
    let mut pool = BulletPool::new(64);
    let mut targets = Vec::with_capacity(8);
    for index in 0..8 {
        targets.push(ShooterTarget {
            id: Id(100 + index),
            team: if index % 2 == 0 {
                Team::Enemy
            } else {
                Team::Player
            },
            x: 120.0 + index as f32 * 80.0,
            y: 180.0,
            w: 28.0,
            h: 28.0,
            active: true,
        });
    }
    // Warm up lazily-initialised thread locals before arming the counter.
    ARMED.with(|flag| flag.set(false));
    COUNT.with(|count| count.set(0));

    ARMED.with(|flag| flag.set(true));
    for wave in 0..600 {
        if wave % 4 == 0 {
            let team = if wave % 8 == 0 {
                Team::Player
            } else {
                Team::Enemy
            };
            let _ = pool.spawn(
                Id(wave as u64),
                team,
                20.0 + (wave % 10) as f32 * 40.0,
                100.0,
                180.0,
                if team == Team::Player { 0.0 } else { 90.0 },
                1.0,
                120,
                2.0,
            );
        }
        let hits = pool.step(960.0, 544.0, &targets);
        // Reading hits keeps the result live without allocating.
        let _ = hits.len();
        // Keep targets alive so bullets keep flying across the arena.
        for target in &mut targets {
            target.y = 180.0 + ((wave % 40) as f32) * 2.0;
        }
    }
    ARMED.with(|flag| flag.set(false));

    let allocations = COUNT.with(|count| count.get());
    assert_eq!(allocations, 0, "bullet hot path must be allocation-free");
    assert!(pool.capacity() <= 64);
}
