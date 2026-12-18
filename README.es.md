# ara1995 · Food Origins Timeline

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Traza cómo el tomate, la papa, el café y cinco alimentos más viajaron por el mundo.**

## Qué hace

Elige un alimento (tomate, papa, café, cacao, trigo, chile, maíz, té) y un año de enfoque: el agente muestra su origen, la fecha aproximada de domesticación, los años de historia, el viaje completo de paradas, cuántas ya habían ocurrido en el año de enfoque y qué vino después.

## Demo (determinista, sin conexión)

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

Gráfico generado por la propia herramienta (`./bin/ara1995 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```bash
./bin/ara1995 serve        # http://127.0.0.1:19950
./bin/ara1995 --version
make check
```

Luego abre la dirección impresa (solo 127.0.0.1). La interfaz es trilingüe: inglés por defecto, con selector PT/ES y preferencia guardada.

## API local

| Endpoint | Descripción |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1995","porta":19950}` |
| `GET /api/demo` | resultado determinista de la demo |
| `POST /api/timeline` | cálculo principal, cuerpo JSON como `exemplo/timeline.json` |

## Pruebas

```bash
make check
```

Las pruebas cubren los cálculos del núcleo, la validación, el determinismo del gráfico, la página trilingüe (mismas claves i18n en EN/PT/ES) y los tres README.

## Privacidad

Local-first: escucha solo en 127.0.0.1, cero dependencias, sin CDN, sin telemetría, sin red externa.

## Límites honestos

Las fechas son consenso académico aproximado: la domesticación fue un proceso gradual y las paradas simplifican siglos de comercio, migración y adaptación en alfileres únicos. Es una línea de tiempo narrativa, no sustituye la historiografía de la alimentación.

## Licencia

MIT © 2026 allyxzs. Parte de la familia ARA (19xx — Comida, Sabor y Orígenes).
