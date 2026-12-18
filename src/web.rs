//! Local HTTP server: 127.0.0.1 only, std::net, zero crates.
use crate::nucleo::{demo_input, parse_input, search_catalog, result_json};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORT: u16 = 20990;

// Trilingual page (EN default, PT/ES selector, localStorage).
pub const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Central Autonomous Futures Hub · ara2099</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;background:radial-gradient(900px 500px at 85% -10%,#facc1533,transparent),radial-gradient(760px 460px at -10% 110%,#f59e0b22,transparent),#141003;color:#fefce8;min-height:100vh}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between;padding:22px clamp(16px,4vw,44px) 6px}
h1{font-size:clamp(26px,4.4vw,42px);margin:0;letter-spacing:-.02em}h1 .num{color:#facc15}
.sub{color:#fde68a;margin:6px 0 0;font-size:clamp(14px,2vw,17px);max-width:820px;line-height:1.5}
.langs{display:flex;gap:6px;background:#241a05;border:1px solid #713f12;border-radius:999px;padding:5px}
.langs button{border:0;background:transparent;color:#fde68a;padding:7px 15px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:#facc15;color:#141003}
main{padding:18px clamp(16px,4vw,44px) 34px;max-width:1180px;margin:0 auto}
.card{background:linear-gradient(160deg,#2a1e06,#1c1404);border:1px solid #713f12;border-radius:26px;padding:22px;box-shadow:0 18px 44px #0008;backdrop-filter:blur(6px)}
.hero{text-align:center;border-radius:120px 120px 26px 26px}.hero svg{max-width:100%;height:auto}.hero p{color:#facc15;font-weight:700;margin:8px 0 0}
.form{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:14px;margin-top:4px}
label{display:flex;flex-direction:column;gap:7px;font-size:13px;font-weight:700;color:#fde68a;text-transform:uppercase;letter-spacing:.06em}
input,select{background:#171002;border:1px solid #854d0e;color:#fefce8;border-radius:13px;padding:12px 13px;font-size:16px;width:100%}
.actions{display:flex;flex-wrap:wrap;gap:11px;margin-top:18px}
button.go{background:#facc15;color:#141003;border:0;border-radius:999px;padding:13px 26px;font-size:16px;font-weight:800;cursor:pointer}
button.ghost{background:transparent;color:#facc15;border:1.5px solid #facc15;border-radius:999px;padding:12px 22px;font-size:15px;font-weight:700;cursor:pointer}
.note{margin-top:16px;background:#facc1514;border:1px solid #facc1555;border-radius:14px;padding:12px 15px;color:#fef9c3;font-size:14px;text-align:left;line-height:1.55}
h2{margin:0 0 14px;font-size:20px}.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(240px,1fr));gap:12px}
.stat{background:#171002;border:1px solid #713f12;border-radius:16px;padding:14px}.stat b{display:block;font-size:19px;line-height:1.3}
.stat span{font-size:13px;color:#fde68a;line-height:1.45}.stat a{color:#facc15;font-weight:800;text-decoration:none}.stat a:hover{text-decoration:underline}
.badge{display:inline-block;background:#facc1522;border:1px solid #facc1555;color:#fde68a;border-radius:999px;padding:2px 10px;font-size:12px;font-weight:800;margin:6px 6px 0 0}
.warn{grid-column:1/-1;background:#2a1e06;border:1px solid #facc1555;border-radius:14px;padding:12px 15px;color:#fef9c3;font-weight:700}
footer{padding:0 clamp(16px,4vw,44px) 26px;color:#a16207;font-size:13px;text-align:center}
.wrap{display:grid;grid-template-columns:1fr;gap:18px}
</style></head><body>
<header><div><h1><span class="num">ara2099</span> <span id="t-title"></span></h1><p class="sub" id="t-subtitle"></p></div>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<main><div class="wrap">
<section class="card hero"><svg viewBox="0 0 320 220" width="340" height="234" role="img" aria-label="autonomy hub ring"><ellipse cx="160" cy="110" rx="118" ry="82" fill="none" stroke="#facc15" stroke-width="5"/><ellipse cx="160" cy="110" rx="86" ry="56" fill="none" stroke="#713f12" stroke-width="3" stroke-dasharray="7 6"/><line x1="160" y1="110" x2="278" y2="110" stroke="#713f12" stroke-width="1.5"/><circle cx="278" cy="110" r="9" fill="#facc15" stroke="#141003" stroke-width="2"/><line x1="160" y1="110" x2="274" y2="131" stroke="#713f12" stroke-width="1.5"/><circle cx="274" cy="131" r="6" fill="#fde68a" stroke="#141003" stroke-width="2"/><line x1="160" y1="110" x2="262" y2="151" stroke="#713f12" stroke-width="1.5"/><circle cx="262" cy="151" r="6" fill="#f59e0b" stroke="#141003" stroke-width="2"/><line x1="160" y1="110" x2="243" y2="168" stroke="#713f12" stroke-width="1.5"/><circle cx="243" cy="168" r="9" fill="#fef08a" stroke="#141003" stroke-width="2"/><line x1="160" y1="110" x2="219" y2="181" stroke="#713f12" stroke-width="1.5"/><circle cx="219" cy="181" r="6" fill="#facc15" stroke="#141003" stroke-width="2"/><line x1="160" y1="110" x2="191" y2="189" stroke="#713f12" stroke-width="1.5"/><circle cx="191" cy="189" r="6" fill="#fde68a" stroke="#141003" stroke-width="2"/><line x1="160" y1="110" x2="160" y2="192" stroke="#713f12" stroke-width="1.5"/><circle cx="160" cy="192" r="9" fill="#f59e0b" stroke="#141003" stroke-width="2"/><line x1="160" y1="110" x2="129" y2="189" stroke="#713f12" stroke-width="1.5"/><circle cx="129" cy="189" r="6" fill="#fef08a" stroke="#141003" stroke-width="2"/><line x1="160" y1="110" x2="101" y2="181" stroke="#713f12" stroke-width="1.5"/><circle cx="101" cy="181" r="6" fill="#facc15" stroke="#141003" stroke-width="2"/><line x1="160" y1="110" x2="77" y2="168" stroke="#713f12" stroke-width="1.5"/><circle cx="77" cy="168" r="9" fill="#fde68a" stroke="#141003" stroke-width="2"/><line x1="160" y1="110" x2="58" y2="151" stroke="#713f12" stroke-width="1.5"/><circle cx="58" cy="151" r="6" fill="#f59e0b" stroke="#141003" stroke-width="2"/><line x1="160" y1="110" x2="46" y2="131" stroke="#713f12" stroke-width="1.5"/><circle cx="46" cy="131" r="6" fill="#fef08a" stroke="#141003" stroke-width="2"/><line x1="160" y1="110" x2="42" y2="110" stroke="#713f12" stroke-width="1.5"/><circle cx="42" cy="110" r="9" fill="#facc15" stroke="#141003" stroke-width="2"/><line x1="160" y1="110" x2="46" y2="89" stroke="#713f12" stroke-width="1.5"/><circle cx="46" cy="89" r="6" fill="#fde68a" stroke="#141003" stroke-width="2"/><line x1="160" y1="110" x2="58" y2="69" stroke="#713f12" stroke-width="1.5"/><circle cx="58" cy="69" r="6" fill="#f59e0b" stroke="#141003" stroke-width="2"/><line x1="160" y1="110" x2="77" y2="52" stroke="#713f12" stroke-width="1.5"/><circle cx="77" cy="52" r="9" fill="#fef08a" stroke="#141003" stroke-width="2"/><line x1="160" y1="110" x2="101" y2="39" stroke="#713f12" stroke-width="1.5"/><circle cx="101" cy="39" r="6" fill="#facc15" stroke="#141003" stroke-width="2"/><line x1="160" y1="110" x2="129" y2="31" stroke="#713f12" stroke-width="1.5"/><circle cx="129" cy="31" r="6" fill="#fde68a" stroke="#141003" stroke-width="2"/><line x1="160" y1="110" x2="160" y2="28" stroke="#713f12" stroke-width="1.5"/><circle cx="160" cy="28" r="9" fill="#f59e0b" stroke="#141003" stroke-width="2"/><line x1="160" y1="110" x2="191" y2="31" stroke="#713f12" stroke-width="1.5"/><circle cx="191" cy="31" r="6" fill="#fef08a" stroke="#141003" stroke-width="2"/><line x1="160" y1="110" x2="219" y2="39" stroke="#713f12" stroke-width="1.5"/><circle cx="219" cy="39" r="6" fill="#facc15" stroke="#141003" stroke-width="2"/><line x1="160" y1="110" x2="243" y2="52" stroke="#713f12" stroke-width="1.5"/><circle cx="243" cy="52" r="9" fill="#fde68a" stroke="#141003" stroke-width="2"/><line x1="160" y1="110" x2="262" y2="69" stroke="#713f12" stroke-width="1.5"/><circle cx="262" cy="69" r="6" fill="#f59e0b" stroke="#141003" stroke-width="2"/><line x1="160" y1="110" x2="274" y2="89" stroke="#713f12" stroke-width="1.5"/><circle cx="274" cy="89" r="6" fill="#fef08a" stroke="#141003" stroke-width="2"/><circle cx="160" cy="110" r="34" fill="#141003" stroke="#facc15" stroke-width="4"/><text x="160" y="122" text-anchor="middle" font-size="30" font-weight="800" fill="#facc15">99</text></svg><p id="t-hero"></p><div class="note" id="t-note"></div></section>
<section class="card"><form class="form" id="form"></form>
<div class="actions"><button class="go" id="run"></button><button class="ghost" id="demo"></button></div></section>
</div>
<section class="card" style="margin-top:22px"><h2 id="t-result"></h2><div class="grid" id="out"></div></section>
</main><footer id="t-footer"></footer>
<script>
var I18N={"en": {"title": "Central Autonomous Futures Hub", "subtitle": "The autonomy ring of family 20xx: search and filter the 99 autonomous-systems and futures agents (2000–2098) by text or language, then jump to each repository.", "hero": "Ninety-nine agents around one ring", "run": "Search", "demo": "Show all 99", "result": "Catalog 2000–2098", "note": "This hub catalogs names, functions, languages and ports from the family registry and links to each repository; it does not run, update or vouch for the 99 agents.", "footer": "Local and private · 127.0.0.1 only · zero dependencies", "f_query": "Search text", "f_lang": "Language", "opt_all": "All languages", "opt_Go": "Go", "opt_TypeScript": "TypeScript", "opt_Python": "Python", "opt_Rust": "Rust", "showing": "Showing", "agents_word": "agents"}, "pt": {"title": "Central de Futuros Autônomos", "subtitle": "O anel de autonomia da família 20xx: busque e filtre os 99 agentes de sistemas autônomos e futuros (2000–2098) por texto ou linguagem e salte para cada repositório.", "hero": "Noventa e nove agentes em volta de um anel", "run": "Buscar", "demo": "Mostrar os 99", "result": "Catálogo 2000–2098", "note": "Esta central cataloga nomes, funções, linguagens e portas do registro da família e linka cada repositório; ela não executa, atualiza nem garante os 99 agentes.", "footer": "Local e privado · só 127.0.0.1 · zero dependências", "f_query": "Texto de busca", "f_lang": "Linguagem", "opt_all": "Todas as linguagens", "opt_Go": "Go", "opt_TypeScript": "TypeScript", "opt_Python": "Python", "opt_Rust": "Rust", "showing": "Mostrando", "agents_word": "agentes"}, "es": {"title": "Central de Futuros Autónomos", "subtitle": "El anillo de autonomía de la familia 20xx: busca y filtra los 99 agentes de sistemas autónomos y futuros (2000–2098) por texto o lenguaje y salta a cada repositorio.", "hero": "Noventa y nueve agentes alrededor de un anillo", "run": "Buscar", "demo": "Mostrar los 99", "result": "Catálogo 2000–2098", "note": "Esta central cataloga nombres, funciones, lenguajes y puertos del registro de la familia y enlaza cada repositorio; no ejecuta, actualiza ni garantiza los 99 agentes.", "footer": "Local y privado · solo 127.0.0.1 · cero dependencias", "f_query": "Texto de búsqueda", "f_lang": "Lenguaje", "opt_all": "Todos los lenguajes", "opt_Go": "Go", "opt_TypeScript": "TypeScript", "opt_Python": "Python", "opt_Rust": "Rust", "showing": "Mostrando", "agents_word": "agentes"}};
var FIELDS=[{"id": "query", "type": "text", "options": null, "default": ""}, {"id": "lang", "type": "select", "options": ["all", "Go", "TypeScript", "Python", "Rust"], "default": "all"}];
var lang=localStorage.getItem("ara2099-lang")||"en";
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
function render(data){
  var out=document.getElementById("out");out.innerHTML="";
  var head=document.createElement("div");head.className="warn";
  head.textContent=t("showing")+" "+data.count+" / "+data.total+" "+t("agents_word")+
    " · Go "+data.by_language.Go+" · TypeScript "+data.by_language.TypeScript+
    " · Python "+data.by_language.Python+" · Rust "+data.by_language.Rust;
  out.appendChild(head);
  (data.entries||[]).forEach(function(e){
    var d=document.createElement("div");d.className="stat";
    var b=document.createElement("b");
    var a=document.createElement("a");a.href=e.link;a.textContent="ara"+e.n+" · "+e.name;
    b.appendChild(a);d.appendChild(b);
    var s=document.createElement("span");s.textContent=e.function;d.appendChild(s);
    var badge=document.createElement("div");
    badge.innerHTML='<span class="badge">'+e.lang+'</span><span class="badge">127.0.0.1:'+e.port+'</span>';
    d.appendChild(badge);
    out.appendChild(d);
  });
}
function payload(){
  var p={};FIELDS.forEach(function(fd){var v=document.getElementById("in-"+fd.id).value;
    p[fd.id]=fd.type==="number"?Number(v):(v==="all"?"":v);});return p;
}
document.getElementById("run").addEventListener("click",function(){
  fetch("/api/search",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(payload())})
    .then(function(r){return r.json();}).then(render);
});
document.getElementById("demo").addEventListener("click",function(){
  fetch("/api/demo").then(function(r){return r.json();}).then(render);
});
document.querySelectorAll(".langs button").forEach(function(b){
  b.addEventListener("click",function(){lang=b.dataset.lang;
    localStorage.setItem("ara2099-lang",lang);applyLang();});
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
            &format!("{{\"ok\":true,\"agente\":\"ara2099\",\"porta\":{}}}", port)),
        ("GET", "/api/demo") | ("GET", "/api/catalog") => {
            let r = search_catalog(&demo_input()).unwrap();
            respond(&mut stream, 200, "application/json; charset=utf-8", &result_json(&r));
        }
        ("POST", "/api/search") | ("POST", "/api/busca") => {
            match parse_input(body).and_then(|i| search_catalog(&i)) {
                Ok(r) => respond(&mut stream, 200, "application/json; charset=utf-8", &result_json(&r)),
                Err(e) => respond(&mut stream, 400, "application/json; charset=utf-8",
                    &format!("{{\"error\":\"{}\"}}", crate::json::escape(&e))),
            }
        }
        _ => respond(&mut stream, 404, "application/json; charset=utf-8", "{\"error\":\"not found\"}"),
    }
}

pub fn serve() -> std::io::Result<()> {
    let port: u16 = std::env::var("ARA_PORT").ok()
        .and_then(|v| v.parse().ok()).unwrap_or(PORT);
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    let actual = listener.local_addr()?.port();
    println!("ara2099 http://127.0.0.1:{}", actual);
    use std::io::Write as _;
    let _ = std::io::stdout().flush();
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            std::thread::spawn(move || handle(s, actual));
        }
    }
    Ok(())
}
