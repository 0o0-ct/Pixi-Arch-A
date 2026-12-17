use crate::backup::BackupManager;
use crate::config::SettingsConfig;
use libadwaita::prelude::*;
use std::sync::{Arc, Mutex};

pub struct ShortcutsPage {
    pub widget: gtk4::Box,
    config: Arc<Mutex<SettingsConfig>>,
    backup: Arc<Mutex<BackupManager>>,
}

impl ShortcutsPage {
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
            .label("Atajos de teclado")
            .halign(gtk4::Align::Start)
            .hexpand(true)
            .build();
        title.add_css_class("title-1");
        title.add_css_class("page-title");

        let subtitle = gtk4::Label::builder()
            .label("Consulta los atajos de teclado de Hyprland")
            .halign(gtk4::Align::Start)
            .hexpand(true)
            .wrap(true)
            .build();
        subtitle.add_css_class("page-subtitle");

        header.append(&title);
        header.append(&subtitle);
        content.append(&header);

        let keybinds_section = create_settings_group("Atajos configurados");

        let keybinds_list = gtk4::ListBox::builder()
            .vexpand(true)
            .hexpand(true)
            .build();
        keybinds_list.add_css_class("keybinds-list");

        let sample_keybinds = vec![
            ("SUPER + Return", "Abrir terminal (Kitty)"),
            ("SUPER + D", "Lanzador de aplicaciones (Rofi)"),
            ("SUPER + E", "Gestor de archivos"),
            ("SUPER + W", "Seleccionar fondo de pantalla"),
            ("SUPER + T", "Selector de tema Wallust"),
            ("SUPER + L", "Bloquear pantalla"),
            ("SUPER + Print", "Captura de pantalla"),
            ("SUPER + Q", "Cerrar ventana activa"),
        ];

        for (key, desc) in sample_keybinds {
            let row = gtk4::Box::builder()
                .orientation(gtk4::Orientation::Horizontal)
                .spacing(16)
                .margin_top(6)
                .margin_bottom(6)
                .margin_start(8)
                .margin_end(8)
                .hexpand(true)
                .build();

            let key_label = gtk4::Label::builder()
                .label(key)
                .halign(gtk4::Align::Start)
                .hexpand(true)
                .build();
            key_label.add_css_class("keybind-key");
            key_label.set_width_request(180);

            let desc_label = gtk4::Label::builder()
                .label(desc)
                .halign(gtk4::Align::Start)
                .hexpand(true)
                .build();
            desc_label.add_css_class("keybind-desc");

            let edit_btn = gtk4::Button::builder()
                .label("Editar")
                .halign(gtk4::Align::End)
                .build();
            edit_btn.add_css_class("flat");

            row.append(&key_label);
            row.append(&desc_label);
            row.append(&edit_btn);

            keybinds_list.append(&row);
        }

        keybinds_section.append(&keybinds_list);
        content.append(&keybinds_section);

        let edit_btn = gtk4::Button::builder()
            .label("Editar archivo de atajos (keybinds.lua)")
            .halign(gtk4::Align::Start)
            .margin_top(24)
            .build();
        edit_btn.add_css_class("suggested-action");
        edit_btn.connect_clicked(|_| {
            let _ = std::process::Command::new("sh")
                .arg("-c")
                .arg("kitty -e nvim ~/.config/hypr/lua/keybinds.lua 2>/dev/null || nano ~/.config/hypr/lua/keybinds.lua")
                .spawn();
        });
        content.append(&edit_btn);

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
