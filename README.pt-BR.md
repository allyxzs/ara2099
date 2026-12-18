# ara2099 · Central de Futuros Autônomos

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**O anel de autonomia da família 20xx: os 99 agentes, pesquisáveis.**

## O que faz

Catálogo, busca e ponto de entrada dos 99 agentes da família 20xx (2000–2098, Sistemas Autônomos & Futuros): cada entrada traz número, nome, função, linguagem, porta local e link para https://github.com/allyxzs/araNNNN, vindos do registro da família. Filtre por texto ou linguagem na página, via `search`/`busca` com exemplo JSON, `lista` para a lista completa, ou via `POST /api/search`. Contagem por linguagem: Go 25, TypeScript 25, Python 25, Rust 24. O gráfico conta agentes por linguagem a partir do próprio catálogo.

## Demo (determinística, offline)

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

Gráfico gerado pela própria ferramenta (`./bin/ara2099 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Como rodar

```bash
./bin/ara2099 serve        # http://127.0.0.1:20990
./bin/ara2099 --version
make check
```

Abra o endereço impresso (só 127.0.0.1). A interface é trilíngue: inglês padrão, com seletor PT/ES e preferência salva.

## API local

| Endpoint | Descrição |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara2099","porta":20990}` |
| `GET /api/demo` | catálogo completo dos 99 agentes |
| `GET /api/catalog` | o mesmo catálogo completo |
| `POST /api/search` / `POST /api/busca` | busca, corpo JSON como `exemplo/search.json` |

## Testes

```bash
make check
```

Os testes cobrem o catálogo de exatamente 99 entradas sem buracos (2000–2098), contagens por linguagem, busca, determinismo do gráfico, a página trilíngue (mesmas chaves i18n em EN/PT/ES), os três READMEs e o servidor local.

## Privacidade

Local-first: só 127.0.0.1, zero dependências, sem CDN, sem telemetria, sem rede externa.

## Limites honestos

Esta central cataloga nomes, funções, linguagens e portas do registro da família e linka cada repositório; ela não executa, atualiza nem garante os 99 agentes. Cada agente é local-first e documenta os próprios limites.

## Licença

MIT © 2026 allyxzs. Parte da família ARA (20xx — Sistemas Autônomos & Futuros).
