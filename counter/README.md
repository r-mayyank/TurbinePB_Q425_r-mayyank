Rust counter program works like the Solana counter example. It runs as a small interactive CLI that lets the user increase or decrease a counter.

## Usage

Recommended: use Cargo (build + run)

1. From the project root, run the program with Cargo:

```bash
cd counter/counter
cargo run --release
```

This builds and runs the binary. The program starts an interactive prompt. Typical controls:

- i or + : increment the counter
- d or - : decrement the counter
- r : reset the counter to 0
- q or ctrl+c : quit the program

Alternative: compile with rustc

If you prefer the single-file approach (not recommended for normal development), compile `main.rs` directly:

```bash
cd /Users/mayank/Developer/SolanaDev/Turbin3/task0/counter/counter/src
rustc main.rs -o counter
./counter
```