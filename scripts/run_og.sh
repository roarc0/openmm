#!/usr/bin/env sh
# Launch the installed game. Pass -nomovie to start at the menu.
set -eu

cd "${OPENMM_PATH_MM6:-data/mm6}"
test -f MM6.exe || { echo "MM6.exe missing in $PWD" >&2; exit 1; }
# Quick Start can replace data/new.lod even when Saves is private.
if [ "${1:-}" = --isolated ]; then
    shift
    isolated=$(mktemp -d "${TMPDIR:-/tmp}/openmm-original.XXXXXXXX")
    echo "Keeping comparison copy in $isolated" >&2
    command cp -RL . "$isolated/"
    cd "$isolated"
    export OPENMM_PATH_MM6="$PWD"
fi
export GDK_BACKEND=x11
wine=${WINE:-wine}

if ! command -v "$wine" >/dev/null && [ -z "${WINE:-}" ]; then
    # Steam Flatpak on hosts without system Wine. Keep this prefix separate
    # from system Wine and supply the 32-bit dependencies only to this game.
    steam="$HOME/.var/app/com.valvesoftware.Steam/.local/share/Steam/steamapps/common"
    proton=${OPENMM_PROTON_FILES:-"$steam/Proton - Experimental/files"}
    wine="$proton/bin/wine"
    test -x "$wine" || { echo "Install Wine or set WINE to a Wine executable" >&2; exit 1; }
    export WINEPREFIX="${WINEPREFIX:-$HOME/.wine-mm6-proton}"
    export PATH="$proton/bin:$PATH"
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
fi

export WINEPREFIX="${WINEPREFIX:-$HOME/.wine-mm6}"
set -- "$wine" explorer /desktop=MM6,640x480 MM6.exe "$@"
if [ "${OPENMM_NO_GAMESCOPE:-0}" != 1 ] && command -v gamescope >/dev/null; then
    exec gamescope -w 640 -h 480 -W 1920 -H 1080 -- "$@"
fi
exec "$@"
