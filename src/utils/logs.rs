use chrono::Local;
use fern::Dispatch;
use log::LevelFilter;
use std::fs::OpenOptions;
use std::path::Path;

pub fn setup_logs(log_file_path: &Path) -> Result<(), fern::InitError> {
    // Create or append into the file
    let log_file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_file_path) // path and name
        .unwrap();

    Dispatch::new()
        .format(|out, message, record| {
            out.finish(format_args!(
                "{} [{}] - {}",
                Local::now().format("%Y-%m-%d %H:%M:%S%.3f"),
                record.level(),
                message
            ))
        })
        .level(LevelFilter::Info)
        .chain(log_file) // redirect logs to the file
        .apply()?;

    Ok(())
}
