mod api;
mod app;
mod config;
mod db;
mod logic;
mod login_app;
mod player;
mod ui;
mod utils;

use crate::db::crud::*;
use crate::db::database_struct::DatabaseSnapshot;
use crate::player::integrated::player_info::*;
use crate::ui::player_tui::*;
use crate::utils::logs::*;
use crate::utils::pop_up_message::*;
use app::App;
use color_eyre::Result;
use crossterm::event::{self, KeyCode};
use log::info;
use login_app::AppLogin;
use ratatui::{
    style::{Color, Style},
    widgets::Block,
};
use std::env;
use std::fs;
use std::io::stdout;
use std::path::PathBuf;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<()> {
    let home_dir = dirs::home_dir().expect("Could not find the home directory on this system");

    let log_path = dirs::data_local_dir()
        .expect("Could not find the data directory on this system")
        .join("toutui/log.txt");

    // this function allow to write all the logs in a file
    setup_logs(&log_path).expect("Failed to execute logger");

    // set dotenv to ~/.config.toutui/.env for linux
    // Library/Application Support/toutui/.env for macos
    // (dotenv will be use in `encrypt_token.rs`)
    // if env::var("XDG_CONFIG_HOME") is not empty env_path will take designed path
    // else, env_path will be set to default path
    let user_config_dir = env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            if cfg!(target_os = "macos") {
                // If XDG_CONFIG_HOME is not defined on macOS, use the default directory
                home_dir.join("Library").join("Preferences")
            } else {
                // Otherwise, use ~/.config for other systems (like Linux)
                home_dir.join(".config")
            }
        });
    let toutui_config_dir = user_config_dir.join("toutui");

    // Construct the dotenv
    let env_file = toutui_config_dir.join(".env");

    dotenv::from_filename(&env_file).expect("Could not create/load .env file");

    let db_file = toutui_config_dir.join("db.sqlite3");

    let config_file = toutui_config_dir.join("config.toml");

    //Check if db exists
    let db_exists = match fs::exists(&db_file) {
        Ok(exists) => exists,
        Err(err) => {
            panic!("Could not determine whether db file exists at {db_file:?} Error: {err}");
        }
    };

    let database = if db_exists {
        DatabaseSnapshot::new(&db_file)?
    } else {
        create_db(&db_file)?;
        DatabaseSnapshot::new(&db_file)?
    };
    let mut login_ready = false;

    let terminal = ratatui::init();

    //TODO prompt the user with what server to use

    // Wait for the database to be ready, waiting for the user to enter their credentials
    loop {
        if database.default_user.is_empty() {
            let app_login = AppLogin::new(&config_file).await?;
            app_login
                .run(terminal)
                .expect("Could not draw the login app");
            // Process login result here
            // Wait for 1 second before checking again
            // If database is reinit to quickly before `auth_process.rs` is finished
            // it can be buggy and mark as failed. Maybe add more time to be sure (like 6 sec).
            // But normally, even it's failed, data are written in db. It will work at the second
            // attempt...
            tokio::time::sleep(Duration::from_secs(1)).await;
        } else {
            // If the database is ready, exit the loop
            print!("\x1B[2J\x1B[1;1H"); // clear all stdout (avoid to sill have the previous print when the app is launched)
            login_ready = true;
            info!("Database ready");
            break;
        }
    }

    // Once the database is ready, initialize the app
    // init current username

    //TODO ask the user what stored account they would like to log into

    // init is_vlc_launched_first_time
    let _ = update_is_vlc_launched_first_time("1", username.as_str());
    let value = get_is_vlc_launched_first_time(username.as_str());
    info!("[main][is_vlc_launched_first_time] {}", value);

    let mut app = App::new().await?;
    let mut terminal = ratatui::init();

    // Running the app in a loop
    loop {
        let is_playing = get_is_vlc_running(app.username.as_str());
        let player_info = player_info(app.username.as_str());

        terminal.draw(|frame| {
            let bg_color = app.config.colors.background_color.clone();
            let bg_color_player = app.config.colors.player_background_color.clone();
            // global background
            let background = Block::default().style(Style::default().bg(Color::Rgb(
                bg_color[0],
                bg_color[1],
                bg_color[2],
            )));

            frame.render_widget(background, frame.area());

            if is_playing == "1" {
                let area = frame.area();
                // render for the player (automatically refreshed)
                render_player(
                    area,
                    frame.buffer_mut(),
                    player_info,
                    bg_color_player,
                    app.username.as_str(),
                );
            }

            // render widget for general app :
            // Will be manually refresh by pressing `R`
            // If `app` variable is reinitialized below (`app = App::new().await?`), it will be taken into account and data will be refreshed
            // Otherwise, the current `app` variable will still be used.
            frame.render_widget(&mut app, frame.area());
        })?;

        // Checking if any key is pressed (waiting for events with a 200ms delay here)
        if crossterm::event::poll(Duration::from_millis(200))? {
            if let event::Event::Key(key) = crossterm::event::read()? {
                app.handle_key(key);
                if let KeyCode::Char('R') = key.code {
                    // pop up message
                    let mut stdout = stdout();
                    let _ = clear_message(&mut stdout, 3); // clear a message, if any, before print the message bellow
                    let _ = pop_message(&mut stdout, 3, "Refreshing app...");
                    // Reinitialize app to refresh
                    app = App::new().await?;
                    // clear message above
                    let _ = clear_message(&mut stdout, 3);
                }
            }
        }

        // Short pause between event checks
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    // Restore the terminal state before exiting the application
    ratatui::restore();
    Ok(())
}
