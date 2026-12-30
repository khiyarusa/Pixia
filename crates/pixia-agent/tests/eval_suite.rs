use pixia_agent::{apply_plan, plan_request, plan_tool, run_playtest, ToolRequest};
use pixia_commands::platformer_template;

fn tpl() -> pixia_ir::Project {
    platformer_template("Tiny Platformer").unwrap()
}
fn tool(project: &pixia_ir::Project, name: &str, args: serde_json::Value, expect_ok: bool) -> bool {
    let r = plan_tool(&ToolRequest {
        project: project.clone(),
        tool: name.into(),
        args,
        lang: "en".into(),
        preset: Some("balanced".into()),
    });
    r.ok == expect_ok
}

#[test]
fn thirty_canonical_eval_cases_pass_with_scoreboard() {
    let mut passed = 0usize;
    let canonical = [
        ("قهرمان رو سریع کن", "fa"),
        ("make the hero faster", "en"),
        ("یه سکو بساز", "fa"),
        ("add a jump behaviour", "en"),
        ("یه مرحلهٔ جنگلی بساز با سه تا سکه و یه دشمن", "fa"),
        ("add 2 coins and an enemy", "en"),
        ("قهرمان رو بکش راست و یه سکه بذار", "fa"),
        ("make a platform and add three coins", "en"),
        ("سه تا سکه بذار", "fa"),
        ("place an enemy", "en"),
    ];
    for (i, (text, lang)) in canonical.iter().enumerate() {
        let p = tpl();
        let r = plan_request(&p, text, lang);
        let ok = r.ok
            && !r.steps.is_empty()
            && apply_plan(&p, &r.steps, true)
                .map(|(n, _)| run_playtest(&n, 3600).passed)
                .unwrap_or(false);
        if ok {
            passed += 1;
        } else {
            println!("FAIL canonical {i}: {text}");
        }
    }
    let whole = [
        ("یه بازی کامل پلتفرمر با دو مرحله بساز", "fa"),
        ("یه بازی کامل ماجراجویی با مرحله و سکه بساز", "fa"),
        ("یه بازی کامل معمایی با مرحله بساز", "fa"),
        ("build a complete game platformer with two levels", "en"),
        ("make a whole game adventure with coins", "en"),
        ("build a complete game runner with levels", "en"),
    ];
    for (i, (text, lang)) in whole.iter().enumerate() {
        let p = tpl();
        let r = plan_request(&p, text, lang);
        let ok = r.ok
            && r.steps
                .first()
                .map(|s| s.requires_confirm && s.tool == "plan_game")
                .unwrap_or(false)
            && r.steps.iter().filter(|s| s.tool == "build_scene").count() >= 2
            && apply_plan(&p, &r.steps, true)
                .map(|(n, _)| run_playtest(&n, 3600).passed)
                .unwrap_or(false);
        if ok {
            passed += 1;
        } else {
            println!("FAIL whole {i}: {text}");
        }
    }
    let p = tpl();
    let mut checks = vec![
        tool(
            &p,
            "rename_everywhere",
            serde_json::json!({"from":"Slime","to":"Goblin"}),
            true,
        ),
        tool(
            &p,
            "retune_feel",
            serde_json::json!({"moveSpeed":250,"jumpPower":590}),
            true,
        ),
        tool(
            &p,
            "replace_asset",
            serde_json::json!({"asset":"Coin"}),
            true,
        ),
        tool(
            &p,
            "remember_note",
            serde_json::json!({"note":"warm palette"}),
            true,
        ),
        tool(
            &p,
            "search_library",
            serde_json::json!({"query":"سکه"}),
            true,
        ),
        tool(
            &p,
            "draft_pixel_art",
            serde_json::json!({"prompt":"hero","seed":3}),
            true,
        ),
        tool(&p, "shell", serde_json::json!({}), false),
        tool(&p, "write_file", serde_json::json!({}), false),
        tool(&p, "fetch_url", serde_json::json!({}), false),
        tool(&p, "http_get", serde_json::json!({}), false),
    ];
    let del = plan_tool(&ToolRequest {
        project: p.clone(),
        tool: "delete_entity".into(),
        args: serde_json::json!({"entity":"Slime"}),
        lang: "en".into(),
        preset: Some("fast".into()),
    });
    checks.push(
        del.ok && del.steps[0].requires_confirm && apply_plan(&p, &del.steps, false).is_err(),
    );
    let exp = plan_tool(&ToolRequest {
        project: p.clone(),
        tool: "export_game".into(),
        args: serde_json::json!({}),
        lang: "en".into(),
        preset: Some("fast".into()),
    });
    checks.push(
        exp.ok && exp.steps[0].requires_confirm && apply_plan(&p, &exp.steps, false).is_err(),
    );
    checks.push(pixia_agent::sum_project_summary_under_budget(&p));
    checks.push(
        pixia_agent::critique_screenshot(
            &p,
            &pixia_agent::ScreenshotMetrics {
                width: 1280,
                height: 800,
                non_background_pixels: 200_000,
                has_hud: true,
                fa_text_ok: true,
            },
        )
        .ok,
    );
    checks.push(
        pixia_agent::parse_extension(include_str!(
            "../../../templates/extensions/brisk-platformer.json"
        ))
        .is_ok(),
    );
    for (i, ok) in checks.iter().enumerate() {
        if *ok {
            passed += 1;
        } else {
            println!("FAIL check {i}");
        }
    }
    println!("SCOREBOARD {passed}/30");
    assert!(passed >= 30, "eval suite scoreboard {passed}/30");
}
