pub mod appearance;
pub mod hyprland;
pub mod shortcuts;
pub mod utilities;

use crate::backup::BackupManager;
use crate::config::SettingsConfig;
use libadwaita::prelude::*;
use libadwaita::{ApplicationWindow, ViewStack};
use std::sync::{Arc, Mutex};

pub fn build_ui(
    app: &libadwaita::Application,
    config: Arc<Mutex<SettingsConfig>>,
    backup: Arc<Mutex<BackupManager>>,
) {
    let win = ApplicationWindow::builder()
        .application(app)
        .default_width(1000)
        .default_height(700)
        .title("Pixi-Arch-A Settings")
        .build();

    let main_box = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Horizontal)
        .hexpand(true)
        .vexpand(true)
        .build();

    let view_stack = ViewStack::new();
    view_stack.set_hexpand(true);
    view_stack.set_vexpand(true);

    // Create pages
    let appearance_page = appearance::AppearancePage::new(
        config.clone(),
        backup.clone(),
    );
    let hyprland_page = hyprland::HyprlandPage::new(
        config.clone(),
        backup.clone(),
    );
    let shortcuts_page = shortcuts::ShortcutsPage::new(
        config.clone(),
        backup.clone(),
    );
    let utilities_page = utilities::UtilitiesPage::new(
        config.clone(),
        backup.clone(),
    );

    // Add pages to stack
    view_stack.add_titled(
        appearance_page.widget(),
        Some("appearance"),
        "Apariencia",
    );
    view_stack.add_titled(
        hyprland_page.widget(),
        Some("hyprland"),
        "Hyprland",
    );
    view_stack.add_titled(
        shortcuts_page.widget(),
        Some("shortcuts"),
        "Atajos de teclado",
    );
    view_stack.add_titled(
        utilities_page.widget(),
        Some("utilities"),
        "Utilidades",
    );

    // Create sidebar
    let sidebar = create_sidebar(&view_stack);

    main_box.append(&sidebar);
    main_box.append(&view_stack);

    win.set_content(Some(&main_box));
    win.present();
}

fn create_sidebar(view_stack: &ViewStack) -> gtk4::Box {
    let sidebar = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Vertical)
        .spacing(0)
        .build();

    sidebar.set_size_request(220, -1);
    sidebar.add_css_class("sidepane");

    // App header
    let header = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Vertical)
        .spacing(12)
        .margin_top(24)
        .margin_bottom(24)
        .margin_start(16)
        .margin_end(16)
        .build();

    let app_icon = gtk4::Image::from_icon_name("preferences-system");
    app_icon.set_pixel_size(48);

    let app_title = gtk4::Label::builder()
        .label("Pixi-Arch-A")
        .halign(gtk4::Align::Start)
        .build();
    app_title.add_css_class("title");
    app_title.set_hexpand(true);

    let app_subtitle = gtk4::Label::builder()
        .label("Gestor de Ajustes")
        .halign(gtk4::Align::Start)
        .build();
    app_subtitle.add_css_class("caption");
    app_subtitle.set_hexpand(true);

    header.append(&app_icon);
    header.append(&app_title);
    header.append(&app_subtitle);
    sidebar.append(&header);

    // Separator
    let sep = gtk4::Separator::builder()
        .margin_start(16)
        .margin_end(16)
        .build();
    sidebar.append(&sep);

    // Navigation items
    let nav_items = vec![
        ("appearance", "preferences-desktop-theme", "Apariencia"),
        ("hyprland", "preferences-system-windows", "Hyprland"),
        ("shortcuts", "input-keyboard", "Atajos de teclado"),
        ("utilities", "applications-other", "Utilidades"),
    ];

    for (page_id, icon_name, label_text) in nav_items {
        let btn = gtk4::Button::builder()
            .halign(gtk4::Align::Fill)
            .valign(gtk4::Align::Center)
            .hexpand(true)
            .margin_top(6)
            .margin_bottom(6)
            .margin_start(12)
            .margin_end(12)
            .build();
        btn.add_css_class("flat");
        btn.add_css_class("nav-item");

        let box_layout = gtk4::Box::builder()
            .orientation(gtk4::Orientation::Horizontal)
            .spacing(12)
            .margin_start(8)
            .margin_end(8)
            .valign(gtk4::Align::Center)
            .build();

        let icon = gtk4::Image::from_icon_name(icon_name);
        icon.set_pixel_size(20);
        icon.add_css_class("nav-icon");

        let label = gtk4::Label::builder()
            .label(label_text)
            .halign(gtk4::Align::Start)
            .hexpand(true)
            .build();
        label.add_css_class("nav-label");

        box_layout.append(&icon);
        box_layout.append(&label);
        btn.set_child(Some(&box_layout));

        let view_stack = view_stack.clone();
        let page_id = page_id.to_string();
        btn.connect_clicked(move |_| {
            view_stack.set_visible_child_name(&page_id);
        });

        sidebar.append(&btn);
    }

    sidebar
}