# ARA 532 — Jardinagem
.PHONY: build test demo regas semear serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara532 demo

regas: build
	./bin/ara532 regas exemplo/plantas.csv

semear: build
	./bin/ara532 semear --mes 12

serve: build
	./bin/ara532 serve

grafico: build
	./bin/ara532 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara532 grafico /tmp/grafico-532.svg
	diff assets/grafico.svg /tmp/grafico-532.svg

clean:
	cargo clean
