A small Rust program example that implements a number-guessing game. 

## What it does

The program picks a random secret number and prompts the player to guess it. After each guess the program reports whether the guess is too small, too big, or correct. It demonstrates:

- Cargo project layout (Cargo.toml + src/main.rs)
- Using the `rand` crate to generate random numbers
- Reading and parsing user input from stdin
- Basic control flow and error handling in Rust

## Prerequisites

- Rust toolchain (rustc and cargo). Install via https://rustup.rs/ if you don't have it already.

Minimum tested versions (common defaults):

- rustc 1.70+

## Build

From the project root (where `Cargo.toml` is located) run:

```bash
cargo build --release
```

This produces an optimized binary in `target/release/guess_game`.

For a quick debug build during development:

```bash
cargo build
```

## Run

Run the debug build with:

```bash
cargo run
```

Or run the release binary directly after building:

```bash
./target/release/guess_game
```

