//! Property tests for swept collision: no tunnelling at up to 4000 px/s.
use pixia_ir::Id;
use pixia_physics::{
    BodyConfig, SimBodyKind, SimEntity, Simulation, TileMapCollision, LAYER_PLAYER,
    TEMPLATE_MASK_PLAYER,
};
use proptest::prelude::*;

fn body(width: f32, height: f32) -> BodyConfig {
    BodyConfig {
        kind: SimBodyKind::Dynamic,
        width,
        height,
        offset_x: 0.0,
        offset_y: 0.0,
        layer: LAYER_PLAYER,
        mask: TEMPLATE_MASK_PLAYER,
        trigger: false,
    }
}

proptest! {
    #[test]
    fn horizontal_fast_mover_never_tunnels_through_wall(
        speed in 100.0_f32..=4000.0,
        width in prop_oneof![Just(4.0_f32), Just(8.0), Just(16.0), Just(32.0)],
        start_x in 0.0_f32..80.0,
    ) {
        let mut map = TileMapCollision::new(960, 448, 32);
        for row in 0..14 {
            map.set_tile(10, row, 1); // wall at x = 320
        }
        let mut mover = SimEntity::new(Id(1), start_x, 64.0, 0.0, 1.0, 1.0)
            .with_body(body(width, 16.0));
        mover.vx = speed;
        let mut sim = Simulation::new_with_tiles(960.0, 448.0, vec![mover], 1, map);
        for _ in 0..40 {
            sim.step();
        }
        prop_assert!(sim.entities()[0].x + width <= 320.0 + 0.01);
    }

    #[test]
    fn vertical_fast_faller_never_tunnels_through_floor(
        speed in 100.0_f32..=4000.0,
        height in prop_oneof![Just(4.0_f32), Just(8.0), Just(16.0), Just(32.0)],
        start_y in 0.0_f32..64.0,
    ) {
        let mut map = TileMapCollision::new(960, 448, 32);
        for col in 0..30 {
            map.set_tile(col, 8, 1); // floor at y = 256
        }
        let mut mover = SimEntity::new(Id(1), 64.0, start_y, 0.0, 1.0, 1.0)
            .with_body(body(16.0, height));
        mover.vy = speed;
        let mut sim = Simulation::new_with_tiles(960.0, 448.0, vec![mover], 1, map);
        for _ in 0..20 {
            sim.step();
        }
        prop_assert!(sim.entities()[0].y + height <= 256.0 + 0.01);
    }

    #[test]
    fn random_input_stream_is_deterministic(
        seed in any::<u64>(),
        inputs in prop::collection::vec(0_u32..64, 1..80),
    ) {
        let build = || {
            let mut map = TileMapCollision::new(960, 448, 32);
            for x in 0..30 {
                map.set_tile(x, 13, 1);
            }
            let hero = SimEntity::new(Id(1), 64.0, 384.0, 0.0, 1.0, 1.0)
                .with_body(body(32.0, 32.0))
                .with_motor(Default::default())
                .as_player();
            Simulation::new_with_tiles(960.0, 448.0, vec![hero], seed, map)
        };
        let mut a = build();
        let mut b = build();
        for input in &inputs {
            a.set_input(*input);
            b.set_input(*input);
            a.step();
            b.step();
        }
        prop_assert_eq!(a.tick_hash(), b.tick_hash());
        prop_assert_eq!(a.state_floats(), b.state_floats());
    }
}
