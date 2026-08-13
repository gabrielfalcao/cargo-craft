MAKEFILE_PATH		:= $(realpath $(firstword $(MAKEFILE_LIST)))
PROJECT_ROOT		:= $(shell dirname $(MAKEFILE_PATH))
SRC_ROOT		:= $(PROJECT_ROOT)/src
TEST_ROOT		:= $(PROJECT_ROOT)/tests
# export RUSTFLAGS	:= "-Awarnings"


all: cls test build-docs


test: cls
	cargo test --all-features
	# cargo test
check: cls
	cargo check --all-features
	# cargo check

build: cls
	cargo build --all-features
	# cargo build

build-docs: cls
	cargo doc --all-features

docs: build-docs
	cargo doc --all-features --open

nextest: cls
	cargo nextest run

format:
	find $(SRC_ROOT) $(TEST_ROOT) -type f -name '*.rs' -exec rustfmt {} \;

clean: format
	cargo clean
cls:
	@1>&2 printf "\x1b[2J\x1b[3J\x1b[H"
	@rm -f couleur.log

.PHONY: test format cls all clean nextest hex-to-bin docs build-docs build check
