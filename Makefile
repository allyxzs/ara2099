.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo:
	./bin/ara2099 demo
grafico:
	./bin/ara2099 grafico assets/grafico.svg
serve:
	./bin/ara2099 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara2099 grafico /tmp/ara2099-grafico-check.svg
	diff assets/grafico.svg /tmp/ara2099-grafico-check.svg
	./bin/ara2099 demo > /dev/null
	./bin/ara2099 lista > /dev/null
	./bin/ara2099 busca exemplo/search.json > /dev/null
clean:
	rm -rf target node_modules dist __pycache__ tools/__pycache__ bin/.ara*-bin
	find . -name __pycache__ -type d -prune -exec rm -rf {} +
