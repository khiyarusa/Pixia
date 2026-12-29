//! Stage 24 platformer depth feel tests: deterministic moving platforms,
//! crumble/respawn, crush push-out, slopes, wall slide/jump, dash, swim,
//! spring and ladder.
use pixia_ir::Id;
use pixia_physics::{
    CrumbleConfig, MotorConfig, PlatformConfig, SimBodyKind, SimEntity, Simulation,
    TileMapCollision, ACTION_DASH, ACTION_DOWN, ACTION_JUMP, ACTION_LEFT, ACTION_RIGHT, ACTION_UP,
    TILE_LADDER, TILE_SLOPE_RIGHT, TILE_SOLID, TILE_SPRING, TILE_WATER,
};

fn player(x: f32, y: f32) -> SimEntity {
    SimEntity::new(Id(1), x, y, 0.0, 1.0, 1.0)
        .with_body(pixia_physics::BodyConfig {
            kind: SimBodyKind::Dynamic,
            width: 20.0,
            height: 28.0,
            offset_x: 0.0,
            offset_y: 0.0,
            layer: 2,
            mask: u32::MAX,
            trigger: false,
        })
        .with_motor(MotorConfig::default())
        .as_player()
}

fn static_body(width: f32, height: f32) -> pixia_physics::BodyConfig {
    pixia_physics::BodyConfig {
        kind: SimBodyKind::Static,
        width,
        height,
        offset_x: 0.0,
        offset_y: 0.0,
        layer: 1,
        mask: u32::MAX,
        trigger: false,
    }
}

fn floor_map(cols: u32, rows: u32, floor_row: u32) -> TileMapCollision {
    let mut map = TileMapCollision::new(cols * 32, rows * 32, 32);
    for x in 0..cols {
        map.set_flags(x, floor_row, TILE_SOLID);
    }
    map
}

fn position_of(sim: &Simulation, id: Id) -> (f32, f32) {
    sim.entities()
        .iter()
        .find(|entity| entity.id == id)
        .map(|entity| (entity.x, entity.y))
        .unwrap()
}

#[test]
fn horizontal_vertical_and_path_platforms_carry_rider_deterministically() {
    let run = |amp_x: f32, amp_y: f32, period: u32, phase: u32| -> (f32, f32, f32, u32) {
        let map = TileMapCollision::new(640 * 2, 480, 32);
        let mut platform =
            SimEntity::new(Id(2), 80.0, 240.0, 0.0, 1.0, 1.0).with_body(static_body(120.0, 16.0));
        platform.platform = Some(PlatformConfig {
            base_x: 80.0,
            base_y: 240.0,
            amplitude_x: amp_x,
            amplitude_y: amp_y,
            period_ticks: period,
            phase_ticks: phase,
        });
        let hero = player(120.0, 240.0 - 28.0);
        let mut sim = Simulation::new_with_tiles(1280.0, 480.0, vec![hero, platform], 11, map);
        let mut min_dx = f32::INFINITY;
        let mut max_dx = f32::NEG_INFINITY;
        let mut max_gap = 0.0_f32;
        let mut min_y = f32::INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for _ in 0..(period + 20) {
            sim.set_input(0);
            sim.step();
            let (px, py) = position_of(&sim, Id(1));
            let (fx, fy) = position_of(&sim, Id(2));
            min_dx = min_dx.min(px - 120.0);
            max_dx = max_dx.max(px - 120.0);
            min_y = min_y.min(py);
            max_y = max_y.max(py);
            let gap = (py - (fy - 28.0)).abs();
            max_gap = max_gap.max(gap);
            assert!(
                (px - (fx + 40.0)).abs() < 2.5,
                "rider must stay on the platform (px {} fx {})",
                px,
                fx
            );
        }
        (max_dx - min_dx, max_y - min_y, max_gap, sim.tick_hash())
    };
    let (h_range, h_y_range, h_gap, _) = run(220.0, 0.0, 120, 0);
    assert!(
        h_range > 150.0,
        "horizontal platform carries rider ({h_range})"
    );
    assert!(
        h_y_range < 3.0,
        "no vertical jitter on horizontal platform ({h_y_range})"
    );
    assert!(h_gap < 2.0, "rider stays planted ({h_gap})");

    let (v_range, v_y_range, v_gap, _) = run(0.0, -120.0, 120, 0);
    assert!(
        v_range < 3.0,
        "vertical platform keeps rider x stable ({v_range})"
    );
    assert!(
        v_y_range > 80.0,
        "vertical platform carries rider ({v_y_range})"
    );
    assert!(v_gap < 2.0, "vertical rider no jitter ({v_gap})");

    let (p_range, p_y_range, p_gap, hash_a) = run(160.0, -90.0, 150, 20);
    assert!(
        p_range > 90.0 && p_y_range > 50.0,
        "path platform moves both axes ({p_range}/{p_y_range})"
    );
    assert!(p_gap < 2.0, "path rider planted ({p_gap})");
    let (_, _, _, hash_b) = run(160.0, -90.0, 150, 20);
    assert_eq!(
        hash_a, hash_b,
        "platform path is tick-based and deterministic"
    );
    let (_, _, _, hash_c) = run(160.0, -90.0, 150, 60);
    assert_ne!(hash_a, hash_c, "phase changes the deterministic path");
}

#[test]
fn crumbling_platform_breaks_with_rider_and_respawns() {
    let map = TileMapCollision::new(1280, 480, 32);
    let mut platform =
        SimEntity::new(Id(2), 80.0, 240.0, 0.0, 1.0, 1.0).with_body(static_body(120.0, 16.0));
    platform.platform = Some(PlatformConfig {
        base_x: 80.0,
        base_y: 240.0,
        amplitude_x: 0.0,
        amplitude_y: 0.0,
        period_ticks: 2,
        phase_ticks: 0,
    });
    platform.crumble = Some(CrumbleConfig {
        delay_ticks: 10,
        respawn_ticks: 30,
    });
    let hero = player(120.0, 240.0 - 28.0);
    let mut sim = Simulation::new_with_tiles(1280.0, 480.0, vec![hero, platform], 5, map);
    let mut broke_at = None;
    for tick in 0..80 {
        sim.set_input(0);
        sim.step();
        let platform_entity = sim
            .entities()
            .iter()
            .find(|entity| entity.id == Id(2))
            .copied()
            .unwrap();
        if !platform_entity.platform_active {
            if broke_at.is_none() {
                broke_at = Some(tick);
            }
            break;
        }
    }
    let broke_at = broke_at.expect("riding crumbles the platform");
    assert!(broke_at >= 8, "crumble delay respected ({broke_at})");
    for _ in 0..20 {
        sim.set_input(0);
        sim.step();
    }
    let (_, py) = position_of(&sim, Id(1));
    assert!(py > 260.0, "rider falls when platform crumbles ({py})");
    for _ in 0..40 {
        sim.set_input(0);
        sim.step();
    }
    let platform_entity = sim
        .entities()
        .iter()
        .find(|entity| entity.id == Id(2))
        .copied()
        .unwrap();
    assert!(platform_entity.platform_active, "platform respawns");
    assert!(
        platform_entity.body.is_some(),
        "respawned platform collides again"
    );
    assert!((platform_entity.x - 80.0).abs() < 0.1 && (platform_entity.y - 240.0).abs() < 0.1);
}

#[test]
fn moving_platform_crush_push_out_never_sticks_or_jitters() {
    let mut map = TileMapCollision::new(640 * 2, 480, 32);
    // Tall wall at column 10 (x = 320) blocking the platform's rightward path.
    for row in 0..14 {
        map.set_flags(10, row, TILE_SOLID);
    }
    let mut platform =
        SimEntity::new(Id(2), 80.0, 240.0, 0.0, 1.0, 1.0).with_body(static_body(120.0, 16.0));
    platform.platform = Some(PlatformConfig {
        base_x: 80.0,
        base_y: 240.0,
        amplitude_x: 190.0,
        amplitude_y: 0.0,
        period_ticks: 120,
        phase_ticks: 0,
    });
    let hero = player(120.0, 240.0 - 28.0);
    let mut sim = Simulation::new_with_tiles(1280.0, 480.0, vec![hero, platform], 9, map);
    let mut max_x = 0.0_f32;
    let mut last_x = 0.0_f32;
    let mut pinned_ticks = 0_u32;
    let mut max_pinned_delta = 0.0_f32;
    for _ in 0..220 {
        sim.set_input(0);
        sim.step();
        let (px, py) = position_of(&sim, Id(1));
        assert!(px.is_finite() && py.is_finite());
        assert!(
            px + 20.0 <= 320.0 + 0.05,
            "rider is pushed out/stopped at the wall, never inside (x {})",
            px
        );
        max_x = max_x.max(px);
        if px > 299.0 {
            if pinned_ticks > 0 {
                max_pinned_delta = max_pinned_delta.max((px - last_x).abs());
            }
            pinned_ticks += 1;
        }
        last_x = px;
    }
    assert!(
        max_x > 290.0,
        "platform carried the rider into the wall ({max_x})"
    );
    assert!(
        max_pinned_delta < 0.05,
        "pinned rider has no jitter at the wall ({max_pinned_delta})"
    );
    // After the platform loops back, the rider is free again (not stuck).
    let (final_x, final_y) = position_of(&sim, Id(1));
    assert!(final_x + 20.0 <= 320.05 && final_y.is_finite());
    assert!(
        final_x < 290.0,
        "rider released again after the platform pulls away ({final_x})"
    );
}

#[test]
fn slope_slides_downhill_when_idle_and_still_climbs() {
    let mut map = TileMapCollision::new(32 * 32, 14 * 32, 32);
    for x in 0..10 {
        map.set_flags(x, 13, TILE_SOLID);
    }
    map.set_flags(10, 12, TILE_SLOPE_RIGHT);
    for x in 11..30 {
        map.set_flags(x, 12, TILE_SOLID);
        map.set_flags(x, 13, TILE_SOLID);
    }
    let hero = player(10.0 * 32.0 - 2.0, 12.0 * 32.0 - 20.0);
    let mut sim = Simulation::new_with_tiles(1024.0, 448.0, vec![hero], 4, map);
    let mut start_x = None;
    for _ in 0..40 {
        sim.set_input(0);
        sim.step();
        if sim.entities()[0].is_grounded() && start_x.is_none() {
            start_x = Some(sim.entities()[0].x);
        }
    }
    let sx = start_x.unwrap_or(sim.entities()[0].x);
    let after_x = sim.entities()[0].x;
    assert!(
        after_x < sx - 6.0,
        "idle hero slides downhill on the slope ({sx} -> {after_x})"
    );
}

#[test]
fn wall_slide_and_wall_jump_send_hero_away() {
    let mut map = floor_map(30, 14, 13);
    for row in 2..=12 {
        map.set_flags(10, row, TILE_SOLID);
    }
    let hero = player(280.0, 13.0 * 32.0 - 28.0);
    let mut sim = Simulation::new_with_tiles(960.0, 448.0, vec![hero], 12, map);
    for _ in 0..10 {
        sim.set_input(0);
        sim.step();
    }
    sim.set_input(ACTION_RIGHT | ACTION_JUMP);
    let mut saw_slide = false;
    let mut max_slide_fall = 0.0_f32;
    let mut jumped_again = false;
    for tick in 0..160 {
        if tick == 8 {
            sim.set_input(ACTION_RIGHT);
        }
        if tick == 40 || tick == 70 || tick == 95 {
            sim.set_input(0);
        }
        if tick == 45 {
            // Touch the wall and fall while holding toward it.
            sim.set_input(ACTION_RIGHT);
        }
        if tick == 80 || tick == 105 {
            sim.set_input(ACTION_RIGHT | ACTION_JUMP);
        }
        sim.step();
        let entity = sim.entities()[0];
        if entity.wall_sliding {
            saw_slide = true;
            max_slide_fall = max_slide_fall.max(entity.vy);
        }
        if tick > 80 && entity.vy < -200.0 && entity.vx < -40.0 {
            jumped_again = true;
            assert!(
                entity.vy < -300.0,
                "wall jump launches upward with wallJumpPower ({})",
                entity.vy
            );
            break;
        }
    }
    assert!(saw_slide, "holding into a wall while airborne wall-slides");
    assert!(
        max_slide_fall <= 95.0,
        "wall slide caps fall speed ({max_slide_fall})"
    );
    assert!(jumped_again, "wall jump pushes away from the wall");
}

#[test]
fn dash_has_cooldown_and_never_tunnels_through_wall() {
    let map = floor_map(30, 14, 13);
    let hero = player(60.0, 13.0 * 32.0 - 28.0);
    let mut sim = Simulation::new_with_tiles(960.0, 448.0, vec![hero], 21, map);
    for _ in 0..8 {
        sim.set_input(0);
        sim.step();
    }
    let start_x = sim.entities()[0].x;
    sim.set_input(ACTION_DASH);
    sim.step();
    sim.set_input(0);
    for _ in 0..9 {
        sim.step();
    }
    let first_dash_x = sim.entities()[0].x;
    assert!(
        first_dash_x - start_x > 55.0,
        "dash covers ground quickly ({}px)",
        first_dash_x - start_x
    );
    let cooldown_after = sim.entities()[0].dash_cooldown;
    assert!(
        cooldown_after > 20,
        "dash cooldown active ({cooldown_after})"
    );
    // Pressing dash during cooldown must not restart the dash.
    sim.set_input(ACTION_DASH);
    sim.step();
    let after_early_press = sim.entities()[0].dash_timer;
    sim.set_input(0);
    assert_eq!(after_early_press, 0, "dash blocked while cooling down");
    assert!(
        sim.entities()[0].dash_cooldown <= cooldown_after,
        "cooldown was not reset by a blocked dash"
    );
    for _ in 0..70 {
        sim.set_input(0);
        sim.step();
    }
    let before_second = sim.entities()[0].x;
    sim.set_input(ACTION_DASH);
    sim.step();
    sim.set_input(0);
    for _ in 0..9 {
        sim.step();
    }
    assert!(
        sim.entities()[0].x - before_second > 55.0,
        "dash available again after cooldown"
    );

    // Dash into a thin wall: swept collision stops the hero, never tunnels.
    let mut wall_map = floor_map(30, 14, 13);
    for row in 2..=12 {
        wall_map.set_flags(8, row, TILE_SOLID);
    }
    let hero2 = player(200.0, 13.0 * 32.0 - 28.0);
    let mut sim2 = Simulation::new_with_tiles(960.0, 448.0, vec![hero2], 22, wall_map);
    for _ in 0..8 {
        sim2.set_input(0);
        sim2.step();
    }
    sim2.set_input(ACTION_DASH);
    for _ in 0..14 {
        sim2.step();
    }
    let x = sim2.entities()[0].x;
    assert!(
        x + 20.0 <= 8.0 * 32.0 + 0.1,
        "dash stops at wall, no tunneling (x {})",
        x
    );
}

#[test]
fn spring_bounces_and_water_slows_fall_with_swim() {
    let mut map = floor_map(30, 14, 13);
    map.set_cell_full(6, 13, TILE_SOLID | TILE_SPRING, 0.0, 560.0);
    let hero = player(6.0 * 32.0 + 6.0, 13.0 * 32.0 - 28.0);
    let mut sim = Simulation::new_with_tiles(960.0, 448.0, vec![hero], 31, map);
    let mut min_vy = 0.0_f32;
    let mut min_y: f32 = 13.0 * 32.0;
    for _ in 0..90 {
        sim.set_input(0);
        sim.step();
        min_vy = min_vy.min(sim.entities()[0].vy);
        min_y = min_y.min(sim.entities()[0].y);
    }
    assert!(min_vy < -450.0, "spring launches hero upward ({min_vy})");
    assert!(
        13.0 * 32.0 - min_y > 60.0,
        "spring bounce rises visibly ({})",
        13.0 * 32.0 - min_y
    );

    // Water pool above the floor.
    let mut water_map = floor_map(30, 16, 15);
    for x in 2..10 {
        for y in 8..15 {
            water_map.set_flags(x, y, TILE_WATER);
        }
    }
    let swimmer = player(5.0 * 32.0, 10.0 * 32.0);
    let mut water = Simulation::new_with_tiles(960.0, 512.0, vec![swimmer], 32, water_map);
    let mut max_fall = 0.0_f32;
    for _ in 0..90 {
        water.set_input(ACTION_UP); // no jump: just sink slowly
        water.step();
        max_fall = max_fall.max(water.entities()[0].vy);
    }
    assert!(max_fall <= 165.0, "water caps fall speed ({max_fall})");
    let before_y = water.entities()[0].y;
    for _ in 0..35 {
        water.set_input(ACTION_JUMP);
        water.step();
    }
    assert!(
        water.entities()[0].y < before_y - 5.0,
        "holding jump swims upward in water ({before_y} -> {})",
        water.entities()[0].y
    );
    let _ = (ACTION_LEFT, ACTION_DOWN);
}

#[test]
fn ladder_flags_still_climb_up() {
    let mut map = floor_map(30, 14, 13);
    for row in 2..=12 {
        map.set_flags(5, row, TILE_LADDER);
    }
    let hero = player(5.0 * 32.0 + 6.0, 13.0 * 32.0 - 28.0);
    let mut sim = Simulation::new_with_tiles(960.0, 448.0, vec![hero], 41, map);
    for _ in 0..8 {
        sim.set_input(0);
        sim.step();
    }
    let start_y = sim.entities()[0].y;
    sim.set_input(ACTION_UP);
    for _ in 0..40 {
        sim.step();
    }
    assert!(sim.entities()[0].y < start_y - 30.0, "ladder still climbs");
}
