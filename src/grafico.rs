//! grafico.rs — SVG gerado pelo próprio código: a pirâmide de
//! energia da cadeia alimentar da demo. Determinístico byte a byte.

use crate::demo::cadeia_demo;
use crate::nucleo::{analisar_cadeia, formatar};

pub fn gerar_grafico_svg() -> String {
    let analise = analisar_cadeia(&cadeia_demo()).expect("cadeia da demo é válida");
    let (w, h) = (880, 480);
    let cores = ["#22c55e", "#84cc16", "#eab308", "#f97316", "#ef4444"];
    let mut s = String::new();
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\" font-family=\"system-ui, sans-serif\">\n"
    ));
    s.push_str("<defs><linearGradient id=\"fundo\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"1\"><stop offset=\"0\" stop-color=\"#04150a\"/><stop offset=\"1\" stop-color=\"#0a2e18\"/></linearGradient></defs>\n");
    s.push_str(&format!("<rect width=\"{w}\" height=\"{h}\" fill=\"url(#fundo)\"/>\n"));
    s.push_str("<text x=\"60\" y=\"48\" fill=\"#ecfdf5\" font-size=\"24\" font-weight=\"700\">Pirâmide de energia da cadeia alimentar</text>\n");
    s.push_str("<text x=\"60\" y=\"74\" fill=\"#86c79a\" font-size=\"14\">a cada nível, só cerca de 10% da energia passa adiante (escala logarítmica)</text>\n");
    // Barras em escala log10 para os 4 níveis caberem na mesma figura.
    let max_log = 4.0f64; // 10000
    let mut y = 110;
    for (i, nivel) in analise.niveis.iter().enumerate() {
        let largura = 560.0 * (nivel.energia.max(1.0).log10() / max_log);
        let cor = cores[i % cores.len()];
        s.push_str(&format!(
            "<rect x=\"230\" y=\"{y}\" width=\"{largura:.2}\" height=\"52\" rx=\"12\" fill=\"{cor}\"/>\n"
        ));
        s.push_str(&format!(
            "<text x=\"218\" y=\"{}\" fill=\"#ecfdf5\" font-size=\"16\" font-weight=\"700\" text-anchor=\"end\">{} </text>\n",
            y + 32,
            nivel.nome
        ));
        s.push_str(&format!(
            "<text x=\"{:.2}\" y=\"{}\" fill=\"#bbf7d0\" font-size=\"15\">{} unidades</text>\n",
            242.0 + largura,
            y + 32,
            formatar(nivel.energia, if nivel.energia < 10.0 { 2 } else { 0 })
        ));
        y += 72;
    }
    s.push_str(&format!(
        "<text x=\"60\" y=\"{}\" fill=\"#86c79a\" font-size=\"14\">capim → gafanhoto → sapo → cobra: o resto da energia vira calor, movimento e fezes.</text>\n",
        y + 26
    ));
    s.push_str("</svg>\n");
    s
}
