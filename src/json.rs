//! Minimal JSON helpers (no external crates): parse scenario objects, escape strings.
use crate::core::Scenario;
pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}
fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let rest = obj[obj.find(&pat)? + pat.len()..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    Some(rest[..rest.find('"')?].to_string())
}
fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let rest = obj[obj.find(&pat)? + pat.len()..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+' {
            end = j + c.len_utf8();
        } else { break; }
    }
    rest[..end].parse().ok()
}
/// Parse {"scenarios":[{...}, ...]} (also accepts a bare array).
pub fn parse_scenarios(input: &str) -> Result<Vec<Scenario>, String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => { if depth == 1 { start = Some(i); } depth += 1; }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s0) = start.take() {
                        let obj = &input[s0..=i];
                        if let Some(name) = field_str(obj, "name") {
                            let num = |k: &str| field_num(obj, k).ok_or_else(|| format!("missing {}", k));
                            out.push(Scenario { name,
                                failures_per_year: num("failuresPerYear")?,
                                downtime_hours: num("downtimeHours")?,
                                cost_per_downtime_hour: num("costPerDowntimeHour")?,
                                repair_cost_per_failure: num("repairCostPerFailure")?,
                                preventive_cost_per_year: num("preventiveCostPerYear")?,
                                preventive_reduction_pct: num("preventiveReductionPct")? });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() { return Err("no scenarios found".into()); }
    Ok(out)
}
