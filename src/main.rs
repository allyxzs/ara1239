use ara1239::core::{demo_input_json, demo_scenarios, demo_text, result_json, simulate};
use ara1239::grafico::chart_svg;
use ara1239::json::parse_scenarios;
use ara1239::web::page_html;
use std::io::{Read, Write};
use std::net::TcpListener;

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}
fn serve() {
    let listener = TcpListener::bind("127.0.0.1:12390").expect("bind 127.0.0.1:12390");
    println!("ARA 1239 Maintenance Simulator at http://127.0.0.1:12390");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1239\",\"porta\":12390}");
        } else if first.starts_with("GET /api/demo") {
            let (s, items) = simulate(&demo_scenarios()).unwrap();
            let body = format!("{{\"input\":{},\"result\":{}}}", demo_input_json(), result_json(&s, &items));
            respond(&mut stream, "200 OK", "application/json", &body);
        } else if first.starts_with("POST /api/simulate") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_scenarios(body).and_then(|sc| simulate(&sc)) {
                Ok((s, items)) => respond(&mut stream, "200 OK", "application/json", &result_json(&s, &items)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", e)),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", &page_html());
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1239 1.0.0"),
        "demo" => println!("{}", demo_text(lang)),
        "simulate" => {
            let path = args.get(1).expect("usage: ara1239 simulate exemplo/scenarios.json [--json]");
            let raw = std::fs::read_to_string(path).expect("read example");
            let scenarios = parse_scenarios(&raw).expect("parse scenarios");
            let (s, items) = simulate(&scenarios).expect("simulate");
            if args.iter().any(|a| a == "--json") {
                println!("{}", result_json(&s, &items));
            } else {
                println!("Scenarios: {} · Best savings: ${:.0}/yr · Adopt: {}", s.scenarios, s.best_savings, s.adopt_count);
                for i in &items {
                    println!("  {:<12} expected ${:.0}  savings ${:.0}  {}", i.name, i.expected_cost, i.savings, i.recommendation);
                }
            }
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg()).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | simulate <file.json> [--json] | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
