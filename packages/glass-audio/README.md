# glass-audio

Mezclador de audio para Arch Linux/Hyprland, implementado en Rust + GTK4. Interfaz One UI 8.5: cristal translúcido, superficies flotantes, esquinas muy redondeadas y **barras de relleno** (sin perilla), con colores dinámicos de Matugen/Wallust a través de `glass-theme`.

## Incluye

- **Salida**: dispositivos, puertos, volumen, mute, predeterminado, canales y opciones avanzadas.
- **Entrada**: fuentes de audio reales con volumen, mute y selección predeterminada.
- **Reproducción** y **Grabación**: controles por stream/aplicación.
- **Configuración**: perfiles disponibles de cada tarjeta de sonido.
- Valores de volumen en porcentaje y dB; volumen máximo de 150%.
- Audio gestionado por el servicio `audio-core` (PipeWire/PulseAudio); sin dispositivos de muestra.
- Tema de vidrio con la paleta de wallpaper cargada por `glass-theme`.

## Compilar e instalar la versión actual

Desde la raíz del repositorio:

```bash
./install-scripts/glass-audio.sh
```

El script compila `packages/glass-audio` y reemplaza el ejecutable de usuario en `~/.local/bin/glass-audio`. Luego abre esa ruta explícitamente, evitando una versión antigua instalada en `/usr/local/bin`.

Para compilar sin instalar:

```bash
cd packages
cargo build --release -p glass-audio
cargo run --release -p glass-audio
```

Para imprimir el estado detectado como JSON: `glass-audio --dump`.

## Integración

- Clic en el icono de audio de Waybar: `~/.config/hypr/scripts/QsCenterToggle.sh audiocenter` → `~/.local/bin/glass-audio`.
- `SUPER + SHIFT + V`: abre `~/.local/bin/glass-audio`.
- `SUPER + V`: queda exclusivamente para QuickShell (`qs -c controlcenter ipc call panel toggle`).
- Las teclas multimedia (`XF86Audio*`) se gestionan con `~/.config/hypr/scripts/Volume.sh` (pamixer).

## Diseño

Lenguaje visual **One UI 8.5**, definido en `src/ui.css` (tokens al inicio del archivo) y `src/ui.rs`:

- **Panel único de cristal**: ventana sin decorar (`decorated(false)`) y un solo contenedor `alpha(@surface, 0.60)` con radio 32, borde `alpha(@color15, 0.18)` y brillo superior `inset`. Sin sombras CSS: la sombra, el redondeo y el blur los aplica Hyprland en `Hyprland-Dots/config/hypr/lua/rules.lua` (regla `com.pixi.glassaudio`, declarada después de la regla global `no_blur` para prevalecer). Los popovers se dibujan en la misma superficie y heredan el desenfoque.
- **Barras de relleno** (`fill_bar`): píldora de 56 px (40 px en canales). El track es CSS (`alpha(@on_surface, 0.10)` + borde) y el relleno lo dibuja cairo: tono `@primary` sólido hasta el valor exacto, **sin perilla**; >100 % cambia a `@tertiary` (sobreimpulso) y el mute baja el relleno a opacidad 0.35. Marca fina de 2 px al 100 % integrada en la barra. Dentro va un círculo claro de 40 px con icono de 20 px: clic alterna el mute. Fila = [barra][bloque de valor de 76 px con "105 %" 16/600 y "1.27 dB" 11 px, cifras tabulares].
- **Interacción**: arrastre con salto al punto pulsado, *throttle* de 50 ms y envío del valor final al soltar; rueda del ratón (±5 %) y teclado (flechas ±1 %, PgUp/PgDn ±5 %, Inicio/Fin) con rol accesible *slider*. Mientras se arrastra, `rebuild()` no destruye widgets: actualiza las demás barras in-place. Las barras de canal (compactas) cambian solo su canal cuando "Canales independientes" está activo.
- **Pestañas**: píldora homogénea de 56 px, 5 segmentos de solo icono (22 px, centrado) con tooltip; la activa lleva relleno `alpha(@primary, 0.30)` con borde sutil y su nombre se lee en el título de sección debajo. `Stack` con *crossfade* de 180 ms.
- **Tarjetas**: radio 28, padding 20 y rejilla única alineada a ambos bordes (sin sangrías de 46 px). Cabecera: círculo tonal de 48 px, título 16/600 con elipsis y tooltip, subtítulo 12 px con el puerto activo, y chip píldora de 36 px único (candado + "Fijar", o check verde `#4ade80` + "Predeterminado"). Pie: desplegable de Puerto en píldora de 40 px ("(desconectado)" atenuado) y botón píldora "Ajustes avanzados" con chevron (Revealer) con las barras compactas por canal y el interruptor "Canales independientes".
- **Desconectados**: dispositivos con todos los puertos no disponibles y no predeterminados se listan como fila compacta de 56 px atenuada (opacidad 0.6) con chip "Desconectado"; un clic expande la tarjeta completa. Orden de la lista: predeterminado → disponibles → desconectados.
- **Medidor VU retirado**: `audio-core` no expone niveles de pico reales en `AudioState` (el `PeakMeter` de meter.rs no está cableado al estado), así que se eliminó el medidor y su casilla "Mostrar los medidores" para no dibujar niveles falsos. Si en el futuro `AudioState` expone picos, pueden dibujarse como segunda capa tenue dentro de la barra.
- **Textos**: en español (incluida "Ocultar perfiles de tarjeta no disponibles"); textos de 11–13 px con alpha ≥ 0.70.
- **Colores**: únicamente variables del tema (`@surface`, `@on_surface`, `@primary`, `@tertiary`, `@outline_variant`, `@color15` y `alpha(...)`) más `#4ade80` para "Predeterminado"; cairo los lee con `StyleContext::lookup_color`, así que se repintan al regenerar la paleta con Matugen/Wallust y funcionan en tema claro y oscuro.
- **Estados**: hover, pressed y foco visible (anillo `@primary`) en todos los controles, con transiciones de 120–200 ms; estados vacíos como tarjeta glass con icono grande tenue.

La ventana arranca en 560×720 (regla de Hyprland) y es redimensionable (420–1040 px).
