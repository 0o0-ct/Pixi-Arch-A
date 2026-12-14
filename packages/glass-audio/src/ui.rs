//! Interfaz del mezclador One UI 8.5: navegación lateral, barras de relleno,
//! tarjetas de cristal y filtros. Solo
//! presentación: la lógica de audio vive en audio-core y no se modifica aquí.

use crate::MixerState;
use audio_core::{
    AudioCommand, AudioState, CardInfo, ChannelInfo, DeviceType, PortInfo, ProfileInfo,
    VolumeTarget,
};
use gtk4::cairo;
use gtk4::gdk::{Key, RGBA};
use gtk4::pango::EllipsizeMode;
use gtk4::prelude::*;
use gtk4::{
    AccessibleRole, Align, Button, DrawingArea, DropDown, EventControllerFocus,
    EventControllerKey, EventControllerScroll, EventControllerScrollFlags, GestureDrag, Image,
    Label, Orientation, Overlay, Revealer, RevealerTransitionType, ScrolledWindow,
    SignalListItemFactory, Stack, StackTransitionType, StringList, Switch,
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    cmp::Reverse,
    rc::Rc,
    time::{Duration, Instant},
};

// ── Pestañas ──────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Tab {
    #[default]
    Playback,
    Record,
    Output,
    Input,
    Config,
}

impl Tab {
    const ALL: [Tab; 5] = [Self::Playback, Self::Record, Self::Output, Self::Input, Self::Config];

    fn name(self) -> &'static str {
        match self {
            Self::Playback => "playback",
            Self::Record => "record",
            Self::Output => "output",
            Self::Input => "input",
            Self::Config => "config",
        }
    }
    /// Nombre que se muestra como título de sección bajo la barra de pestañas.
    fn label(self) -> &'static str {
        match self {
            Self::Playback => "Reproducción",
            Self::Record => "Grabación",
            Self::Output => "Dispositivos de salida",
            Self::Input => "Dispositivos de entrada",
            Self::Config => "Configuración",
        }
    }
    fn icon(self) -> &'static str {
        match self {
            Self::Playback => "audio-x-generic-symbolic",
            Self::Record => "media-record-symbolic",
            Self::Output => "audio-speakers-symbolic",
            Self::Input => "audio-input-microphone-symbolic",
            Self::Config => "audio-card-symbolic",
        }
    }
    fn nav_label(self) -> &'static str {
        match self {
            Self::Playback => "Reproducción",
            Self::Record => "Grabación",
            Self::Output => "Salida",
            Self::Input => "Entrada",
            Self::Config => "Configuración",
        }
    }
    fn title(self) -> &'static str {
        match self {
            Self::Playback => "Aplicaciones reproduciendo",
            Self::Record => "Aplicaciones usando el micrófono",
            Self::Output => "Dispositivos de salida",
            Self::Input => "Dispositivos de entrada",
            Self::Config => "Perfiles de sonido",
        }
    }
    fn badge(self) -> &'static str {
        match self {
            Self::Playback => "01 // PLAYBACK",
            Self::Record => "02 // CAPTURE",
            Self::Output => "03 // OUTPUT",
            Self::Input => "04 // INPUT",
            Self::Config => "05 // HARDWARE",
        }
    }
    /// Opciones del selector "Mostrar:". Configuración usa interruptores.
    fn filters(self) -> &'static [&'static str] {
        match self {
            Self::Playback | Self::Record => &["Aplicaciones", "Todos los streams"],
            Self::Output => &["Todos los dispositivos de salida", "Disponibles"],
            Self::Input => &["Todos excepto los monitores", "Todos los dispositivos de entrada"],
            Self::Config => &[],
        }
    }
    fn from_name(name: &str) -> Self {
        match name {
            "record" => Self::Record,
            "output" => Self::Output,
            "input" => Self::Input,
            "config" => Self::Config,
            _ => Self::Playback,
        }
    }
}

// ── Utilidades ────────────────────────────────────────────────────────────

/// Etiqueta alineada a la izquierda (GTK4 centra por defecto: xalign 0.5).
fn label(text: &str, class: &str) -> Label {
    let widget = Label::new(Some(text));
    widget.set_xalign(0.0);
    widget.add_css_class(class);
    widget
}

/// Título de ítem: elipsis al final y tooltip con el nombre completo.
fn title_label(text: &str, class: &str) -> Label {
    let widget = label(text, class);
    widget.set_ellipsize(EllipsizeMode::End);
    widget.set_tooltip_text(Some(text));
    widget
}

fn icon(name: &str, class: &str) -> Image {
    let widget = Image::from_icon_name(name);
    widget.add_css_class(class);
    widget
}

fn icon_button(name: &str, class: &str, tooltip: &str) -> Button {
    let widget = Button::new();
    let image = icon(name, "button-icon");
    image.set_pixel_size(20);
    widget.set_child(Some(&image));
    widget.add_css_class(class);
    widget.set_tooltip_text(Some(tooltip));
    widget
}

/// Icono del dispositivo según su descripción.
fn device_icon_name(description: &str, source: bool) -> &'static str {
    let text = description.to_lowercase();
    if source || text.contains("microphone") || text.contains("mic ") {
        "audio-input-microphone-symbolic"
    } else if text.contains("hdmi") || text.contains("displayport") || text.contains("monitor") {
        "video-display-symbolic"
    } else if text.contains("headset") {
        "audio-headset-symbolic"
    } else if text.contains("headphone") {
        "audio-headphones-symbolic"
    } else {
        "audio-speakers-symbolic"
    }
}

fn send(state: &MixerState, command: AudioCommand) {
    state.send(command);
}

fn target_key(target: VolumeTarget) -> String {
    format!("{target:?}")
}

fn percent_text(volume: f32) -> String {
    format!("{}%", (volume.max(0.0) * 100.0).round() as i32)
}

fn db_text(volume: f32) -> String {
    if volume <= 0.000_001 {
        "−∞ dB".into()
    } else {
        format!("{:.2} dB", 60.0 * volume.log10())
    }
}

/// Mantiene el volumen por canales (o todos a la vez) sin tocar audio-core.
fn channels_for(state: &MixerState, target: VolumeTarget, current: &[f32], volume: f32) {
    if !state.unlocked.borrow().contains(&target_key(target)) || current.is_empty() {
        send(
            state,
            AudioCommand::SetVolume {
                target,
                volume,
                channels: current.len().max(1),
            },
        );
        return;
    }
    let average = current.iter().copied().sum::<f32>() / current.len() as f32;
    let values = if average <= f32::EPSILON {
        vec![volume; current.len()]
    } else {
        current
            .iter()
            .map(|channel| (channel * volume / average).clamp(0.0, 1.5))
            .collect()
    };
    send(
        state,
        AudioCommand::SetChannelVolumes {
            target,
            channels: values,
        },
    );
}

fn channels(volume: &[ChannelInfo]) -> Vec<f32> {
    volume.iter().map(|channel| channel.volume).collect()
}

fn set_default(state: &MixerState, device_type: DeviceType, name: String) {
    send(state, AudioCommand::SetDefault { device_type, name });
}

/// Volumen, mute y canales de un objetivo a partir del estado recibido.
fn lookup_audio(audio: &AudioState, target: VolumeTarget) -> Option<(f32, bool, Vec<f32>)> {
    match target {
        VolumeTarget::Sink(index) => audio.sinks.iter().find(|d| d.index == index).map(|d| {
            (d.volume, d.muted, channels(&d.channels))
        }),
        VolumeTarget::Source(index) => audio.sources.iter().find(|d| d.index == index).map(|d| {
            (d.volume, d.muted, channels(&d.channels))
        }),
        VolumeTarget::PlaybackStream(index) => audio
            .playback_streams
            .iter()
            .find(|s| s.index == index)
            .map(|s| (s.volume, s.muted, channels(&s.channels))),
        VolumeTarget::RecordStream(index) => audio
            .record_streams
            .iter()
            .find(|s| s.index == index)
            .map(|s| (s.volume, s.muted, channels(&s.channels))),
    }
}

/// Escapa texto para usarlo como markup de Pango.
fn plain_markup(text: &str) -> String {
    glib::markup_escape_text(text).to_string()
}

/// Elemento de desplegable de puerto con "(desconectado)" atenuado.
fn port_markup(description: &str, available: bool) -> String {
    if available {
        plain_markup(description)
    } else {
        format!(
            "{} <span alpha=\"55%\">(desconectado)</span>",
            plain_markup(description)
        )
    }
}

/// Rango para ordenar dispositivos: predeterminado → disponibles → resto.
fn device_rank(is_default: bool, available: bool) -> u8 {
    (is_default as u8) * 2 + (available as u8)
}

/// Valores de canal actuales del objetivo, para no alterar el balance.
fn current_channels(state: &MixerState, target: VolumeTarget, volume: f32) -> Vec<f32> {
    let audio = state.audio.borrow();
    let found = match target {
        VolumeTarget::Sink(index) => audio
            .sinks
            .iter()
            .find(|d| d.index == index)
            .map(|d| channels(&d.channels)),
        VolumeTarget::Source(index) => audio
            .sources
            .iter()
            .find(|d| d.index == index)
            .map(|d| channels(&d.channels)),
        VolumeTarget::PlaybackStream(index) => audio
            .playback_streams
            .iter()
            .find(|s| s.index == index)
            .map(|s| channels(&s.channels)),
        VolumeTarget::RecordStream(index) => audio
            .record_streams
            .iter()
            .find(|s| s.index == index)
            .map(|s| channels(&s.channels)),
    };
    found.unwrap_or_else(|| vec![volume; 2])
}

// ── Referencias a una barra para actualizar in-place ──────────────────────

#[derive(Clone)]
struct BarRefs {
    target: VolumeTarget,
    /// Índice del canal (barras compactas de "Canales independientes").
    channel: Option<usize>,
    value: Rc<Cell<f32>>,
    muted: Rc<Cell<bool>>,
    area: DrawingArea,
    value_label: Label,
    db_label: Option<Label>,
    mute_image: Option<Image>,
    mute_button: Option<Button>,
    app_icon: String,
}

impl BarRefs {
    /// Refresca la barra sin reconstruir widgets. No hace falta un guard
    /// `updating`: el área no emite señales al cambiar el valor por código.
    fn update(&self, volume: f32, muted: bool) {
        self.value.set(volume.clamp(0.0, 1.5));
        self.muted.set(muted);
        self.area.queue_draw();
        self.value_label.set_label(&percent_text(volume));
        if let Some(db) = &self.db_label {
            db.set_label(&db_text(volume));
        }
        if let Some(image) = &self.mute_image {
            let name = if muted || volume <= 0.0 {
                "audio-volume-muted-symbolic"
            } else {
                self.app_icon.as_str()
            };
            image.set_icon_name(Some(name));
        }
        if let Some(button) = &self.mute_button {
            button.set_tooltip_text(Some(if muted {
                "Activar sonido"
            } else {
                "Silenciar"
            }));
        }
    }
}

type Bars = Rc<RefCell<HashMap<String, BarRefs>>>;

// ── Referencias de la UI ──────────────────────────────────────────────────

#[derive(Clone)]
struct UiRefs {
    pages: Rc<RefCell<Vec<(Tab, ScrolledWindow)>>>,
    tabs: Rc<RefCell<Vec<(Tab, Button)>>>,
    section_badge: Label,
    section_title: Label,
    stack: Stack,
    filter_bar: gtk4::Box,
    filter_combo: DropDown,
    updating_filter: Rc<Cell<bool>>,
    last_tab: Rc<RefCell<String>>,
    bars: Bars,
    /// Dispositivos desconectados que el usuario expandió a tarjeta completa.
    expanded: Rc<RefCell<HashMap<String, ()>>>,
}

/// Reconstruye la UI, salvo que haya un arrastre activo: en ese caso solo
/// actualiza en sitio las barras que el usuario no está moviendo.
fn rebuild(refs: &UiRefs, state: &MixerState) {
    let tab = Tab::from_name(&state.current_tab.borrow());
    let snapshot = state.audio.borrow().clone();
    refs.section_badge.set_label(tab.badge());
    refs.section_title.set_label(tab.title());
    for item in Tab::ALL {
        refs.section_badge
            .remove_css_class(&format!("accent-{}", item.name()));
    }
    refs.section_badge
        .add_css_class(&format!("accent-{}", tab.name()));

    if state.dragging.get() {
        for bar in refs.bars.borrow().values() {
            // La barra que el usuario mueve no se sobrescribe.
            if state.dragging_target.borrow().as_deref() == Some(target_key(bar.target).as_str()) {
                continue;
            }
            let unlocked = state.unlocked.borrow().contains(&target_key(bar.target));
            if let Some((volume, muted, channel_values)) = lookup_audio(&snapshot, bar.target) {
                let (value, m) = match bar.channel {
                    Some(index) if unlocked => {
                        (channel_values.get(index).copied().unwrap_or(volume), muted)
                    }
                    _ => (volume, muted),
                };
                bar.update(value, m);
            }
        }
        return;
    }

    refs.bars.borrow_mut().clear();
    for (item, page) in refs.pages.borrow().iter() {
        page.set_child(Some(&build_page(*item, state, &snapshot, refs)));
    }

    for (item, button) in refs.tabs.borrow().iter() {
        if *item == tab {
            button.add_css_class("active");
            button.remove_css_class("inactive");
        } else {
            button.remove_css_class("active");
            button.add_css_class("inactive");
        }
    }

    let options = tab.filters();
    refs.filter_bar.set_visible(!options.is_empty());
    if *refs.last_tab.borrow() != tab.name() {
        *refs.last_tab.borrow_mut() = tab.name().to_string();
        if !options.is_empty() {
            refs.updating_filter.set(true);
            let items: Vec<String> = options.iter().map(|text| plain_markup(text)).collect();
            refs.filter_combo.set_model(Some(&string_list(&items)));
            refs.filter_combo
                .set_selected(state.filter_index(tab.name()) as u32);
            refs.updating_filter.set(false);
        }
    }

    // Recupera el foco de la barra que se estaba usando con el teclado.
    let focus = state.focus_target.borrow().clone();
    if let Some(key) = focus {
        if let Some(bar) = refs.bars.borrow().get(&key) {
            bar.area.grab_focus();
        }
        state.focus_target.borrow_mut().take();
    }
}

fn string_list(items: &[String]) -> StringList {
    let refs: Vec<&str> = items.iter().map(|text| text.as_str()).collect();
    StringList::new(&refs)
}

// ── Desplegable en píldora ────────────────────────────────────────────────

/// Desplegable con etiquetas ya preparadas como markup seguro. Mismo factory
/// para el botón cerrado y la lista emergente, con elipsis.
fn pill_dropdown(items: &[String], selected: usize, on_select: impl Fn(usize) + 'static) -> DropDown {
    let factory = SignalListItemFactory::new();
    let bound = items.to_vec();
    factory.connect_setup(move |_, item| {
        if let Some(item) = item.downcast_ref::<gtk4::ListItem>() {
            let label = Label::new(None);
            label.set_use_markup(true);
            label.set_xalign(0.0);
            label.set_ellipsize(EllipsizeMode::End);
            item.set_child(Some(&label));
        }
    });
    factory.connect_bind(move |_, item| {
        let Some(item) = item.downcast_ref::<gtk4::ListItem>() else {
            return;
        };
        if let Some(label) = item.child().and_downcast::<Label>() {
            if let Some(text) = bound.get(item.position() as usize) {
                label.set_markup(text);
            }
        }
    });
    let dropdown = DropDown::builder()
        .model(&string_list(items))
        .factory(&factory)
        .build();
    dropdown.add_css_class("pill-combo");
    dropdown.set_selected(selected as u32);
    dropdown.connect_selected_notify(move |widget| on_select(widget.selected() as usize));
    dropdown
}

// ── Construcción principal ────────────────────────────────────────────────

pub fn build_mixer(
    state: MixerState,
    window: gtk4::ApplicationWindow,
) -> (gtk4::Box, impl Fn() + 'static) {
    // Panel de cristal con navegación vertical a la izquierda.
    let panel = gtk4::Box::new(Orientation::Horizontal, 16);
    panel.add_css_class("audio-panel");
    panel.set_hexpand(true);
    panel.set_vexpand(true);

    let sidebar = gtk4::Box::new(Orientation::Vertical, 12);
    sidebar.add_css_class("audio-sidebar");
    sidebar.set_size_request(188, -1);
    sidebar.set_vexpand(true);

    let brand = gtk4::Box::new(Orientation::Horizontal, 10);
    brand.add_css_class("sidebar-brand");
    let brand_mark = gtk4::CenterBox::new();
    brand_mark.set_size_request(40, 40);
    brand_mark.add_css_class("brand-mark");
    let brand_mark_icon = icon("audio-speakers-symbolic", "brand-mark-icon");
    brand_mark_icon.set_pixel_size(24);
    brand_mark_icon.set_tooltip_text(Some("Mezclador de sonido"));
    brand_mark.set_center_widget(Some(&brand_mark_icon));
    let identity = gtk4::Box::new(Orientation::Vertical, 2);
    identity.set_hexpand(true);
    identity.append(&label("Sonido", "brand-title"));
    let server = state.audio.borrow().server_name.clone();
    identity.append(&label(
        if server.is_empty() { "PipeWire" } else { &server },
        "brand-subtitle",
    ));
    brand.append(&brand_mark);
    brand.append(&identity);
    let brand_audio_icon = icon("audio-volume-high-symbolic", "brand-chip");
    brand_audio_icon.set_pixel_size(18);
    brand_audio_icon.set_tooltip_text(Some("Audio"));
    brand.append(&brand_audio_icon);
    sidebar.append(&brand);

    let nav_box = gtk4::Box::new(Orientation::Vertical, 6);
    nav_box.add_css_class("sidebar-nav");
    nav_box.set_vexpand(true);
    sidebar.append(&nav_box);
    sidebar.append(&label("PIPEWIRE · AUDIO", "sidebar-footer"));

    let content = gtk4::Box::new(Orientation::Vertical, 0);
    content.add_css_class("audio-content");
    content.set_hexpand(true);
    content.set_vexpand(true);

    let header = gtk4::Box::new(Orientation::Horizontal, 12);
    header.add_css_class("audio-header");
    let heading = gtk4::Box::new(Orientation::Vertical, 4);
    heading.set_hexpand(true);
    heading.set_valign(Align::Center);
    let section_badge = label(Tab::default().badge(), "section-badge");
    section_badge.add_css_class("accent-playback");
    let section_title = label(Tab::default().title(), "section-title");
    heading.append(&section_badge);
    heading.append(&section_title);
    header.append(&heading);
    let close = icon_button("window-close-symbolic", "close-button", "Cerrar");
    let close_window = window.clone();
    close.connect_clicked(move |_| close_window.close());
    header.append(&close);
    content.append(&header);

    let stack = Stack::new();
    stack.add_css_class("audio-stack");
    stack.set_hexpand(true);
    stack.set_vexpand(true);
    stack.set_transition_type(StackTransitionType::Crossfade);
    stack.set_transition_duration(180);

    let pages: Rc<RefCell<Vec<(Tab, ScrolledWindow)>>> = Rc::new(RefCell::new(Vec::new()));
    let tabs: Rc<RefCell<Vec<(Tab, Button)>>> = Rc::new(RefCell::new(Vec::new()));
    let bars: Bars = Rc::new(RefCell::new(HashMap::new()));

    // Pie fijo "Mostrar:".
    let filter_bar = gtk4::Box::new(Orientation::Horizontal, 10);
    filter_bar.add_css_class("filter-bar");
    filter_bar.append(&label("Mostrar:", "filter-label"));
    let default_filters: Vec<String> = Tab::default()
        .filters()
        .iter()
        .map(|text| plain_markup(text))
        .collect();
    let filter_combo = pill_dropdown(&default_filters, 0, |_| {});
    filter_combo.add_css_class("filter-combo");
    filter_combo.set_hexpand(true);
    filter_bar.append(&filter_combo);

    let refs = UiRefs {
        pages: pages.clone(),
        tabs: tabs.clone(),
        section_badge: section_badge.clone(),
        section_title: section_title.clone(),
        stack: stack.clone(),
        filter_bar: filter_bar.clone(),
        filter_combo: filter_combo.clone(),
        updating_filter: Rc::new(Cell::new(false)),
        last_tab: Rc::new(RefCell::new(String::new())),
        bars: bars.clone(),
        expanded: Rc::new(RefCell::new(HashMap::new())),
    };

    for tab in Tab::ALL {
        let page = ScrolledWindow::new();
        page.add_css_class("audio-scroll");
        page.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
        page.set_hexpand(true);
        page.set_vexpand(true);
        stack.add_named(&page, Some(tab.name()));
        pages.borrow_mut().push((tab, page));

        let icon_badge = gtk4::CenterBox::new();
        icon_badge.set_size_request(36, 36);
        icon_badge.add_css_class("nav-icon-badge");
        icon_badge.add_css_class(&format!("nav-icon-badge-{}", tab.name()));
        let tab_image = icon(tab.icon(), "nav-icon");
        tab_image.set_pixel_size(22);
        tab_image.set_halign(Align::Center);
        tab_image.set_valign(Align::Center);
        icon_badge.set_center_widget(Some(&tab_image));
        let row = gtk4::Box::new(Orientation::Horizontal, 12);
        row.set_valign(Align::Center);
        row.append(&icon_badge);
        row.append(&label(tab.nav_label(), "nav-label"));
        let tab_button = Button::new();
        tab_button.set_child(Some(&row));
        tab_button.add_css_class("nav-item");
        tab_button.add_css_class(&format!("nav-{}", tab.name()));
        tab_button.set_hexpand(true);
        tab_button.set_halign(Align::Fill);
        tab_button.set_tooltip_text(Some(tab.label()));

        let refs_c = refs.clone();
        let state_c = state.clone();
        tab_button.connect_clicked(move |_| {
            *state_c.current_tab.borrow_mut() = tab.name().to_string();
            refs_c.stack.set_visible_child_name(tab.name());
            rebuild(&refs_c, &state_c);
        });
        tabs.borrow_mut().push((tab, tab_button.clone()));
        nav_box.append(&tab_button);
    }

    {
        let refs_c = refs.clone();
        let state_c = state.clone();
        filter_combo.connect_selected_notify(move |widget| {
            if refs_c.updating_filter.get() {
                return;
            }
            let tab = Tab::from_name(&state_c.current_tab.borrow());
            if tab.filters().is_empty() {
                return;
            }
            state_c
                .filters
                .borrow_mut()
                .insert(tab.name().to_string(), widget.selected() as usize);
            send(&state_c, AudioCommand::Refresh);
        });
    }

    // Pestaña inicial: Reproducción, o GLASS_AUDIO_TAB (depuración/capturas).
    let initial = std::env::var("GLASS_AUDIO_TAB")
        .ok()
        .map(|name| Tab::from_name(&name))
        .unwrap_or_default();
    *state.current_tab.borrow_mut() = initial.name().to_string();
    stack.set_visible_child_name(initial.name());
    rebuild(&refs, &state);

    content.append(&stack);
    content.append(&filter_bar);
    panel.append(&sidebar);
    panel.append(&content);

    let refresh_refs = refs.clone();
    let refresh_state = state.clone();
    let refresh = move || rebuild(&refresh_refs, &refresh_state);
    (panel, refresh)
}

fn build_page(tab: Tab, state: &MixerState, audio: &AudioState, refs: &UiRefs) -> gtk4::Box {
    let content = gtk4::Box::new(Orientation::Vertical, 12);
    content.add_css_class("audio-list");
    let filter = state.filter_index(tab.name());
    let bars = &refs.bars;

    match tab {
        Tab::Playback => {
            let mut streams: Vec<_> = audio.playback_streams.iter().collect();
            if filter == 0 {
                streams.retain(|s| !s.app_name.is_empty() && s.media_role != "event");
            }
            if streams.is_empty() {
                content.append(&empty_state(
                    "Ninguna aplicación está reproduciendo audio.",
                    "audio-volume-high-symbolic",
                ));
            } else {
                for stream in streams {
                    content.append(&stream_card(
                        state,
                        &stream.app_name,
                        &stream.media_name,
                        stream.icon_name.as_deref(),
                        stream.volume,
                        stream.muted,
                        VolumeTarget::PlaybackStream(stream.index),
                        bars,
                    ));
                }
            }
        }
        Tab::Record => {
            let mut streams: Vec<_> = audio.record_streams.iter().collect();
            if filter == 0 {
                streams.retain(|s| !s.app_name.is_empty() && s.media_role != "event");
            }
            if streams.is_empty() {
                content.append(&empty_state(
                    "Ninguna aplicación está grabando audio.",
                    "audio-input-microphone-symbolic",
                ));
            } else {
                for stream in streams {
                    content.append(&stream_card(
                        state,
                        &stream.app_name,
                        &stream.media_name,
                        stream.icon_name.as_deref(),
                        stream.volume,
                        stream.muted,
                        VolumeTarget::RecordStream(stream.index),
                        bars,
                    ));
                }
            }
        }
        Tab::Output => {
            let mut devices: Vec<_> = audio.sinks.iter().collect();
            if filter == 1 {
                devices.retain(|device| device.ports.iter().any(|port| port.available));
            }
            // Orden: predeterminado primero, luego disponibles, luego desconectados.
            devices.sort_by_key(|device| Reverse(device_rank(
                device.is_default,
                device.ports.iter().any(|port| port.available),
            )));
            if devices.is_empty() {
                content.append(&empty_state(
                    "No se encontraron dispositivos de salida.",
                    "audio-speakers-symbolic",
                ));
            }
            for device in devices {
                let full = || {
                    device_card_body(
                        state,
                        bars,
                        &device.description,
                        &device.name,
                        VolumeTarget::Sink(device.index),
                        DeviceType::Sink,
                        device_icon_name(&device.description, false),
                        device.volume,
                        device.muted,
                        device.is_default,
                        &device.ports,
                        device.active_port.as_deref(),
                        &device.channels,
                    )
                };
                content.append(&device_entry(
                    state,
                    refs,
                    &device.name,
                    &device.description,
                    false,
                    device.is_default,
                    device.ports.iter().any(|port| port.available),
                    full,
                ));
            }
        }
        Tab::Input => {
            let mut devices: Vec<_> = audio.sources.iter().collect();
            if filter == 0 {
                devices.retain(|device| !device.is_monitor);
            }
            devices.sort_by_key(|device| Reverse(device_rank(
                device.is_default,
                device.ports.iter().any(|port| port.available),
            )));
            if devices.is_empty() {
                content.append(&empty_state(
                    "No se encontraron micrófonos.",
                    "audio-input-microphone-symbolic",
                ));
            }
            for device in devices {
                let full = || {
                    device_card_body(
                        state,
                        bars,
                        &device.description,
                        &device.name,
                        VolumeTarget::Source(device.index),
                        DeviceType::Source,
                        device_icon_name(&device.description, true),
                        device.volume,
                        device.muted,
                        device.is_default,
                        &device.ports,
                        device.active_port.as_deref(),
                        &device.channels,
                    )
                };
                content.append(&device_entry(
                    state,
                    refs,
                    &device.name,
                    &device.description,
                    true,
                    device.is_default,
                    device.ports.iter().any(|port| port.available),
                    full,
                ));
            }
        }
        Tab::Config => {
            if audio.cards.is_empty() {
                content.append(&empty_state(
                    "No hay tarjetas de sonido.",
                    "preferences-system-symbolic",
                ));
            } else {
                for card in &audio.cards {
                    content.append(&profile_card(state, card));
                }
            }
            content.append(&config_checks(state));
        }
    }
    content
}

/// Muestra una fila compacta para dispositivos desconectados no
/// predeterminados, o la tarjeta completa si ya se expandió manualmente.
fn device_entry(
    state: &MixerState,
    refs: &UiRefs,
    name: &str,
    description: &str,
    source: bool,
    is_default: bool,
    has_available_port: bool,
    full_card: impl FnOnce() -> gtk4::Box,
) -> gtk4::Widget {
    // Solo los dispositivos sin ningún puerto disponible y que no son el
    // predeterminado se pliegan en fila compacta (o si el usuario los abrió).
    let compact = !is_default
        && !has_available_port
        && !refs.expanded.borrow().contains_key(name);
    if compact {
        compact_device_row(state, refs, description, source, name.to_string()).upcast()
    } else {
        full_card().upcast()
    }
}

// ── Componente estrella: fill_bar ─────────────────────────────────────────

/// Ruta de píldora (rectángulo con extremos redondeados).
fn pill_path(cr: &cairo::Context, x: f64, y: f64, w: f64, h: f64) {
    let r = (h / 2.0).min(w / 2.0);
    cr.new_sub_path();
    cr.arc(x + w - r, y + r, r, -std::f64::consts::FRAC_PI_2, 0.0);
    cr.arc(x + w - r, y + h - r, r, 0.0, std::f64::consts::FRAC_PI_2);
    cr.arc(x + r, y + h - r, r, std::f64::consts::FRAC_PI_2, std::f64::consts::PI);
    cr.arc(x + r, y + r, r, std::f64::consts::PI, 3.0 * std::f64::consts::FRAC_PI_2);
    cr.close_path();
}

/// Mismo color con otro alpha.
fn faded(color: RGBA, alpha: f32) -> RGBA {
    RGBA::new(color.red(), color.green(), color.blue(), alpha)
}

/// Aplica un color del tema al contexto cairo.
fn set_source(cr: &cairo::Context, color: RGBA) {
    cr.set_source_rgba(
        f64::from(color.red()),
        f64::from(color.green()),
        f64::from(color.blue()),
        f64::from(color.alpha()),
    );
}

/// Barra de relleno horizontal sin perilla. El track es CSS; el relleno y la
/// marca del 100% se dibujan con cairo leyendo los colores dinámicos del tema.
/// `compact` (40px) se usa para los canales; fila = [barra][bloque de valor].
#[allow(clippy::too_many_arguments)]
#[allow(deprecated)] // StyleContext::lookup_color sigue siendo la vía estable
fn fill_bar(
    state: &MixerState,
    target: VolumeTarget,
    volume: f32,
    muted: bool,
    app_icon: &str,
    compact: bool,
    channel: Option<usize>,
    bars: &Bars,
) -> gtk4::Box {
    let height = if compact { 40 } else { 56 };
    let row = gtk4::Box::new(Orientation::Horizontal, 12);

    let value = Rc::new(Cell::new(volume.clamp(0.0, 1.5)));
    let muted_cell = Rc::new(Cell::new(muted));

    // ── Área de la barra: track CSS + relleno cairo ──
    let area = DrawingArea::new();
    area.add_css_class("fill-area");
    area.set_hexpand(true);
    area.set_size_request(140, height);
    area.set_focusable(true);
    area.set_accessible_role(AccessibleRole::Slider);
    area.update_property(&[gtk4::accessible::Property::ValueNow(
        volume.clamp(0.0, 1.5) as f64,
    )]);

    {
        let value = value.clone();
        let muted = muted_cell.clone();
        area.set_draw_func(move |area, cr, width, height| {
            let w = f64::from(width);
            let h = f64::from(height);
            let context = area.style_context();
            let (Some(primary), Some(tertiary), Some(on_surface)) = (
                context.lookup_color("primary"),
                context.lookup_color("tertiary"),
                context.lookup_color("on_surface"),
            ) else {
                return;
            };
            // Relleno sólido hasta el valor exacto. Silenciado → opacidad 0.35;
            // sobreimpulso (>100%) → tono cálido del tema.
            let frac = f64::from(value.get().clamp(0.0, 1.5)) / 1.5;
            let border = 1.0; // coincide con el borde CSS del track
            let inner = (w - 2.0 * border).max(1.0);
            let fill_w = frac * inner;
            if fill_w >= 1.0 {
                let color = if muted.get() {
                    faded(primary, 0.35)
                } else if value.get() > 1.0 {
                    tertiary
                } else {
                    primary
                };
                pill_path(cr, border, border, fill_w, h - 2.0 * border);
                set_source(cr, color);
                let _ = cr.fill();
            }
            // Marca fina de 2px integrada en la barra al 100% (2/3 del rango).
            let mark = faded(on_surface, 0.35);
            set_source(cr, mark);
            let mark_x = border + inner * (1.0 / 1.5);
            cr.rectangle(mark_x - 1.0, h * 0.32, 2.0, h * 0.36);
            let _ = cr.fill();
        });
    }

    // Círculo de icono DENTRO de la barra: clic = mute (solo variante normal).
    let mut mute_image: Option<Image> = None;
    let mut mute_button: Option<Button> = None;
    if !compact {
        let icon_name = if muted || volume <= 0.0 {
            "audio-volume-muted-symbolic"
        } else {
            app_icon
        };
        let image = icon(icon_name, "bar-icon-image");
        image.set_pixel_size(20);
        let button = Button::new();
        button.set_child(Some(&image));
        button.add_css_class("bar-icon");
        button.set_halign(Align::Start);
        button.set_valign(Align::Center);
        button.set_margin_start(8);
        button.set_tooltip_text(Some(if muted { "Activar sonido" } else { "Silenciar" }));
        let state_mute = state.clone();
        let target_mute = target;
        let was_muted = muted;
        button.connect_clicked(move |_| {
            send(
                &state_mute,
                AudioCommand::SetMute {
                    target: target_mute,
                    muted: !was_muted,
                },
            );
        });
        mute_image = Some(image);
        mute_button = Some(button);
    }

    if compact {
        row.append(&area);
    } else {
        let overlay = Overlay::new();
        overlay.set_child(Some(&area));
        if let Some(button) = &mute_button {
            overlay.add_overlay(button);
            overlay.set_measure_overlay(button, false);
        }
        row.append(&overlay);
    }

    // Bloque de valor: "105%" 16/600 y debajo "1.27 dB" 11px (76px fijos);
    // en la variante compacta solo el porcentaje.
    let value_label = label(
        &percent_text(volume),
        if compact { "channel-value" } else { "bar-value" },
    );
    value_label.set_halign(Align::End);
    value_label.set_xalign(1.0);
    value_label.set_valign(Align::Center);
    let db_label: Option<Label> = if compact {
        row.append(&value_label);
        None
    } else {
        let column = gtk4::Box::new(Orientation::Vertical, 0);
        column.set_size_request(76, -1);
        column.set_valign(Align::Center);
        let db = label(&db_text(volume), "bar-db");
        db.set_halign(Align::End);
        db.set_xalign(1.0);
        column.append(&value_label);
        column.append(&db);
        row.append(&column);
        Some(db)
    };

    // ── Envío: throttle de 50 ms durante el gesto y valor final al soltar ──
    let channel_values = current_channels(state, target, volume);
    let last_tick = Rc::new(Cell::new(Instant::now() - Duration::from_millis(200)));
    let last_sent = Rc::new(Cell::new(volume));
    let settle: Rc<RefCell<Option<glib::SourceId>>> = Rc::new(RefCell::new(None));

    // Barra de canal: cambia SOLO ese canal (Canales independientes).
    let send_volume = Rc::new(move |state: &MixerState, volume: f32| {
        if let Some(index) = channel {
            let mut values = channel_values.clone();
            if values.is_empty() {
                values = vec![volume];
            } else {
                let index = index.min(values.len() - 1);
                values[index] = volume;
            }
            send(
                state,
                AudioCommand::SetChannelVolumes {
                    target,
                    channels: values,
                },
            );
        } else {
            channels_for(state, target, &channel_values, volume);
        }
    });

    let finalize = {
        let state = state.clone();
        let value = value.clone();
        let last_sent = last_sent.clone();
        let settle = settle.clone();
        let send_volume = send_volume.clone();
        move || {
            if let Some(id) = settle.borrow_mut().take() {
                id.remove();
            }
            let final_value = value.get();
            state.dragging.set(false);
            *state.dragging_target.borrow_mut() = None;
            if (final_value - last_sent.get()).abs() > 0.001 {
                send_volume(&state, final_value);
                last_sent.set(final_value);
            }
            send(&state, AudioCommand::Refresh);
        }
    };

    let push = {
        let state = state.clone();
        let value = value.clone();
        let area_weak = area.downgrade();
        let value_label = value_label.clone();
        let db_label = db_label.clone();
        let last_tick = last_tick.clone();
        let last_sent = last_sent.clone();
        let settle = settle.clone();
        let finalize = finalize.clone();
        let send_volume = send_volume.clone();
        let key = target_key(target);
        Rc::new(move |requested: f64| {
            let new_value = (requested as f32).clamp(0.0, 1.5);
            value.set(new_value);
            if let Some(area) = area_weak.upgrade() {
                area.queue_draw();
                area.update_property(&[gtk4::accessible::Property::ValueNow(new_value as f64)]);
            }
            value_label.set_label(&percent_text(new_value));
            if let Some(db) = &db_label {
                db.set_label(&db_text(new_value));
            }
            state.dragging.set(true);
            *state.dragging_target.borrow_mut() = Some(key.clone());
            // Throttle: como mucho un comando cada 50 ms.
            if last_tick.get().elapsed() >= Duration::from_millis(50) {
                last_tick.set(Instant::now());
                last_sent.set(new_value);
                send_volume(&state, new_value);
            }
            // Valor final tras 140 ms de calma.
            if let Some(id) = settle.borrow_mut().take() {
                id.remove();
            }
            let finalize = finalize.clone();
            let id = glib::timeout_add_local(Duration::from_millis(140), move || {
                finalize();
                glib::ControlFlow::Break
            });
            *settle.borrow_mut() = Some(id);
        })
    };

    // Arrastre: salto al punto pulsado, actualización continua y envío final
    // al soltar. El ancho se lee por WeakRef para no crear ciclos de referencias.
    let drag = GestureDrag::new();
    let start_x = Rc::new(Cell::new(0.0));
    let start_w = Rc::new(Cell::new(1.0));
    {
        let state = state.clone();
        let key = target_key(target);
        let sx = start_x.clone();
        let sw = start_w.clone();
        let weak = area.downgrade();
        drag.connect_drag_begin(move |_, x, _y| {
            sx.set(x);
            sw.set(
                weak.upgrade()
                    .map(|a| f64::from(a.width()))
                    .unwrap_or(1.0)
                    .max(1.0),
            );
            // Bloquea la reconstrucción desde el primer instante del gesto.
            state.dragging.set(true);
            *state.dragging_target.borrow_mut() = Some(key.clone());
        });
    }
    {
        let push = push.clone();
        let sx = start_x.clone();
        let sw = start_w.clone();
        drag.connect_drag_update(move |_, dx, _dy| {
            let inner = (sw.get() - 2.0).max(1.0);
            let x = (sx.get() + dx - 1.0).clamp(0.0, inner);
            push(x / inner * 1.5);
        });
    }
    {
        let finalize = finalize.clone();
        drag.connect_drag_end(move |_, _, _| finalize());
    }
    area.add_controller(drag);

    // Teclado: flechas ±1%, PgUp/PgDn ±5%, Inicio/Fin. Accesible por foco.
    {
        let keys = EventControllerKey::new();
        let push = push.clone();
        let value = value.clone();
        keys.connect_key_pressed(move |_, key, _code, _mods| {
            let delta: Option<f64> = match key {
                Key::Left | Key::Down => Some(-0.01),
                Key::Right | Key::Up => Some(0.01),
                Key::Page_Down => Some(-0.05),
                Key::Page_Up => Some(0.05),
                Key::Home => Some(-f64::from(value.get())),
                Key::End => Some(1.5 - f64::from(value.get())),
                _ => None,
            };
            match delta {
                Some(delta) => {
                    push((f64::from(value.get()) + delta).clamp(0.0, 1.5));
                    glib::Propagation::Stop
                }
                None => glib::Propagation::Proceed,
            }
        });
        area.add_controller(keys);
    }

    // Rueda del ratón: ±5% por paso.
    {
        let scroll = EventControllerScroll::new(EventControllerScrollFlags::VERTICAL);
        let push = push.clone();
        let value = value.clone();
        scroll.connect_scroll(move |_, _dx, dy| {
            push((f64::from(value.get()) - dy * 0.05).clamp(0.0, 1.5));
            glib::Propagation::Stop
        });
        area.add_controller(scroll);
    }

    // Foco: recordamos la barra para devolverlo tras un refresco.
    {
        let focus = EventControllerFocus::new();
        let state_focus = state.clone();
        let key_focus = if compact {
            let used = bars.borrow().values().filter(|b| b.target == target).count();
            format!("{}#ch{used}", target_key(target))
        } else {
            target_key(target)
        };
        focus.connect_enter(move |_| {
            *state_focus.focus_target.borrow_mut() = Some(key_focus.clone());
        });
        area.add_controller(focus);
    }

    // Registro para actualizaciones in-place (barras de canal con clave propia).
    let key = if compact {
        let used = bars.borrow().values().filter(|b| b.target == target).count();
        format!("{}#ch{used}", target_key(target))
    } else {
        target_key(target)
    };
    bars.borrow_mut().insert(
        key,
        BarRefs {
            target,
            channel,
            value,
            muted: muted_cell,
            area,
            value_label,
            db_label,
            mute_image,
            mute_button,
            app_icon: app_icon.to_string(),
        },
    );
    row
}

// ── Tarjetas ──────────────────────────────────────────────────────────────

/// Cabecera común: círculo tonal 48 + título con elipsis + subtítulo + acción.
fn card_head(
    icon_name: &str,
    title: &str,
    subtitle: Option<&str>,
    action: Option<&(impl IsA<gtk4::Widget> + WidgetExt)>,
) -> gtk4::Box {
    let head = gtk4::Box::new(Orientation::Horizontal, 12);
    head.add_css_class("item-head");

    let badge = gtk4::Box::new(Orientation::Horizontal, 0);
    badge.add_css_class("head-badge");
    badge.set_size_request(48, 48);
    badge.set_valign(Align::Center);
    let image = icon(icon_name, "head-badge-image");
    image.set_pixel_size(22);
    image.set_halign(Align::Center);
    image.set_valign(Align::Center);
    badge.append(&image);
    head.append(&badge);

    let names = gtk4::Box::new(Orientation::Vertical, 2);
    names.set_hexpand(true);
    names.set_valign(Align::Center);
    names.append(&title_label(title, "item-title"));
    if let Some(sub) = subtitle {
        names.append(&label(sub, "item-sub"));
    }
    head.append(&names);

    if let Some(action) = action {
        action.set_valign(Align::Center);
        head.append(action);
    }
    head
}

/// Tarjeta de stream/aplicación.
fn stream_card(
    state: &MixerState,
    app: &str,
    media: &str,
    icon_name: Option<&str>,
    volume: f32,
    muted: bool,
    target: VolumeTarget,
    bars: &Bars,
) -> gtk4::Box {
    let card = gtk4::Box::new(Orientation::Vertical, 12);
    card.add_css_class("stream-item");
    let name = icon_name
        .filter(|name| !name.is_empty())
        .unwrap_or("audio-volume-high-symbolic");
    let (title, subtitle): (String, Option<String>) = if media.is_empty() {
        (app.to_string(), None)
    } else {
        (media.to_string(), Some(app.to_string()))
    };
    let head = if let Some(sub) = &subtitle {
        card_head(name, &title, Some(sub), None::<&Button>)
    } else {
        card_head(name, &title, None, None::<&Button>)
    };
    card.append(&head);
    card.append(&fill_bar(state, target, volume, muted, name, false, None, bars));
    card
}

/// Cuerpo común de tarjetas de dispositivo (salida y entrada): rejilla única
/// alineada a ambos bordes, sin sangrías.
#[allow(clippy::too_many_arguments)]
fn device_card_body(
    state: &MixerState,
    bars: &Bars,
    description: &str,
    internal: &str,
    target: VolumeTarget,
    kind: DeviceType,
    icon_name: &str,
    volume: f32,
    muted: bool,
    is_default: bool,
    ports: &[PortInfo],
    active_port: Option<&str>,
    channel_info: &[ChannelInfo],
) -> gtk4::Box {
    let card = gtk4::Box::new(Orientation::Vertical, 12);
    card.add_css_class("device-item");

    let active_port_desc = active_port
        .and_then(|name| ports.iter().find(|port| port.name == *name))
        .map(|port| port.description.clone())
        .unwrap_or_else(|| {
            if ports.iter().any(|port| port.available) {
                "Sin puerto activo".to_string()
            } else {
                "Desconectado".to_string()
            }
        });

    let chip = default_chip(state, kind, internal, is_default);
    card.append(&card_head(
        icon_name,
        description,
        Some(&active_port_desc),
        Some(&chip),
    ));
    card.append(&fill_bar(state, target, volume, muted, icon_name, false, None, bars));

    let foot = gtk4::Box::new(Orientation::Vertical, 8);
    let index = match target {
        VolumeTarget::Sink(index) | VolumeTarget::Source(index) => index,
        _ => 0,
    };
    if !ports.is_empty() {
        foot.append(&port_combo(state, kind, index, ports, active_port));
    }
    foot.append(&advanced_section(state, target, channel_info, bars));
    card.append(&foot);
    card
}

/// Fila compacta de 56px para dispositivos con todos los puertos no
/// disponibles y que no sean el predeterminado. Clic = expandir la tarjeta.
fn compact_device_row(
    state: &MixerState,
    refs: &UiRefs,
    description: &str,
    source: bool,
    name: String,
) -> Button {
    let row = gtk4::Box::new(Orientation::Horizontal, 12);
    let badge = gtk4::Box::new(Orientation::Horizontal, 0);
    badge.add_css_class("compact-badge");
    badge.set_size_request(40, 40);
    badge.set_valign(Align::Center);
    let image = icon(device_icon_name(description, source), "compact-badge-image");
    image.set_pixel_size(18);
    image.set_halign(Align::Center);
    image.set_valign(Align::Center);
    badge.append(&image);
    row.append(&badge);

    let title = title_label(description, "compact-title");
    title.set_hexpand(true);
    title.set_valign(Align::Center);
    row.append(&title);

    let chip = label("Desconectado", "compact-chip");
    chip.set_valign(Align::Center);
    row.append(&chip);

    let chevron = icon("pan-end-symbolic", "pill-icon");
    chevron.set_pixel_size(16);
    chevron.set_valign(Align::Center);
    row.append(&chevron);

    let button = Button::new();
    button.add_css_class("compact-device");
    button.set_child(Some(&row));
    button.set_tooltip_text(Some("Mostrar la tarjeta completa"));

    let state_c = state.clone();
    let refs_c = refs.clone();
    button.connect_clicked(move |_| {
        refs_c.expanded.borrow_mut().insert(name.clone(), ());
        rebuild(&refs_c, &state_c);
    });
    button
}

/// Chip píldora único: candado + "Fijar", o check verde + "Predeterminado".
fn default_chip(state: &MixerState, kind: DeviceType, internal: &str, is_default: bool) -> Button {
    let chip_icon = icon(
        if is_default {
            "emblem-ok-symbolic"
        } else {
            "changes-allow-symbolic"
        },
        "chip-icon",
    );
    chip_icon.set_pixel_size(14);
    let inner = gtk4::Box::new(Orientation::Horizontal, 6);
    inner.append(&chip_icon);
    inner.append(&label(
        if is_default { "Predeterminado" } else { "Fijar" },
        "chip-text",
    ));
    let chip = Button::new();
    chip.set_child(Some(&inner));
    chip.add_css_class("default-chip");
    if is_default {
        chip.add_css_class("is-default");
        chip.set_tooltip_text(Some("Dispositivo predeterminado"));
    } else {
        chip.set_tooltip_text(Some("Fijar como predeterminado"));
    }
    let state_c = state.clone();
    let device = internal.to_string();
    chip.connect_clicked(move |_| set_default(&state_c, kind, device.clone()));
    chip
}

/// Desplegable de Puerto en píldora de 40px; "(desconectado)" atenuado.
fn port_combo(
    state: &MixerState,
    kind: DeviceType,
    index: u32,
    ports: &[PortInfo],
    active_port: Option<&str>,
) -> DropDown {
    let items: Vec<String> = ports
        .iter()
        .map(|port| port_markup(&port.description, port.available))
        .collect();
    let active = ports
        .iter()
        .position(|port| Some(port.name.as_str()) == active_port)
        .unwrap_or(0);
    let state_c = state.clone();
    let choices = ports.to_vec();
    let combo = pill_dropdown(&items, active, move |position| {
        if let Some(port) = choices.get(position) {
            send(
                &state_c,
                AudioCommand::SetPort {
                    device_type: kind,
                    device_index: index,
                    port_name: port.name.clone(),
                },
            );
        }
    });
    combo.set_hexpand(true);
    combo
}

// ── Opciones avanzadas ────────────────────────────────────────────────────

/// Botón píldora "Ajustes avanzados" con chevron + Revealer con los canales.
fn advanced_section(
    state: &MixerState,
    target: VolumeTarget,
    channel_info: &[ChannelInfo],
    bars: &Bars,
) -> gtk4::Box {
    let wrap = gtk4::Box::new(Orientation::Vertical, 10);

    let caption = label("Ajustes avanzados", "pill-text");
    caption.set_valign(Align::Center);
    let chevron = icon("pan-down-symbolic", "pill-icon");
    chevron.set_pixel_size(16);
    chevron.set_valign(Align::Center);
    let inner = gtk4::Box::new(Orientation::Horizontal, 8);
    inner.append(&caption);
    inner.append(&chevron);
    let toggle = Button::new();
    toggle.add_css_class("pill-button");
    toggle.set_child(Some(&inner));

    let content = advanced_content(state, target, channel_info, bars);
    let revealer = Revealer::new();
    revealer.set_child(Some(&content));
    revealer.set_transition_type(RevealerTransitionType::SlideDown);
    revealer.set_transition_duration(180);
    revealer.set_reveal_child(false);

    let revealer_c = revealer.clone();
    let chevron_c = chevron.clone();
    toggle.connect_clicked(move |_| {
        let open = revealer_c.reveals_child();
        revealer_c.set_reveal_child(!open);
        chevron_c.set_icon_name(Some(if open {
            "pan-down-symbolic"
        } else {
            "pan-up-symbolic"
        }));
    });

    wrap.append(&toggle);
    wrap.append(&revealer);
    wrap
}

fn advanced_content(
    state: &MixerState,
    target: VolumeTarget,
    channel_info: &[ChannelInfo],
    bars: &Bars,
) -> gtk4::Box {
    let content = gtk4::Box::new(Orientation::Vertical, 10);
    content.add_css_class("advanced-content");
    let key = target_key(target);
    let unlocked = state.unlocked.borrow().contains(&key);
    let state_link = state.clone();
    let key_link = key.clone();
    content.append(&setting_row("Canales independientes", unlocked, move |active| {
        let mut set = state_link.unlocked.borrow_mut();
        if active {
            set.insert(key_link.clone());
        } else {
            set.remove(&key_link);
        }
        drop(set);
        send(&state_link, AudioCommand::Refresh);
    }));

    for (index, channel) in channel_info.iter().enumerate() {
        let line = gtk4::Box::new(Orientation::Horizontal, 10);
        let name = label(&channel.name, "channel-name");
        name.set_valign(Align::Center);
        line.append(&name);
        line.append(&fill_bar(
            state,
            target,
            channel.volume,
            false,
            "audio-volume-high-symbolic",
            true,
            Some(index),
            bars,
        ));
        content.append(&line);
    }
    content
}

// ── Configuración ─────────────────────────────────────────────────────────

/// Tarjeta de perfiles de una card de sonido.
fn profile_card(state: &MixerState, card: &CardInfo) -> gtk4::Box {
    let item = gtk4::Box::new(Orientation::Vertical, 12);
    item.add_css_class("device-item");
    item.append(&card_head(
        "audio-speakers-symbolic",
        &card.description,
        Some("Perfiles de la tarjeta"),
        None::<&Button>,
    ));

    let profiles: Vec<&ProfileInfo> = if state.hide_unavailable.get() {
        card.profiles.iter().filter(|p| p.available).collect()
    } else {
        card.profiles.iter().collect()
    };
    if profiles.is_empty() {
        item.append(&label("No hay perfiles disponibles", "muted-text"));
        return item;
    }

    let items: Vec<String> = profiles
        .iter()
        .map(|profile| {
            if profile.available {
                plain_markup(&profile.description)
            } else {
                format!(
                    "{} <span alpha=\"55%\">(no disponible)</span>",
                    plain_markup(&profile.description)
                )
            }
        })
        .collect();
    let active = card
        .active_profile
        .as_deref()
        .and_then(|name| profiles.iter().position(|profile| profile.name == name))
        .unwrap_or(0);
    let state_c = state.clone();
    let card_index = card.index;
    let choices: Vec<ProfileInfo> = profiles.iter().map(|p| (*p).clone()).collect();
    let combo = pill_dropdown(&items, active, move |position| {
        if let Some(profile) = choices.get(position) {
            send(
                &state_c,
                AudioCommand::SetCardProfile {
                    card_index,
                    profile_name: profile.name.clone(),
                },
            );
        }
    });
    combo.set_hexpand(true);
    item.append(&combo);
    item
}

/// Fila etiqueta + interruptor estilo One UI.
fn setting_row(text: &str, active: bool, on_change: impl Fn(bool) + 'static) -> gtk4::Box {
    let row = gtk4::Box::new(Orientation::Horizontal, 12);
    row.add_css_class("setting-row");
    let caption = label(text, "setting-label");
    caption.set_hexpand(true);
    row.append(&caption);
    let switch = Switch::new();
    switch.add_css_class("oneui-switch");
    switch.set_active(active);
    switch.connect_active_notify(move |widget| on_change(widget.is_active()));
    row.append(&switch);
    row
}

/// Casillas de Configuración. El medidor VU se retiró: audio-core no expone
/// niveles de pico reales (ver README).
fn config_checks(state: &MixerState) -> gtk4::Box {
    let box_ = gtk4::Box::new(Orientation::Vertical, 4);
    box_.add_css_class("config-checks");

    let state_hide = state.clone();
    box_.append(&setting_row(
        "Ocultar perfiles de tarjeta no disponibles",
        state.hide_unavailable.get(),
        move |active| {
            state_hide.hide_unavailable.set(active);
            send(&state_hide, AudioCommand::Refresh);
        },
    ));
    box_
}

/// Estado vacío: tarjeta glass con icono grande tenue + texto.
fn empty_state(text: &str, icon_name: &str) -> gtk4::Box {
    let box_ = gtk4::Box::new(Orientation::Vertical, 12);
    box_.add_css_class("empty-state");
    let image = icon(icon_name, "empty-icon");
    image.set_pixel_size(56);
    image.set_halign(Align::Center);
    box_.append(&image);
    let message = label(text, "empty-text");
    message.set_halign(Align::Center);
    message.set_xalign(0.5);
    box_.append(&message);
    box_
}
