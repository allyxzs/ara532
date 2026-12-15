<p align="center"><img src="assets/demo.gif" alt="ARA 532 Jardinagem — canteiro visto de cima com regador" width="820"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo ARA 532" width="96"></p>

# ARA 532 · Jardinagem

**O canteiro visto de cima, com plaquinha em cada muda — e o regador na sua máquina.**

Agente de domínio da família ARA (5xx) para plantas, regas e estações:
cadastra suas plantas, ajusta o intervalo de rega pela estação do
hemisfério sul, estima a umidade do solo, diz quantos ml cada vaso pede
hoje e mostra o que semear em cada mês. Local e privado: só Rust
(biblioteca padrão, zero crates), sem nuvem e sem dependência externa.

> As umidades e volumes são **estimativas** por decaimento a partir da
> última rega — confira a terra com o dedo antes de regar. O calendário
> de semeadura mira clima subtropical do hemisfério sul; ajuste à sua região.

## O que faz

- **Plano de rega** — próxima rega de cada planta com intervalo ajustado
  pela estação (verão ×0,7 · primavera ×0,85 · outono ×1,0 · inverno ×1,4),
  estado (`atrasada`, `regar hoje`, `regar amanhã`, `tranquila`) e volume
  sugerido (≈ 15% do vaso, em ml).
- **Umidade estimada do solo** — decaimento exponencial desde a última
  rega (≈ 33% no dia em que a rega vence).
- **Calendário de semeadura** — 10 culturas com meses ideais, dias de
  germinação, dias até a colheita e sol mínimo.
- **Interface-objeto** — o canteiro visto de cima: terra, moldura de
  madeira, mudinhas com plaquinhas espetadas; clicar numa muda mostra a
  ficha completa e a barra de umidade; o calendário consulta a API local.

## Exemplo real (demo determinística, 2026-12-15, verão)

```console
$ ./bin/ara532 demo
ARA 532 · Jardinagem — canteiro em 2026-12-15 (verão)
  A3 Alface crespa    última 2026-12-12  próxima 2026-12-13  (-2 d, atrasada)  umidade 4%  ≈ 750 ml
  B1 Alecrim          última 2026-12-08  próxima 2026-12-13  (-2 d, atrasada)  umidade 21%  ≈ 600 ml
  A2 Manjericão       última 2026-12-14  próxima 2026-12-15  (+0 d, regar hoje)  umidade 33%  ≈ 450 ml
  A1 Tomate cereja    última 2026-12-14  próxima 2026-12-16  (+1 d, regar amanhã)  umidade 57%  ≈ 1500 ml
  B2 Morango          última 2026-12-14  próxima 2026-12-16  (+1 d, regar amanhã)  umidade 57%  ≈ 900 ml
  B3 Pimentão         última 2026-12-14  próxima 2026-12-17  (+2 d, tranquila)  umidade 69%  ≈ 1200 ml
Hoje: 3 planta(s) pedindo água, ≈ 1800 ml no total.

$ ./bin/ara532 semear --mes 12
Semear no mês 12 (verão):
  Manjericão   germina em 5–10 d · colhe em ~40 d · sol ≥ 5 h/dia
  Abobrinha    germina em 4–8 d · colhe em ~50 d · sol ≥ 6 h/dia
```

Os dados de exemplo vivem em [`exemplo/plantas.csv`](exemplo/plantas.csv)
(`nome;especie;ultima_rega;intervalo_dias;sol_horas;vaso_litros;canteiro`)
— copie, edite com suas plantas e rode `./bin/ara532 regas meu.csv`.

<p align="center"><img src="assets/print.png" alt="Print do canteiro visto de cima" width="820"></p>

## Gráfico

Gerado pelo próprio código (`./bin/ara532 grafico`), umidade por planta:

<p align="center"><img src="assets/grafico.svg" alt="Gráfico de umidade do solo" width="820"></p>

## Como rodar

Requer Rust (cargo). Nenhuma crate externa é baixada.

```console
./bin/ara532 demo                                   # exemplo offline, data fixa
./bin/ara532 regas exemplo/plantas.csv              # seu canteiro
./bin/ara532 regas exemplo/plantas.csv --data 2026-07-15   # e no inverno?
./bin/ara532 semear --mes 9
./bin/ara532 grafico assets/grafico.svg
./bin/ara532 serve                                  # http://127.0.0.1:5320
./bin/ara532 --version
```

## Interface web e API JSON

`serve` sobe só em `127.0.0.1:5320`:

| Rota | O que devolve |
|---|---|
| `GET /` | o canteiro visto de cima (clique nas mudas) |
| `GET /api/health` | `{"ok":true,"agente":"ara532",...}` |
| `GET /api/demo` | plano de rega completo do exemplo |
| `GET /api/semear?mes=12` | culturas para semear no mês |

## Testes

```console
make test     # cargo test: datas, estações, demo, CSV, semeadura, gráfico, servidor
make demo
make grafico  # regenera assets/grafico.svg (byte a byte no CI)
make assets   # regenera print.png e demo.gif com PIL
make check    # testes + diff do gráfico
```

## Privacidade

Tudo roda na sua máquina: nenhum dado do jardim sai dela, nenhuma chamada
de rede externa, nenhuma crate além da biblioteca padrão do Rust.
O servidor escuta apenas em `127.0.0.1`.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
