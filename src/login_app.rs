use std::path::Path;

use crate::config::*;
use color_eyre::Result;
use ratatui::DefaultTerminal;

pub enum AppViewLogin {
    Auth,
}

pub struct AppLogin {
    pub view_state: AppViewLogin,
    pub should_exit: bool,
    pub config: ConfigFile,
}

/// Init app
impl AppLogin {
    pub async fn new(config_file: &Path) -> Result<Self> {
        let config = load_config(config_file)?;

        // init view_state
        let view_state = AppViewLogin::Auth;
        Ok(Self {
            should_exit: false,
            view_state,
            config,
        })
    }

    /// handle events
    pub fn run(mut self, mut terminal: DefaultTerminal) -> Result<()> {
        terminal.clear();
        while !self.should_exit {
            terminal.draw(|frame| frame.render_widget(&mut self, frame.area()))?;
        }
        Ok(())
    }
}
