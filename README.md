# ARA 2079 — Space Elevator Feasibility Lab

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Climb the ribbon to GEO — and face the material gap honestly.

## What it does

Computes the specific-strength scale a ribbon needs (with safety factor), strength ratio, taper ratio, climber trip time to GEO, energy and average power for your payload, speed and material.

![print](assets/print.png)

![chart](assets/grafico.svg)

## Real demo output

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

## Run it

Local only, zero dependencies. Requires Rust (cargo), no external crates.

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

## Tests

```sh
make check
```

cargo test: physics, validation, i18n key parity (each key x3), READMEs.

## Privacy

Runs only on 127.0.0.1, no external network, no CDN, no telemetry. Your inputs never leave this machine.

## Honest limits

Toy educational physics only — not an engineering design or investment advice. No bulk material today is manufactured at the required strength and 36,000 km length; debris, dynamics, power beaming and ribbon failure remain unsolved system problems.

## License

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
