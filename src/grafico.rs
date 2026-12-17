//! Deterministic SVG bar chart of demo savings (negative bars in accent2).
use crate::core::{demo_scenarios, simulate};
pub fn chart_svg() -> String {
    let (_, items) = simulate(&demo_scenarios()).unwrap();
    let mx = items.iter().map(|i| i.savings.abs()).fold(1.0f64, f64::max);
    let mut rows = String::new();
    for (idx, i) in items.iter().enumerate() {
        let y = 56 + idx * 44;
        let w = 460.0 * i.savings.abs() / mx;
        let (x, fill) = if i.savings >= 0.0 { (330.0, "#fb7185") } else { (330.0 - w, "#f43f5e") };
        rows += &format!("<text x=\"24\" y=\"{}\" fill=\"#fff1f2\" font-family=\"system-ui\" font-size=\"15\">{}</text><rect x=\"170\" y=\"{}\" width=\"620\" height=\"24\" rx=\"12\" fill=\"#ffffff22\"/><rect x=\"{:.1}\" y=\"{}\" width=\"{:.1}\" height=\"24\" rx=\"12\" fill=\"{}\"/><text x=\"800\" y=\"{}\" fill=\"#fff1f2\" font-family=\"system-ui\" font-size=\"15\">${:.0}</text>\n",
            y + 18, i.name, y, x, y, w, fill, y + 18, i.savings);
    }
    let h = 80 + items.len() * 44;
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"900\" height=\"{}\" viewBox=\"0 0 900 {}\">\n<rect width=\"100%\" height=\"100%\" fill=\"#1c0a0e\"/>\n<text x=\"24\" y=\"34\" fill=\"#fb7185\" font-family=\"system-ui\" font-size=\"20\" font-weight=\"bold\">ARA 1239 · Preventive savings per year (USD)</text>\n{}</svg>\n", h, h, rows)
}
