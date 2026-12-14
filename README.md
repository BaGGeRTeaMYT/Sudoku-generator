# Sudoku Generator

This repository contains the original Python/Pygame game and a Rust version
with the same core gameplay.

## Run the Rust game

Install the Rust toolchain, then run:

```sh
cargo run --release
```

The game generates puzzles with a unique solution. Select a cell and use the
number pad or `1`–`9` to enter a value. Use `Space` to toggle pencil mode,
the arrow keys (or `WASD`) to move, `H` for a hint, `C` to check, `N` for a
new puzzle, `R` to reset, and `Delete` to clear a cell. The buttons provide
the same actions, including revealing the solution.

Run the Rust tests with:

```sh
cargo test
```

## Run the Python game

The existing Python version can still be started with `python sudoku_gui.py`
after installing the requirements in `requirements.txt`.
