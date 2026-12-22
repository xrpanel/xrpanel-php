.PHONY: help test guard

help:
	@echo "make test         everything that runs without building PHP"
	@echo "make guard        look for keys, addresses and private names"
	@echo "gate/run.sh 9     run the gate for one release (Linux, needs Docker)"

test: guard
	@bash tests/guard-test.sh
	@bash tests/syntax-test.sh

guard:
	@bash scripts/guard.sh
