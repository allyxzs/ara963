//! Núcleo: rede neural de brinquedo com plasticidade de Hebb.
//!
//! Cada neurônio soma o estímulo externo com as entradas sinápticas
//! (peso × atividade anterior do pré-sináptico) e responde com tanh.
//! Depois de cada passo, cada sinapse é atualizada pela regra de Hebb
//! com decaimento leve e teto: Δw = η · pré · pós, w ← clamp(w·0,995
//! + Δw, −1, 1). Simulação rotulada: números didáticos, sem qualquer
//! pretensão de reproduzir um cérebro de verdade.

pub const AVISO: &str = "SIMULAÇÃO ROTULADA: rede de brinquedo com 6 neurônios e regra de Hebb \
didática. Não é um cérebro, não usa dados reais e não diagnostica nem trata nada.";

#[derive(Debug, Clone)]
pub struct Sinapse {
    pub de: usize,
    pub para: usize,
    pub peso: f64,
}

#[derive(Debug, Clone)]
pub struct Rede {
    pub nomes: Vec<String>,
    pub sinapses: Vec<Sinapse>,
}

#[derive(Debug, Clone)]
pub struct PesoFinal {
    pub de: String,
    pub para: String,
    pub inicial: f64,
    pub final_: f64,
}

#[derive(Debug, Clone)]
pub struct Resultado {
    pub nomes: Vec<String>,
    pub eta: f64,
    pub estimulos: Vec<Vec<f64>>,
    /// atividade[passo][neurônio], em (−1, 1).
    pub atividade: Vec<Vec<f64>>,
    /// Quantas vezes cada neurônio passou de 0,5 (\"disparou\").
    pub disparos: Vec<usize>,
    pub pesos: Vec<PesoFinal>,
    pub aviso: &'static str,
}

/// Um passo da regra de Hebb com decaimento e teto em [−1, 1].
pub fn hebb(peso: f64, pre: f64, pos: f64, eta: f64) -> f64 {
    (peso * 0.995 + eta * pre * pos).clamp(-1.0, 1.0)
}

impl Rede {
    /// Rede da demo: via visual simplificada + memória e emoção,
    /// tudo fictício e fixo (determinístico byte a byte).
    pub fn demo() -> Rede {
        let nomes = ["Retina", "V1", "V2", "Hipocampo", "Amígdala", "Pré-frontal"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let ligacoes: [(usize, usize, f64); 10] = [
            (0, 1, 0.80),
            (1, 2, 0.65),
            (2, 3, 0.45),
            (2, 4, 0.30),
            (3, 5, 0.40),
            (4, 5, 0.35),
            (5, 2, 0.20),
            (5, 3, 0.25),
            (1, 3, 0.15),
            (4, 3, 0.20),
        ];
        Rede {
            nomes,
            sinapses: ligacoes
                .iter()
                .map(|&(de, para, peso)| Sinapse { de, para, peso })
                .collect(),
        }
    }

    pub fn simular(&self, estimulos: &[Vec<f64>], eta: f64) -> Result<Resultado, String> {
        if !(0.0..=1.0).contains(&eta) {
            return Err(format!("eta deve estar entre 0 e 1 (veio {})", eta));
        }
        if estimulos.is_empty() {
            return Err("informe ao menos um passo de estímulo".to_string());
        }
        if estimulos.len() > 200 {
            return Err("no máximo 200 passos por simulação".to_string());
        }
        let n = self.nomes.len();
        for (i, passo) in estimulos.iter().enumerate() {
            if passo.len() != n {
                return Err(format!(
                    "passo {} tem {} valores; a rede tem {} neurônios",
                    i + 1,
                    passo.len(),
                    n
                ));
            }
            if passo.iter().any(|v| !(-1.0..=1.0).contains(v)) {
                return Err(format!("passo {} tem estímulo fora de [-1, 1]", i + 1));
            }
        }

        let iniciais: Vec<f64> = self.sinapses.iter().map(|s| s.peso).collect();
        let mut pesos = iniciais.clone();
        let mut anterior = vec![0.0; n];
        let mut atividade: Vec<Vec<f64>> = Vec::new();
        let mut disparos = vec![0usize; n];

        for estimulo in estimulos {
            let mut entrada = estimulo.clone();
            for (k, s) in self.sinapses.iter().enumerate() {
                entrada[s.para] += pesos[k] * anterior[s.de];
            }
            let atual: Vec<f64> = entrada.iter().map(|v| v.tanh()).collect();
            for (i, v) in atual.iter().enumerate() {
                if *v > 0.5 {
                    disparos[i] += 1;
                }
            }
            // Hebb: pré e pós ativos juntos fortalecem a sinapse.
            for (k, s) in self.sinapses.iter().enumerate() {
                pesos[k] = hebb(pesos[k], atual[s.de], atual[s.para], eta);
            }
            anterior = atual.clone();
            atividade.push(atual);
        }

        let pesos_finais = self
            .sinapses
            .iter()
            .enumerate()
            .map(|(k, s)| PesoFinal {
                de: self.nomes[s.de].clone(),
                para: self.nomes[s.para].clone(),
                inicial: iniciais[k],
                final_: pesos[k],
            })
            .collect();

        Ok(Resultado {
            nomes: self.nomes.clone(),
            eta,
            estimulos: estimulos.to_vec(),
            atividade,
            disparos,
            pesos: pesos_finais,
            aviso: AVISO,
        })
    }
}

/// Estímulos fixos da demo: um \"rosto\" fictício aparece (Retina forte),
/// some, volta — e a via visual aprende a responder junta.
pub fn estimulos_demo() -> Vec<Vec<f64>> {
    vec![
        vec![0.9, 0.0, 0.0, 0.0, 0.2, 0.0],
        vec![0.9, 0.1, 0.0, 0.0, 0.3, 0.0],
        vec![0.8, 0.2, 0.1, 0.0, 0.3, 0.1],
        vec![0.0, 0.0, 0.0, 0.2, 0.0, 0.4],
        vec![0.9, 0.0, 0.0, 0.1, 0.2, 0.0],
        vec![0.9, 0.1, 0.1, 0.2, 0.3, 0.1],
        vec![-0.6, 0.0, 0.0, 0.0, -0.2, 0.3],
        vec![0.9, 0.2, 0.1, 0.3, 0.3, 0.2],
    ]
}

pub const ETA_DEMO: f64 = 0.12;

pub fn resultado_demo() -> Resultado {
    Rede::demo()
        .simular(&estimulos_demo(), ETA_DEMO)
        .expect("demo é válida")
}

pub fn relatorio(r: &Resultado) -> String {
    let mut s = String::new();
    s.push_str("ARA 963 · Neurociência Computacional — lâmina de microscópio\n");
    s.push_str(&format!("{}\n\n", r.aviso));
    s.push_str(&format!(
        "rede: {} neurônios · {} sinapses · {} passos · eta={:.2}\n",
        r.nomes.len(),
        r.pesos.len(),
        r.atividade.len(),
        r.eta
    ));
    s.push_str("atividade por passo (tanh, disparo > 0,50 marcado com *):\n");
    s.push_str(&format!("  passo  {}\n", r.nomes.iter().map(|n| format!("{:>12}", n)).collect::<Vec<_>>().join("")));
    for (i, passo) in r.atividade.iter().enumerate() {
        let celulas: Vec<String> = passo
            .iter()
            .map(|v| format!("{:>11.3}{}", v, if *v > 0.5 { "*" } else { " " }))
            .collect();
        s.push_str(&format!("  {:>5}  {}\n", i + 1, celulas.join("")));
    }
    let disparos: Vec<String> = r
        .nomes
        .iter()
        .zip(&r.disparos)
        .map(|(n, d)| format!("{}={}", n, d))
        .collect();
    s.push_str(&format!("\ndisparos: {}\n", disparos.join(" ")));
    s.push_str("sinapses (Hebb: quem dispara junto, liga-se junto):\n");
    for p in &r.pesos {
        s.push_str(&format!(
            "  peso: {} -> {} = {:.3} (inicial {:.3}, delta {:+.3})\n",
            p.de,
            p.para,
            p.final_,
            p.inicial,
            p.final_ - p.inicial
        ));
    }
    let mais_forte = r
        .pesos
        .iter()
        .max_by(|a, b| (a.final_ - a.inicial).partial_cmp(&(b.final_ - b.inicial)).unwrap());
    if let Some(p) = mais_forte {
        s.push_str(&format!(
            "maior fortalecimento: {} -> {} ({:+.3})\n",
            p.de,
            p.para,
            p.final_ - p.inicial
        ));
    }
    s
}

// ---- JSON mínimo (só stdlib): leitura da entrada e escrita da saída ----

pub fn escapar(texto: &str) -> String {
    let mut out = String::with_capacity(texto.len());
    for c in texto.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn lista_numeros(valores: &[f64]) -> String {
    valores
        .iter()
        .map(|v| format!("{:.4}", v))
        .collect::<Vec<_>>()
        .join(",")
}

pub fn resultado_json(r: &Resultado) -> String {
    let nomes = r
        .nomes
        .iter()
        .map(|n| format!("\"{}\"", escapar(n)))
        .collect::<Vec<_>>()
        .join(",");
    let estimulos = r
        .estimulos
        .iter()
        .map(|p| format!("[{}]", lista_numeros(p)))
        .collect::<Vec<_>>()
        .join(",");
    let atividade = r
        .atividade
        .iter()
        .map(|p| format!("[{}]", lista_numeros(p)))
        .collect::<Vec<_>>()
        .join(",");
    let disparos = r
        .disparos
        .iter()
        .map(|d| d.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let pesos = r
        .pesos
        .iter()
        .map(|p| {
            format!(
                "{{\"de\":\"{}\",\"para\":\"{}\",\"inicial\":{:.4},\"final\":{:.4}}}",
                escapar(&p.de),
                escapar(&p.para),
                p.inicial,
                p.final_
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"agente\":\"ara963\",\"simulacao\":true,\"aviso\":\"{}\",\"eta\":{:.4},\
         \"neuronios\":[{}],\"estimulos\":[{}],\"atividade\":[{}],\"disparos\":[{}],\"pesos\":[{}]}}",
        escapar(r.aviso),
        r.eta,
        nomes,
        estimulos,
        atividade,
        disparos,
        pesos
    )
}

/// Extrai `"eta": 0.12` de um JSON simples (sem biblioteca externa).
pub fn extrair_eta(texto: &str) -> Option<f64> {
    let pos = texto.find("\"eta\"")?;
    let resto = &texto[pos + 5..];
    let inicio = resto.find(|c: char| c == '-' || c.is_ascii_digit())?;
    let fim = resto[inicio..]
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+'))
        .map(|i| inicio + i)
        .unwrap_or(resto.len());
    resto[inicio..fim].parse().ok()
}

/// Extrai `"estimulos": [[...],[...]]` (arrays de números aninhados).
pub fn extrair_estimulos(texto: &str) -> Result<Vec<Vec<f64>>, String> {
    let pos = texto
        .find("\"estimulos\"")
        .ok_or("campo 'estimulos' não encontrado")?;
    let resto = &texto[pos..];
    let abertura = resto.find('[').ok_or("estimulos deve ser uma lista de listas")?;
    let chars: Vec<char> = resto[abertura..].chars().collect();
    let mut passos: Vec<Vec<f64>> = Vec::new();
    let mut atual: Option<Vec<f64>> = None;
    let mut profundidade = 0usize;
    let mut i = 0usize;
    while i < chars.len() {
        match chars[i] {
            '[' => {
                profundidade += 1;
                if profundidade == 2 {
                    atual = Some(Vec::new());
                }
                i += 1;
            }
            ']' => {
                if profundidade == 2 {
                    if let Some(p) = atual.take() {
                        passos.push(p);
                    }
                }
                profundidade = profundidade.saturating_sub(1);
                i += 1;
                if profundidade == 0 {
                    break;
                }
            }
            c if c == '-' || c.is_ascii_digit() => {
                let inicio = i;
                while i < chars.len()
                    && (chars[i].is_ascii_digit()
                        || matches!(chars[i], '.' | '-' | '+' | 'e' | 'E'))
                {
                    i += 1;
                }
                let numero: String = chars[inicio..i].iter().collect();
                let valor: f64 = numero
                    .parse()
                    .map_err(|_| format!("número inválido em estimulos: '{}'", numero))?;
                match &mut atual {
                    Some(p) => p.push(valor),
                    None => return Err("estimulos deve ser lista de listas".to_string()),
                }
            }
            _ => i += 1,
        }
    }
    if passos.is_empty() {
        return Err("estimulos vazio".to_string());
    }
    Ok(passos)
}

/// Lê a entrada completa (arquivo ou POST) e simula na rede da demo.
pub fn simular_json(texto: &str) -> Result<Resultado, String> {
    let eta = extrair_eta(texto).unwrap_or(ETA_DEMO);
    let estimulos = extrair_estimulos(texto)?;
    Rede::demo().simular(&estimulos, eta)
}
