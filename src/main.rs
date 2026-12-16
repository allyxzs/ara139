//! main.rs — CLI do ARA 139 · Biologia Essencial.
//! Comandos: demo · cadeia <arquivo.json> · grafico <arquivo.svg> ·
//! serve [porta] · --version

use std::process::ExitCode;

use ara139::demo::texto_demo;
use ara139::grafico::gerar_grafico_svg;
use ara139::json::{analisar, Json};
use ara139::nucleo::{analisar_cadeia, formatar, Elo};
use ara139::web::{servir, PORTA_PADRAO, VERSAO};

fn ajuda() -> String {
    format!(
        "ARA 139 · Biologia Essencial — células, corpo humano e ecossistemas\n\n\
         Uso:\n  \
         ara139 demo                     demonstração determinística offline\n  \
         ara139 cadeia <arquivo.json>    analisa a cadeia alimentar do arquivo\n  \
         ara139 grafico <arquivo.svg>    grava a pirâmide de energia da demo\n  \
         ara139 serve [porta]            painel local em 127.0.0.1 (padrão {PORTA_PADRAO})\n  \
         ara139 --version                versão\n"
    )
}

fn cadeia_do_arquivo(caminho: &str) -> Result<String, String> {
    let conteudo = std::fs::read_to_string(caminho)
        .map_err(|_| format!("não consegui ler {caminho}"))?;
    let dados = analisar(&conteudo).map_err(|e| format!("JSON inválido: {e}"))?;
    let lista = dados
        .get("cadeia")
        .and_then(Json::lista)
        .ok_or("o arquivo precisa ter {\"cadeia\":[{\"nome\":...,\"papel\":...}]}")?;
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
    let mut saida = String::new();
    for nivel in &analise.niveis {
        saida.push_str(&format!(
            "nível {} · {} ({}) — {} unidades de energia\n",
            nivel.nivel,
            nivel.nome,
            nivel.papel,
            formatar(nivel.energia, if nivel.energia < 10.0 { 2 } else { 0 })
        ));
    }
    saida.push_str(&format!("\n{}\n", analise.leitura));
    Ok(saida)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(String::as_str);
    let resto = &args[args.len().min(1)..];
    let resultado: Result<Option<String>, String> = match comando {
        None | Some("--help") | Some("-h") | Some("ajuda") => Ok(Some(ajuda())),
        Some("--version") | Some("-v") => Ok(Some(format!("ara139 {VERSAO}\n"))),
        Some("demo") => Ok(Some(texto_demo())),
        Some("cadeia") => match resto.first() {
            Some(arquivo) => cadeia_do_arquivo(arquivo).map(Some),
            None => Err("uso: ara139 cadeia <arquivo.json>".to_string()),
        },
        Some("grafico") => match resto.first() {
            Some(arquivo) => std::fs::write(arquivo, gerar_grafico_svg())
                .map(|_| None)
                .map_err(|e| format!("não consegui gravar {arquivo}: {e}")),
            None => Err("uso: ara139 grafico <arquivo.svg>".to_string()),
        },
        Some("serve") => {
            let porta: u16 = match resto.first() {
                Some(texto) => match texto.parse() {
                    Ok(p) => p,
                    Err(_) => {
                        eprintln!("erro: porta inválida");
                        return ExitCode::from(1);
                    }
                },
                None => PORTA_PADRAO,
            };
            match servir(porta) {
                Ok(()) => Ok(None),
                Err(e) => Err(format!("não consegui subir o servidor: {e}")),
            }
        }
        Some(outro) => {
            eprintln!("comando desconhecido: {outro}\n");
            eprint!("{}", ajuda());
            return ExitCode::from(2);
        }
    };
    match resultado {
        Ok(Some(texto)) => {
            print!("{texto}");
            ExitCode::SUCCESS
        }
        Ok(None) => ExitCode::SUCCESS,
        Err(mensagem) => {
            eprintln!("erro: {mensagem}");
            ExitCode::from(1)
        }
    }
}
