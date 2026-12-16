use std::io::{Read, Write};
use std::net::TcpStream;
use std::thread;

use ara139::demo::{demo_json, texto_demo};
use ara139::grafico::gerar_grafico_svg;
use ara139::json::analisar;
use ara139::nucleo::{
    analisar_cadeia, crescimento_logistico, organela, organelas_do_tipo, sistemas_do_corpo, Elo,
};
use ara139::web::{atender, criar_listener, pagina_html, PORTA_PADRAO};

fn elo(nome: &str, papel: &str) -> Elo {
    Elo {
        nome: nome.to_string(),
        papel: papel.to_string(),
    }
}

#[test]
fn celula_vegetal_tem_cloroplasto_e_parede() {
    let animal = organelas_do_tipo("animal").unwrap();
    let vegetal = organelas_do_tipo("vegetal").unwrap();
    assert!(animal.iter().all(|o| o.id != "cloroplasto"));
    assert!(vegetal.iter().any(|o| o.id == "cloroplasto"));
    assert!(vegetal.iter().any(|o| o.id == "parede"));
    assert!(animal.iter().any(|o| o.id == "lisossomo"));
    assert!(organelas_do_tipo("fungo").is_err());
    assert_eq!(organela("nucleo").unwrap().nome, "Núcleo");
    assert!(organela("inexistente").is_none());
}

#[test]
fn cadeia_aplica_regra_dos_dez_por_cento() {
    let analise = analisar_cadeia(&[
        elo("capim", "produtor"),
        elo("gafanhoto", "herbívoro"),
        elo("sapo", "carnívoro"),
        elo("cobra", "topo"),
    ])
    .unwrap();
    let energias: Vec<f64> = analise.niveis.iter().map(|n| n.energia).collect();
    assert_eq!(energias, vec![10_000.0, 1_000.0, 100.0, 10.0]);
    assert_eq!(analise.niveis[3].nivel, 4);
    assert!(analise.leitura.contains("cobra"));
}

#[test]
fn cadeia_invalida_e_recusada() {
    assert!(analisar_cadeia(&[elo("capim", "produtor")]).is_err());
    assert!(analisar_cadeia(&[elo("", "produtor"), elo("sapo", "carnívoro")]).is_err());
}

#[test]
fn crescimento_logistico_freia_perto_da_capacidade() {
    let serie = crescimento_logistico(10.0, 0.35, 500.0, 20).unwrap();
    assert_eq!(serie.len(), 21);
    assert!(serie.windows(2).all(|par| par[1] >= par[0]));
    let ultimo = *serie.last().unwrap();
    assert!(ultimo > 450.0 && ultimo <= 500.0);
    assert!(crescimento_logistico(0.0, 0.35, 500.0, 20).is_err());
    assert!(crescimento_logistico(600.0, 0.35, 500.0, 20).is_err());
}

#[test]
fn sistemas_e_demo_e_grafico_deterministicos() {
    assert_eq!(sistemas_do_corpo().len(), 6);
    assert_eq!(texto_demo(), texto_demo());
    assert!(texto_demo().contains("Biologia Essencial"));
    assert!(demo_json().contains("\"agente\":\"ara139\""));
    let svg = gerar_grafico_svg();
    assert_eq!(svg, gerar_grafico_svg());
    assert!(svg.starts_with("<svg "));
    assert!(svg.contains("Pirâmide de energia"));
}

#[test]
fn json_minimo_le_objetos_e_listas() {
    let dados = analisar(r#"{"cadeia":[{"nome":"capim","papel":"produtor"}],"n":3}"#).unwrap();
    let lista = dados.get("cadeia").unwrap().lista().unwrap();
    assert_eq!(lista[0].get("nome").unwrap().texto().unwrap(), "capim");
    assert!(analisar("{quebrado").is_err());
}

fn requisitar(porta: u16, pedido: &str) -> String {
    let mut fluxo = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    fluxo.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    fluxo.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_responde_health_pagina_demo_e_cadeia() {
    assert_eq!(PORTA_PADRAO, 1390);
    let listener = criar_listener(0).unwrap();
    let porta = listener.local_addr().unwrap().port();
    thread::spawn(move || atender(listener));

    let health = requisitar(porta, "GET /api/health HTTP/1.1\r\nhost: x\r\n\r\n");
    assert!(health.contains("200 OK"), "{health}");
    assert!(health.contains("\"agente\":\"ara139\""));
    assert!(health.contains("\"porta\":1390"));

    let pagina = requisitar(porta, "GET / HTTP/1.1\r\nhost: x\r\n\r\n");
    assert!(pagina.contains("Biologia Essencial"));
    assert!(pagina.contains("id=\"celula\""));
    assert!(pagina_html().contains("organela"));

    let demo = requisitar(porta, "GET /api/demo HTTP/1.1\r\nhost: x\r\n\r\n");
    assert!(demo.contains("\"agente\":\"ara139\""));

    let corpo = r#"{"cadeia":[{"nome":"milho","papel":"produtor"},{"nome":"galinha","papel":"herbívora"}]}"#;
    let pedido = format!(
        "POST /api/cadeia HTTP/1.1\r\nhost: x\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{}",
        corpo.len(),
        corpo
    );
    let resposta = requisitar(porta, &pedido);
    assert!(resposta.contains("200 OK"), "{resposta}");
    assert!(resposta.contains("\"energia\":1000"));

    let nao_existe = requisitar(porta, "GET /api/nada HTTP/1.1\r\nhost: x\r\n\r\n");
    assert!(nao_existe.contains("404"));
}
