//! json.rs — JSON mínimo, só com a biblioteca padrão: leitura de
//! objetos/arrays/textos/números e escrita com escape correto.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Nulo,
    Booleano(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Json>),
    Objeto(BTreeMap<String, Json>),
}

impl Json {
    pub fn get(&self, chave: &str) -> Option<&Json> {
        match self {
            Json::Objeto(mapa) => mapa.get(chave),
            _ => None,
        }
    }
    pub fn texto(&self) -> Option<&str> {
        match self {
            Json::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn lista(&self) -> Option<&Vec<Json>> {
        match self {
            Json::Lista(v) => Some(v),
            _ => None,
        }
    }
}

pub fn escapar(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len() + 2);
    saida.push('"');
    for c in texto.chars() {
        match c {
            '"' => saida.push_str("\\\""),
            '\\' => saida.push_str("\\\\"),
            '\n' => saida.push_str("\\n"),
            '\r' => saida.push_str("\\r"),
            '\t' => saida.push_str("\\t"),
            c if (c as u32) < 0x20 => saida.push_str(&format!("\\u{:04x}", c as u32)),
            c => saida.push(c),
        }
    }
    saida.push('"');
    saida
}

pub fn analisar(entrada: &str) -> Result<Json, String> {
    let bytes: Vec<char> = entrada.chars().collect();
    let mut pos = 0usize;
    let valor = ler_valor(&bytes, &mut pos)?;
    pular_espacos(&bytes, &mut pos);
    if pos != bytes.len() {
        return Err("conteúdo extra depois do JSON".to_string());
    }
    Ok(valor)
}

fn pular_espacos(b: &[char], pos: &mut usize) {
    while *pos < b.len() && b[*pos].is_whitespace() {
        *pos += 1;
    }
}

fn ler_valor(b: &[char], pos: &mut usize) -> Result<Json, String> {
    pular_espacos(b, pos);
    match b.get(*pos) {
        Some('{') => {
            *pos += 1;
            let mut mapa = BTreeMap::new();
            pular_espacos(b, pos);
            if b.get(*pos) == Some(&'}') {
                *pos += 1;
                return Ok(Json::Objeto(mapa));
            }
            loop {
                let chave = match ler_valor(b, pos)? {
                    Json::Texto(s) => s,
                    _ => return Err("chave de objeto precisa ser texto".to_string()),
                };
                pular_espacos(b, pos);
                if b.get(*pos) != Some(&':') {
                    return Err("esperava ':' no objeto".to_string());
                }
                *pos += 1;
                let valor = ler_valor(b, pos)?;
                mapa.insert(chave, valor);
                pular_espacos(b, pos);
                match b.get(*pos) {
                    Some(',') => *pos += 1,
                    Some('}') => {
                        *pos += 1;
                        return Ok(Json::Objeto(mapa));
                    }
                    _ => return Err("esperava ',' ou '}' no objeto".to_string()),
                }
            }
        }
        Some('[') => {
            *pos += 1;
            let mut lista = Vec::new();
            pular_espacos(b, pos);
            if b.get(*pos) == Some(&']') {
                *pos += 1;
                return Ok(Json::Lista(lista));
            }
            loop {
                lista.push(ler_valor(b, pos)?);
                pular_espacos(b, pos);
                match b.get(*pos) {
                    Some(',') => *pos += 1,
                    Some(']') => {
                        *pos += 1;
                        return Ok(Json::Lista(lista));
                    }
                    _ => return Err("esperava ',' ou ']' na lista".to_string()),
                }
            }
        }
        Some('"') => Ok(Json::Texto(ler_texto(b, pos)?)),
        Some('t') => ler_literal(b, pos, "true", Json::Booleano(true)),
        Some('f') => ler_literal(b, pos, "false", Json::Booleano(false)),
        Some('n') => ler_literal(b, pos, "null", Json::Nulo),
        Some(c) if c.is_ascii_digit() || *c == '-' => ler_numero(b, pos),
        _ => Err("valor JSON inesperado".to_string()),
    }
}

fn ler_literal(b: &[char], pos: &mut usize, literal: &str, valor: Json) -> Result<Json, String> {
    for esperado in literal.chars() {
        if b.get(*pos) != Some(&esperado) {
            return Err(format!("literal inválido, esperava {literal}"));
        }
        *pos += 1;
    }
    Ok(valor)
}

fn ler_texto(b: &[char], pos: &mut usize) -> Result<String, String> {
    *pos += 1; // aspas iniciais
    let mut saida = String::new();
    loop {
        match b.get(*pos) {
            None => return Err("texto sem fechamento".to_string()),
            Some('"') => {
                *pos += 1;
                return Ok(saida);
            }
            Some('\\') => {
                *pos += 1;
                match b.get(*pos) {
                    Some('"') => saida.push('"'),
                    Some('\\') => saida.push('\\'),
                    Some('/') => saida.push('/'),
                    Some('n') => saida.push('\n'),
                    Some('t') => saida.push('\t'),
                    Some('r') => saida.push('\r'),
                    Some('b') => saida.push('\u{0008}'),
                    Some('f') => saida.push('\u{000c}'),
                    Some('u') => {
                        let hex: String = (1..=4)
                            .map(|i| b.get(*pos + i).copied().unwrap_or('0'))
                            .collect();
                        let codigo = u32::from_str_radix(&hex, 16)
                            .map_err(|_| "escape \\u inválido".to_string())?;
                        saida.push(char::from_u32(codigo).unwrap_or('\u{fffd}'));
                        *pos += 4;
                    }
                    _ => return Err("escape inválido em texto".to_string()),
                }
                *pos += 1;
            }
            Some(c) => {
                saida.push(*c);
                *pos += 1;
            }
        }
    }
}

fn ler_numero(b: &[char], pos: &mut usize) -> Result<Json, String> {
    let inicio = *pos;
    while *pos < b.len()
        && (b[*pos].is_ascii_digit() || matches!(b[*pos], '-' | '+' | '.' | 'e' | 'E'))
    {
        *pos += 1;
    }
    let texto: String = b[inicio..*pos].iter().collect();
    texto
        .parse::<f64>()
        .map(Json::Numero)
        .map_err(|_| format!("número inválido: {texto}"))
}
