# day-note

A TUI for viewing and toggling tasks in Obsidian markdown files.
Navigate your vault, open any `.md` file, toggle `- [ ]` tasks in-place.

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
src/
  main.rs    # entry point: wires tui + app + run loop. 
  tui.rs     # terminal lifecycle: init, restore, panic safety
  app.rs     # all state + input handling. the brain.
  tasks.rs   # markdown task parsing and file write-back
  ui.rs      # rendering only. reads App, never writes it.
```



