//! web.rs — HTTP local do ARA 139 (só 127.0.0.1:1390) e a UI:
//! verde profundo de vidro, neon verde, célula desenhada como
//! herói com organelas clicáveis e cadeia alimentar interativa.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::demo::demo_json;
use crate::json::{analisar, escapar, Json};
use crate::nucleo::{analisar_cadeia, organelas, Elo};

pub const PORTA_PADRAO: u16 = 1390;
pub const VERSAO: &str = "1.0.0";

pub fn criar_listener(porta: u16) -> std::io::Result<TcpListener> {
    TcpListener::bind(("127.0.0.1", porta))
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = criar_listener(porta)?;
    println!("ARA 139 · Biologia Essencial em http://127.0.0.1:{porta} (só local)");
    atender(listener);
    Ok(())
}

pub fn atender(listener: TcpListener) {
    for fluxo in listener.incoming() {
        if let Ok(mut fluxo) = fluxo {
            let _ = tratar(&mut fluxo);
        }
    }
}

fn responder(fluxo: &mut TcpStream, status: u16, tipo: &str, corpo: &str) -> std::io::Result<()> {
    let razao = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Error",
    };
    let resposta = format!(
        "HTTP/1.1 {status} {razao}\r\ncontent-type: {tipo}; charset=utf-8\r\ncontent-length: {}\r\ncache-control: no-store\r\nconnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    fluxo.write_all(resposta.as_bytes())
}

fn tratar(fluxo: &mut TcpStream) -> std::io::Result<()> {
    let mut buffer = Vec::new();
    let mut pedaco = [0u8; 4096];
    loop {
        let lidos = fluxo.read(&mut pedaco)?;
        if lidos == 0 {
            break;
        }
        buffer.extend_from_slice(&pedaco[..lidos]);
        if buffer.len() > 128 * 1024 {
            break;
        }
        if let Some(fim) = posicao(&buffer, b"\r\n\r\n") {
            let cabecalho = String::from_utf8_lossy(&buffer[..fim]).to_string();
            let tamanho: usize = cabecalho
                .lines()
                .find_map(|l| {
                    let (nome, valor) = l.split_once(':')?;
                    if nome.trim().eq_ignore_ascii_case("content-length") {
                        valor.trim().parse().ok()
                    } else {
                        None
                    }
                })
                .unwrap_or(0);
            if buffer.len() >= fim + 4 + tamanho {
                break;
            }
        }
    }
    let texto = String::from_utf8_lossy(&buffer).to_string();
    let mut partes = texto.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let mut linha = cabecalho.lines().next().unwrap_or("").split_whitespace();
    let metodo = linha.next().unwrap_or("");
    let caminho_bruto = linha.next().unwrap_or("/");
    let caminho = caminho_bruto.split('?').next().unwrap_or("/");

    match (metodo, caminho) {
        ("GET", "/") => responder(fluxo, 200, "text/html", &pagina_html()),
        ("GET", "/api/health") => responder(
            fluxo,
            200,
            "application/json",
            &format!("{{\"ok\":true,\"agente\":\"ara139\",\"porta\":{PORTA_PADRAO}}}"),
        ),
        ("GET", "/api/demo") => responder(fluxo, 200, "application/json", &demo_json()),
        ("GET", "/api/organelas") => {
            let itens: Vec<String> = organelas()
                .iter()
                .map(|o| {
                    format!(
                        "{{\"id\":{},\"nome\":{},\"funcao\":{},\"analogia\":{},\"animal\":{},\"vegetal\":{}}}",
                        escapar(o.id),
                        escapar(o.nome),
                        escapar(o.funcao),
                        escapar(o.analogia),
                        o.animal,
                        o.vegetal
                    )
                })
                .collect();
            responder(
                fluxo,
                200,
                "application/json",
                &format!("{{\"ok\":true,\"organelas\":[{}]}}", itens.join(",")),
            )
        }
        ("POST", "/api/cadeia") => match cadeia_do_corpo(corpo) {
            Ok(json) => responder(fluxo, 200, "application/json", &json),
            Err(mensagem) => responder(
                fluxo,
                400,
                "application/json",
                &format!("{{\"ok\":false,\"erro\":{}}}", escapar(&mensagem)),
            ),
        },
        _ => responder(
            fluxo,
            404,
            "application/json",
            "{\"ok\":false,\"erro\":\"rota não encontrada\"}",
        ),
    }
}

fn posicao(dados: &[u8], padrao: &[u8]) -> Option<usize> {
    dados
        .windows(padrao.len())
        .position(|janela| janela == padrao)
}

pub fn cadeia_do_corpo(corpo: &str) -> Result<String, String> {
    let dados = analisar(corpo)?;
    let lista = dados
        .get("cadeia")
        .and_then(Json::lista)
        .ok_or("corpo precisa ter {\"cadeia\":[{\"nome\":...,\"papel\":...}]}")?;
    let mut elos = Vec::new();
    for item in lista {
        let nome = item
            .get("nome")
            .and_then(Json::texto)
            .ok_or("cada elo precisa de nome")?;
        let papel = item
            .get("papel")
            .and_then(Json::texto)
            .unwrap_or("consumidor");
        elos.push(Elo {
            nome: nome.to_string(),
            papel: papel.to_string(),
        });
    }
    let analise = analisar_cadeia(&elos).map_err(|e| e.0)?;
    let niveis: Vec<String> = analise
        .niveis
        .iter()
        .map(|n| {
            format!(
                "{{\"nome\":{},\"papel\":{},\"nivel\":{},\"energia\":{}}}",
                escapar(&n.nome),
                escapar(&n.papel),
                n.nivel,
                n.energia
            )
        })
        .collect();
    Ok(format!(
        "{{\"ok\":true,\"resultado\":{{\"niveis\":[{}],\"eficienciaPercentual\":{},\"leitura\":{}}}}}",
        niveis.join(","),
        analise.eficiencia_percentual,
        escapar(&analise.leitura)
    ))
}

pub fn pagina_html() -> String {
    PAGINA.to_string()
}

const PAGINA: &str = r##"<!doctype html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 139 · Biologia Essencial</title>
<style>
  :root{--verde:#22c55e;--verde2:#4ade80;--texto:#ecfdf5;--muted:#86c79a;--vidro:rgba(34,197,94,.08);--borda:rgba(74,222,128,.24)}
  *{box-sizing:border-box} body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;color:var(--texto);
    background:radial-gradient(900px 520px at 88% -10%,rgba(22,163,74,.40),transparent 60%),
               radial-gradient(720px 520px at -10% 112%,rgba(34,197,94,.18),transparent 60%),
               linear-gradient(160deg,#03130a,#07271a 55%,#04150a);min-height:100vh}
  .wrap{max-width:1120px;margin:0 auto;padding:28px 20px 48px}
  header{display:flex;flex-wrap:wrap;gap:16px;align-items:center;justify-content:space-between}
  .marca{display:flex;gap:14px;align-items:center}
  .logo{width:54px;height:54px;border-radius:18px;background:linear-gradient(145deg,#22c55e,#14532d);
    display:grid;place-items:center;font-weight:800;font-size:20px;box-shadow:0 0 28px rgba(34,197,94,.5)}
  h1{margin:0;font-size:28px;letter-spacing:-.02em}.sub{color:var(--muted);margin-top:2px}
  nav{display:flex;gap:8px;flex-wrap:wrap}
  .pilula{border:1px solid var(--borda);background:var(--vidro);color:var(--texto);padding:8px 16px;
    border-radius:999px;cursor:pointer;font-size:14px;backdrop-filter:blur(8px)}
  .pilula.ativa{background:linear-gradient(90deg,#16a34a,#4ade80);color:#052e16;font-weight:700;border-color:transparent}
  .heroi{margin-top:22px;border:1px solid var(--borda);border-radius:28px;padding:22px;
    background:linear-gradient(150deg,rgba(34,197,94,.12),rgba(4,21,10,.55));backdrop-filter:blur(14px);
    box-shadow:0 24px 60px rgba(0,0,0,.45);display:grid;grid-template-columns:1.25fr .75fr;gap:8px;align-items:center}
  @media(max-width:860px){.heroi{grid-template-columns:1fr}}
  svg{width:100%;height:auto;display:block}
  .organela{cursor:pointer} .organela:hover{filter:brightness(1.25)}
  .organela.selecionada{filter:drop-shadow(0 0 10px rgba(74,222,128,.95)) brightness(1.2)}
  .painel h2{margin:0 0 4px;font-size:26px}
  .painel .analogia{color:var(--verde2);font-weight:700;margin-bottom:10px}
  .painel p{color:var(--muted);line-height:1.6;margin:0}
  .etiqueta{display:inline-block;border:1px solid var(--borda);border-radius:999px;
    padding:4px 12px;font-size:13px;margin:14px 6px 0 0;background:rgba(4,21,10,.5)}
  .grade{display:grid;grid-template-columns:1fr 1fr;gap:18px;margin-top:18px}
  @media(max-width:860px){.grade{grid-template-columns:1fr}}
  .cartao{border:1px solid var(--borda);border-radius:22px;padding:20px;background:var(--vidro);backdrop-filter:blur(12px)}
  .cartao h3{margin:0 0 6px;font-size:16px;color:#bbf7d0;text-transform:uppercase;letter-spacing:.08em}
  .cartao p{color:var(--muted);line-height:1.55}
  .cadeia{display:flex;flex-wrap:wrap;gap:8px;align-items:center;margin:16px 0 6px}
  .elo{border:1px solid var(--borda);background:rgba(4,21,10,.55);border-radius:16px;
    padding:10px 14px;text-align:center;min-width:104px}
  .elo .nome{font-weight:800;font-size:17px}.elo .papel{color:var(--muted);font-size:12px}
  .elo .energia{color:var(--verde2);font-weight:800;font-size:19px;margin-top:4px}
  .seta{color:var(--verde2);font-size:20px;font-weight:800}
  .barra{height:12px;border-radius:999px;background:rgba(74,222,128,.14);overflow:hidden;margin-top:8px}
  .barra i{display:block;height:100%;border-radius:999px;background:linear-gradient(90deg,#16a34a,#4ade80)}
  .acoes{display:flex;gap:8px;flex-wrap:wrap;margin-top:14px}
  .botao{border:1px solid var(--borda);background:rgba(4,21,10,.5);color:var(--texto);
    padding:9px 16px;border-radius:999px;cursor:pointer;font-size:14px}
  .botao.forte{background:linear-gradient(90deg,#16a34a,#4ade80);color:#052e16;font-weight:700;border-color:transparent}
  .mini{display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:14px;margin-top:18px}
  .mini .grande{font-size:22px;font-weight:800}
  .mini p{color:var(--muted);line-height:1.55;margin:6px 0 0}
  .nota{color:var(--muted);font-size:13px;line-height:1.55;margin-top:16px}
  .equacao{font-size:18px;font-weight:700;color:#dcfce7;background:rgba(4,21,10,.5);
    border:1px solid var(--borda);border-radius:14px;padding:12px 16px;margin-top:10px}
</style>
</head>
<body>
<div class="wrap">
  <header>
    <div class="marca"><div class="logo">139</div>
      <div><h1>Biologia Essencial</h1><div class="sub">células, corpo humano e ecossistemas · local e privado</div></div>
    </div>
    <nav>
      <button class="pilula ativa" data-tipo="animal">Célula animal</button>
      <button class="pilula" data-tipo="vegetal">Célula vegetal</button>
    </nav>
  </header>

  <section class="heroi">
    <svg id="celula" viewBox="0 0 620 440" role="img" aria-label="Célula desenhada com organelas clicáveis"></svg>
    <div class="painel">
      <h2 id="org-nome">Clique numa organela</h2>
      <div class="analogia" id="org-analogia">cada peça tem um trabalho</div>
      <p id="org-funcao">A célula é uma cidadezinha: tem diretoria, usina, correios,
      portaria e centro de reciclagem. Clique nas peças desenhadas para conhecer cada uma.
      Troque para a célula vegetal e repare no que aparece de novo.</p>
      <div id="org-etiquetas"></div>
    </div>
  </section>

  <div class="grade">
    <section class="cartao">
      <h3>Cadeia alimentar interativa</h3>
      <p>Quem come quem — e quanta energia sobra em cada nível. A regra dos 10%:
      a cada elo, cerca de 90% da energia se perde em calor, movimento e fezes.</p>
      <div class="cadeia" id="cadeia"></div>
      <p id="cadeia-leitura"></p>
      <div class="acoes">
        <button class="botao exemplo-cadeia" data-cadeia="capim|produtor,gafanhoto|herbívoro,sapo|carnívoro,cobra|carnívoro de topo">capim → cobra</button>
        <button class="botao exemplo-cadeia" data-cadeia="fitoplâncton|produtor,krill|herbívoro,peixe pequeno|carnívoro,atum|carnívoro,baleia orca|topo">oceano</button>
        <button class="botao exemplo-cadeia" data-cadeia="milho|produtor,galinha|herbívora,ser humano|consumidor">milho → gente</button>
      </div>
    </section>
    <section class="cartao">
      <h3>As duas equações da vida</h3>
      <p>Quase toda a energia dos seres vivos entra por uma porta e sai pela outra:</p>
      <div class="equacao">Fotossíntese<br>6 CO₂ + 6 H₂O + luz → C₆H₁₂O₆ + 6 O₂</div>
      <div class="equacao">Respiração celular<br>C₆H₁₂O₆ + 6 O₂ → 6 CO₂ + 6 H₂O + energia (ATP)</div>
      <p>Uma monta o açúcar guardando luz; a outra desmonta o açúcar soltando a
      energia. Plantas fazem as duas; a gente só faz a segunda — por isso comemos.</p>
    </section>
  </div>

  <div class="mini">
    <section class="cartao"><div class="grande">Circulatório</div>
      <p>Coração, artérias e veias levando oxigênio e defesa. O coração bate cerca de 100 mil vezes por dia.</p></section>
    <section class="cartao"><div class="grande">Respiratório</div>
      <p>Troca oxigênio por gás carbônico nos pulmões — umas 20 mil respirações por dia, sem você pensar.</p></section>
    <section class="cartao"><div class="grande">Nervoso</div>
      <p>Cérebro, medula e nervos coordenando tudo com sinais que podem passar de 100 m/s.</p></section>
    <section class="cartao"><div class="grande">Imunológico</div>
      <p>Guarda memória dos invasores que já viu. É exatamente assim que a vacina funciona.</p></section>
  </div>
  <p class="nota">ARA 139 roda só na sua máquina (127.0.0.1:1390), sem rede externa e sem telemetria.
  O desenho da célula é esquemático e a regra dos 10% é uma média ecológica — na natureza os
  números variam, mas a ideia se mantém.</p>
</div>
<script>
const ORGANELAS = {
  nucleo:{nome:"Núcleo",analogia:"a biblioteca e a diretoria",funcao:"Guarda o DNA e comanda a célula: decide quais proteínas serão produzidas.",animal:true,vegetal:true},
  mitocondria:{nome:"Mitocôndria",analogia:"a usina de energia",funcao:"Respiração celular: quebra a glicose com oxigênio e libera energia (ATP).",animal:true,vegetal:true},
  ribossomo:{nome:"Ribossomo",analogia:"a linha de montagem",funcao:"Monta proteínas seguindo a receita do RNA mensageiro.",animal:true,vegetal:true},
  membrana:{nome:"Membrana plasmática",analogia:"a portaria com catraca",funcao:"Controla o que entra e o que sai da célula, como uma portaria seletiva.",animal:true,vegetal:true},
  citoplasma:{nome:"Citoplasma",analogia:"o chão de fábrica",funcao:"O meio gelatinoso onde as organelas vivem e as reações acontecem.",animal:true,vegetal:true},
  cloroplasto:{nome:"Cloroplasto",analogia:"o painel solar com cozinha",funcao:"Fotossíntese: usa luz, água e CO₂ para produzir glicose e liberar O₂.",animal:false,vegetal:true},
  vacuolo:{nome:"Vacúolo",analogia:"a caixa-d'água e despensa",funcao:"Armazena água e substâncias; na célula vegetal é grande e mantém a firmeza.",animal:true,vegetal:true},
  parede:{nome:"Parede celular",analogia:"a muralha da cidade",funcao:"Camada rígida de celulose que protege e dá forma à célula vegetal.",animal:false,vegetal:true},
  lisossomo:{nome:"Lisossomo",analogia:"o centro de reciclagem",funcao:"Digere restos e invasores com enzimas; faz a faxina e a reciclagem.",animal:true,vegetal:false},
  golgiense:{nome:"Complexo golgiense",analogia:"os correios",funcao:"Empacota, etiqueta e despacha proteínas para dentro e fora da célula.",animal:true,vegetal:true}
};
const $ = (id) => document.getElementById(id);
let tipo = "animal";

function desenharCelula(){
  const vegetal = tipo === "vegetal";
  let s = "";
  // parede (vegetal) / membrana
  if(vegetal){
    s += '<rect class="organela" data-org="parede" x="46" y="36" width="528" height="368" rx="46" fill="rgba(21,128,61,.28)" stroke="#4ade80" stroke-width="7"/>';
    s += '<rect class="organela" data-org="membrana" x="66" y="56" width="488" height="328" rx="38" fill="rgba(34,197,94,.13)" stroke="#86efac" stroke-width="3" stroke-dasharray="9 7"/>';
  } else {
    s += '<path class="organela" data-org="membrana" d="M310 34 C470 20 586 110 578 224 C570 342 452 418 306 410 C160 402 44 336 42 222 C40 104 156 46 310 34 Z" fill="rgba(34,197,94,.13)" stroke="#4ade80" stroke-width="5"/>';
  }
  s += '<g class="organela" data-org="citoplasma"><circle cx="150" cy="120" r="7" fill="rgba(134,239,172,.5)"/><circle cx="500" cy="330" r="7" fill="rgba(134,239,172,.5)"/><circle cx="120" cy="330" r="6" fill="rgba(134,239,172,.5)"/></g>';
  // vacúolo
  if(vegetal){
    s += '<ellipse class="organela" data-org="vacuolo" cx="420" cy="230" rx="104" ry="88" fill="rgba(56,189,248,.30)" stroke="#7dd3fc" stroke-width="3"/>';
  } else {
    s += '<ellipse class="organela" data-org="vacuolo" cx="468" cy="300" rx="46" ry="36" fill="rgba(56,189,248,.30)" stroke="#7dd3fc" stroke-width="3"/>';
  }
  // núcleo
  const nx = vegetal ? 196 : 300, ny = vegetal ? 196 : 208;
  s += '<g class="organela" data-org="nucleo"><circle cx="'+nx+'" cy="'+ny+'" r="66" fill="#7c3aed" stroke="#c4b5fd" stroke-width="4"/>';
  s += '<path d="M'+(nx-34)+' '+(ny+16)+' q18 -44 36 0 q18 44 36 0" fill="none" stroke="#ede9fe" stroke-width="5" stroke-linecap="round"/>';
  s += '<circle cx="'+nx+'" cy="'+(ny-24)+'" r="15" fill="#5b21b6"/></g>';
  // mitocôndrias
  [[452,116],[150,318]].forEach(([x,y])=>{
    s += '<g class="organela" data-org="mitocondria"><ellipse cx="'+x+'" cy="'+y+'" rx="52" ry="30" fill="#ea580c" stroke="#fdba74" stroke-width="3" transform="rotate(-18 '+x+' '+y+')"/>';
    s += '<path d="M'+(x-36)+' '+y+' q12 -18 24 0 q12 18 24 0 q12 -18 24 0" fill="none" stroke="#ffedd5" stroke-width="4" stroke-linecap="round"/></g>';
  });
  // cloroplastos (vegetal)
  if(vegetal){
    [[140,96],[512,96],[150,344]].forEach(([x,y])=>{
      s += '<g class="organela" data-org="cloroplasto"><ellipse cx="'+x+'" cy="'+y+'" rx="48" ry="27" fill="#16a34a" stroke="#86efac" stroke-width="3" transform="rotate(14 '+x+' '+y+')"/>';
      s += '<line x1="'+(x-30)+'" y1="'+y+'" x2="'+(x+30)+'" y2="'+y+'" stroke="#dcfce7" stroke-width="4" stroke-linecap="round"/></g>';
    });
  }
  // golgiense
  s += '<g class="organela" data-org="golgiense" fill="none" stroke="#f472b6" stroke-width="7" stroke-linecap="round">';
  s += '<path d="M392 330 q44 -26 88 0"/><path d="M400 352 q36 -20 72 0"/><path d="M410 372 q26 -14 52 0"/></g>';
  // lisossomo (animal)
  if(!vegetal){
    s += '<g class="organela" data-org="lisossomo"><circle cx="150" cy="150" r="30" fill="#eab308" stroke="#fde68a" stroke-width="3"/>';
    s += '<circle cx="140" cy="142" r="6" fill="#713f12"/><circle cx="160" cy="156" r="5" fill="#713f12"/></g>';
  }
  // ribossomos
  s += '<g class="organela" data-org="ribossomo" fill="#fda4af">';
  [[240,96],[392,84],[520,196],[212,356],[96,238],[540,286]].forEach(([x,y])=>{
    s += '<circle cx="'+x+'" cy="'+y+'" r="8"/>';
  });
  s += '</g>';
  $("celula").innerHTML = s;
  document.querySelectorAll(".organela").forEach(el=>{
    el.addEventListener("click", ()=> selecionar(el.dataset.org));
  });
}
function selecionar(id){
  const o = ORGANELAS[id];
  if(!o) return;
  document.querySelectorAll(".organela").forEach(el=>
    el.classList.toggle("selecionada", el.dataset.org === id));
  $("org-nome").textContent = o.nome;
  $("org-analogia").textContent = o.analogia;
  $("org-funcao").textContent = o.funcao;
  $("org-etiquetas").innerHTML =
    (o.animal ? '<span class="etiqueta">célula animal ✓</span>' : '') +
    (o.vegetal ? '<span class="etiqueta">célula vegetal ✓</span>' : '');
}
document.querySelectorAll("[data-tipo]").forEach(b=>b.addEventListener("click",()=>{
  document.querySelectorAll("[data-tipo]").forEach(x=>x.classList.remove("ativa"));
  b.classList.add("ativa");
  tipo = b.dataset.tipo;
  desenharCelula();
  selecionar(tipo === "vegetal" ? "cloroplasto" : "mitocondria");
}));

const fmt = (v) => v.toLocaleString("pt-BR",{maximumFractionDigits:2});
async function mostrarCadeia(texto){
  const elos = texto.split(",").map(par=>{
    const [nome,papel] = par.split("|");
    return {nome:nome.trim(), papel:(papel||"consumidor").trim()};
  });
  try{
    const r = await fetch("/api/cadeia",{method:"POST",headers:{"content-type":"application/json"},
      body:JSON.stringify({cadeia:elos})});
    const d = await r.json();
    if(!d.ok) throw new Error(d.erro);
    const niveis = d.resultado.niveis;
    $("cadeia").innerHTML = niveis.map((n,i)=>{
      const largura = Math.max(4, 100*Math.log10(Math.max(n.energia,1))/4);
      return (i>0 ? '<span class="seta">→</span>' : '') +
        '<div class="elo"><div class="nome">'+n.nome+'</div><div class="papel">'+n.papel+
        ' · nível '+n.nivel+'</div><div class="energia">'+fmt(n.energia)+'</div>'+
        '<div class="barra"><i style="width:'+largura+'%"></i></div></div>';
    }).join("");
    $("cadeia-leitura").textContent = d.resultado.leitura;
  }catch(e){
    $("cadeia-leitura").textContent = "Não consegui calcular: " + e.message;
  }
}
document.querySelectorAll(".exemplo-cadeia").forEach(b=>
  b.addEventListener("click", ()=> mostrarCadeia(b.dataset.cadeia)));

desenharCelula();
selecionar("nucleo");
mostrarCadeia("capim|produtor,gafanhoto|herbívoro,sapo|carnívoro,cobra|carnívoro de topo");
</script>
</body>
</html>
"##;
