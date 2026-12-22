.PHONY: help test lint fmt guard recipes list

help:
	@echo "make test      everything that runs without building PHP"
	@echo "make lint      formatting and clippy"
	@echo "make recipes   check the recipes"
	@echo "make list      list the packages the recipes make"
	@echo "make guard     look for keys, addresses and private names"

test: guard
	@bash tests/guard-test.sh
	@bash tests/syntax-test.sh
	cargo test --workspace --locked
	@$(MAKE) --no-print-directory recipes

lint:
	cargo fmt --all --check
	cargo clippy --workspace --all-targets --locked -- -D warnings

fmt:
	cargo fmt --all

guard:
	@bash scripts/guard.sh

recipes:
	@cargo run --quiet --locked -- check

list:
	@cargo run --quiet --locked -- list
