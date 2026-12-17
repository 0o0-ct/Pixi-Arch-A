use crate::backup::BackupManager;
use crate::config::SettingsConfig;
use libadwaita::prelude::*;
use std::sync::{Arc, Mutex};

pub struct UtilitiesPage {
    pub widget: gtk4::Box,
    config: Arc<Mutex<SettingsConfig>>,
    backup: Arc<Mutex<BackupManager>>,
}

impl UtilitiesPage {
    pub fn new(
        config: Arc<Mutex<SettingsConfig>>,
        backup: Arc<Mutex<BackupManager>>,
    ) -> Self {
        let widget = gtk4::Box::builder()
            .orientation(gtk4::Orientation::Vertical)
            .spacing(0)
            .valign(gtk4::Align::Fill)
            .hexpand(true)
            .vexpand(true)
            .build();

        let scrolled = gtk4::ScrolledWindow::builder()
            .hscrollbar_policy(gtk4::PolicyType::Never)
            .vscrollbar_policy(gtk4::PolicyType::Automatic)
            .vexpand(true)
            .hexpand(true)
            .build();

        let content = gtk4::Box::builder()
            .orientation(gtk4::Orientation::Vertical)
            .spacing(24)
            .margin_top(24)
            .margin_bottom(24)
            .margin_start(24)
            .margin_end(24)
            .vexpand(true)
            .hexpand(true)
            .build();

        let header = gtk4::Box::builder()
            .orientation(gtk4::Orientation::Vertical)
            .spacing(8)
            .hexpand(true)
            .build();

        let title = gtk4::Label::builder()
            .label("Utilidades")
            .halign(gtk4::Align::Start)
            .hexpand(true)
            .build();
        title.add_css_class("title-1");
        title.add_css_class("page-title");

        let subtitle = gtk4::Label::builder()
            .label("Acceso rápido a herramientas de configuración independientes")
            .halign(gtk4::Align::Start)
            .hexpand(true)
            .wrap(true)
            .build();
        subtitle.add_css_class("page-subtitle");

        header.append(&title);
        header.append(&subtitle);
        content.append(&header);

        let utils_section = create_settings_group("Herramientas disponibles");

        let utilities = vec![
            ("nwg-look", "Apariencia GTK", "Configura temas GTK, iconos y fuentes",
             "nwg-look"),
            ("nwg-displays", "Configuración de monitores", "Gestiona disposiciones y resoluciones de monitores",
             "nwg-displays"),
            ("qt5ct", "Apariencia Qt5", "Configura el tema de aplicaciones Qt5",
             "qt5ct"),
            ("qt6ct", "Apariencia Qt6", "Configura el tema de aplicaciones Qt6",
             "qt6ct"),
        ];

        for (name, desc, _, cmd) in &utilities {
            let row = gtk4::Box::builder()
                .orientation(gtk4::Orientation::Horizontal)
                .spacing(16)
                .margin_top(8)
                .margin_bottom(8)
                .margin_start(8)
                .margin_end(8)
                .hexpand(true)
                .build();
            row.add_css_class("utility-row");

            let info = gtk4::Box::builder()
                .orientation(gtk4::Orientation::Vertical)
                .spacing(4)
                .hexpand(true)
                .build();

            let name_label = gtk4::Label::builder()
                .label(name.to_string())
                .halign(gtk4::Align::Start)
                .hexpand(true)
                .build();
            name_label.add_css_class("utility-name");

            let desc_label = gtk4::Label::builder()
                .label(desc.to_string())
                .halign(gtk4::Align::Start)
                .hexpand(true)
                .wrap(true)
                .build();
            desc_label.add_css_class("utility-desc");

            info.append(&name_label);
            info.append(&desc_label);

            let launch_btn = gtk4::Button::builder()
                .label("Abrir")
                .halign(gtk4::Align::End)
                .build();
            launch_btn.add_css_class("flat");

            let cmd = cmd.to_string();
            launch_btn.connect_clicked(move |_| {
                let _ = std::process::Command::new("sh")
                    .arg("-c")
                    .arg(&cmd)
                    .spawn();
            });

            row.append(&info);
            row.append(&launch_btn);

            utils_section.append(&row);
        }

        content.append(&utils_section);

        let sys_section = create_settings_group("Utilidades del sistema");

        let refresh_btn = gtk4::Button::builder()
            .label("Recargar barra y menús")
            .halign(gtk4::Align::Start)
            .build();
        refresh_btn.connect_clicked(|_| {
            let _ = std::process::Command::new("sh")
                .arg("-c")
                .arg("sh ~/.config/hypr/scripts/Refresh.sh")
                .spawn();
        });
        sys_section.append(&refresh_btn);

        let theme_btn = gtk4::Button::builder()
            .label("Cambiar tema global (Wallust)")
            .halign(gtk4::Align::Start)
            .margin_top(8)
            .build();
        theme_btn.connect_clicked(|_| {
            let _ = std::process::Command::new("sh")
                .arg("-c")
                .arg("sh ~/.config/hypr/scripts/ThemeChanger.sh")
                .spawn();
        });
        sys_section.append(&theme_btn);

        content.append(&sys_section);

        content.set_hexpand(true);
        content.set_vexpand(true);

        scrolled.set_child(Some(&content));
        widget.append(&scrolled);

        Self {
            widget,
            config,
            backup,
        }
    }

    pub fn widget(&self) -> &gtk4::Box {
        &self.widget
    }
}

fn create_settings_group(title: &str) -> gtk4::Box {
    let section = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Vertical)
        .spacing(8)
        .margin_top(16)
        .margin_bottom(16)
        .hexpand(true)
        .build();

    let section_title = gtk4::Label::builder()
        .label(title)
        .halign(gtk4::Align::Start)
        .hexpand(true)
        .build();
    section_title.add_css_class("title-3");
    section_title.add_css_class("section-title");

    section.append(&section_title);
    section
}
