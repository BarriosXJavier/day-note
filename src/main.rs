mod app;
mod config;
mod tasks;
mod tui;
mod ui;

use std::path::PathBuf;

use app::App;

fn main() -> anyhow::Result<()> {
    // TODO: replace with config file / CLI arg
    let vault_root = PathBuf::from(std::env::var("VAULT_PATH").unwrap_or_else(|_| {
        format!(
            "{}/Documents/Obsidian",
            std::env::var("HOME").unwrap_or_default()
        )
    }));

    let config = config::Config::load()?;

    let mut terminal = tui::init()?;
    let mut app = App::new(config.vault_path)?;

    let result = run(&mut terminal, &mut app);

    tui::restore()?;
    result
}

fn run(terminal: &mut tui::Tui, app: &mut App) -> anyhow::Result<()> {
    while app.running {
        terminal.draw(|frame| ui::render(app, frame))?;
        app.handle_events()?;
    }
    Ok(())
}
