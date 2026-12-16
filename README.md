<p align="center"><img src="assets/demo.gif" alt="ARA 139 em ação: da célula animal para a célula vegetal" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 139" width="96"></p>

# ARA 139 · Biologia Essencial

**Células, corpo humano e ecossistemas — clique na organela, siga a energia.**

Um agente local e privado da família ARA (Fundamentos & Aprendizado)
que ensina biologia mexendo: a célula desenhada é o herói da tela, cada
organela é clicável e ganha uma analogia de cidade (núcleo é a
diretoria, mitocôndria é a usina, complexo golgiense são os correios).
Troque de célula animal para vegetal e veja cloroplasto e parede
celular aparecerem. Depois siga a energia pela cadeia alimentar e
descubra por que ela quase sempre tem só 4 ou 5 elos.

## O que ele faz

- **Organelas** — 10 peças com função e analogia, marcando o que é só
  da célula animal, só da vegetal ou das duas.
- **Cadeia alimentar** — níveis tróficos com a regra dos 10% de energia
  a cada elo, para qualquer cadeia que você montar.
- **Crescimento populacional** — modelo logístico: cresce rápido e
  freia ao encostar na capacidade do ambiente.
- **Corpo humano** — seis sistemas essenciais com função, órgãos e um
  fato para guardar.
- **As duas equações da vida** — fotossíntese e respiração celular,
  uma quase espelho da outra.

> **Modelo honesto:** o desenho da célula é esquemático e a regra dos
> 10% é uma média ecológica. Na natureza os números variam — a ideia
> se mantém.

## Demonstração

Saída real de `./bin/ara139 demo` (determinística, offline, dados fixos):

```text
ARA 139 · Biologia Essencial — demonstração (offline, dados fixos)
Data de referência: 2026-12-16

• Célula animal tem 8 organelas nesta lista; a vegetal tem 9 — a vegetal ganha cloroplasto e parede celular; a animal, o lisossomo.
• Fotossíntese: 6 CO2 + 6 H2O + luz -> C6H12O6 + 6 O2. Respiração: C6H12O6 + 6 O2 -> 6 CO2 + 6 H2O + energia (ATP). Uma é quase o espelho da outra.
• De 10.000 unidades de energia capturadas por capim, só 10 chegam a cobra no nível 4 — por isso cadeias alimentares raramente passam de 4 ou 5 elos, e comer mais perto do produtor aproveita muito mais energia.
• Uma população de 10 indivíduos, crescendo 35% por período num ambiente que suporta 500, chega a 476 em 20 períodos — cresce rápido no começo e freia perto do limite.
• O corpo humano em 6 sistemas nesta visão essencial; o circulatório, por exemplo: O coração bate cerca de 100 mil vezes por dia.

Energia da cadeia pela regra dos 10%; crescimento logístico clássico.
```

<p align="center"><img src="assets/print.png" alt="Painel verde profundo do ARA 139 com a célula desenhada e a cadeia alimentar" width="860"></p>

<p align="center"><img src="assets/grafico.svg" alt="Pirâmide de energia gerada pelo próprio código" width="760"></p>

## Como rodar

Requer Rust (cargo). Zero crates externas.

```bash
./bin/ara139 demo                       # demonstração offline
./bin/ara139 cadeia exemplo/cadeia.json # analisa a cadeia do arquivo
./bin/ara139 grafico assets/grafico.svg # regenera a pirâmide de energia
./bin/ara139 serve                      # painel em http://127.0.0.1:1390
./bin/ara139 --version
```

O arquivo de exemplo é um JSON simples:

```json
{"cadeia": [{"nome": "capim", "papel": "produtor"}, {"nome": "gafanhoto", "papel": "herbívoro"}]}
```

## API local

Com o servidor no ar (só em `127.0.0.1:1390`):

| Rota | O que devolve |
|---|---|
| `GET /` | a célula clicável e a cadeia interativa |
| `GET /api/health` | `{"ok":true,"agente":"ara139","porta":1390}` |
| `GET /api/demo` | os cenários da demonstração em JSON |
| `GET /api/organelas` | as 10 organelas com função e analogia |
| `POST /api/cadeia` | níveis e energia a partir de `{"cadeia":[...]}` |

## Testes

```bash
make test    # cargo test
make check   # testes + gráfico byte a byte + demo + exemplo
```

Os testes cobrem organelas (animal × vegetal), a regra dos 10%, o
crescimento logístico, o JSON mínimo, demo/gráfico determinísticos e o
servidor (health, página, demo, POST e 404).

## Privacidade

Roda 100% na sua máquina: servidor só em `127.0.0.1`, sem rede externa,
sem CDN, sem telemetria e sem crates externas.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
