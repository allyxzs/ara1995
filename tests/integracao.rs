use ara1995::grafico::grafico_svg;
use ara1995::nucleo::{demo_input, parse_input, trace_timeline, TimelineInput};
use ara1995::web::PAGE;
use std::io::{BufRead, BufReader, Read, Write};

fn input(food: &str, year: i32) -> TimelineInput {
    TimelineInput { food: food.into(), focus_year: year }
}

#[test]
fn demo_tomato_1600() {
    let r = trace_timeline(&demo_input()).unwrap();
    assert_eq!(r.domesticated, "c. 500 BCE");
    assert_eq!(r.years_of_history, 2526);
    assert_eq!(r.stops_total, 5);
    assert_eq!(r.stops_by_focus, 3); // 1520, 1544, 1600
    assert!(r.next_stop.contains("1820"), "{}", r.next_stop);
    assert!(r.journey.contains("Spain"));
    assert!(r.warnings.iter().any(|w| w == "approx_dates"));
    assert!(r.warnings.iter().any(|w| w == "global_today"));
}

#[test]
fn journeys_and_focus() {
    let coffee = trace_timeline(&input("coffee", 1500)).unwrap();
    assert_eq!(coffee.stops_by_focus, 1); // Yemen 1450
    assert!(coffee.next_stop.contains("Istanbul"), "{}", coffee.next_stop);
    let wheat = trace_timeline(&input("wheat", -11000)).unwrap();
    assert_eq!(wheat.stops_by_focus, 0);
    assert!(wheat.warnings.iter().any(|w| w == "before_origin"));
    assert_eq!(wheat.years_of_history, 12026);
    let tea = trace_timeline(&input("tea", 2026)).unwrap();
    assert_eq!(tea.next_stop, "—");
    assert_eq!(tea.stops_by_focus, tea.stops_total);
}

#[test]
fn validation_and_parse() {
    assert!(trace_timeline(&input("quinoa", 1600)).is_err());
    assert!(trace_timeline(&input("tomato", 3000)).is_err());
    assert!(trace_timeline(&input("tomato", -20000)).is_err());
    let parsed = parse_input("{\"food\": \"potato\", \"focus_year\": 1700}").unwrap();
    assert_eq!(trace_timeline(&parsed).unwrap().stops_by_focus, 2);
}

#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("<svg"));
}

fn i18n_keys(segment: &str) -> Vec<String> {
    let mut keys = Vec::new();
    let bytes: Vec<char> = segment.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == '"' {
            let mut j = i + 1;
            let mut s = String::new();
            while j < bytes.len() && bytes[j] != '"' {
                if bytes[j] == '\\' { j += 1; }
                if j < bytes.len() { s.push(bytes[j]); j += 1; }
            }
            let mut k = j + 1;
            while k < bytes.len() && bytes[k] == ' ' { k += 1; }
            if k < bytes.len() && bytes[k] == ':' { keys.push(s); }
            i = j + 1;
        } else {
            i += 1;
        }
    }
    keys
}

#[test]
fn page_i18n_parity() {
    let raw = PAGE.split("var I18N=").nth(1).unwrap().split(";\nvar FIELDS").next().unwrap();
    let en = raw.split("\"en\": {").nth(1).unwrap().split("}, \"pt\"").next().unwrap();
    let pt = raw.split("\"pt\": {").nth(1).unwrap().split("}, \"es\"").next().unwrap();
    let es = raw.split("\"es\": {").nth(1).unwrap().split("}}").next().unwrap();
    let (mut a, mut b, mut c) = (i18n_keys(en), i18n_keys(pt), i18n_keys(es));
    a.sort(); b.sort(); c.sort();
    assert_eq!(a, b);
    assert_eq!(a, c);
    assert!(PAGE.contains("localStorage"));
    for lab in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(PAGE.contains(lab), "{}", lab);
    }
}

#[test]
fn readmes_link_each_other() {
    let root = env!("CARGO_MANIFEST_DIR");
    for name in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(format!("{}/{}", root, name)).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            assert!(text.contains(other), "{} -> {}", name, other);
        }
    }
}

#[test]
fn server_health_and_demo() {
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_ara1995"))
        .arg("serve")
        .env("ARA_PORT", "0")
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let mut line = String::new();
    BufReader::new(stdout).read_line(&mut line).unwrap();
    let port: u16 = line.trim().rsplit(':').next().unwrap().parse().unwrap();
    let get = |path: &str| -> String {
        let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        write!(s, "GET {} HTTP/1.1\r\nHost: localhost\r\n\r\n", path).unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).unwrap();
        out
    };
    let health = get("/api/health");
    assert!(health.contains("\"ok\":true"), "{}", health);
    assert!(health.contains("\"agente\":\"ara1995\""), "{}", health);
    let demo = get("/api/demo");
    assert!(demo.contains("\"tomato\""), "{}", demo);
    let _ = child.kill();
}
