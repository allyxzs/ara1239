# ARA 1239 · Simulador de Mantenimiento

[English](README.md) · [Português](README.pt-BR.md) · **Español**

![ARA 1239 Simulador de Mantenimiento demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1239 logo" width="96" align="left">

**Simulador coral oscuro de escenarios de mantenimiento: fallas esperadas, paradas y costo anual con o sin preventivo, más sensibilidad — privado y sin conexión.**

<br clear="left">

![Página trilingüe](assets/print.png)

## Qué hace

- **Costo anual esperado** con preventivo vs base, incluyendo paradas y reparaciones.
- **Banda de sensibilidad** — costo si las fallas son 20% menores o mayores, para que una sola suposición no decida.
- **UI coral oscura de escenarios** — franjas de comparación, número grande de ahorro e interfaz trilingüe (EN por defecto, PT, ES).

![Gráfico generado por el agente](assets/grafico.svg)

## Ejemplo real (demo determinista)

```console
$ ./bin/ara1239 demo
ARA 1239 · Maintenance Simulator — demo (fictional scenarios, 2026-12-17)
Scenarios: 5 · Best savings: $23010/yr · Downtime: 98.3h/yr · Adopt preventive: 3
  Press P-01   expected $    35190  baseline $    58200  savings $    23010  downtime  21.6h  avail 99.75%  band $29952–$40428  adopt
  Oven O-03    expected $    30100  baseline $    42000  savings $    11900  downtime  27.5h  avail 99.69%  band $25480–$34720  adopt
  Pump B-04    expected $    10800  baseline $    15600  savings $     4800  downtime  12.0h  avail 99.86%  band $9240–$12360  adopt
  Mixer M-06   expected $    10500  baseline $    10500  savings $        0  downtime  12.0h  avail 99.86%  band $9240–$11760  marginal
  Crane C-05   expected $    37940  baseline $    34200  savings $    -3740  downtime  25.2h  avail 99.71%  band $33152–$42728  skip
```

## Entrada

`scenarios[]` con `name`, `failuresPerYear`, `downtimeHours`, `costPerDowntimeHour`, `repairCostPerFailure`, `preventiveCostPerYear`, `preventiveReductionPct`.

```console
$ ./bin/ara1239 simulate exemplo/scenarios.json
$ ./bin/ara1239 simulate exemplo/scenarios.json --json
```

## Cómo ejecutarlo

Requiere Rust (cargo). Cero dependencias, solo biblioteca estándar.

```console
$ make check
$ ./bin/ara1239 serve
```

Luego abre http://127.0.0.1:12390 — inglés por defecto, selector EN/PT/ES, preferencia guardada en `localStorage`.

## API (solo local)

- `GET /api/health` → `{"ok":true,"agente":"ara1239","porta":12390}`
- `GET /api/demo` → demo input + result
- `POST /api/simulate` → JSON input as above, returns `{summary, items}`

## Pruebas

```console
$ make check
```

Tests cover the core math/rules, the API, deterministic chart output, and
the trilingual contract: EN/PT/ES dictionaries share the exact same keys,
the selector defaults to English and persists in `localStorage`, and the
three READMEs link to each other.

## Privacidad

Todo corre en tu máquina, solo en `127.0.0.1:12390`: sin cuenta, sin telemetría, sin red externa, sin CDN. Tu entrada nunca sale del ordenador.

## Límites honestos

Límites honestos: aritmética de valor esperado sobre supuestos que aportas — las fallas reales son aleatorias y los costos varían. No es asesoramiento financiero y no sustituye la ingeniería de confiabilidad ni el análisis de seguridad.

## Licencia

MIT © 2026 allyxzs. Parte de la familia ARA (12xx — Trabajo, Negocios & Producción).
