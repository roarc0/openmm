#!/usr/bin/env sh
# Launch the installed game. Other arguments go to the game, e.g. -nomovie to start at the menu.
#   --game 6|7|8     choose the original game (default 6)
#   --isolated       play a disposable copy of the installation
#   --proton NAME    use this Proton build (also OPENMM_PROTON) instead of Proton 11.0
#   --choose         pick a Proton build from a menu
#   --list-protons   print the available builds
# WINE selects a specific Wine executable and skips Proton.
set -eu

experimental="Proton - Experimental"
preferred="Proton 11.0"

# Print the directory of every Proton build that has a Wine executable.
find_protons() {
    seen=:
    for steam in "$HOME/.var/app/com.valvesoftware.Steam/.local/share/Steam" \
        "$HOME/.local/share/Steam" "$HOME/.steam/root"; do
        # Native Steam paths are usually links to the same directory.
        steam=$(readlink -f "$steam") || continue
        case "$seen" in *":$steam:"*) continue ;; esac
        seen="$seen$steam:"
        for build in "$steam/steamapps/common/$experimental" "$steam"/steamapps/common/Proton* \
            "$steam"/compatibilitytools.d/* /usr/share/steam/compatibilitytools.d/*; do
            [ -x "$build/files/bin/wine" ] || continue
            case "$seen" in *":$build:"*) continue ;; esac
            seen="$seen$build:"
            echo "$build"
        done
    done
}

list_names() {
    echo "$protons" | while IFS= read -r build; do echo "${build##*/}"; done
}

# Set $build to the build called $1.
select_named() {
    while IFS= read -r build; do
        [ "${build##*/}" != "$1" ] || return 0
    done <<LIST
$protons
LIST
    return 1
}

# Set $build from a numbered menu. Enter takes the preferred build.
select_from_menu() {
    default=$preferred
    select_named "$default" || default=$(list_names | { IFS= read -r name; echo "$name"; })
    echo "Proton builds:" >&2
    count=0
    while IFS= read -r build; do
        count=$((count + 1))
        mark=
        [ "${build##*/}" != "$default" ] || mark=" (default)"
        echo "  $count) ${build##*/}$mark" >&2
    done <<LIST
$protons
LIST
    while :; do
        printf 'Choose [1-%s, Enter for default]: ' "$count" >&2
        IFS= read -r answer || exit 1
        if [ -z "$answer" ]; then select_named "$default"; break; fi
        number=0
        while IFS= read -r build; do
            number=$((number + 1))
            [ "$number" != "$answer" ] || break 2
        done <<LIST
$protons
LIST
    done
}

# Set up $wine and its environment for the Proton files directory $1.
use_proton() {
    proton=$1
    wine="$proton/bin/wine"
    # A prefix updated by a newer build may not work in an older one, so each
    # build keeps its own, separate from system Wine.
    build=${proton%/files}
    name=${build##*/}
    case "$name" in
        "$experimental" | files) suffix= ;;
        *) suffix="-$(printf %s "${name#Proton[ -]}" | tr -c 'A-Za-z0-9._-' '-')" ;;
    esac
    export WINEPREFIX="${WINEPREFIX:-$HOME/.wine-mm${game}-proton$suffix}"
    export PATH="$proton/bin:$PATH"
    # Supply the 32-bit Flatpak dependencies only to this game.
    runtime=/var/lib/flatpak/runtime
    for lib in "$runtime"/org.freedesktop.Platform.Compat.i386/x86_64/*/active/files; do
        test -f "$lib/libpulse.so.0" || continue
        version=${lib%/active/files}
        gl="$runtime/org.freedesktop.Platform.GL32.default/x86_64/${version##*/}/active/files/lib"
        # libpulse.so needs its private libpulsecommon in the subdirectory.
        export LD_LIBRARY_PATH="$lib/pulseaudio:$gl:/usr/lib:$lib:$proton/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
        if [ -d "$gl/dri" ]; then
            export LIBGL_DRIVERS_PATH="$gl/dri:/usr/lib64/dri"
        fi
    done
    dlls="$WINEPREFIX/drive_c/windows/syswow64"
    if [ ! -d "$dlls" ]; then
        "$wine" wineboot -u
    fi
    for dll in "$proton"/lib/vkd3d/i386-windows/libvkd3d*.dll; do
        if [ -f "$dll" ] && [ ! -e "$dlls/${dll##*/}" ]; then
            command cp "$dll" "$dlls/"
        fi
    done
}

game=6
isolate=false
choose=false
requested=${OPENMM_PROTON:-}
while [ $# -gt 0 ]; do
    case "$1" in
        --game)
            case "${2:-}" in
                6|7|8) game=$2; shift ;;
                *) echo "--game needs 6, 7 or 8" >&2; exit 1 ;;
            esac
            ;;
        --isolated) isolate=true ;;
        --choose) choose=true ;;
        --proton)
            [ $# -ge 2 ] || { echo "--proton needs a build name" >&2; exit 1; }
            requested=$2
            shift
            ;;
        --list-protons) protons=$(find_protons); [ -z "$protons" ] || list_names; exit ;;
        *) break ;;
    esac
    shift
done

case "$game" in
    6) cd "${OPENMM_PATH_MM6:-data/mm6}" ;;
    7) cd "${OPENMM_PATH_MM7:-data/mm7}" ;;
    8) cd "${OPENMM_PATH_MM8:-data/mm8}" ;;
esac
exe="MM$game.exe"
test -f "$exe" || { echo "$exe missing in $PWD" >&2; exit 1; }

# Choose before copying the installation, so mistakes fail quickly.
files=
if $choose; then
    protons=$(find_protons)
    [ -n "$protons" ] || { echo "No Proton builds found" >&2; exit 1; }
    select_from_menu
    files="$build/files"
elif [ -n "$requested" ]; then
    protons=$(find_protons)
    select_named "$requested" || {
        echo "Proton build '$requested' not found. Available:" >&2
        list_names >&2
        exit 1
    }
    files="$build/files"
elif [ -n "${WINE:-}" ]; then
    :
elif [ -n "${OPENMM_PROTON_FILES:-}" ]; then
    files=$OPENMM_PROTON_FILES
elif protons=$(find_protons) && select_named "$preferred"; then
    files="$build/files"
elif ! command -v wine >/dev/null; then
    [ -n "$protons" ] || { echo "Install Wine or Proton, or set WINE to a Wine executable" >&2; exit 1; }
    IFS= read -r build <<LIST
$protons
LIST
    files="$build/files"
fi

# Quick Start can replace data/new.lod even when Saves is private.
if $isolate; then
    isolated=$(mktemp -d "${TMPDIR:-/tmp}/openmm-original.XXXXXXXX")
    echo "Keeping comparison copy in $isolated" >&2
    command cp -RL . "$isolated/"
    cd "$isolated"
    export "OPENMM_PATH_MM$game=$PWD"
fi

export GDK_BACKEND=x11
# Some shells set this for safety. Wine honors it and then cannot find the game executable here.
unset NoDefaultCurrentDirectoryInExePath
wine=${WINE:-wine}
if [ -n "$files" ]; then
    echo "Using ${files%/files}" >&2
    use_proton "$files"
fi

export WINEPREFIX="${WINEPREFIX:-$HOME/.wine-mm$game}"
if [ "${OPENMM_NO_GAMESCOPE:-0}" != 1 ] && command -v gamescope >/dev/null; then
    # gamescope scales the native frame to a centered fullscreen picture.
    # Its file capabilities make the loader drop LD_LIBRARY_PATH, so set it again for Wine.
    exec gamescope -f -w 640 -h 480 -W 1920 -H 1080 -- \
        env ${LD_LIBRARY_PATH:+"LD_LIBRARY_PATH=$LD_LIBRARY_PATH"} "$wine" explorer "/desktop=MM$game,640x480" "$exe" "$@"
fi
exec "$wine" explorer "/desktop=MM$game,${OPENMM_OG_DESKTOP:-640x480}" "$exe" "$@"
