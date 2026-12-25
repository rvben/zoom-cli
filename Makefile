# The minimum supported Rust version, as a rustup toolchain name.
MSRV = $(shell sed -n 's/^rust-version = "\([0-9]*\.[0-9]*\)"$$/\1.0/p' Cargo.toml)

.PHONY: build release test lint fmt check msrv coverage ci-tools clean install release-patch release-minor release-major

build:
	cargo build

release:
	cargo build --release

test:
	cargo nextest run

lint:
	cargo fmt -- --check
	cargo clippy -- -D warnings

fmt:
	cargo fmt

check: lint test

# Measure test coverage and write cobertura.xml for Codecov.
coverage:
	cargo tarpaulin --out xml

# Install the toolchain from rust-toolchain.toml and the pinned test runner on
# a bare runner.
ci-tools:
	rustup toolchain install
	cargo install cargo-nextest --version 0.9.143 --locked

clean:
	cargo clean

install: check release
	cp target/release/zoom ~/.local/bin/zoom

release-patch:
	vership bump patch

release-minor:
	vership bump minor

release-major:
	vership bump major

# Check that the crate builds on the declared minimum supported Rust version.
msrv:
	cargo +$(MSRV) check --locked --all-targets
