# Sudoku Generator

This repository contains the original Python/Pygame game and a Rust version
with the same core gameplay.

## Run the Rust game

Install the Rust toolchain, then run:

```sh
cargo run --release
```

The game generates puzzles with a unique solution and prepares the next one
in the background. Select a cell and enter a value with `1`–`9` or the
numeric keypad. Click a keypad number to highlight it, use `Shift` to toggle
the selected cell's number highlight, and `Ctrl`+`1`–`9` to toggle a specific
number. Use `Space` to toggle pencil mode, `Q` to remove a selected number
from peer pencil marks, the arrow keys (or `WASD`) to move, `H` for a hint,
`C` to check, `N` for a new puzzle, `R` to reset, and `Backspace`/`Delete` to
clear a cell. The buttons provide the same actions, including revealing the
solution.

The Rust game bundles Ubuntu, the font Pygame resolves for Arial on this
system, for consistent rendering. Its font license is included at
`assets/fonts/LICENSE.txt`.

Run the Rust tests with:

```sh
cargo test
```

## Run the Python game

The existing Python version can still be started with `python sudoku_gui.py`
after installing the requirements in `requirements.txt`.
