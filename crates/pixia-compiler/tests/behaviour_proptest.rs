//! Property: random behaviour card graphs either compile cleanly or return a
//! typed validation error — never panic (docs/06 tests).
use pixia_compiler::compile;
use pixia_ir::{
    Behaviour, BehaviourAction, BehaviourCard, BehaviourTrigger, Id, Project, VariableOp,
    VariableValue,
};
use proptest::prelude::*;

fn trigger() -> impl Strategy<Value = BehaviourTrigger> {
    prop_oneof![
        Just(BehaviourTrigger::OnStart),
        Just(BehaviourTrigger::OnUpdate),
        Just(BehaviourTrigger::OnCollect),
        Just(BehaviourTrigger::OnHealthZero),
        "[a-z]{0,8}".prop_map(|action| BehaviourTrigger::OnKeyPressed { action }),
        "[a-z]{0,8}".prop_map(|tag| BehaviourTrigger::OnCollide { tag }),
        "[a-z]{0,4}".prop_map(|tag| BehaviourTrigger::OnTriggerEnter { tag }),
        "[a-z]{0,4}".prop_map(|tag| BehaviourTrigger::OnTriggerExit { tag }),
        Just(BehaviourTrigger::OnVariableChanged { variable: Id(1) }),
        (-1.0_f32..100.0).prop_map(|seconds| BehaviourTrigger::OnTimer { seconds }),
        "[a-z]{0,6}".prop_map(|name| BehaviourTrigger::OnEvent { name }),
    ]
}

fn action(variable: Id) -> impl Strategy<Value = BehaviourAction> {
    prop_oneof![
        (-100.0_f32..1000.0).prop_map(|speed| BehaviourAction::MoveWithKeys { speed }),
        (-100.0_f32..1000.0).prop_map(|power| BehaviourAction::Jump { power }),
        (-5.0_f32..5.0).prop_map(move |amount| BehaviourAction::AddToVariable { variable, amount }),
        (-5.0_f32..5.0).prop_map(|amount| BehaviourAction::TakeDamage { amount }),
        Just(BehaviourAction::ChangeScene { scene: Id(999) }),
        Just(BehaviourAction::ReachGoal),
        ("[a-z]{0,5}", -1.0_f32..2.0)
            .prop_map(|(clip, volume)| BehaviourAction::PlaySound { clip, volume }),
        Just(BehaviourAction::DestroySelf),
        (-5.0_f32..500.0).prop_map(|speed| BehaviourAction::Patrol { speed }),
        (
            prop_oneof![
                Just(VariableOp::Set),
                Just(VariableOp::Add),
                Just(VariableOp::Sub),
                Just(VariableOp::Mul),
                Just(VariableOp::Div),
                Just(VariableOp::Random),
            ],
            -5.0_f32..20.0,
            prop::option::of(-5.0_f32..20.0)
        )
            .prop_map(
                move |(op, value, value_max)| BehaviourAction::ChangeVariable {
                    variable,
                    op,
                    value,
                    value_max,
                }
            ),
        (-1.0_f32..50.0).prop_map(|seconds| BehaviourAction::Wait { seconds }),
        (-100.0_f32..500.0, -100.0_f32..500.0, -1.0_f32..10.0)
            .prop_map(|(x, y, duration)| { BehaviourAction::TweenTo { x, y, duration } }),
        (-50.0_f32..500.0, -50.0_f32..500.0, -1.0_f32..50.0).prop_map(|(x, y, spread)| {
            BehaviourAction::Spawn {
                entity: Id(1),
                x,
                y,
                spread,
            }
        }),
        "[a-z]{0,6}".prop_map(|name| BehaviourAction::BroadcastEvent { name }),
    ]
}

proptest! {
    #[test]
    fn random_behaviour_graphs_compile_or_error_without_panicking(
        cards in prop::collection::vec((trigger(), action(Id(1))), 0..8),
    ) {
        let mut project = Project::new("Fuzz");
        let var_id = project.allocate_id();
        project.variables.push(pixia_ir::Variable::global(
            var_id,
            "coins",
            VariableValue::Number(0.0),
        ));
        let behaviour_id = project.allocate_id();
        project.behaviours.push(Behaviour {
            id: behaviour_id,
            name: "Random".into(),
            owner: None,
            cards: cards
                .into_iter()
                .map(|(trigger, action)| BehaviourCard { trigger, action })
                .collect(),

        script: None,});
        match compile(&project) {
            Ok(bundle) => {
                prop_assert!(!bundle.data_json.is_empty());
            }
            Err(pixia_compiler::CompileError::InvalidProject(_)) => {}
            Err(other) => prop_assert!(false, "unexpected compile error: {other}"),
        }
    }
}
