//! demo.rs — demonstração determinística e offline do ARA 139.

use crate::json::escapar;
use crate::nucleo::{
    analisar_cadeia, crescimento_logistico, equacao_fotossintese, equacao_respiracao,
    formatar, organelas_do_tipo, sistemas_do_corpo, Elo,
};

pub const DATA_REFERENCIA: &str = "2026-12-16";

pub fn cadeia_demo() -> Vec<Elo> {
    vec![
        Elo { nome: "capim".to_string(), papel: "produtor".to_string() },
        Elo { nome: "gafanhoto".to_string(), papel: "herbívoro".to_string() },
        Elo { nome: "sapo".to_string(), papel: "carnívoro".to_string() },
        Elo { nome: "cobra".to_string(), papel: "carnívoro de topo".to_string() },
    ]
}

pub struct Demo {
    pub leitura: Vec<String>,
}

pub fn executar_demo() -> Demo {
    let cadeia = analisar_cadeia(&cadeia_demo()).expect("cadeia da demo é válida");
    let animal = organelas_do_tipo("animal").expect("tipo válido");
    let vegetal = organelas_do_tipo("vegetal").expect("tipo válido");
    let serie = crescimento_logistico(10.0, 0.35, 500.0, 20).expect("parâmetros válidos");
    let sistemas = sistemas_do_corpo();
    Demo {
        leitura: vec![
            format!(
                "Célula animal tem {} organelas nesta lista; a vegetal tem {} — a vegetal ganha cloroplasto e parede celular; a animal, o lisossomo.",
                animal.len(),
                vegetal.len()
            ),
            format!("Fotossíntese: {}. Respiração: {}. Uma é quase o espelho da outra.",
                equacao_fotossintese(), equacao_respiracao()),
            cadeia.leitura.clone(),
            format!(
                "Uma população de 10 indivíduos, crescendo 35% por período num ambiente que suporta 500, chega a {} em 20 períodos — cresce rápido no começo e freia perto do limite.",
                formatar(*serie.last().unwrap(), 0)
            ),
            format!(
                "O corpo humano em {} sistemas nesta visão essencial; o circulatório, por exemplo: {}",
                sistemas.len(),
                sistemas[0].fato
            ),
        ],
    }
}

pub fn texto_demo() -> String {
    let demo = executar_demo();
    let mut s = String::new();
    s.push_str("ARA 139 · Biologia Essencial — demonstração (offline, dados fixos)\n");
    s.push_str(&format!("Data de referência: {DATA_REFERENCIA}\n\n"));
    for linha in &demo.leitura {
        s.push_str(&format!("• {linha}\n"));
    }
    s.push_str("\nEnergia da cadeia pela regra dos 10%; crescimento logístico clássico.\n");
    s
}

pub fn demo_json() -> String {
    let demo = executar_demo();
    let cadeia = analisar_cadeia(&cadeia_demo()).expect("cadeia da demo é válida");
    let niveis: Vec<String> = cadeia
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
    let leitura: Vec<String> = demo.leitura.iter().map(|l| escapar(l)).collect();
    format!(
        "{{\"agente\":\"ara139\",\"dataReferencia\":{},\"cadeia\":[{}],\"leitura\":[{}]}}",
        escapar(DATA_REFERENCIA),
        niveis.join(","),
        leitura.join(",")
    )
}
