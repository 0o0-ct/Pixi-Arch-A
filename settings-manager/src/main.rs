mod app;
mod backup;
mod config;
mod pages;

use app::SettingsApp;

fn main() {
    glib::set_application_name("pixi-settings");
    glib::set_prgname(Some("pixi-settings"));

    let app = match SettingsApp::new() {
        Ok(app) => app,
        Err(e) => {
            eprintln!("Failed to create settings application: {}", e);
            std::process::exit(1);
        }
    };

    app.run();
}