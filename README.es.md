# ARA 2079 — Laboratorio de Viabilidad del Ascensor Espacial

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Sube por la cinta hasta GEO — y enfrenta la brecha de material con honestidad.

## Qué hace

Calcula la escala de resistencia específica que exige la cinta (con factor de seguridad), razón de resistencia, razón de conicidad, tiempo de viaje del escalador a GEO, energía y potencia media para tu carga, velocidad y material.

![print](assets/print.png)

![chart](assets/grafico.svg)

## Salida real de la demo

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

## Cómo ejecutarlo

Solo local, cero dependencias. Requiere Rust (cargo), no external crates.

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

## Pruebas

```sh
make check
```

cargo test: physics, validation, i18n key parity (each key x3), READMEs.

## Privacidad

Se ejecuta solo en 127.0.0.1, sin red externa, sin CDN, sin telemetría. Tus datos nunca salen de esta máquina.

## Límites honestos

Física educativa simplificada — no es un diseño de ingeniería ni asesoría de inversión. Ningún material actual se fabrica con la resistencia requerida en 36.000 km; escombros, dinámica, transmisión de energía y ruptura de la cinta siguen siendo problemas de sistema sin resolver.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
