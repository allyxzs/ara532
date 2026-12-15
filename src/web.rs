//! UI-objeto do ARA 532: canteiro visto de cima, com terra, fileiras,
//! mudinhas e plaquinhas de madeira espetadas. Servidor só std.

use crate::nucleo::{analise_json, demo, escapar_json, semeadura_json, PORTA, VERSAO};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

const CSS: &str = r#"
*{box-sizing:border-box}body{margin:0;background:#5d7a43;background-image:radial-gradient(#6b8a4f 1.5px,transparent 1.5px);background-size:26px 26px;font-family:Georgia,serif;color:#3d2c17;padding:26px 14px}
.jardim{max-width:900px;margin:auto}
.placa{background:#8a6238;color:#fdf6e3;border:4px solid #6b4a26;border-radius:10px;padding:16px 24px;box-shadow:0 10px 24px #0007;text-align:center}
.placa h1{margin:0;font-size:28px;letter-spacing:1px}.placa p{margin:4px 0 0;font-style:italic}
.canteiro{margin-top:20px;background:#6b4a2e;background-image:radial-gradient(#7d5836 2px,transparent 2px),radial-gradient(#5a3d24 2px,transparent 2px);background-size:34px 34px,26px 26px;background-position:0 0,12px 12px;border:10px solid #8a6238;border-radius:8px;padding:26px;box-shadow:inset 0 0 40px #0008,0 14px 30px #0007}
.fileira{display:grid;grid-template-columns:repeat(3,1fr);gap:34px 20px}
.cova{text-align:center;cursor:pointer;background:none;border:none;font-family:inherit;padding:0}
.muda{width:96px;height:96px;margin:auto;position:relative}
.folha{position:absolute;left:50%;top:50%;width:34px;height:52px;background:#4d7c4d;border-radius:0 60% 0 60%;transform-origin:0 100%}
.folha:nth-child(1){transform:rotate(0deg) translate(-2px,-46px)}
.folha:nth-child(2){transform:rotate(60deg) translate(-2px,-46px);background:#5d8f57}
.folha:nth-child(3){transform:rotate(120deg) translate(-2px,-46px)}
.folha:nth-child(4){transform:rotate(180deg) translate(-2px,-46px);background:#5d8f57}
.folha:nth-child(5){transform:rotate(240deg) translate(-2px,-46px)}
.folha:nth-child(6){transform:rotate(300deg) translate(-2px,-46px);background:#5d8f57}
.centro{position:absolute;left:50%;top:50%;width:22px;height:22px;margin:-11px;background:#d9932c;border-radius:50%;border:3px solid #b97a1c;z-index:2}
.seca .folha{background:#a98a4b}.seca .centro{background:#b3402e;border-color:#8c2f20}
.plaquinha{display:inline-block;margin-top:8px;background:#e8d9b0;border:2px solid #8a6238;border-radius:4px;padding:4px 12px;font-size:15px;transform:rotate(-2deg);box-shadow:2px 3px 0 #0005}
.plaquinha small{display:block;font-size:12.5px;color:#7a5c3e}
.plaquinha .alerta{color:#b3402e;font-weight:bold}
.detalhe{margin-top:20px;background:#fdf6e3;border:3px solid #8a6238;border-radius:10px;padding:18px 24px;box-shadow:0 10px 24px #0006}
.detalhe h2{margin:0 0 6px;color:#3f6128}.detalhe .esp{font-style:italic;color:#7a5c3e}
.barra{height:18px;background:#e8d9b0;border:2px solid #8a6238;border-radius:9px;overflow:hidden;margin:10px 0}
.barra div{height:100%;background:linear-gradient(90deg,#7fb3d5,#3d7ea6)}
.ferramenta{margin-top:20px;background:#f3e9d2;border:3px dashed #4d7c4d;border-radius:10px;padding:18px 24px}
.ferramenta h2{margin-top:0;color:#3f6128}
select,button{font-family:inherit;font-size:16px;padding:7px 12px;border-radius:8px;border:2px solid #8a6238;background:#fffdf4}
button{background:#4d7c4d;color:#fdf6e3;border-color:#3f6128;cursor:pointer}
#semeadura{margin-top:12px;font-size:16px;line-height:1.55}
.rodape{margin-top:16px;text-align:center;color:#eef3e2;font-style:italic;font-size:14px}
@media(max-width:640px){.fileira{grid-template-columns:repeat(2,1fr)}}
"#;

const JS: &str = r#"
const dados=JSON.parse(document.getElementById('dados').textContent);
function detalhe(i){const p=dados.plantas[i];
 document.getElementById('d-nome').textContent=p.canteiro+' · '+p.nome;
 document.getElementById('d-esp').textContent=p.especie;
 document.getElementById('d-info').innerHTML=
  'Última rega: <b>'+p.ultima_rega+'</b> ('+p.dias_desde_rega+' d atrás) · '+
  'próxima: <b>'+p.proxima_rega+'</b> ('+p.estado+') · intervalo no '+dados.estacao+
  ': '+p.intervalo_ajustado+' d · regar com ≈ <b>'+p.volume_ml+' ml</b> · '+
  'sol '+p.sol_horas+' h/dia · vaso '+p.vaso_litros+' L';
 document.getElementById('d-umidade').style.width=p.umidade_pct+'%';
 document.getElementById('d-umidade-txt').textContent='Umidade estimada do solo: '+p.umidade_pct+'%';}
async function semear(ev){ev.preventDefault();
 const mes=document.getElementById('mes').value;
 const r=await fetch('/api/semear?mes='+mes);const j=await r.json();
 document.getElementById('semeadura').innerHTML=r.ok?
  ('🌱 No '+j.estacao+', semeie: '+j.culturas.map(c=>'<b>'+c.cultura+'</b> (germina em '+
   c.germinacao_dias[0]+'–'+c.germinacao_dias[1]+' d, colhe em ~'+c.colheita_dias+
   ' d, sol ≥ '+c.sol_min_horas+' h)').join(' · ')):
  ('Erro: '+j.erro);}
detalhe(0);
"#;

pub fn pagina() -> String {
    let a = demo();
    // ordem do canteiro (A1..B3), não a ordem de urgência
    let mut no_canteiro: Vec<(usize, _)> = a.plantas.iter().enumerate().collect();
    no_canteiro.sort_by(|x, y| x.1.planta.canteiro.cmp(&y.1.planta.canteiro));
    let covas: String = no_canteiro
        .iter()
        .map(|(i, p)| {
            let seca = if p.dias_para_rega <= 0 { " seca" } else { "" };
            let alerta = if p.dias_para_rega <= 0 {
                format!("<small class=\"alerta\">💧 {} · {} ml</small>", p.estado, p.volume_ml)
            } else {
                format!("<small>umidade {}% · rega {}</small>", p.umidade_pct, p.proxima_rega)
            };
            format!(
                "<button class=\"cova\" onclick=\"detalhe({i})\"><div class=\"muda{seca}\">\
                 <div class=\"folha\"></div><div class=\"folha\"></div><div class=\"folha\"></div>\
                 <div class=\"folha\"></div><div class=\"folha\"></div><div class=\"folha\"></div>\
                 <div class=\"centro\"></div></div>\
                 <span class=\"plaquinha\">{} · {}{}</span></button>",
                p.planta.canteiro,
                escapar_html(&p.planta.nome),
                alerta
            )
        })
        .collect();
    let dados = analise_json(&a).replace("</", "<\\/");
    format!(
        "<!DOCTYPE html>\n<html lang=\"pt-BR\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
         <title>ARA 532 · Jardinagem — canteiro</title><style>{CSS}</style></head><body>\
         <main class=\"jardim\">\
         <header class=\"placa\"><h1>🌻 Canteiro da Família</h1>\
         <p>ARA 532 · Jardinagem — plantas, regas e estações · {data} ({estacao}) · \
         {precisam} planta(s) pedindo água hoje, ≈ {agua} ml no total</p></header>\
         <section class=\"canteiro\"><div class=\"fileira\">{covas}</div></section>\
         <section class=\"detalhe\"><h2 id=\"d-nome\"></h2><div class=\"esp\" id=\"d-esp\"></div>\
         <p id=\"d-info\"></p><div class=\"barra\"><div id=\"d-umidade\"></div></div>\
         <div id=\"d-umidade-txt\"></div></section>\
         <section class=\"ferramenta\"><h2>Calendário de semeadura</h2>\
         <form onsubmit=\"semear(event)\"><label>Semear em \
         <select id=\"mes\">{meses}</select></label> \
         <button type=\"submit\">Consultar</button></form>\
         <div id=\"semeadura\"></div></section>\
         <p class=\"rodape\">Clique numa mudinha para ver a plaquinha completa. \
         Estimativas locais — confira a terra com o dedo antes de regar. \
         Nada sai de 127.0.0.1:{PORTA}.</p></main>\
         <script id=\"dados\" type=\"application/json\">{dados}</script>\
         <script>{JS}</script></body></html>\n",
        data = a.data,
        estacao = a.estacao,
        precisam = a.precisam_hoje,
        agua = a.agua_total_ml,
        meses = meses_options(),
    )
}

fn meses_options() -> String {
    let nomes = [
        "janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto",
        "setembro", "outubro", "novembro", "dezembro",
    ];
    nomes
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let sel = if i == 11 { " selected" } else { "" };
            format!("<option value=\"{}\"{}>{}</option>", i + 1, sel, n)
        })
        .collect()
}

fn escapar_html(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn responder(stream: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
    let _ = stream.shutdown(std::net::Shutdown::Write);
    // drena o restante do pedido para fechar sem reset
    let mut resto = [0u8; 1024];
    while matches!(stream.read(&mut resto), Ok(n) if n > 0) {}
}

pub fn atender(mut stream: TcpStream) {
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
    let mut buf = Vec::new();
    let mut pedaco = [0u8; 4096];
    loop {
        match stream.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&pedaco[..n]);
                if buf.windows(4).any(|w| w == b"\r\n\r\n") || buf.len() > 16384 {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let pedido = String::from_utf8_lossy(&buf);
    let rota = pedido
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .unwrap_or("/")
        .to_string();
    let (caminho, consulta) = match rota.split_once('?') {
        Some((c, q)) => (c.to_string(), q.to_string()),
        None => (rota.clone(), String::new()),
    };
    match caminho.as_str() {
        "/" => responder(&mut stream, "200 OK", "text/html", &pagina()),
        "/api/health" => responder(
            &mut stream,
            "200 OK",
            "application/json",
            &format!("{{\"ok\":true,\"agente\":\"ara532\",\"versao\":\"{VERSAO}\",\"porta\":{PORTA}}}"),
        ),
        "/api/demo" => responder(&mut stream, "200 OK", "application/json", &analise_json(&demo())),
        "/api/semear" => {
            let mes: u32 = consulta
                .split('&')
                .find_map(|kv| kv.strip_prefix("mes="))
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);
            match semeadura_json(mes) {
                Ok(j) => responder(&mut stream, "200 OK", "application/json", &j),
                Err(e) => responder(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    &format!("{{\"erro\":\"{}\"}}", escapar_json(&e)),
                ),
            }
        }
        _ => responder(
            &mut stream,
            "404 Not Found",
            "application/json",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

pub fn servir_listener(listener: TcpListener) {
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            atender(s);
        }
    }
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 532 · Jardinagem em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    servir_listener(listener);
    Ok(())
}
