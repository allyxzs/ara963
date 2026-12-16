//! CLI do ARA 963 · Neurociência Computacional: demo, simular,
//! grafico, serve, --version/--help.

use std::process::ExitCode;

use ara963::grafico::grafico_svg;
use ara963::rede::{relatorio, resultado_demo, simular_json};
use ara963::web::{servir, PORTA_PADRAO};

const VERSAO: &str = "ara963 1.0.0";

const AJUDA: &str = "\
ARA 963 · Neurociência Computacional — lâmina de microscópio
Rede neural de brinquedo (6 neurônios, 10 sinapses) com plasticidade
de Hebb simulada e rotulada: quem dispara junto, liga-se junto.
Não é um cérebro, não usa dados reais, nada sai da máquina.

Uso:
  ara963 demo                    simulação da demo (estímulos fictícios fixos)
  ara963 simular arquivo.json    simula os estímulos do arquivo (JSON)
  ara963 grafico [saida.svg]     atividade da demo em SVG (padrão: stdout)
  ara963 serve [porta]           lâmina interativa em http://127.0.0.1:9630/
  ara963 --version               versão
  ara963 --help                  esta ajuda

Formato do arquivo (veja exemplo/rede.json):
  {\"eta\": 0.12, \"estimulos\": [[0.9,0,0,0,0.2,0], [0,0,0,0.2,0,0.4]]}
  Um vetor por passo, um valor em [-1, 1] por neurônio, na ordem:
  Retina, V1, V2, Hipocampo, Amígdala, Pré-frontal.

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e não há
rede, contas nem telemetria. Sem crates externas — só a stdlib.";

fn erro(msg: &str) -> ExitCode {
    eprintln!("erro: {}", msg);
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto = if args.is_empty() { &[][..] } else { &args[1..] };

    match comando {
        "--help" | "-h" | "help" | "ajuda" => {
            println!("{}", AJUDA);
            ExitCode::SUCCESS
        }
        "--version" | "-V" | "version" => {
            println!("{}", VERSAO);
            ExitCode::SUCCESS
        }
        "demo" => {
            print!("{}", relatorio(&resultado_demo()));
            ExitCode::SUCCESS
        }
        "simular" => {
            let Some(caminho) = resto.first() else {
                return erro("uso: ara963 simular arquivo.json");
            };
            let texto = match std::fs::read_to_string(caminho) {
                Ok(t) => t,
                Err(e) => return erro(&format!("não consegui ler '{}': {}", caminho, e)),
            };
            match simular_json(&texto) {
                Ok(r) => {
                    print!("{}", relatorio(&r));
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&e),
            }
        }
        "grafico" => {
            let svg = grafico_svg();
            match resto.first() {
                Some(caminho) => match std::fs::write(caminho, &svg) {
                    Ok(()) => {
                        println!("gráfico escrito em {}", caminho);
                        ExitCode::SUCCESS
                    }
                    Err(e) => erro(&format!("não consegui escrever '{}': {}", caminho, e)),
                },
                None => {
                    print!("{}", svg);
                    ExitCode::SUCCESS
                }
            }
        }
        "serve" => {
            let porta = match resto.first() {
                None => PORTA_PADRAO,
                Some(v) => match v.parse::<u16>() {
                    Ok(p) => p,
                    Err(_) => return erro(&format!("porta inválida: '{}'", v)),
                },
            };
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => erro(&format!("não consegui subir o servidor: {}", e)),
            }
        }
        outro => erro(&format!("comando desconhecido: '{}' (tente --help)", outro)),
    }
}
