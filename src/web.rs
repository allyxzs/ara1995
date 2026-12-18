//! Local HTTP server: 127.0.0.1 only, std::net, zero crates.
use crate::nucleo::{demo_input, parse_input, trace_timeline, result_json};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORT: u16 = 19950;

// Trilingual page (EN default, PT/ES selector, localStorage).
pub const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Food Origins Timeline · ara1995</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;background:radial-gradient(900px 500px at 85% -10%,#34d39933,transparent),#0b0f17;color:#e8edf5;min-height:100vh}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between;padding:22px clamp(16px,4vw,44px) 6px}
h1{font-size:clamp(26px,4.4vw,42px);margin:0;letter-spacing:-.02em}h1 .num{color:#34d399}
.sub{color:#9fb0c7;margin:6px 0 0;font-size:clamp(14px,2vw,17px)}
.langs{display:flex;gap:6px;background:#141d2d;border:1px solid #26344c;border-radius:999px;padding:5px}
.langs button{border:0;background:transparent;color:#9fb0c7;padding:7px 15px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:#34d399;color:#0b0f17}
main{padding:18px clamp(16px,4vw,44px) 34px;max-width:1180px;margin:0 auto}
.card{background:linear-gradient(160deg,#16202f,#101826);border:1px solid #26344c;border-radius:22px;padding:22px;box-shadow:0 18px 44px #0008;backdrop-filter:blur(6px)}
.hero{text-align:center}.hero svg{max-width:100%;height:auto}.hero p{color:#34d399;font-weight:700;margin:8px 0 0}
.form{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:14px;margin-top:4px}
label{display:flex;flex-direction:column;gap:7px;font-size:13px;font-weight:700;color:#9fb0c7;text-transform:uppercase;letter-spacing:.06em}
input,select{background:#0d1420;border:1px solid #2b3c58;color:#e8edf5;border-radius:13px;padding:12px 13px;font-size:16px;width:100%}
.actions{display:flex;flex-wrap:wrap;gap:11px;margin-top:18px}
button.go{background:#34d399;color:#0b0f17;border:0;border-radius:999px;padding:13px 26px;font-size:16px;font-weight:800;cursor:pointer}
button.ghost{background:transparent;color:#34d399;border:1.5px solid #34d399;border-radius:999px;padding:12px 22px;font-size:15px;font-weight:700;cursor:pointer}
.note{margin-top:16px;background:#34d39914;border:1px solid #34d39955;border-radius:14px;padding:12px 15px;color:#d7e1ef;font-size:14px;text-align:left}
h2{margin:0 0 14px;font-size:20px}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(158px,1fr));gap:12px}
.stat{background:#0d1420;border:1px solid #26344c;border-radius:16px;padding:14px}.stat b{display:block;font-size:26px;color:#34d399;word-break:break-word}
.stat span{font-size:12px;color:#9fb0c7;text-transform:uppercase;letter-spacing:.06em;font-weight:700}
.warn{grid-column:1/-1;background:#2a1a12;border:1px solid #b4530955;border-radius:14px;padding:12px 15px;color:#fcd9b8}
footer{padding:0 clamp(16px,4vw,44px) 26px;color:#7286a0;font-size:13px;text-align:center}
.wrap{display:grid;grid-template-columns:1fr;gap:18px}
.wrap{grid-template-columns:minmax(300px,7fr) minmax(280px,5fr)}@media(max-width:760px){.wrap{grid-template-columns:1fr}}.hero{border-radius:28px 28px 28px 6px}.form{grid-template-columns:1fr}
</style></head><body>
<header><div><h1><span class="num">ara1995</span> <span id="t-title"></span></h1><p class="sub" id="t-subtitle"></p></div>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<main><div class="wrap">
<section class="card hero"><svg viewBox="0 0 320 200" width="320" height="200" role="img" aria-label="hero"><ellipse cx="62" cy="78" rx="52" ry="34" fill="#12291f" stroke="#26344c" stroke-width="3"/><ellipse cx="92" cy="140" rx="34" ry="42" fill="#12291f" stroke="#26344c" stroke-width="3"/><ellipse cx="196" cy="62" rx="66" ry="36" fill="#12291f" stroke="#26344c" stroke-width="3"/><ellipse cx="252" cy="136" rx="40" ry="28" fill="#12291f" stroke="#26344c" stroke-width="3"/><path d="M48 128 Q110 60 168 96 T286 66" fill="none" stroke="#34d399" stroke-width="4" stroke-dasharray="3 9" stroke-linecap="round"/><circle cx="48" cy="128" r="9" fill="#34d399"/><circle cx="48" cy="128" r="3.5" fill="#0b0f17"/><circle cx="132" cy="82" r="9" fill="#f59e0b"/><circle cx="132" cy="82" r="3.5" fill="#0b0f17"/><circle cx="214" cy="92" r="9" fill="#38bdf8"/><circle cx="214" cy="92" r="3.5" fill="#0b0f17"/><circle cx="286" cy="66" r="9" fill="#f472b6"/><circle cx="286" cy="66" r="3.5" fill="#0b0f17"/></svg><p id="t-hero"></p><div class="note" id="t-note"></div></section>
<section class="card"><form class="form" id="form"></form>
<div class="actions"><button class="go" id="run"></button><button class="ghost" id="demo"></button></div></section>
</div>
<section class="card" style="margin-top:22px"><h2 id="t-result"></h2><div class="grid" id="out"></div></section>
</main><footer id="t-footer"></footer>
<script>
var I18N={"en": {"title": "Food Origins Timeline", "subtitle": "History and origin journeys of the foods on your plate", "hero": "An ingredient voyage map, pin by pin", "run": "Trace the journey", "demo": "Load demo", "result": "Timeline", "note": "Dates are approximate scholarly consensus, not exact birthdays.", "footer": "Local and private · 127.0.0.1 only · zero dependencies", "f_food": "Food", "f_focus_year": "Focus year", "opt_tomato": "Tomato", "opt_potato": "Potato", "opt_coffee": "Coffee", "opt_cacao": "Cacao", "opt_wheat": "Wheat", "opt_chili": "Chili pepper", "opt_maize": "Maize (corn)", "opt_tea": "Tea", "r_origin": "Origin", "r_domesticated": "Domesticated", "r_years_of_history": "Years of history", "r_journey": "Journey", "r_stops_total": "Journey stops", "r_stops_by_focus": "Stops by focus year", "r_next_stop": "Next stop after focus", "r_warnings": "Notes", "w_approx_dates": "All dates are approximate; domestication was a slow process, not an event.", "w_before_origin": "Focus year is before domestication: the wild ancestor was still just a wild plant.", "w_global_today": "By the focus year this food was already on its way around the world."}, "pt": {"title": "Food Origins Timeline", "subtitle": "História e viagens de origem dos alimentos do seu prato", "hero": "Um mapa de viagem do ingrediente, alfinete a alfinete", "run": "Traçar a viagem", "demo": "Carregar demo", "result": "Linha do tempo", "note": "As datas são consenso acadêmico aproximado, não aniversários exatos.", "footer": "Local e privado · só 127.0.0.1 · zero dependências", "f_food": "Alimento", "f_focus_year": "Ano de foco", "opt_tomato": "Tomate", "opt_potato": "Batata", "opt_coffee": "Café", "opt_cacao": "Cacau", "opt_wheat": "Trigo", "opt_chili": "Pimenta", "opt_maize": "Milho", "opt_tea": "Chá", "r_origin": "Origem", "r_domesticated": "Domesticado", "r_years_of_history": "Anos de história", "r_journey": "Viagem", "r_stops_total": "Paradas da viagem", "r_stops_by_focus": "Paradas até o ano de foco", "r_next_stop": "Próxima parada após o foco", "r_warnings": "Notas", "w_approx_dates": "Todas as datas são aproximadas; a domesticação foi um processo lento, não um evento.", "w_before_origin": "O ano de foco é anterior à domesticação: o ancestral selvagem ainda era só uma planta selvagem.", "w_global_today": "No ano de foco, este alimento já estava a caminho de dar a volta ao mundo."}, "es": {"title": "Food Origins Timeline", "subtitle": "Historia y viajes de origen de los alimentos de tu plato", "hero": "Un mapa de viaje del ingrediente, alfiler a alfiler", "run": "Trazar el viaje", "demo": "Cargar demo", "result": "Línea de tiempo", "note": "Las fechas son consenso académico aproximado, no cumpleaños exactos.", "footer": "Local y privado · solo 127.0.0.1 · cero dependencias", "f_food": "Alimento", "f_focus_year": "Año de enfoque", "opt_tomato": "Tomate", "opt_potato": "Papa", "opt_coffee": "Café", "opt_cacao": "Cacao", "opt_wheat": "Trigo", "opt_chili": "Chile", "opt_maize": "Maíz", "opt_tea": "Té", "r_origin": "Origen", "r_domesticated": "Domesticado", "r_years_of_history": "Años de historia", "r_journey": "Viaje", "r_stops_total": "Paradas del viaje", "r_stops_by_focus": "Paradas hasta el año de enfoque", "r_next_stop": "Siguiente parada tras el enfoque", "r_warnings": "Notas", "w_approx_dates": "Todas las fechas son aproximadas; la domesticación fue un proceso lento, no un evento.", "w_before_origin": "El año de enfoque es anterior a la domesticación: el ancestro silvestre aún era solo una planta silvestre.", "w_global_today": "En el año de enfoque, este alimento ya estaba camino de dar la vuelta al mundo."}};
var FIELDS=[{"id": "food", "type": "select", "options": ["tomato", "potato", "coffee", "cacao", "wheat", "chili", "maize", "tea"], "default": "tomato"}, {"id": "focus_year", "type": "number", "options": null, "default": 1600}];
var lang=localStorage.getItem("ara1995-lang")||"en";
if(!I18N[lang])lang="en";
function t(k){return I18N[lang][k]||k;}
function buildForm(){
  var f=document.getElementById("form");f.innerHTML="";
  FIELDS.forEach(function(fd){
    var lab=document.createElement("label");lab.textContent=t("f_"+fd.id);
    var inp;
    if(fd.type==="select"){inp=document.createElement("select");
      fd.options.forEach(function(o){var op=document.createElement("option");op.value=o;op.textContent=t("opt_"+o);inp.appendChild(op);});
    }else{inp=document.createElement("input");inp.type=fd.type==="text"?"text":"number";if(fd.type!=="text")inp.step="any";}
    inp.id="in-"+fd.id;inp.value=fd.default;lab.appendChild(inp);f.appendChild(lab);
  });
}
function applyLang(){
  document.documentElement.lang=lang==="pt"?"pt-BR":lang;
  ["title","subtitle","hero","note","result","footer"].forEach(function(k){
    document.getElementById("t-"+k).textContent=t(k);});
  document.getElementById("run").textContent=t("run");
  document.getElementById("demo").textContent=t("demo");
  document.querySelectorAll(".langs button").forEach(function(b){
    b.classList.toggle("on",b.dataset.lang===lang);});
  var vals={};FIELDS.forEach(function(fd){var el=document.getElementById("in-"+fd.id);if(el)vals[fd.id]=el.value;});
  buildForm();
  FIELDS.forEach(function(fd){if(vals[fd.id]!==undefined)document.getElementById("in-"+fd.id).value=vals[fd.id];});
}
function fmt(v){
  if(Array.isArray(v))return v.map(function(x){return t("w_"+x)!==("w_"+x)?t("w_"+x):x;}).join(" ");
  if(v&&typeof v==="object")return Object.keys(v).map(function(k){return k.replace(/_/g," ")+": "+v[k];}).join(" · ");
  return String(v);
}
function render(data){
  var out=document.getElementById("out");out.innerHTML="";
  Object.keys(data).forEach(function(k){
    if(k==="warnings"&&(!data[k]||!data[k].length))return;
    var d=document.createElement("div");
    if(k==="warnings"){d.className="warn";d.textContent=t("r_warnings")+": "+fmt(data[k]);}
    else{d.className="stat";var b=document.createElement("b");b.textContent=fmt(data[k]);
      var s=document.createElement("span");s.textContent=t("r_"+k)!==("r_"+k)?t("r_"+k):k.replace(/_/g," ");
      d.appendChild(b);d.appendChild(s);}
    out.appendChild(d);
  });
}
function payload(){
  var p={};FIELDS.forEach(function(fd){var v=document.getElementById("in-"+fd.id).value;
    p[fd.id]=fd.type==="number"?Number(v):v;});return p;
}
document.getElementById("run").addEventListener("click",function(){
  fetch("/api/timeline",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(payload())})
    .then(function(r){return r.json();}).then(render);
});
document.getElementById("demo").addEventListener("click",function(){
  fetch("/api/demo").then(function(r){return r.json();}).then(render);
});
document.querySelectorAll(".langs button").forEach(function(b){
  b.addEventListener("click",function(){lang=b.dataset.lang;
    localStorage.setItem("ara1995-lang",lang);applyLang();});
});
applyLang();
fetch("/api/demo").then(function(r){return r.json();}).then(render);
</script></body></html>
"##;

fn respond(stream: &mut std::net::TcpStream, code: u16, ctype: &str, body: &str) {
    let status = match code { 200 => "OK", 400 => "Bad Request", _ => "Not Found" };
    let _ = write!(
        stream,
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, status, ctype, body.len(), body);
}

fn handle(mut stream: std::net::TcpStream, port: u16) {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    let mut body_start = None;
    let mut content_length = 0usize;
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(k) => {
                buf.extend_from_slice(&chunk[..k]);
                if body_start.is_none() {
                    if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        body_start = Some(pos + 4);
                        let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                        for line in head.lines() {
                            if let Some(v) = line.strip_prefix("content-length:") {
                                content_length = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                }
                if let Some(start) = body_start {
                    if buf.len() >= start + content_length {
                        break;
                    }
                }
            }
            Err(_) => break,
        }
    }
    let text = String::from_utf8_lossy(&buf).to_string();
    let mut parts = text.splitn(2, "\r\n\r\n");
    let head = parts.next().unwrap_or("");
    let body = parts.next().unwrap_or("");
    let mut line = head.split_whitespace();
    let method = line.next().unwrap_or("");
    let path = line.next().unwrap_or("");
    match (method, path) {
        ("GET", "/") => respond(&mut stream, 200, "text/html; charset=utf-8", PAGE),
        ("GET", "/api/health") => respond(&mut stream, 200, "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"agente\":\"ara1995\",\"porta\":{}}}", port)),
        ("GET", "/api/demo") => {
            let r = trace_timeline(&demo_input()).unwrap();
            respond(&mut stream, 200, "application/json; charset=utf-8", &result_json(&r));
        }
        ("POST", "/api/timeline") => match parse_input(body).and_then(|i| trace_timeline(&i)) {
            Ok(r) => respond(&mut stream, 200, "application/json; charset=utf-8", &result_json(&r)),
            Err(e) => respond(&mut stream, 400, "application/json; charset=utf-8",
                &format!("{{\"error\":\"{}\"}}", crate::json::escape(&e))),
        },
        _ => respond(&mut stream, 404, "application/json; charset=utf-8", "{\"error\":\"not found\"}"),
    }
}

pub fn serve() -> std::io::Result<()> {
    let port: u16 = std::env::var("ARA_PORT").ok()
        .and_then(|v| v.parse().ok()).unwrap_or(PORT);
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    let actual = listener.local_addr()?.port();
    println!("ara1995 http://127.0.0.1:{}", actual);
    use std::io::Write as _;
    let _ = std::io::stdout().flush();
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            std::thread::spawn(move || handle(s, actual));
        }
    }
    Ok(())
}
