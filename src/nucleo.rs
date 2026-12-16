//! nucleo.rs — núcleo do ARA 139 · Biologia Essencial.
//! Células, corpo humano e ecossistemas: organelas e suas funções,
//! cadeia alimentar com a regra dos 10% de energia, crescimento
//! populacional logístico e os sistemas do corpo.

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct ErroBiologia(pub String);

impl fmt::Display for ErroBiologia {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl std::error::Error for ErroBiologia {}

fn erro<T>(mensagem: &str) -> Result<T, ErroBiologia> {
    Err(ErroBiologia(mensagem.to_string()))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Organela {
    pub id: &'static str,
    pub nome: &'static str,
    pub funcao: &'static str,
    pub analogia: &'static str,
    pub animal: bool,
    pub vegetal: bool,
}

pub fn organelas() -> Vec<Organela> {
    vec![
        Organela { id: "nucleo", nome: "Núcleo", funcao: "Guarda o DNA e comanda a célula: decide quais proteínas serão produzidas.", analogia: "a biblioteca e a diretoria ao mesmo tempo", animal: true, vegetal: true },
        Organela { id: "mitocondria", nome: "Mitocôndria", funcao: "Respiração celular: quebra a glicose com oxigênio e libera energia (ATP).", analogia: "a usina de energia", animal: true, vegetal: true },
        Organela { id: "ribossomo", nome: "Ribossomo", funcao: "Monta proteínas seguindo a receita do RNA mensageiro.", analogia: "a linha de montagem", animal: true, vegetal: true },
        Organela { id: "membrana", nome: "Membrana plasmática", funcao: "Controla o que entra e o que sai da célula, como uma portaria seletiva.", analogia: "a portaria com catraca", animal: true, vegetal: true },
        Organela { id: "citoplasma", nome: "Citoplasma", funcao: "O meio gelatinoso onde as organelas vivem e as reações acontecem.", analogia: "o chão de fábrica", animal: true, vegetal: true },
        Organela { id: "cloroplasto", nome: "Cloroplasto", funcao: "Fotossíntese: usa luz, água e CO2 para produzir glicose e liberar O2.", analogia: "o painel solar com cozinha", animal: false, vegetal: true },
        Organela { id: "vacuolo", nome: "Vacúolo", funcao: "Armazena água e substâncias; na célula vegetal é grande e mantém a firmeza.", analogia: "a caixa-d'água e despensa", animal: true, vegetal: true },
        Organela { id: "parede", nome: "Parede celular", funcao: "Camada rígida de celulose que protege e dá forma à célula vegetal.", analogia: "a muralha da cidade", animal: false, vegetal: true },
        Organela { id: "lisossomo", nome: "Lisossomo", funcao: "Digere restos e invasores com enzimas; faz a faxina e a reciclagem.", analogia: "o centro de reciclagem", animal: true, vegetal: false },
        Organela { id: "golgiense", nome: "Complexo golgiense", funcao: "Empacota, etiqueta e despacha proteínas para dentro e fora da célula.", analogia: "os correios", animal: true, vegetal: true },
    ]
}

pub fn organela(id: &str) -> Option<Organela> {
    organelas().into_iter().find(|o| o.id == id)
}

pub fn organelas_do_tipo(tipo: &str) -> Result<Vec<Organela>, ErroBiologia> {
    match tipo {
        "animal" => Ok(organelas().into_iter().filter(|o| o.animal).collect()),
        "vegetal" => Ok(organelas().into_iter().filter(|o| o.vegetal).collect()),
        _ => erro("tipo de célula precisa ser 'animal' ou 'vegetal'"),
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Elo {
    pub nome: String,
    pub papel: String, // produtor, herbivoro, carnivoro, decompositor...
}

#[derive(Debug, Clone, PartialEq)]
pub struct NivelTrofico {
    pub nome: String,
    pub papel: String,
    pub nivel: usize,
    pub energia: f64, // unidades arbitrárias, base 10000 no produtor
}

#[derive(Debug, Clone, PartialEq)]
pub struct AnaliseCadeia {
    pub niveis: Vec<NivelTrofico>,
    pub eficiencia_percentual: f64,
    pub leitura: String,
}

/// Analisa uma cadeia alimentar na ordem produtor -> consumidor final.
/// A cada nível, só cerca de 10% da energia passa adiante (regra dos
/// 10%): o resto vira calor, movimento e fezes.
pub fn analisar_cadeia(elos: &[Elo]) -> Result<AnaliseCadeia, ErroBiologia> {
    if elos.len() < 2 {
        return erro("uma cadeia alimentar precisa de pelo menos 2 elos (produtor e consumidor)");
    }
    if elos.iter().any(|e| e.nome.trim().is_empty()) {
        return erro("todo elo precisa de um nome");
    }
    let mut energia = 10_000.0;
    let mut niveis = Vec::new();
    for (i, elo) in elos.iter().enumerate() {
        if i > 0 {
            energia *= 0.10;
        }
        niveis.push(NivelTrofico {
            nome: elo.nome.clone(),
            papel: elo.papel.clone(),
            nivel: i + 1,
            energia: arredondar(energia, 2),
        });
    }
    let primeiro = &niveis[0];
    let ultimo = niveis.last().unwrap();
    let leitura = format!(
        "De {} unidades de energia capturadas por {}, só {} chegam a {} no nível {} — por isso cadeias alimentares raramente passam de 4 ou 5 elos, e comer mais perto do produtor aproveita muito mais energia.",
        formatar(primeiro.energia, 0),
        primeiro.nome,
        formatar(ultimo.energia, if ultimo.energia < 10.0 { 2 } else { 0 }),
        ultimo.nome,
        ultimo.nivel
    );
    Ok(AnaliseCadeia {
        niveis,
        eficiencia_percentual: 10.0,
        leitura,
    })
}

/// Crescimento populacional logístico: cresce rápido, depois freia
/// ao encostar na capacidade de suporte do ambiente (K).
pub fn crescimento_logistico(
    populacao_inicial: f64,
    taxa: f64,
    capacidade: f64,
    periodos: usize,
) -> Result<Vec<f64>, ErroBiologia> {
    if populacao_inicial <= 0.0 {
        return erro("populacaoInicial precisa ser maior que zero");
    }
    if taxa <= 0.0 {
        return erro("taxa precisa ser maior que zero");
    }
    if capacidade <= populacao_inicial {
        return erro("capacidade precisa ser maior que a população inicial");
    }
    if periodos == 0 || periodos > 200 {
        return erro("periodos precisa estar entre 1 e 200");
    }
    let mut serie = Vec::with_capacity(periodos + 1);
    let mut n = populacao_inicial;
    serie.push(arredondar(n, 2));
    for _ in 0..periodos {
        n += taxa * n * (1.0 - n / capacidade);
        if n > capacidade {
            n = capacidade;
        }
        serie.push(arredondar(n, 2));
    }
    Ok(serie)
}

#[derive(Debug, Clone, PartialEq)]
pub struct SistemaCorpo {
    pub nome: &'static str,
    pub funcao: &'static str,
    pub orgaos: &'static str,
    pub fato: &'static str,
}

pub fn sistemas_do_corpo() -> Vec<SistemaCorpo> {
    vec![
        SistemaCorpo { nome: "Circulatório", funcao: "Transporta oxigênio, nutrientes e defesas pelo sangue.", orgaos: "coração, artérias, veias", fato: "O coração bate cerca de 100 mil vezes por dia." },
        SistemaCorpo { nome: "Respiratório", funcao: "Troca oxigênio por gás carbônico nos pulmões.", orgaos: "nariz, traqueia, pulmões", fato: "Você respira cerca de 20 mil vezes por dia, sem pensar." },
        SistemaCorpo { nome: "Digestório", funcao: "Quebra os alimentos e absorve os nutrientes.", orgaos: "boca, estômago, intestinos", fato: "O intestino delgado, esticado, tem cerca de 6 metros." },
        SistemaCorpo { nome: "Nervoso", funcao: "Coordena o corpo com sinais elétricos e químicos.", orgaos: "cérebro, medula, nervos", fato: "Sinais nervosos podem viajar a mais de 100 m/s." },
        SistemaCorpo { nome: "Esquelético", funcao: "Sustenta o corpo, protege órgãos e produz células do sangue.", orgaos: "ossos e cartilagens", fato: "Um adulto tem 206 ossos; um bebê nasce com cerca de 300." },
        SistemaCorpo { nome: "Imunológico", funcao: "Reconhece e combate vírus, bactérias e outros invasores.", orgaos: "linfonodos, baço, medula", fato: "Ele guarda memória dos invasores: é assim que a vacina funciona." },
    ]
}

pub fn equacao_fotossintese() -> &'static str {
    "6 CO2 + 6 H2O + luz -> C6H12O6 + 6 O2"
}

pub fn equacao_respiracao() -> &'static str {
    "C6H12O6 + 6 O2 -> 6 CO2 + 6 H2O + energia (ATP)"
}

pub fn arredondar(v: f64, casas: u32) -> f64 {
    let f = 10f64.powi(casas as i32);
    (v * f).round() / f
}

/// Formata com vírgula decimal (pt-BR) e separador de milhar simples.
pub fn formatar(v: f64, casas: usize) -> String {
    let texto = format!("{:.*}", casas, v);
    let (inteiro, fracao) = match texto.split_once('.') {
        Some((i, f)) => (i.to_string(), Some(f.to_string())),
        None => (texto, None),
    };
    let sinal = if inteiro.starts_with('-') { "-" } else { "" };
    let digitos = inteiro.trim_start_matches('-');
    let mut agrupado = String::new();
    for (i, c) in digitos.chars().enumerate() {
        if i > 0 && (digitos.len() - i) % 3 == 0 {
            agrupado.push('.');
        }
        agrupado.push(c);
    }
    match fracao {
        Some(f) => format!("{sinal}{agrupado},{f}"),
        None => format!("{sinal}{agrupado}"),
    }
}
