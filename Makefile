.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo:
	./bin/ara1995 demo
grafico:
	./bin/ara1995 grafico assets/grafico.svg
serve:
	./bin/ara1995 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara1995 grafico /tmp/ara1995-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1995-grafico-check.svg
	./bin/ara1995 demo > /dev/null
	./bin/ara1995 timeline exemplo/timeline.json > /dev/null
clean:
	rm -rf target node_modules dist __pycache__ tools/__pycache__ bin/.ara*-bin
	find . -name __pycache__ -type d -prune -exec rm -rf {} +
