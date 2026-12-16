//! Servidor web local (só 127.0.0.1:9630) e a lâmina de microscópio
//! interativa. Sem CDN, sem fontes externas: 100% offline.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::rede::{escapar, resultado_demo, resultado_json, simular_json};

pub const PORTA_PADRAO: u16 = 9630;
const JSON: &str = "application/json; charset=utf-8";
const HTML: &str = "text/html; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!(
        "ARA 963 · Neurociência Computacional — lâmina em http://127.0.0.1:{}/ (Ctrl+C para fechar)",
        porta
    );
    println!("Simulação rotulada: rede de brinquedo, não é um cérebro.");
    for fluxo in listener.incoming() {
        if let Ok(mut s) = fluxo {
            let _ = atender(&mut s);
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cabecalho: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 {
            break;
        }
        dados.extend_from_slice(&buf[..lidos]);
        if dados.len() > 262_144 {
            break;
        }
        if fim_cabecalho.is_none() {
            if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                fim_cabecalho = Some(pos + 4);
                let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cabecalho {
            if dados.len() >= fim + tamanho_corpo {
                break;
            }
        }
    }
    let pedido = String::from_utf8_lossy(&dados).to_string();
    let mut partes = pedido.split_whitespace();
    let metodo = partes.next().unwrap_or("").to_string();
    let caminho = partes.next().unwrap_or("/").to_string();
    let corpo = pedido.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
    let (status, tipo, texto) = rotear(&metodo, &caminho, &corpo);
    let resposta = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{}",
        status,
        tipo,
        texto.len(),
        texto
    );
    s.write_all(resposta.as_bytes())
}

fn erro(status: &'static str, msg: &str) -> (&'static str, &'static str, String) {
    (status, JSON, format!("{{\"erro\":\"{}\"}}", escapar(msg)))
}

/// Roteador puro (testável sem abrir socket).
pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (&'static str, &'static str, String) {
    let rota = caminho.split('?').next().unwrap_or("/");
    match (metodo, rota) {
        ("GET", "/") => ("200 OK", HTML, PAGINA_HTML.to_string()),
        ("GET", "/api/health") => (
            "200 OK",
            JSON,
            "{\"ok\":true,\"status\":\"ok\",\"agente\":\"ara963\",\"nome\":\"Neurociência Computacional\",\"porta\":9630,\"simulacao\":true}"
                .to_string(),
        ),
        ("GET", "/api/demo") => ("200 OK", JSON, resultado_json(&resultado_demo())),
        ("POST", "/api/simular") => match simular_json(corpo) {
            Ok(r) => ("200 OK", JSON, resultado_json(&r)),
            Err(e) => erro("400 Bad Request", &e),
        },
        (_, "/") | (_, "/api/health") | (_, "/api/demo") | (_, "/api/simular") => {
            erro("405 Method Not Allowed", "método não permitido")
        }
        _ => erro("404 Not Found", "rota desconhecida"),
    }
}

/// Lâmina de microscópio: vidro fosco sobre bancada escura, etiqueta
/// de papel à esquerda, lamínula redonda com neurônios corados pelo
/// método de Golgi (preto/vinho sobre fundo rosado) e o registro de
/// atividade como fita de papel pautado embaixo.
pub const PAGINA_HTML: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 963 — Lâmina de Neurociência Computacional</title>
<style>
  *{box-sizing:border-box}
  body{margin:0;font-family:Georgia,'Times New Roman',serif;color:#3d2c1e;
    background:#22302c;background-image:radial-gradient(circle,#2b3d37 1.4px,transparent 1.5px);
    background-size:26px 26px}
  .bancada{max-width:1040px;margin:28px auto;padding:0 16px 40px}
  .cabeca{text-align:center;color:#e9dcc0}
  .cabeca h1{margin:0;font-size:30px;letter-spacing:2px;text-transform:uppercase}
  .cabeca p{margin:6px 0 0;font-style:italic;color:#c9b995}
  .lamina{display:flex;margin-top:22px;background:linear-gradient(100deg,#fdf6ea,#f6ecd8 60%,#efe2c8);
    border:2px solid #b9a888;border-radius:10px;box-shadow:0 22px 55px rgba(0,0,0,.55);overflow:hidden}
  .etiqueta{flex:0 0 168px;background:#e8dcc4;border-right:1px dashed #b9a888;padding:20px 16px;
    font-size:13px;line-height:1.55;color:#5b4a2f}
  .etiqueta b{display:block;font-size:17px;letter-spacing:1px;color:#3d2c1e}
  .etiqueta .carimbo{display:inline-block;margin-top:14px;border:2.5px solid #7b1e3b;color:#7b1e3b;
    border-radius:4px;padding:2px 9px;font-family:ui-monospace,monospace;font-weight:bold;
    transform:rotate(-5deg);opacity:.85}
  .campo{flex:1;padding:18px 22px 8px;position:relative}
  .laminula{width:430px;height:430px;max-width:92%;margin:2px auto;border-radius:50%;
    background:radial-gradient(circle at 42% 38%,#fbeef0,#f3d9de 55%,#e7c3cb);
    border:3px solid rgba(122,90,70,.45);box-shadow:inset 0 0 46px rgba(123,30,59,.18),0 4px 14px rgba(0,0,0,.18);
    position:relative;overflow:hidden}
  .laminula svg{width:100%;height:100%;display:block}
  .legenda{text-align:center;font-style:italic;color:#7a6448;font-size:13.5px;margin:10px 0 4px}
  .controles{display:flex;gap:14px;align-items:center;justify-content:center;flex-wrap:wrap;
    padding:12px 10px 18px}
  .controles label{font-size:14px;color:#5b4a2f}
  input[type=range]{accent-color:#7b1e3b;width:190px}
  button{background:#7b1e3b;color:#fdf6ea;border:2px solid #57142a;border-radius:20px;
    font-family:Georgia,serif;font-size:15px;padding:8px 22px;cursor:pointer;letter-spacing:1px}
  button:hover{background:#93254a}
  .fita{margin-top:20px;background:#fdf6ea;border:1px solid #cbb894;border-radius:4px;padding:16px 20px;
    box-shadow:0 10px 26px rgba(0,0,0,.4);
    background-image:repeating-linear-gradient(180deg,transparent 0 25px,rgba(138,98,56,.13) 25px 26px)}
  .fita h2{margin:0 0 8px;font-size:17px;letter-spacing:1px;text-transform:uppercase;color:#5b4a2f}
  table{border-collapse:collapse;font-family:ui-monospace,monospace;font-size:13px;width:100%}
  th,td{padding:3px 8px;text-align:right}
  th:first-child,td:first-child{text-align:left}
  td.disparo{color:#7b1e3b;font-weight:bold}
  .pesos{display:flex;flex-wrap:wrap;gap:8px;margin-top:12px}
  .peso{font-family:ui-monospace,monospace;font-size:12px;background:#f3e9dc;
    border:1px solid #cbb894;border-radius:12px;padding:4px 11px}
  .peso b{color:#2e6f6a}
  .aviso{font-family:ui-monospace,monospace;font-size:12.5px;color:#57142a;background:#fbeef0;
    border:1px dashed #b03a5b;border-radius:4px;padding:9px 13px;margin-top:16px}
  footer{margin-top:22px;text-align:center;color:#c9b995;font-style:italic;font-size:13px}
</style>
</head>
<body>
<div class="bancada">
  <div class="cabeca">
    <h1>ARA 963 · Neurociência Computacional</h1>
    <p>cérebro modelado, simulado e compreendido — numa lâmina de microscópio</p>
  </div>
  <div class="lamina">
    <aside class="etiqueta">
      <b>Lâmina nº 963</b>
      Preparado: rede de brinquedo<br>
      Coloração: Golgi (didática)<br>
      Neurônios: 6 · Sinapses: 10<br>
      Regra: Hebb, η ajustável<br>
      Origem: 100% fictícia
      <span class="carimbo">SIMULAÇÃO</span>
    </aside>
    <div class="campo">
      <div class="laminula" id="laminula" aria-label="Neurônios corados sob a lamínula"></div>
      <p class="legenda">soma e dendritos corados; o brilho vinho marca quem disparou no último passo</p>
      <div class="controles">
        <label for="eta">taxa de aprendizagem η = <span id="etaValor">0,12</span></label>
        <input type="range" id="eta" min="0" max="0.60" step="0.02" value="0.12">
        <button id="rodar" type="button">Estimular a rede</button>
      </div>
    </div>
  </div>
  <section class="fita">
    <h2>Registro de atividade</h2>
    <div id="registro">carregando a demo…</div>
    <div class="pesos" id="pesos"></div>
    <p class="aviso" id="aviso"></p>
  </section>
  <footer>local e privado · 127.0.0.1:9630 · nada sai desta máquina</footer>
</div>
<script>
const POS = [[215,78],[140,168],[292,168],[140,300],[292,300],[215,368]];
let estimulosDemo = null;
function desenhar(r){
  const ultimo = r.atividade[r.atividade.length-1];
  let svg = '<svg viewBox="0 0 430 430" role="img">';
  r.pesos.forEach(p=>{
    const a = POS[r.neuronios.indexOf(p.de)], b = POS[r.neuronios.indexOf(p.para)];
    const larg = 1 + Math.abs(p.final)*5;
    svg += '<path d="M'+a[0]+' '+a[1]+' Q215 215 '+b[0]+' '+b[1]+'" fill="none" stroke="#57142a" stroke-opacity="'+(0.25+Math.abs(p.final)*0.6)+'" stroke-width="'+larg.toFixed(1)+'"/>';
  });
  r.neuronios.forEach((nome,i)=>{
    const [x,y] = POS[i], disparou = ultimo[i] > 0.5;
    for(let k=0;k<7;k++){
      const ang = k/7*Math.PI*2 + i, r1 = 26+((i*13+k*7)%17);
      const x2 = x+Math.cos(ang)*r1, y2 = y+Math.sin(ang)*r1;
      const x3 = x2+Math.cos(ang+0.5)*16, y3 = y2+Math.sin(ang+0.5)*16;
      svg += '<path d="M'+x+' '+y+' L'+x2.toFixed(0)+' '+y2.toFixed(0)+' L'+x3.toFixed(0)+' '+y3.toFixed(0)+'" fill="none" stroke="#2b1620" stroke-width="2.2" stroke-linecap="round"/>';
    }
    svg += '<circle cx="'+x+'" cy="'+y+'" r="'+(15+Math.max(0,ultimo[i])*9)+'" fill="'+(disparou?'#b03a5b':'#2b1620')+'"/>';
    svg += '<circle cx="'+x+'" cy="'+y+'" r="5" fill="#fbeef0"/>';
    svg += '<text x="'+x+'" y="'+(y+38)+'" text-anchor="middle" font-family="Georgia,serif" font-size="14" fill="#57142a">'+nome+'</text>';
  });
  document.getElementById('laminula').innerHTML = svg + '</svg>';
  let html = '<table><tr><th>passo</th>' + r.neuronios.map(n=>'<th>'+n+'</th>').join('') + '</tr>';
  r.atividade.forEach((passo,i)=>{
    html += '<tr><td>'+(i+1)+'</td>' + passo.map(v=>'<td class="'+(v>0.5?'disparo':'')+'">'+v.toFixed(3).replace('.',',')+(v>0.5?' *':'')+'</td>').join('') + '</tr>';
  });
  html += '<tr><td><b>disparos</b></td>' + r.disparos.map(d=>'<td><b>'+d+'</b></td>').join('') + '</tr></table>';
  document.getElementById('registro').innerHTML = html;
  document.getElementById('pesos').innerHTML = r.pesos.map(p=>{
    const d = p.final - p.inicial;
    return '<span class="peso">'+p.de+' → '+p.para+' <b>'+p.final.toFixed(3).replace('.',',')+'</b> ('+(d>=0?'+':'')+d.toFixed(3).replace('.',',')+')</span>';
  }).join('');
  document.getElementById('aviso').textContent = r.aviso;
}
async function carregar(){
  const r = await (await fetch('/api/demo')).json();
  estimulosDemo = r.estimulos;
  desenhar(r);
}
document.getElementById('eta').addEventListener('input', e=>{
  document.getElementById('etaValor').textContent = Number(e.target.value).toFixed(2).replace('.',',');
});
document.getElementById('rodar').addEventListener('click', async ()=>{
  const eta = Number(document.getElementById('eta').value);
  const resp = await fetch('/api/simular', {method:'POST', headers:{'Content-Type':'application/json'},
    body: JSON.stringify({eta: eta, estimulos: estimulosDemo})});
  desenhar(await resp.json());
});
carregar();
</script>
</body>
</html>
"##;
