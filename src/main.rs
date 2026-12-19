mod app;
mod loader;
mod ui;

use std::path::PathBuf;

use app::App;

const DEFAULT_FILE: &str = "oriole.yml";

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;

    let path = std::env::args_os()
        .nth(1)
        .map_or_else(|| PathBuf::from(DEFAULT_FILE), PathBuf::from);
    let document = loader::load(&path)?;

    ratatui::run(|terminal| App::new(document).run(terminal))?;
    Ok(())
}
