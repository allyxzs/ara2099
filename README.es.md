# ara2099 · Central de Futuros Autónomos

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**El anillo de autonomía de la familia 20xx: los 99 agentes, buscables.**

## Qué hace

Catálogo, búsqueda y punto de entrada de los 99 agentes de la familia 20xx (2000–2098, Sistemas Autónomos y Futuros): cada entrada lleva número, nombre, función, lenguaje, puerto local y enlace a https://github.com/allyxzs/araNNNN, tomados del registro de la familia. Filtra por texto o lenguaje en la página, vía `search`/`busca` con ejemplo JSON, `lista` para la lista completa, o vía `POST /api/search`. Conteo por lenguaje: Go 25, TypeScript 25, Python 25, Rust 24. El gráfico cuenta agentes por lenguaje desde el propio catálogo.

## Demo (determinista, sin conexión)

```bash
./bin/ara2099 demo
./bin/ara2099 lista
./bin/ara2099 busca exemplo/search.json
```

```text
{
  "count": 99,
  "total": 99,
  "by_language": {"Go": 25, "TypeScript": 25, "Python": 25, "Rust": 24},
  "entries": [
    {"n": 2000, "name": "Arquiteto de Futuros · Robôs Domésticos", "function": "desenha cenários de robôs em casa, com riscos e limites", "lang": "Go", "port": 20000, "link": "https://github.com/allyxzs/ara2000"},
    {"n": 2001, "name": "Home Robot Task Planner", "function": "plans household robot tasks, schedules and no-go zones", "lang": "TypeScript", "port": 20010, "link": "https://github.com/allyxzs/ara2001"},
    {"n": 2002, "name": "Robot Vacuum Route Lab", "function": "coverage patterns and obstacle handling for robot vacuums", "lang": "Python", "port": 20020, "link": "https://github.com/allyxzs/ara2002"},
    {"n": 2003, "name": "Delivery Drone Planner", "function": "last-mile drone delivery routes, payload and weather limits", "lang": "Rust", "port": 20030, "link": "https://github.com/allyxzs/ara2003"},
    {"n": 2004, "name": "Warehouse Robot Fleet Board", "function": "warehouse robot fleet tasks, charging and aisle traffic", "lang": "Go", "port": 20040, "link": "https://github.com/allyxzs/ara2004"},
    {"n": 2005, "name": "Autonomous Tractor Planner", "function": "field passes, headlands and safety zones for driverless tractors", "lang": "TypeScript", "port": 20050, "link": "https://github.com/allyxzs/ara2005"},
    {"n": 2006, "name": "Self-Driving Sensor Lab", "function": "lidar, camera and radar sensor fusion explainer", "lang": "Python", "port": 20060, "link": "https://github.com/allyxzs/ara2006"},
    ... (full catalog of 99 in the demo output) ...
    {"n": 2095, "name": "Self Healing Materials Lab", "function": "self-healing concrete, polymers and coatings laboratory", "lang": "Rust", "port": 20950, "link": "https://github.com/allyxzs/ara2095"},
    {"n": 2096, "name": "Programmable Matter Explainer", "function": "shape-changing materials and swarm matter explainer", "lang": "Go", "port": 20960, "link": "https://github.com/allyxzs/ara2096"},
    {"n": 2097, "name": "Nanorobot Scenarios Notebook", "function": "medical nanorobots: promises, physics and timelines notebook", "lang": "TypeScript", "port": 20970, "link": "https://github.com/allyxzs/ara2097"},
    {"n": 2098, "name": "Future Timeline Builder", "function": "build evidence-based future timelines with uncertainty bands", "lang": "Python", "port": 20980, "link": "https://github.com/allyxzs/ara2098"}
  ]
}
```

![Screenshot](assets/print.png)

Gráfico generado por la propia herramienta (`./bin/ara2099 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Cómo ejecutar

```bash
./bin/ara2099 serve        # http://127.0.0.1:20990
./bin/ara2099 --version
make check
```

Abre la dirección impresa (solo 127.0.0.1). La interfaz es trilingüe: inglés por defecto, con selector PT/ES y preferencia guardada.

## API local

| Endpoint | Descripción |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara2099","porta":20990}` |
| `GET /api/demo` | catálogo completo de los 99 agentes |
| `GET /api/catalog` | el mismo catálogo completo |
| `POST /api/search` / `POST /api/busca` | búsqueda, cuerpo JSON como `exemplo/search.json` |

## Pruebas

```bash
make check
```

Las pruebas cubren el catálogo de exactamente 99 entradas sin huecos (2000–2098), conteos por lenguaje, búsqueda, determinismo del gráfico, la página trilingüe (mismas claves i18n en EN/PT/ES), los tres READMEs y el servidor local.

## Privacidad

Local-first: solo 127.0.0.1, cero dependencias, sin CDN, sin telemetría, sin red externa.

## Límites honestos

Esta central cataloga nombres, funciones, lenguajes y puertos del registro de la familia y enlaza cada repositorio; no ejecuta, actualiza ni garantiza los 99 agentes. Cada agente es local-first y documenta sus propios límites.

## Licencia

MIT © 2026 allyxzs. Parte de la familia ARA (20xx — Sistemas Autónomos y Futuros).
