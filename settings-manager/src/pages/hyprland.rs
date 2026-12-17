use crate::backup::BackupManager;
use crate::config::SettingsConfig;
use libadwaita::prelude::*;
use std::sync::{Arc, Mutex};

pub struct HyprlandPage {
    pub widget: gtk4::Box,
    config: Arc<Mutex<SettingsConfig>>,
    backup: Arc<Mutex<BackupManager>>,
}

impl HyprlandPage {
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
            .label("Hyprland")
            .halign(gtk4::Align::Start)
            .hexpand(true)
            .build();
        title.add_css_class("title-1");
        title.add_css_class("page-title");

        let subtitle = gtk4::Label::builder()
            .label("Configura bordes, espacios, animaciones y comportamiento del compositor")
            .halign(gtk4::Align::Start)
            .hexpand(true)
            .wrap(true)
            .build();
        subtitle.add_css_class("page-subtitle");

        header.append(&title);
        header.append(&subtitle);
        content.append(&header);

        let layout_section = create_settings_group("Disposición");
        let layout_row = create_settings_row(
            "Disposición predeterminada",
            "Dwindle o Master",
        );
        let layout_dropdown = gtk4::DropDown::from_strings(&[
            "Dwindle",
            "Master",
        ]);
        layout_dropdown.set_selected(0);
        layout_row.append(&layout_dropdown);
        layout_section.append(&layout_row);

        let gaps_in_row = create_settings_row(
            "Gaps interiores",
            "Espacio entre ventanas",
        );
        let gaps_in_adj = gtk4::Adjustment::new(4.0, 0.0, 50.0, 1.0, 1.0, 0.0);
        let gaps_in_scale = gtk4::Scale::new(gtk4::Orientation::Horizontal, Some(&gaps_in_adj));
        gaps_in_scale.set_hexpand(true);
        gaps_in_scale.set_width_request(200);
        gaps_in_row.append(&gaps_in_scale);
        layout_section.append(&gaps_in_row);

        let gaps_out_row = create_settings_row(
            "Gaps exteriores",
            "Espacio en los bordes de pantalla",
        );
        let gaps_out_adj = gtk4::Adjustment::new(8.0, 0.0, 50.0, 1.0, 1.0, 0.0);
        let gaps_out_scale = gtk4::Scale::new(gtk4::Orientation::Horizontal, Some(&gaps_out_adj));
        gaps_out_scale.set_hexpand(true);
        gaps_out_scale.set_width_request(200);
        gaps_out_row.append(&gaps_out_scale);
        layout_section.append(&gaps_out_row);

        let border_row = create_settings_row(
            "Grosor de borde",
            "Grosor del borde de las ventanas",
        );
        let border_adj = gtk4::Adjustment::new(2.0, 0.0, 10.0, 0.5, 0.5, 0.0);
        let border_scale = gtk4::Scale::new(gtk4::Orientation::Horizontal, Some(&border_adj));
        border_scale.set_hexpand(true);
        border_scale.set_width_request(200);
        border_row.append(&border_scale);
        layout_section.append(&border_row);

        content.append(&layout_section);

        let dec_section = create_settings_group("Decoraciones");
        let rounding_row = create_settings_row(
            "Redondeo de esquinas",
            "Radio de esquinas de ventanas",
        );
        let rounding_adj = gtk4::Adjustment::new(12.0, 0.0, 30.0, 1.0, 1.0, 0.0);
        let rounding_scale = gtk4::Scale::new(gtk4::Orientation::Horizontal, Some(&rounding_adj));
        rounding_scale.set_hexpand(true);
        rounding_scale.set_width_request(200);
        rounding_row.append(&rounding_scale);
        dec_section.append(&rounding_row);

        let active_opacity_row = create_settings_row(
            "Opacidad ventana activa",
            "Opacidad de la ventana con foco",
        );
        let active_opacity_adj = gtk4::Adjustment::new(1.0, 0.1, 1.0, 0.05, 0.1, 0.0);
        let active_opacity_scale = gtk4::Scale::new(gtk4::Orientation::Horizontal, Some(&active_opacity_adj));
        active_opacity_scale.set_hexpand(true);
        active_opacity_scale.set_width_request(200);
        active_opacity_row.append(&active_opacity_scale);
        dec_section.append(&active_opacity_row);

        let inactive_opacity_row = create_settings_row(
            "Opacidad ventana inactiva",
            "Opacidad de ventanas sin foco",
        );
        let inactive_opacity_adj = gtk4::Adjustment::new(0.95, 0.1, 1.0, 0.05, 0.1, 0.0);
        let inactive_opacity_scale = gtk4::Scale::new(gtk4::Orientation::Horizontal, Some(&inactive_opacity_adj));
        inactive_opacity_scale.set_hexpand(true);
        inactive_opacity_scale.set_width_request(200);
        inactive_opacity_row.append(&inactive_opacity_scale);
        dec_section.append(&inactive_opacity_row);

        let shadow_row = create_switch_row(
            "Sombras",
            "Mostrar sombras bajo ventanas",
            true,
        );
        dec_section.append(&shadow_row);

        let blur_row = create_switch_row(
            "Desenfoque global",
            "Desenfoque de fondo en ventanas",
            true,
        );
        dec_section.append(&blur_row);

        content.append(&dec_section);

        let anim_section = create_settings_group("Animaciones");
        let anim_enabled_row = create_switch_row(
            "Animaciones habilitadas",
            "Activar animaciones de ventanas y espacios",
            true,
        );
        anim_section.append(&anim_enabled_row);

        let anim_style_row = create_settings_row(
            "Estilo de animación",
            "Tipo de animación para transiciones",
        );
        let anim_style_dropdown = gtk4::DropDown::from_strings(&[
            "Predeterminada",
            "Suave",
            "Rápida",
            "Sin animaciones",
        ]);
        anim_style_dropdown.set_selected(0);
        anim_style_row.append(&anim_style_dropdown);
        anim_section.append(&anim_style_row);

        content.append(&anim_section);

        let apply_btn = gtk4::Button::builder()
            .label("Aplicar cambios en Hyprland")
            .halign(gtk4::Align::Start)
            .margin_top(24)
            .build();
        apply_btn.add_css_class("suggested-action");
        apply_btn.connect_clicked(|_| {
            let _ = std::process::Command::new("sh")
                .arg("-c")
                .arg("hyprctl reload 2>/dev/null || echo 'Hyprland not running'")
                .spawn();
        });
        content.append(&apply_btn);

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
