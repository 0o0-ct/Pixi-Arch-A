use crate::backup::BackupManager;
use crate::config::SettingsConfig;
use libadwaita::prelude::*;
use std::sync::{Arc, Mutex};

pub struct AppearancePage {
    pub widget: gtk4::Box,
    config: Arc<Mutex<SettingsConfig>>,
    backup: Arc<Mutex<BackupManager>>,
}

impl AppearancePage {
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
            .label("Apariencia")
            .halign(gtk4::Align::Start)
            .hexpand(true)
            .build();
        title.add_css_class("title-1");
        title.add_css_class("page-title");

        let subtitle = gtk4::Label::builder()
            .label("Personaliza el fondo de pantalla, colores y estilos visuales")
            .halign(gtk4::Align::Start)
            .hexpand(true)
            .wrap(true)
            .build();
        subtitle.add_css_class("page-subtitle");

        header.append(&title);
        header.append(&subtitle);
        content.append(&header);

        let wallpaper_section = create_settings_group("Fondo de pantalla");
        let wallpaper_row = create_settings_row(
            "Fondo de pantalla actual",
            "Selecciona una imagen de fondo para el escritorio",
        );
        let wallpaper_btn = gtk4::Button::builder()
            .label("Elegir fondo...")
            .halign(gtk4::Align::End)
            .vexpand(false)
            .build();
        wallpaper_btn.add_css_class("suggested-action");
        wallpaper_btn.connect_clicked(|_| {
            println!("Seleccionar fondo de pantalla");
        });
        wallpaper_row.append(&wallpaper_btn);
        wallpaper_section.append(&wallpaper_row);

        let wallpaper_dir_row = create_settings_row(
            "Carpeta de fondos",
            "Directorio donde se almacenan los wallpapers",
        );
        let wallpaper_dir_btn = gtk4::Button::builder()
            .label("Examinar...")
            .halign(gtk4::Align::End)
            .build();
        wallpaper_dir_btn.connect_clicked(|_| {
            println!("Examinar carpeta de wallpapers");
        });
        wallpaper_dir_row.append(&wallpaper_dir_btn);
        wallpaper_section.append(&wallpaper_dir_row);

        content.append(&wallpaper_section);

        let colors_section = create_settings_group("Colores (Matugen)");
        let colors_row = create_settings_row(
            "Generar colores desde wallpaper",
            "Extrae la paleta Material You del fondo de pantalla actual",
        );
        let colors_btn = gtk4::Button::builder()
            .label("Extraer colores")
            .halign(gtk4::Align::End)
            .build();
        colors_btn.connect_clicked(|_| {
            println!("Extraer colores Matugen");
        });
        colors_row.append(&colors_btn);
        colors_section.append(&colors_row);

        let scheme_row = create_settings_row(
            "Esquema de color",
            "Claro, oscuro o automático",
        );
        let scheme_dropdown = gtk4::DropDown::from_strings(&[
            "Automático",
            "Claro",
            "Oscuro",
        ]);
        scheme_dropdown.set_selected(0);
        scheme_row.append(&scheme_dropdown);
        colors_section.append(&scheme_row);

        let apply_gtk_row = create_switch_row(
            "Aplicar esquema a GTK",
            "Aplica los colores extraídos a las aplicaciones GTK",
            true,
        );
        colors_section.append(&apply_gtk_row);

        let reload_row = create_switch_row(
            "Recargar automáticamente",
            "Recarga los colores al cambiar el fondo de pantalla",
            true,
        );
        colors_section.append(&reload_row);

        content.append(&colors_section);

        let visuals_section = create_settings_group("Visuales de Hyprland");

        let rounding_row = create_settings_row(
            "Radio de esquinas",
            "Redondeo de ventanas y elementos",
        );
        let rounding_adj = gtk4::Adjustment::new(12.0, 0.0, 30.0, 1.0, 1.0, 0.0);
        let rounding_scale = gtk4::Scale::new(gtk4::Orientation::Horizontal, Some(&rounding_adj));
        rounding_scale.set_hexpand(true);
        rounding_scale.set_width_request(200);
        rounding_row.append(&rounding_scale);
        visuals_section.append(&rounding_row);

        let blur_row = create_switch_row(
            "Desenfoque (Blur)",
            "Desenfoque de fondo para ventanas y popups",
            true,
        );
        visuals_section.append(&blur_row);

        let opacity_row = create_settings_row(
            "Opacidad de ventanas inactivas",
            "Transparencia de ventanas no activas",
        );
        let opacity_adj = gtk4::Adjustment::new(0.95, 0.5, 1.0, 0.05, 0.1, 0.0);
        let opacity_scale = gtk4::Scale::new(gtk4::Orientation::Horizontal, Some(&opacity_adj));
        opacity_scale.set_hexpand(true);
        opacity_scale.set_width_request(200);
        opacity_row.append(&opacity_scale);
        visuals_section.append(&opacity_row);

        content.append(&visuals_section);

        let backup_section = create_settings_group("Copia de seguridad y restauración");
        let backup_btn = gtk4::Button::builder()
            .label("Crear respaldo de configuración")
            .halign(gtk4::Align::Start)
            .build();
        backup_btn.connect_clicked(|_| {
            println!("Creando respaldo de configuración");
        });
        backup_section.append(&backup_btn);

        let restore_btn = gtk4::Button::builder()
            .label("Restaurar desde respaldo")
            .halign(gtk4::Align::Start)
            .build();
        restore_btn.connect_clicked(|_| {
            println!("Restaurando configuración");
        });
        backup_section.append(&restore_btn);

        content.append(&backup_section);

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

fn create_settings_row(title: &str, description: &str) -> gtk4::Box {
    let row = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Horizontal)
        .spacing(16)
        .margin_top(8)
        .margin_bottom(8)
        .hexpand(true)
        .build();

    let info = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Vertical)
        .spacing(4)
        .hexpand(true)
        .build();

    let title_label = gtk4::Label::builder()
        .label(title)
        .halign(gtk4::Align::Start)
        .hexpand(true)
        .build();
    title_label.add_css_class("row-title");

    let desc_label = gtk4::Label::builder()
        .label(description)
        .halign(gtk4::Align::Start)
        .hexpand(true)
        .wrap(true)
        .build();
    desc_label.add_css_class("row-description");

    info.append(&title_label);
    info.append(&desc_label);
    row.append(&info);

    row
}

fn create_switch_row(title: &str, description: &str, default: bool) -> gtk4::Box {
    let row = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Horizontal)
        .spacing(16)
        .margin_top(8)
        .margin_bottom(8)
        .hexpand(true)
        .build();

    let info = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Vertical)
        .spacing(4)
        .hexpand(true)
        .build();

    let title_label = gtk4::Label::builder()
        .label(title)
        .halign(gtk4::Align::Start)
        .hexpand(true)
        .build();
    title_label.add_css_class("row-title");

    let desc_label = gtk4::Label::builder()
        .label(description)
        .halign(gtk4::Align::Start)
        .hexpand(true)
        .wrap(true)
        .build();
    desc_label.add_css_class("row-description");

    info.append(&title_label);
    info.append(&desc_label);

    let switch = gtk4::Switch::builder()
        .active(default)
        .valign(gtk4::Align::Center)
        .build();

    row.append(&info);
    row.append(&switch);

    row
}
