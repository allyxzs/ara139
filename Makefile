# ARA 139 — Biologia Essencial
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara139 demo

serve: build
	./bin/ara139 serve

grafico: build
	./bin/ara139 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test
	cargo build --release
	./bin/ara139 grafico /tmp/grafico-139.svg
	diff assets/grafico.svg /tmp/grafico-139.svg
	./bin/ara139 demo > /dev/null
	./bin/ara139 cadeia exemplo/cadeia.json > /dev/null

clean:
	cargo clean
