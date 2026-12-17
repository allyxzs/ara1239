use ara1239::core::{demo_scenarios, demo_text, simulate, Scenario};
use ara1239::grafico::chart_svg;
use ara1239::json::parse_scenarios;
use ara1239::web::{dictionaries, page_html};
use std::collections::BTreeSet;

#[test]
fn expected_cost_and_savings_math() {
    // baseline: 10 failures x (5h x $100 + $200) = $7000
    // preventive halves failures: 5 x $700 + $1000 = $4500, savings $2500
    let s = Scenario { name: "A".into(), failures_per_year: 10.0, downtime_hours: 5.0,
        cost_per_downtime_hour: 100.0, repair_cost_per_failure: 200.0,
        preventive_cost_per_year: 1000.0, preventive_reduction_pct: 50.0 };
    let (summary, items) = simulate(&[s]).unwrap();
    assert_eq!(items[0].baseline_cost, 7000.0);
    assert_eq!(items[0].expected_cost, 4500.0);
    assert_eq!(items[0].savings, 2500.0);
    assert_eq!(items[0].downtime_hours, 25.0);
    assert_eq!(items[0].recommendation, "adopt");
    assert!(items[0].cost_low < items[0].expected_cost && items[0].cost_high > items[0].expected_cost);
    assert_eq!(summary.adopt_count, 1);
}
#[test]
fn demo_sorted_by_savings_with_skip_case() {
    let (summary, items) = simulate(&demo_scenarios()).unwrap();
    assert_eq!(summary.scenarios, 5);
    assert!(items.windows(2).all(|w| w[0].savings >= w[1].savings));
    assert!(items.iter().any(|i| i.recommendation == "skip" || i.recommendation == "marginal"));
}
#[test]
fn validation_and_parsing() {
    assert!(simulate(&[]).is_err());
    let parsed = parse_scenarios(r#"{"scenarios":[{"name":"A","failuresPerYear":2,"downtimeHours":3,"costPerDowntimeHour":100,"repairCostPerFailure":50,"preventiveCostPerYear":200,"preventiveReductionPct":25}]}"#).unwrap();
    assert_eq!(parsed.len(), 1);
    assert!(parse_scenarios("{}").is_err());
    let bad = Scenario { name: "B".into(), failures_per_year: 1.0, downtime_hours: 1.0,
        cost_per_downtime_hour: 1.0, repair_cost_per_failure: 1.0,
        preventive_cost_per_year: 1.0, preventive_reduction_pct: 150.0 };
    assert!(simulate(&[bad]).is_err());
}
#[test]
fn demo_and_chart_deterministic() {
    assert_eq!(demo_text("en"), demo_text("en"));
    assert!(demo_text("pt").contains("Simulador de Manutenção"));
    assert!(demo_text("es").contains("Simulador de Mantenimiento"));
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("ARA 1239"));
}
#[test]
fn i18n_dictionaries_same_keys_and_page_contract() {
    let dicts = dictionaries();
    assert_eq!(dicts.len(), 3);
    let en: BTreeSet<&str> = dicts[0].1.iter().map(|(k, _)| *k).collect();
    for (_, entries) in &dicts {
        let keys: BTreeSet<&str> = entries.iter().map(|(k, _)| *k).collect();
        assert_eq!(keys, en);
        assert!(entries.iter().all(|(_, v)| !v.trim().is_empty()));
    }
    let html = page_html();
    for l in ["en", "pt", "es"] { assert!(html.contains(&format!("data-lang=\"{}\"", l))); }
    assert!(html.contains("localStorage.getItem(\"ara1239-lang\") || \"en\""));
    assert!(html.contains("localStorage.setItem(\"ara1239-lang\""));
    assert!(html.contains("<html lang=\"en\">"));
    assert!(!html.contains("https://"), "no external resources/CDN");
}
#[test]
fn readmes_link_each_other() {
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(format!("{}/{}", root, f)).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            if other != f { assert!(text[..1200.min(text.len())].contains(other), "{} must link {}", f, other); }
        }
        assert!(text.contains("assets/demo.gif"));
        assert!(text.contains("127.0.0.1:12390"));
    }
}
