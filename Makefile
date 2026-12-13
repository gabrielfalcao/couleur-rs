MAKEFILE_PATH		:= $(realpath $(firstword $(MAKEFILE_LIST)))
PROJECT_ROOT		:= $(shell dirname $(MAKEFILE_PATH))
SRC_ROOT		:= $(PROJECT_ROOT)/src
TEST_ROOT		:= $(PROJECT_ROOT)/tests
# export RUSTFLAGS	:= "-Awarnings"


all: cls  test run-couleur
# all: cls run-couleur test


hex-to-bin: cls
	cargo run -q --all-features --bin hex-to-bin ./palettes/cs108.hex

contrast: cls
	cargo run -q --all-features --bin contrast web "#E83B3B" "Hello World"

run: cls run-couleur

run-couleur: cls
	@cargo run -q --all-features --bin couleur -- "{color:#239063}Hello{contrast@harmonic}{color:#239063} World"
	@cargo run -q --all-features --bin couleur -- "{color:#FB6B1D}Hello{contrast@web}{color:#FB6B1D} World"
	@cargo run -q --all-features --bin couleur -- "{color:#E83B3B}Hello {contrast@web}{bg:#E83B3B}World"
	@cargo run -q --all-features --bin couleur -- "{color:#E83B3B}Hello {contrast@high_bit}{bg:#E83B3B}World"
	@cargo run -q --all-features --bin couleur -- "{color:#E83B3B}Hello {contrast@read}{bg:#E83B3B}World"

test-all: cls test nextest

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

.PHONY: run test format cls all clean nextest hex-to-bin run-contrast run-couleur docs build-docs build check
