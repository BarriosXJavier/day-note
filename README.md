# day-note

A TUI for viewing and toggling tasks in Obsidian markdown files.
Navigate your vault, open any `.md` file, toggle `- [ ]` tasks in-place.

Clone the repo and `cargo install --path .`
Run with `day-note`
---

## Stack

```toml
[dependencies]
anyhow    = "1"       # ergonomic error handling for application code
crossterm = "0.28"    # cross-platform terminal control (input events, raw mode)
ratatui   = "0.29"    # TUI widget library (immediate-mode rendering)
```

## Project structure

```
main.rs # entry point: wires tui + app + run loop.
tui.rs # terminal lifecycle: init, restore, panic safety
app.rs # all state + input handling.
tasks.rs # markdown task parsing and file write-back
ui.rs # rendering only.

```
