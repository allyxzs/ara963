# ARA 963 · Neurociência Computacional

![Demonstração do ARA 963: neurônios corados disparando sob a lamínula](assets/demo.gif)

![Logo do ARA 963](assets/logo.svg)

> **Cérebro modelado, simulado e compreendido — numa lâmina de microscópio.**
> Uma rede neural de brinquedo com plasticidade de Hebb que você estimula,
> observa disparar e vê aprender, tudo nesta máquina.

Família **9xx Inteligência & Pesquisa** dos agentes ARA: local, privado,
sem nuvem, sem contas, sem telemetria. Rust com **só a biblioteca padrão**
— nenhuma crate externa.

> ⚠️ **Simulação rotulada:** rede de brinquedo com 6 neurônios e regra de
> Hebb didática. Não é um cérebro, não usa dados reais de ninguém e não
> diagnostica nem trata nada.

## O que ele faz

- **Rede de brinquedo** com 6 neurônios fictícios (Retina, V1, V2,
  Hipocampo, Amígdala, Pré-frontal) e 10 sinapses com peso.
- **Atividade passo a passo**: cada neurônio soma o estímulo externo com
  as entradas sinápticas e responde com `tanh`; acima de 0,50, "dispara".
- **Plasticidade de Hebb simulada**: depois de cada passo,
  `Δw = η · pré · pós` com decaimento leve e teto em [−1, 1] — quem
  dispara junto, liga-se junto. O η (taxa de aprendizagem) é ajustável.
- **Seus próprios estímulos** em JSON: um vetor por passo, um valor em
  [−1, 1] por neurônio.
- **Gráfico SVG** da atividade gerado pelo próprio código,
  determinístico byte a byte.

## Exemplo conferido (saída real da demo)

```console
$ ./bin/ara963 demo
ARA 963 · Neurociência Computacional — lâmina de microscópio
SIMULAÇÃO ROTULADA: rede de brinquedo com 6 neurônios e regra de Hebb didática. Não é um cérebro, não usa dados reais e não diagnostica nem trata nada.

rede: 6 neurônios · 10 sinapses · 8 passos · eta=0.12
atividade por passo (tanh, disparo > 0,50 marcado com *):
  passo        Retina          V1          V2   Hipocampo    Amígdala Pré-frontal
      1        0.716*      0.000       0.000       0.000       0.197       0.000
      2        0.716*      0.585*      0.000       0.039       0.291       0.069
      3        0.664*      0.666*      0.454       0.162       0.291       0.214
      4        0.000       0.531*      0.458       0.556*      0.141       0.514*
      5        0.716*      0.000       0.458       0.538*      0.332       0.283
      6        0.716*      0.624*      0.169       0.533*      0.424       0.433
      7       -0.537       0.583*      0.503*      0.451      -0.141       0.616*
      8        0.716*     -0.271       0.612*      0.722*      0.435       0.357

disparos: Retina=6 V1=5 V2=2 Hipocampo=4 Amígdala=0 Pré-frontal=2
sinapses (Hebb: quem dispara junto, liga-se junto):
  peso: Retina -> V1 = 0.862 (inicial 0.800, delta +0.062)
  peso: V2 -> Hipocampo = 0.591 (inicial 0.450, delta +0.141)
  ...
maior fortalecimento: V2 -> Hipocampo (+0.141)
```

Repare no passo 4: o estímulo some, mas a rede continua respondendo —
é a atividade reverberando pelas sinapses que Hebb fortaleceu.

## A lâmina interativa

![Print da lâmina de microscópio com neurônios corados e barras de disparos](assets/print.png)

```console
$ ./bin/ara963 serve
ARA 963 · Neurociência Computacional — lâmina em http://127.0.0.1:9630/ (Ctrl+C para fechar)
```

Etiqueta de papel à esquerda, lamínula redonda com neurônios corados à
Golgi (soma e dendritos em vinho sobre fundo rosado), controle deslizante
de η e o registro de atividade em fita pautada. Quem disparou no último
passo acende; a espessura de cada ligação mostra o peso final da sinapse.

![Gráfico de atividade por neurônio ao longo dos passos](assets/grafico.svg)

## Como rodar

Pré-requisito: Rust (`cargo`) instalado. Nenhuma crate é baixada.

```console
./bin/ara963 demo                      # simulação da demo (estímulos fictícios fixos)
./bin/ara963 simular exemplo/rede.json # seus estímulos em JSON
./bin/ara963 grafico assets/grafico.svg
./bin/ara963 serve                     # http://127.0.0.1:9630
./bin/ara963 --version
```

Formato do arquivo de estímulos (veja `exemplo/rede.json`):

```json
{"eta": 0.12, "estimulos": [[0.9,0,0,0,0.2,0], [0,0,0,0.2,0,0.4]]}
```

Um vetor por passo (até 200), na ordem Retina, V1, V2, Hipocampo,
Amígdala, Pré-frontal.

Com `make`: `make test`, `make demo`, `make grafico`, `make serve`,
`make assets` (regenera print/GIF com PIL a partir da demo real) e
`make check` (testes + demo + gráfico conferido byte a byte).

## API JSON local

| Rota | Método | O que devolve |
| --- | --- | --- |
| `/api/health` | GET | `{"ok":true,"agente":"ara963","porta":9630,...}` |
| `/api/demo` | GET | resultado completo da demo (atividade, disparos, pesos) |
| `/api/simular` | POST | `{"eta":0.12,"estimulos":[[...]]}` → mesmo formato da demo |

## Testes

11 testes de integração (`cargo test`): regra de Hebb (fortalece,
enfraquece, respeita o teto), demo determinística, via visual aprendendo,
η = 0 só com decaimento, entradas inválidas recusadas, JSON de entrada e
saída, gráfico determinístico e todas as rotas do servidor.

## Privacidade

Tudo roda em `127.0.0.1:9630`, sem rede externa, sem CDN, sem fontes
externas e sem telemetria. Os estímulos que você simular não saem da
máquina — e nenhum dado real de cérebro entra nela.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
