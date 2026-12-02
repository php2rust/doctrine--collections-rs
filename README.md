# doctrine--collections-rs

<a href="https://www.php2rust.io/"><img src="php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://www.php2rust.io/) · [All projects](https://github.com/php2rust)

## Purpose

The main purpose of php2rust is to support the migration of applications
built on PHP's Symfony framework to Rust. The long-term goal is to replace
all non-Rust code in those applications while preserving application behavior.

Dependencies are ported as separate projects to keep the code modular,
reduce complexity, and make each component easier to develop and maintain.

**These ports are migration components, not drop-in replacements for PHP
packages.** They provide building blocks for converting applications to Rust;
they are not intended to be installed in an existing PHP application as
package substitutes. Supported behavior is limited to each project's
documented scope.

An unofficial Rust port of [doctrine/collections](https://github.com/doctrine/collections), preserving the existing partial port and its tests. The upstream source revision and implemented scope are recorded in `parity/packages.tsv` and the [crate README](crates/php2rust-doctrine-collections/README.md).

This project is not affiliated with or endorsed by the Doctrine Project. See `LICENSE` and `LICENSE-UPSTREAM` for the MIT licenses and copyright notices.

## Checks

`python scripts/port_check.py` (from any directory) runs every local check:
`cargo +nightly fmt --all --check` (rustfmt.toml has nightly-only options),
then `python scripts/dev_check.py full` (script self-tests, `cargo fmt --check`,
`cargo clippy --workspace --all-targets -- -D warnings` with and without
`--all-features`, `cargo test --workspace --all-features`, and the sources,
parity and classes checks). It runs them all and lists the failures at the end.
