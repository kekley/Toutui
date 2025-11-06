use std::path::Path;

use crate::db::crud::*;
use color_eyre::Result;
use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};

pub struct DatabaseSnapshot {
    servers: Vec<Server>,
    users: Vec<User>,
    pub listening_session: ListeningSession,
    pub others: Others,
}

pub struct Server {
    address: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct User {
    pub username: String,
    pub token: String,
    pub name_selected_lib: String,
    pub id_selected_lib: String,
    pub is_loop_break: String,
    pub is_vlc_launched_first_time: String,
    pub speed_rate: f32,
    pub is_vlc_running: String,
    pub is_show_key_bindings: String,
}

#[derive(Serialize, Deserialize, Debug)]
// currently use for close listening session when app is quit
// but in future could be used to sync offline items
pub struct ListeningSession {
    pub id_session: String,
    pub id_item: String,
    pub current_time: u32,
    pub duration: String,
    pub is_finished: bool,
    pub id_pod: String,
    pub elapsed_time: u32,
    pub title: String,
    pub author: String,
    pub is_playback: bool,
    pub chapter: String,
}

pub struct Others {
    pub login_err: String,
}

pub async fn create_db_file(db_file: &Path) -> Result<(), rusqlite::Error> {
    create_db(db_file)
}

impl DatabaseSnapshot {
    pub fn new(db_file: &Path) -> Result<Self> {
        let connection = Connection::open_with_flags(db_file, OpenFlags::SQLITE_OPEN_READ_WRITE)?;

        // init empty Vec<User> for future add of users
        let users: Vec<User> = vec![];

        // retrieve default user
        let default_user = select_default_usr(&connection)?;

        // init listening_session
        let listening_session = ListeningSession {
            id_session: String::new(),
            id_item: String::new(),
            current_time: 0,
            duration: String::new(),
            is_finished: false,
            id_pod: String::new(),
            elapsed_time: 0,
            title: String::new(),
            author: String::new(),
            is_playback: false,
            chapter: String::new(),
        };

        let others = Others {
            login_err: String::new(),
        };

        Ok(Self {
            users,
            listening_session,
            others,
            servers: todo!(),
        })
    }
}
