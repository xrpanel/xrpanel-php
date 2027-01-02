.PHONY: help test lint fmt guard recipes list source image libraries packages test-packages test-together

# What the targets below work on, unless told otherwise.
PHP ?= 8.4
SYSTEM ?= almalinux-10

help:
	@echo "make test      everything that runs without building PHP"
	@echo "make lint      formatting and clippy"
	@echo "make recipes   check the recipes"
	@echo "make list      list the packages the recipes make"
	@echo "make guard     look for keys, addresses and private names"
	@echo "make source    bring the source of PHP=$(PHP) and check it"
	@echo
	@echo "With Docker, on x86_64:"
	@echo "make image          make the build image of SYSTEM=$(SYSTEM)"
	@echo "make libraries      make the packages of our libraries, for every PHP"
	@echo "make packages       make the packages of PHP=$(PHP) for SYSTEM=$(SYSTEM)"
	@echo "make test-packages  test them in clean containers"
	@echo "make test-together  test all the PHPs that were made, side by side"

test: guard
	@bash tests/guard-test.sh
	@bash tests/syntax-test.sh
	@bash tests/php-tests-test.sh
	@command -v gpg >/dev/null || echo "gpg is not installed: the signature tests only run in the CI"
	cargo test --workspace --locked
	@cargo build --quiet --locked
	@XR_PHP="$(CURDIR)/target/debug/xr-php" bash tests/plan-test.sh
	@XR_PHP="$(CURDIR)/target/debug/xr-php" bash tests/keys-test.sh
	@XR_PHP="$(CURDIR)/target/debug/xr-php" bash tests/channel-test.sh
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

source:
	@cargo run --quiet --locked -- source $(PHP) --into out/sources/$(PHP)

image:
	@bash scripts/build-image.sh $(SYSTEM)

libraries:
	@bash scripts/build-libraries.sh $(SYSTEM)

packages:
	@bash scripts/build-packages.sh $(PHP) $(SYSTEM)

test-packages:
	@bash scripts/test-packages.sh $(PHP) $(SYSTEM)

test-together:
	@bash scripts/test-together.sh $(SYSTEM)
