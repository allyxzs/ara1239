//! Core: expected-value maintenance scenario simulation.
#[derive(Debug, Clone)]
pub struct Scenario {
    pub name: String,
    pub failures_per_year: f64,
    pub downtime_hours: f64,
    pub cost_per_downtime_hour: f64,
    pub repair_cost_per_failure: f64,
    pub preventive_cost_per_year: f64,
    pub preventive_reduction_pct: f64,
}
#[derive(Debug, Clone)]
pub struct Item {
    pub name: String,
    pub expected_cost: f64,
    pub baseline_cost: f64,
    pub savings: f64,
    pub downtime_hours: f64,
    pub availability_pct: f64,
    pub cost_low: f64,
    pub cost_high: f64,
    pub recommendation: String,
}
#[derive(Debug, Clone)]
pub struct Summary {
    pub scenarios: usize,
    pub best_savings: f64,
    pub total_downtime_hours: f64,
    pub adopt_count: usize,
}
fn r2(x: f64) -> f64 { (x * 100.0).round() / 100.0 }
fn annual_cost(s: &Scenario, failure_factor: f64, preventive: bool) -> (f64, f64) {
    let reduction = if preventive { s.preventive_reduction_pct / 100.0 } else { 0.0 };
    let failures = s.failures_per_year * failure_factor * (1.0 - reduction);
    let downtime = failures * s.downtime_hours;
    let cost = downtime * s.cost_per_downtime_hour
        + failures * s.repair_cost_per_failure
        + if preventive { s.preventive_cost_per_year } else { 0.0 };
    (cost, downtime)
}
pub fn simulate(scenarios: &[Scenario]) -> Result<(Summary, Vec<Item>), String> {
    if scenarios.is_empty() { return Err("scenarios must be a non-empty array".into()); }
    let mut items = Vec::new();
    for s in scenarios {
        if s.name.is_empty() { return Err("each scenario needs a name".into()); }
        for (k, v) in [("failuresPerYear", s.failures_per_year), ("downtimeHours", s.downtime_hours),
            ("costPerDowntimeHour", s.cost_per_downtime_hour), ("repairCostPerFailure", s.repair_cost_per_failure),
            ("preventiveCostPerYear", s.preventive_cost_per_year), ("preventiveReductionPct", s.preventive_reduction_pct)] {
            if !v.is_finite() || v < 0.0 { return Err(format!("{}: {} must be a number >= 0", s.name, k)); }
        }
        if s.preventive_reduction_pct > 100.0 {
            return Err(format!("{}: preventiveReductionPct must be <= 100", s.name));
        }
        let (expected, downtime) = annual_cost(s, 1.0, true);
        let (baseline, _) = annual_cost(s, 1.0, false);
        let (low, _) = annual_cost(s, 0.8, true);
        let (high, _) = annual_cost(s, 1.2, true);
        let savings = baseline - expected;
        let recommendation = if savings > 0.0 { "adopt" }
            else if baseline > 0.0 && savings > -0.10 * baseline { "marginal" } else { "skip" };
        items.push(Item { name: s.name.clone(), expected_cost: r2(expected), baseline_cost: r2(baseline),
            savings: r2(savings), downtime_hours: r2(downtime),
            availability_pct: r2((8760.0 - downtime) / 8760.0 * 100.0),
            cost_low: r2(low), cost_high: r2(high), recommendation: recommendation.into() });
    }
    items.sort_by(|a, b| b.savings.partial_cmp(&a.savings).unwrap());
    let summary = Summary { scenarios: items.len(),
        best_savings: items.first().map(|i| i.savings).unwrap_or(0.0),
        total_downtime_hours: r2(items.iter().map(|i| i.downtime_hours).sum()),
        adopt_count: items.iter().filter(|i| i.recommendation == "adopt").count() };
    Ok((summary, items))
}
pub fn demo_scenarios() -> Vec<Scenario> {
    let mk = |name: &str, f: f64, d: f64, c: f64, r: f64, p: f64, red: f64| Scenario {
        name: name.into(), failures_per_year: f, downtime_hours: d, cost_per_downtime_hour: c,
        repair_cost_per_failure: r, preventive_cost_per_year: p, preventive_reduction_pct: red };
    vec![
        mk("Press P-01", 6.0, 8.0, 900.0, 2500.0, 9000.0, 55.0),
        mk("Oven O-03", 10.0, 5.0, 600.0, 1200.0, 7000.0, 45.0),
        mk("Pump B-04", 4.0, 6.0, 500.0, 900.0, 3000.0, 50.0),
        mk("Crane C-05", 3.0, 12.0, 700.0, 3000.0, 14000.0, 30.0),
        mk("Mixer M-06", 5.0, 4.0, 350.0, 700.0, 4200.0, 40.0),
    ]
}
pub fn demo_input_json() -> String {
    let parts: Vec<String> = demo_scenarios().iter().map(|s| format!(
        "{{\"name\":\"{}\",\"failuresPerYear\":{},\"downtimeHours\":{},\"costPerDowntimeHour\":{},\"repairCostPerFailure\":{},\"preventiveCostPerYear\":{},\"preventiveReductionPct\":{}}}",
        crate::json::escape(&s.name), s.failures_per_year, s.downtime_hours, s.cost_per_downtime_hour,
        s.repair_cost_per_failure, s.preventive_cost_per_year, s.preventive_reduction_pct)).collect();
    format!("{{\"scenarios\":[{}]}}", parts.join(","))
}
pub fn result_json(summary: &Summary, items: &[Item]) -> String {
    let rows: Vec<String> = items.iter().map(|i| format!(
        "{{\"name\":\"{}\",\"expectedCost\":{:.2},\"baselineCost\":{:.2},\"savings\":{:.2},\"downtimeHours\":{:.2},\"availabilityPct\":{:.2},\"costLow\":{:.2},\"costHigh\":{:.2},\"recommendation\":\"{}\"}}",
        crate::json::escape(&i.name), i.expected_cost, i.baseline_cost, i.savings, i.downtime_hours,
        i.availability_pct, i.cost_low, i.cost_high, i.recommendation)).collect();
    format!("{{\"summary\":{{\"scenarios\":{},\"bestSavings\":{:.2},\"totalDowntimeHours\":{:.2},\"adoptCount\":{}}},\"items\":[{}]}}",
        summary.scenarios, summary.best_savings, summary.total_downtime_hours, summary.adopt_count, rows.join(","))
}
pub fn demo_text(lang: &str) -> String {
    let (s, items) = simulate(&demo_scenarios()).unwrap();
    let title = match lang {
        "pt" => "ARA 1239 · Simulador de Manutenção — demo (cenários fictícios, 2026-12-17)",
        "es" => "ARA 1239 · Simulador de Mantenimiento — demo (escenarios ficticios, 2026-12-17)",
        _ => "ARA 1239 · Maintenance Simulator — demo (fictional scenarios, 2026-12-17)",
    };
    let mut out = format!("{}\nScenarios: {} · Best savings: ${:.0}/yr · Downtime: {:.1}h/yr · Adopt preventive: {}",
        title, s.scenarios, s.best_savings, s.total_downtime_hours, s.adopt_count);
    for i in &items {
        out += &format!("\n  {:<12} expected ${:>9.0}  baseline ${:>9.0}  savings ${:>9.0}  downtime {:>5.1}h  avail {:.2}%  band ${:.0}–${:.0}  {}",
            i.name, i.expected_cost, i.baseline_cost, i.savings, i.downtime_hours, i.availability_pct,
            i.cost_low, i.cost_high, i.recommendation);
    }
    out
}
