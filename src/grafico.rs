//! Gráfico SVG determinístico: atividade de cada neurônio ao longo
//! dos passos da demo (linhas) sobre o fundo de uma lâmina corada.

use crate::rede::{resultado_demo, Resultado};

const CORES: [&str; 6] = ["#7b1e3b", "#b03a5b", "#d97742", "#2e6f6a", "#8a5a2b", "#33415c"];

pub fn grafico_svg() -> String {
    grafico_de(&resultado_demo())
}

pub fn grafico_de(r: &Resultado) -> String {
    let (l, a) = (920.0, 540.0);
    let (x0, x1, y0, y1) = (80.0, 700.0, 90.0, 450.0);
    let passos = r.atividade.len().max(2) as f64;
    let px = |i: usize| x0 + (i as f64) / (passos - 1.0) * (x1 - x0);
    // atividade em [-1, 1] -> tela invertida
    let py = |v: f64| y0 + (1.0 - (v + 1.0) / 2.0) * (y1 - y0);

    let mut s = String::new();
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{:.0}\" height=\"{:.0}\" viewBox=\"0 0 {:.0} {:.0}\">\n",
        l, a, l, a
    ));
    s.push_str("<rect width=\"920\" height=\"540\" fill=\"#f3e9dc\"/>\n");
    // lâmina de vidro com etiqueta
    s.push_str("<rect x=\"18\" y=\"18\" width=\"884\" height=\"504\" rx=\"10\" fill=\"#fdf6ea\" stroke=\"#b9a888\" stroke-width=\"2\"/>\n");
    s.push_str("<rect x=\"18\" y=\"18\" width=\"150\" height=\"504\" fill=\"#e8dcc4\"/>\n");
    s.push_str("<text x=\"93\" y=\"270\" font-family=\"Georgia,serif\" font-size=\"19\" fill=\"#5b4a2f\" text-anchor=\"middle\" transform=\"rotate(-90 93 270)\">ARA 963 · lâmina nº 963</text>\n");
    s.push_str("<text x=\"520\" y=\"52\" font-family=\"Georgia,serif\" font-size=\"24\" fill=\"#3d2c1e\" text-anchor=\"middle\">Atividade da rede de brinquedo (simulação rotulada)</text>\n");
    s.push_str(&format!(
        "<text x=\"520\" y=\"76\" font-family=\"Georgia,serif\" font-style=\"italic\" font-size=\"14\" fill=\"#7a6448\" text-anchor=\"middle\">tanh por passo · eta={:.2} · disparo acima de 0,50</text>\n",
        r.eta
    ));
    // grade e limiar de disparo
    for v in [-1.0, -0.5, 0.0, 0.5, 1.0] {
        let y = py(v);
        let (cor, dash) = if v == 0.5 { ("#b03a5b", " stroke-dasharray=\"6 4\"") } else { ("#ddd0b8", "") };
        s.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"1\"{}/>\n",
            x0, y, x1, y, cor, dash
        ));
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"12\" fill=\"#7a6448\" text-anchor=\"end\">{:.1}</text>\n",
            x0 - 8.0,
            y + 4.0,
            v
        ));
    }
    for i in 0..r.atividade.len() {
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"12\" fill=\"#7a6448\" text-anchor=\"middle\">{}</text>\n",
            px(i),
            y1 + 22.0,
            i + 1
        ));
    }
    s.push_str(&format!(
        "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"Georgia,serif\" font-size=\"13\" fill=\"#5b4a2f\" text-anchor=\"middle\">passo</text>\n",
        (x0 + x1) / 2.0,
        y1 + 44.0
    ));
    // linhas por neurônio
    for (n, nome) in r.nomes.iter().enumerate() {
        let cor = CORES[n % CORES.len()];
        let pontos: Vec<String> = r
            .atividade
            .iter()
            .enumerate()
            .map(|(i, passo)| format!("{:.1},{:.1}", px(i), py(passo[n])))
            .collect();
        s.push_str(&format!(
            "<polyline points=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"2.6\"/>\n",
            pontos.join(" "),
            cor
        ));
        for (i, passo) in r.atividade.iter().enumerate() {
            let raio = if passo[n] > 0.5 { 5.0 } else { 3.0 };
            s.push_str(&format!(
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{}\"/>\n",
                px(i),
                py(passo[n]),
                raio,
                cor
            ));
        }
        let ly = 120.0 + n as f64 * 34.0;
        s.push_str(&format!(
            "<line x1=\"722\" y1=\"{:.1}\" x2=\"752\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"3\"/>\n",
            ly, ly, cor
        ));
        s.push_str(&format!(
            "<text x=\"760\" y=\"{:.1}\" font-family=\"Georgia,serif\" font-size=\"15\" fill=\"#3d2c1e\">{} ({} disparos)</text>\n",
            ly + 5.0,
            nome,
            r.disparos[n]
        ));
    }
    s.push_str("<text x=\"520\" y=\"522\" font-family=\"monospace\" font-size=\"11\" fill=\"#97835f\" text-anchor=\"middle\">modelo didático determinístico · não é um cérebro · 127.0.0.1:9630</text>\n");
    s.push_str("</svg>\n");
    s
}
