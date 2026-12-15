//! Gráfico SVG gerado pelo próprio agente: umidade estimada por planta.

use crate::nucleo::{demo, Analise};

pub fn grafico_svg(analise: Option<&Analise>) -> String {
    let padrao;
    let a = match analise {
        Some(a) => a,
        None => {
            padrao = demo();
            &padrao
        }
    };
    let mut plantas: Vec<_> = a.plantas.iter().collect();
    plantas.sort_by_key(|p| p.umidade_pct);
    let altura = 90 + 44 * plantas.len();
    let mut s = String::new();
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"{altura}\" viewBox=\"0 0 820 {altura}\" font-family=\"Georgia, serif\">\n"
    ));
    s.push_str(&format!("<rect width=\"820\" height=\"{altura}\" fill=\"#f3e9d2\"/>\n"));
    s.push_str("<text x=\"30\" y=\"42\" font-size=\"24\" fill=\"#3d2c17\">ARA 532 · Jardinagem — umidade do solo</text>\n");
    s.push_str(&format!(
        "<text x=\"30\" y=\"66\" font-size=\"14\" fill=\"#7a5c3e\">canteiro em {} · {} · regue quem estiver abaixo de 35%</text>\n",
        a.data, a.estacao
    ));
    // linha dos 35%
    let x35 = 300 + 420 * 35 / 100;
    s.push_str(&format!(
        "<line x1=\"{x35}\" y1=\"80\" x2=\"{x35}\" y2=\"{}\" stroke=\"#b3402e\" stroke-width=\"2\" stroke-dasharray=\"5 4\"/>\n",
        altura - 14
    ));
    for (i, p) in plantas.iter().enumerate() {
        let y = 96 + i * 44;
        let comp = (420 * p.umidade_pct / 100).max(3);
        let cor = if p.umidade_pct < 35 {
            "#b3402e"
        } else if p.umidade_pct < 55 {
            "#d9932c"
        } else {
            "#4d7c4d"
        };
        s.push_str(&format!(
            "<text x=\"30\" y=\"{}\" font-size=\"15\" fill=\"#3d2c17\">{} · {}</text>\n",
            y + 16,
            p.planta.canteiro,
            p.planta.nome
        ));
        s.push_str(&format!(
            "<rect x=\"300\" y=\"{y}\" width=\"{comp}\" height=\"20\" rx=\"4\" fill=\"{cor}\"/>\n"
        ));
        s.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" font-size=\"14\" fill=\"#3d2c17\">{}%</text>\n",
            308 + comp,
            y + 16,
            p.umidade_pct
        ));
    }
    s.push_str("</svg>\n");
    s
}
