# ara1995 · Food Origins Timeline

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Trace como tomate, batata, café e outros cinco alimentos viajaram o mundo.**

## O que faz

Escolha um alimento (tomate, batata, café, cacau, trigo, pimenta, milho, chá) e um ano de foco: o agente mostra a origem, a data aproximada de domesticação, os anos de história, a viagem completa de paradas, quantas já tinham acontecido no ano de foco e o que veio depois.

## Demo (determinística, offline)

```bash
./bin/ara1995 demo
./bin/ara1995 timeline exemplo/timeline.json
```

```json
{
  "food": "tomato",
  "origin": "western South America, domesticated in Mexico",
  "domesticated": "c. 500 BCE",
  "years_of_history": 2526,
  "journey": "Spain (c. 1520) → described in Italy (c. 1544) → northern Europe, mostly ornamental (c. 1600) → widely eaten in North America (c. 1820) → Naples pizza era (c. 1889)",
  "stops_total": 5,
  "stops_by_focus": 3,
  "next_stop": "widely eaten in North America (c. 1820)",
  "warnings": [
    "approx_dates",
    "global_today"
  ]
}
```

![Screenshot](assets/print.png)

Gráfico gerado pela própria ferramenta (`./bin/ara1995 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Como rodar

```bash
./bin/ara1995 serve        # http://127.0.0.1:19950
./bin/ara1995 --version
make check
```

Depois abra o endereço impresso (só 127.0.0.1). A interface é trilíngue: inglês padrão, com seletor PT/ES e preferência salva.

## API local

| Endpoint | Descrição |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1995","porta":19950}` |
| `GET /api/demo` | resultado determinístico da demo |
| `POST /api/timeline` | cálculo principal, corpo JSON como `exemplo/timeline.json` |

## Testes

```bash
make check
```

Os testes cobrem os cálculos do núcleo, validação, determinismo do gráfico, a página trilíngue (mesmas chaves i18n em EN/PT/ES) e os três READMEs.

## Privacidade

Local-first: escuta só em 127.0.0.1, zero dependências, sem CDN, sem telemetria, sem rede externa.

## Limites honestos

As datas são consenso acadêmico aproximado: a domesticação foi um processo gradual e as paradas simplificam séculos de comércio, migração e adaptação em alfinetes únicos. É uma linha do tempo narrativa, não substitui a historiografia da alimentação.

## Licença

MIT © 2026 allyxzs. Parte da família ARA (19xx — Comida, Sabor & Origens).
