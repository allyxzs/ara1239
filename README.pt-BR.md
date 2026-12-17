# ARA 1239 · Simulador de Manutenção

[English](README.md) · **Português** · [Español](README.es.md)

![ARA 1239 Simulador de Manutenção demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1239 logo" width="96" align="left">

**Simulador coral escuro de cenários de manutenção: falhas esperadas, paradas e custo anual com ou sem preventiva, mais sensibilidade — privado e offline.**

<br clear="left">

![Página trilíngue](assets/print.png)

## O que faz

- **Custo anual esperado** com preventiva vs base, incluindo paradas e reparos.
- **Faixa de sensibilidade** — custo se as falhas forem 20% menores ou maiores, para um palpite só não decidir.
- **UI coral escura de cenários** — faixas de comparação, número grande de economia e interface trilíngue (EN padrão, PT, ES).

![Gráfico gerado pelo agente](assets/grafico.svg)

## Exemplo real (demo determinística)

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

`scenarios[]` com `name`, `failuresPerYear`, `downtimeHours`, `costPerDowntimeHour`, `repairCostPerFailure`, `preventiveCostPerYear`, `preventiveReductionPct`.

```console
$ ./bin/ara1239 simulate exemplo/scenarios.json
$ ./bin/ara1239 simulate exemplo/scenarios.json --json
```

## Como rodar

Requer Rust (cargo). Zero dependências, só biblioteca padrão.

```console
$ make check
$ ./bin/ara1239 serve
```

Depois abra http://127.0.0.1:12390 — inglês por padrão, seletor EN/PT/ES, preferência salva em `localStorage`.

## API (só local)

- `GET /api/health` → `{"ok":true,"agente":"ara1239","porta":12390}`
- `GET /api/demo` → demo input + result
- `POST /api/simulate` → JSON input as above, returns `{summary, items}`

## Testes

```console
$ make check
```

Tests cover the core math/rules, the API, deterministic chart output, and
the trilingual contract: EN/PT/ES dictionaries share the exact same keys,
the selector defaults to English and persists in `localStorage`, and the
three READMEs link to each other.

## Privacidade

Tudo roda na sua máquina, só em `127.0.0.1:12390`: sem conta, sem telemetria, sem rede externa, sem CDN. Sua entrada nunca sai do computador.

## Limites honestos

Limites honestos: aritmética de valor esperado sobre premissas que você fornece — falhas reais são aleatórias e custos variam. Não é aconselhamento financeiro e não substitui engenharia de confiabilidade nem análise de segurança.

## Licença

MIT © 2026 allyxzs. Parte da família ARA (12xx — Trabalho, Negócios & Produção).
