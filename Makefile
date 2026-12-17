.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1239 demo
serve: build
	./bin/ara1239 serve
grafico: build
	./bin/ara1239 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1239 grafico /tmp/ara1239-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1239-grafico-check.svg
	./bin/ara1239 demo > /dev/null
	./bin/ara1239 simulate exemplo/scenarios.json > /dev/null
clean:
	cargo clean
