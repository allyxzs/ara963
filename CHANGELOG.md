# Changelog — ARA 963 · Neurociência Computacional

## 1.0.0 — 2026-12-16

- Primeira versão: rede neural de brinquedo local em Rust (só stdlib,
  sem crates externas), família 9xx Inteligência & Pesquisa.
- 6 neurônios fictícios e 10 sinapses; ativação tanh e plasticidade
  de Hebb simulada e rotulada (η ajustável, decaimento, teto [−1, 1]).
- CLI: `demo` determinística, `simular arquivo.json`, `grafico`,
  `serve`, `--version`/`--help`.
- Lâmina de microscópio interativa em `127.0.0.1:9630`: etiqueta de
  papel, lamínula com neurônios corados à Golgi, controle de η e
  registro de atividade em fita pautada.
- API JSON local: `/api/health`, `/api/demo`, `POST /api/simular`.
- `assets/grafico.svg` gerado pelo próprio código e conferido byte a
  byte no CI; `demo.gif`/`print.png` com PIL a partir da demo real.
- Simulação rotulada: não é um cérebro, não usa dados reais, não
  diagnostica nem trata nada.
