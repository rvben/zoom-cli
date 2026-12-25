.PHONY: build release test lint fmt check coverage ci-tools clean install release-patch release-minor release-major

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
