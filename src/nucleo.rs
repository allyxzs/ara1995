//! Food origins timeline: domestication and journey stops of classic foods.
use crate::json::{escape, get_number, get_string};

pub struct Food {
    pub origin: &'static str,
    pub first_year: i32, // approximate domestication year (negative = BCE)
    pub stops: &'static [(i32, &'static str)],
}

pub fn food(name: &str) -> Option<Food> {
    Some(match name {
        "tomato" => Food { origin: "western South America, domesticated in Mexico", first_year: -500,
            stops: &[(1520, "Spain"), (1544, "described in Italy"), (1600, "northern Europe, mostly ornamental"),
                     (1820, "widely eaten in North America"), (1889, "Naples pizza era")] },
        "potato" => Food { origin: "Andean highlands (Peru/Bolivia)", first_year: -8000,
            stops: &[(1570, "Spain"), (1600, "European gardens"), (1719, "staple in Ireland"),
                     (1845, "late blight famine"), (2000, "global top-five crop")] },
        "coffee" => Food { origin: "Ethiopian highlands", first_year: 850,
            stops: &[(1450, "Yemen"), (1554, "Istanbul coffeehouses"), (1615, "Venice"),
                     (1650, "London coffeehouses"), (1727, "Brazil")] },
        "cacao" => Food { origin: "Mesoamerica (Maya/Olmec world)", first_year: -1500,
            stops: &[(1528, "Spanish court"), (1657, "London chocolate houses"), (1828, "cocoa press"),
                     (1875, "milk chocolate"), (1900, "chocolate bars for everyone")] },
        "wheat" => Food { origin: "Fertile Crescent", first_year: -10000,
            stops: &[( -6000, "Europe"), (-3000, "Egyptian bread ovens"), (1493, "the Americas"),
                     (1870, "roller milling"), (1960, "dwarf varieties")] },
        "chili" => Food { origin: "the Americas (Mexico/Central America)", first_year: -6000,
            stops: &[(1493, "Europe"), (1500, "India via Portuguese routes"), (1550, "China"),
                     (1600, "Hungarian paprika"), (1900, "in kitchens worldwide")] },
        "maize" => Food { origin: "central Mexico (Balsas valley)", first_year: -7000,
            stops: &[(1493, "Europe"), (1550, "Africa"), (1600, "China"),
                     (1800, "cornmeal staple on several continents"), (1900, "hybrid breeding begins")] },
        "tea" => Food { origin: "southwest China", first_year: -1000,
            stops: &[(800, "Japan"), (1610, "Dutch trade to Europe"), (1662, "England"),
                     (1848, "Assam plantations"), (1904, "tea bag")] },
        _ => return None,
    })
}

#[derive(Debug, Clone)]
pub struct TimelineInput { pub food: String, pub focus_year: i32 }

#[derive(Debug, Clone)]
pub struct TimelineResult {
    pub food: String,
    pub origin: String,
    pub domesticated: String,
    pub years_of_history: i32,
    pub journey: String,
    pub stops_total: usize,
    pub stops_by_focus: usize,
    pub next_stop: String,
    pub warnings: Vec<String>,
}

pub fn demo_input() -> TimelineInput {
    TimelineInput { food: "tomato".into(), focus_year: 1600 }
}

pub fn parse_input(src: &str) -> Result<TimelineInput, String> {
    Ok(TimelineInput {
        food: get_string(src, "food").ok_or("missing food")?,
        focus_year: get_number(src, "focus_year").ok_or("missing focus_year")? as i32,
    })
}

fn fmt_year(y: i32) -> String {
    if y < 0 { format!("c. {} BCE", -y) } else { format!("c. {}", y) }
}

pub fn trace_timeline(input: &TimelineInput) -> Result<TimelineResult, String> {
    let spec = food(&input.food).ok_or_else(|| format!("unknown food: {}", input.food))?;
    if input.focus_year < -12000 || input.focus_year > 2026 {
        return Err("focus_year must be in [-12000, 2026]".into());
    }
    let journey = spec.stops.iter()
        .map(|(y, place)| format!("{} ({})", place, fmt_year(*y)))
        .collect::<Vec<_>>().join(" → ");
    let stops_by_focus = spec.stops.iter().filter(|(y, _)| *y <= input.focus_year).count();
    let next_stop = spec.stops.iter().find(|(y, _)| *y > input.focus_year)
        .map(|(y, place)| format!("{} ({})", place, fmt_year(*y)))
        .unwrap_or_else(|| "—".to_string());
    let mut warnings = vec!["approx_dates".to_string()];
    if input.focus_year < spec.first_year {
        warnings.push("before_origin".into());
    }
    if stops_by_focus >= 3 {
        warnings.push("global_today".into());
    }
    Ok(TimelineResult {
        food: input.food.clone(),
        origin: spec.origin.to_string(),
        domesticated: fmt_year(spec.first_year),
        years_of_history: 2026 - spec.first_year,
        journey,
        stops_total: spec.stops.len(),
        stops_by_focus,
        next_stop,
        warnings,
    })
}

pub fn result_json(r: &TimelineResult) -> String {
    let warnings: Vec<String> = r.warnings.iter().map(|w| format!("\"{}\"", escape(w))).collect();
    format!(
        "{{\"food\":\"{}\",\"origin\":\"{}\",\"domesticated\":\"{}\",\"years_of_history\":{},\"journey\":\"{}\",\"stops_total\":{},\"stops_by_focus\":{},\"next_stop\":\"{}\",\"warnings\":[{}]}}",
        escape(&r.food), escape(&r.origin), escape(&r.domesticated), r.years_of_history,
        escape(&r.journey), r.stops_total, r.stops_by_focus, escape(&r.next_stop),
        warnings.join(","))
}

pub fn result_json_pretty(r: &TimelineResult) -> String {
    let warnings: Vec<String> = r.warnings.iter().map(|w| format!("\"{}\"", escape(w))).collect();
    format!(
        "{{\n  \"food\": \"{}\",\n  \"origin\": \"{}\",\n  \"domesticated\": \"{}\",\n  \"years_of_history\": {},\n  \"journey\": \"{}\",\n  \"stops_total\": {},\n  \"stops_by_focus\": {},\n  \"next_stop\": \"{}\",\n  \"warnings\": [{}]\n}}",
        escape(&r.food), escape(&r.origin), escape(&r.domesticated), r.years_of_history,
        escape(&r.journey), r.stops_total, r.stops_by_focus, escape(&r.next_stop),
        if warnings.is_empty() { String::new() } else { format!("\n    {}\n  ", warnings.join(",\n    ")) })
}
