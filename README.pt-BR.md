# ARA 2079 — Laboratório de Viabilidade do Elevador Espacial

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Suba pela fita até GEO — e encare a lacuna de material com honestidade.

## O que faz

Calcula a escala de resistência específica que a fita exige (com fator de segurança), razão de resistência, razão de afunilamento, tempo de viagem do escalador até GEO, energia e potência média para sua carga, velocidade e material.

![print](assets/print.png)

![chart](assets/grafico.svg)

## Saída real da demo

```json
{
  "agent": "ara2079",
  "referenceDate": "2026-12-18",
  "input": {
    "payloadKg": 1000,
    "climberSpeedKmh": 200,
    "materialSpecificStrength": 60,
    "safetyFactor": 1.5,
    "material": "carbon-nanotube (theoretical)"
  },
  "result": {
    "material": "carbon-nanotube (theoretical)",
    "geoAltitudeKm": 35786,
    "requiredSpecificStrength": 79.6668,
    "materialSpecificStrength": 60.0,
    "strengthRatio": 0.7531,
    "taperRatio": 2.4234,
    "travelDays": 7.4554,
    "energyMWh": 14.7531,
    "avgPowerKW": 82.4518,
    "feasibilityScore": 60.1432,
    "verdict": "close on paper, not yet a buildable ribbon",
    "honestLimits": [
      "Toy physics: uniform-ribbon specific-strength scale, no dynamics, weather, debris, radiation or climber engineering.",
      "No known bulk material today is manufactured at the required strength and length; nanotube values are theoretical/small-sample.",
      "A ribbon failure, orbital debris and power beaming are unsolved system problems, not details.",
      "This lab is education, not an engineering design or investment advice."
    ]
  }
}
```

Example input: `exemplo/caso.json`

## Como rodar

Somente local, zero dependências. Requer Rust (cargo), no external crates.

```sh
make check
./bin/ara2079 demo
./bin/ara2079 assess exemplo/caso.json
./bin/ara2079 grafico assets/grafico.svg
./bin/ara2079 serve   # http://127.0.0.1:20790
./bin/ara2079 --version
```

The web UI is fully trilingual (EN/PT/ES selector, saved in localStorage, English by default).

## API

- `GET /api/health` → `{"ok":true,"agente":"ara2079","porta":20790}`
- `GET /api/demo`
- `POST /api/assess` with the example JSON shape

## Testes

```sh
make check
```

cargo test: physics, validation, i18n key parity (each key x3), READMEs.

## Privacidade

Roda só em 127.0.0.1, sem rede externa, sem CDN, sem telemetria. Suas entradas nunca saem desta máquina.

## Limites honestos

Física educacional simplificada — não é projeto de engenharia nem recomendação de investimento. Nenhum material atual é fabricado com a resistência exigida em 36.000 km; detritos, dinâmica, transmissão de energia e ruptura da fita seguem problemas de sistema não resolvidos.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
