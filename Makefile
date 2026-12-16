# ARA 963 — Neurociência Computacional
.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara963 demo

grafico: build
	./bin/ara963 grafico assets/grafico.svg

serve: build
	./bin/ara963 serve

assets:
	python3 tools/make_assets.py

check: test
	cargo build --release
	./bin/ara963 demo > /dev/null
	./bin/ara963 simular exemplo/rede.json > /dev/null
	./bin/ara963 grafico /tmp/grafico-963.svg
	diff assets/grafico.svg /tmp/grafico-963.svg

clean:
	cargo clean
