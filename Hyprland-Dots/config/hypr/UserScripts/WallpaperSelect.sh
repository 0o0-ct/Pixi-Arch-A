#!/usr/bin/env bash
# /* ---- 💫 https://github.com/0o0-ct/Pixi-Arch-A 💫 ---- */
# This script for selecting wallpapers (SUPER W)

# Hyprland keybinds run with a PATH that omits ~/.local/bin, where the
# swww/awww shim and other user tools live. Make sure they are found.
export PATH="$HOME/.local/bin:$PATH"

# WALLPAPERS PATH
terminal=kitty
PICTURES_DIR="$(xdg-user-dir PICTURES 2>/dev/null || echo "$HOME/Pictures")"
wall_dirs=()
[[ -d "$PICTURES_DIR/wallpapers" ]] && wall_dirs+=("$PICTURES_DIR/wallpapers")
[[ -d "$HOME/Pictures/wallpapers" && "$HOME/Pictures/wallpapers" != "$PICTURES_DIR/wallpapers" ]] && wall_dirs+=("$HOME/Pictures/wallpapers")
[[ -d "$HOME/Imágenes/wallpapers" && "$HOME/Imágenes/wallpapers" != "$PICTURES_DIR/wallpapers" ]] && wall_dirs+=("$HOME/Imágenes/wallpapers")

if [ ${#wall_dirs[@]} -eq 0 ]; then
  wall_dirs+=("$PICTURES_DIR/wallpapers")
fi
wallDIR="${wall_dirs[0]}"
SCRIPTSDIR="$HOME/.config/hypr/scripts"
wallpaper_current="$HOME/.config/hypr/wallpaper_effects/.wallpaper_current"

# Directory for swaync
iDIR="$HOME/.config/swaync/images"
iDIRi="$HOME/.config/swaync/icons"

# swww transition config
FPS=30
TYPE="fade"
DURATION=1
BEZIER=".43,1.19,1,.4"
SWWW_PARAMS="--transition-fps $FPS --transition-type $TYPE --transition-duration $DURATION --transition-bezier $BEZIER"

# Check if package bc exists
if ! command -v bc &>/dev/null; then
  notify-send -i "$iDIR/error.png" "bc missing" "Install package bc first"
  exit 1
fi

# Variables
rofi_theme="$HOME/.config/rofi/config-wallpaper.rasi"
focused_monitor=$(hyprctl monitors -j | jq -r '.[] | select(.focused) | .name')

# Ensure focused_monitor is detected
if [[ -z "$focused_monitor" ]]; then
  notify-send -i "$iDIR/error.png" "E-R-R-O-R" "Could not detect focused monitor"
  exit 1
fi

# Monitor details
scale_factor=$(hyprctl monitors -j | jq -r --arg mon "$focused_monitor" '.[] | select(.name == $mon) | .scale')
monitor_height=$(hyprctl monitors -j | jq -r --arg mon "$focused_monitor" '.[] | select(.name == $mon) | .height')

calc_icon_size=$(echo "scale=0; ($monitor_height * 130) / ($scale_factor * 1080)" | bc 2>/dev/null || echo 130)
[[ -z "$calc_icon_size" || "$calc_icon_size" -lt 80 ]] && calc_icon_size=130
rofi_override="element-icon{size:${calc_icon_size}px;}"

# Kill existing wallpaper daemons for video
kill_wallpaper_for_video() {
  swww kill 2>/dev/null
  pkill mpvpaper 2>/dev/null
  pkill swaybg 2>/dev/null
  pkill hyprpaper 2>/dev/null
}

# Kill existing wallpaper daemons for image
kill_wallpaper_for_image() {
  pkill mpvpaper 2>/dev/null
  pkill swaybg 2>/dev/null
  pkill hyprpaper 2>/dev/null
}

# Retrieve wallpapers (both images & videos)
mapfile -d '' PICS < <(find -L "${wall_dirs[@]}" -type f \( \
  -iname "*.jpg" -o -iname "*.jpeg" -o -iname "*.png" -o -iname "*.gif" -o \
  -iname "*.bmp" -o -iname "*.tiff" -o -iname "*.webp" -o \
  -iname "*.mp4" -o -iname "*.mkv" -o -iname "*.mov" -o -iname "*.webm" \) -print0)

RANDOM_PIC="${PICS[$((RANDOM % ${#PICS[@]}))]}"
RANDOM_PIC_NAME=". aleatorio"

# Rofi command
rofi_command="rofi -i -dmenu -config $rofi_theme -theme-str $rofi_override"

# Sorting Wallpapers
menu() {
  declare -A seen_names
  local unique_pics=()
  for p in "${PICS[@]}"; do
    local bname
    bname=$(basename "$p")
    if [[ -z "${seen_names[$bname]}" ]]; then
      seen_names["$bname"]=1
      unique_pics+=("$p")
    fi
  done

  readarray -t sorted_options < <(printf '%s\n' "${unique_pics[@]}" | sort -V)

  # Safe thumbnail for random option to prevent crash/freeze on raw unstripped image
  local random_pic_name
  random_pic_name=$(basename "$RANDOM_PIC")
  local random_icon=""
  if [[ "$random_pic_name" =~ \.gif$ ]]; then
    random_icon="$HOME/.cache/gif_preview/${random_pic_name}.png"
  elif [[ "$random_pic_name" =~ \.(mp4|mkv|mov|webm|MP4|MKV|MOV|WEBM)$ ]]; then
    random_icon="$HOME/.cache/video_preview/${random_pic_name}.png"
  else
    random_icon="$HOME/.cache/wallpaper_preview/${random_pic_name}"
  fi
  if [[ ! -s "$random_icon" ]]; then
    random_icon="$iDIRi/picture.png"
    [[ ! -f "$random_icon" ]] && random_icon="$RANDOM_PIC"
  fi

  printf "%s\x00icon\x1f%s\n" "$RANDOM_PIC_NAME" "$random_icon"

  for pic_path in "${sorted_options[@]}"; do
    pic_name=$(basename "$pic_path")
    if [[ "$pic_name" =~ \.gif$ ]]; then
      cache_gif_image="$HOME/.cache/gif_preview/${pic_name}.png"
      if [[ ! -s "$cache_gif_image" ]]; then
        mkdir -p "$HOME/.cache/gif_preview"
        magick "$pic_path[0]" -thumbnail 240x135 -strip "$cache_gif_image" 2>/dev/null
      fi
      printf "%s\x00icon\x1f%s\n" "$pic_name" "$cache_gif_image"
    elif [[ "$pic_name" =~ \.(mp4|mkv|mov|webm|MP4|MKV|MOV|WEBM)$ ]]; then
      cache_preview_image="$HOME/.cache/video_preview/${pic_name}.png"
      if [[ ! -s "$cache_preview_image" ]]; then
        mkdir -p "$HOME/.cache/video_preview"
        ffmpeg -v error -y -i "$pic_path" -ss 00:00:01.000 -vframes 1 -s 240x135 "$cache_preview_image" 2>/dev/null
      fi
      printf "%s\x00icon\x1f%s\n" "$pic_name" "$cache_preview_image"
    else
      cache_image="$HOME/.cache/wallpaper_preview/${pic_name}"
      if [[ ! -s "$cache_image" ]]; then
        mkdir -p "$HOME/.cache/wallpaper_preview"
        magick "$pic_path" -thumbnail 240x135 -strip "$cache_image" 2>/dev/null
      fi
      printf "%s\x00icon\x1f%s\n" "$pic_name" "$cache_image"
    fi
  done
}


modify_startup_config() {
  local selected_file="$1"
  local startup_config="$HOME/.config/hypr/UserConfigs/Startup_Apps.conf"

  # Check if it's a live wallpaper (video)
  if [[ "$selected_file" =~ \.(mp4|mkv|mov|webm)$ ]]; then
    # For video wallpapers:
    sed -i '/^\s*exec-once\s*=\s*swww-daemon\s*--format\s*xrgb\s*$/s/^/\#/' "$startup_config"
    sed -i '/^\s*#\s*exec-once\s*=\s*mpvpaper\s*.*$/s/^#\s*//;' "$startup_config"

    # Update the livewallpaper variable with the selected video path (using $HOME)
    selected_file="${selected_file/#$HOME/\$HOME}" # Replace /home/user with $HOME
    sed -i "s|^\$livewallpaper=.*|\$livewallpaper=\"$selected_file\"|" "$startup_config"

    echo "Configured for live wallpaper (video)."
  else
    # For image wallpapers:
    sed -i '/^\s*#\s*exec-once\s*=\s*swww-daemon\s*--format\s*xrgb\s*$/s/^\s*#\s*//;' "$startup_config"

    sed -i '/^\s*exec-once\s*=\s*mpvpaper\s*.*$/s/^/\#/' "$startup_config"

    echo "Configured for static wallpaper (image)."
  fi
}

# Apply Image Wallpaper
apply_image_wallpaper() {
  local image_path="$1"

  kill_wallpaper_for_image

  if ! pgrep -x "swww-daemon" >/dev/null && ! pgrep -x "awww-daemon" >/dev/null; then
    echo "Starting wallpaper daemon..."
    (awww-daemon || swww-daemon) &
    # Wait for the daemon to accept commands before applying the image
    for _ in $(seq 1 20); do
      swww query >/dev/null 2>&1 && break
      sleep 0.1
    done
  fi

  # Apply wallpaper to all monitors/outputs
  swww img "$image_path" $SWWW_PARAMS

  # The engine renders every palette and performs the targeted reloads.
  "$SCRIPTSDIR/WallustSwww.sh" "$image_path"

}

apply_video_wallpaper() {
  local video_path="$1"

  # Check if mpvpaper is installed
  if ! command -v mpvpaper &>/dev/null; then
    notify-send -i "$iDIR/error.png" "E-R-R-O-R" "mpvpaper not found"
    return 1
  fi
  kill_wallpaper_for_video

  # Apply video wallpaper using mpvpaper
  mpvpaper '*' -o "load-scripts=no no-audio --loop" "$video_path" &
}

# Main function
main() {
  choice=$(menu | $rofi_command)
  choice=$(echo "$choice" | xargs)
  RANDOM_PIC_NAME=$(echo "$RANDOM_PIC_NAME" | xargs)

  if [[ -z "$choice" ]]; then
    echo "No choice selected. Exiting."
    exit 0
  fi

  # Handle random selection correctly
  if [[ "$choice" == "$RANDOM_PIC_NAME" ]]; then
    choice=$(basename "$RANDOM_PIC")
  fi

  choice_basename=$(basename "$choice" | sed 's/\(.*\)\.[^.]*$/\1/')

  # Search for the selected file in the wallpapers directory, including subdirectories
  selected_file=$(find "${wall_dirs[@]}" -iname "$choice_basename.*" -print -quit)

  if [[ -z "$selected_file" ]]; then
    echo "File not found. Selected choice: $choice"
    exit 1
  fi

  # Modify the Startup_Apps.conf file based on wallpaper type
  modify_startup_config "$selected_file"

  # **CHECK FIRST** if it's a video or an image **before calling any function**
  if [[ "$selected_file" =~ \.(mp4|mkv|mov|webm|MP4|MKV|MOV|WEBM)$ ]]; then
    apply_video_wallpaper "$selected_file"
  else
    apply_image_wallpaper "$selected_file"
  fi
}

# Check if rofi is already running
if [[ "${BASH_SOURCE[0]}" == "${0}" ]]; then
  if pidof rofi >/dev/null; then
    pkill rofi
  fi
  main
fi