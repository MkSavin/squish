#!/bin/sh
set -eu

uninstall=false
if [ "${1:-}" = "--uninstall" ]; then
    uninstall=true
    shift
fi

os=$(uname -s)
case "$os" in
    Darwin)
        target="$HOME/Library/Services/Squish.workflow"
        if $uninstall; then
            rm -rf "$target"
            printf '%s\n' 'Removed Squish from Finder Quick Actions.'
            exit 0
        fi

        root=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
        mkdir -p "$HOME/Library/Services"
        rm -rf "$target"
        cp -R "$root/macos/Squish.workflow" "$target"
        printf '%s\n' 'Installed Squish in Finder > Quick Actions.'
        printf '%s\n' 'Enable it in System Settings > General > Login Items & Extensions > Finder if hidden.'
        ;;
    Linux)
        data=${XDG_DATA_HOME:-$HOME/.local/share}
        wrapper="$data/squish/context-menu"
        nautilus="$data/nautilus/scripts/Squish"
        nemo="$data/nemo/scripts/Squish"
        dolphin="$data/kio/servicemenus/squish.desktop"
        legacy_dolphin="$data/kservices5/ServiceMenus/squish.desktop"

        if $uninstall; then
            rm -f "$wrapper" "$nautilus" "$nemo" "$dolphin" "$legacy_dolphin"
            rmdir "$data/squish" 2>/dev/null || true
            printf '%s\n' 'Removed Squish from Nautilus, Nemo and Dolphin.'
            exit 0
        fi

        binary=${1:-}
        if [ -z "$binary" ]; then
            binary=$(command -v squish || true)
        fi
        if [ -z "$binary" ] || [ ! -x "$binary" ]; then
            printf '%s\n' 'squish was not found; pass the full path to its executable.' >&2
            exit 1
        fi

        mkdir -p "$(dirname "$wrapper")" "$(dirname "$nautilus")" \
            "$(dirname "$nemo")" "$(dirname "$dolphin")" "$(dirname "$legacy_dolphin")"
        quoted_binary=$(printf '%s' "$binary" | sed "s/'/'\\\\''/g")
        {
            printf '%s\n' '#!/bin/sh'
            printf "exec '%s'" "$quoted_binary"
            printf '%s\n' ' -- "$@"'
        } > "$wrapper"
        chmod +x "$wrapper"
        cp "$wrapper" "$nautilus"
        cp "$wrapper" "$nemo"

        quoted_wrapper=$(printf '%s' "$wrapper" | sed 's/\\/\\\\/g; s/"/\\"/g; s/`/\\`/g; s/\$/\\$/g')
        for desktop in "$dolphin" "$legacy_dolphin"; do
            {
                printf '%s\n' '[Desktop Entry]' 'Type=Service' 'MimeType=video/*;' 'Actions=Squish'
                printf '%s\n' '[Desktop Action Squish]' 'Name=Squish video' 'Icon=video-x-generic'
                printf 'Exec="%s" %%F\n' "$quoted_wrapper"
            } > "$desktop"
            chmod +x "$desktop"
        done
        printf '%s\n' 'Installed Squish for Nautilus, Nemo and Dolphin.'
        printf '%s\n' 'Look under Scripts or Actions; restart the file manager if needed.'
        ;;
    *)
        printf 'Unsupported operating system: %s\n' "$os" >&2
        exit 1
        ;;
esac

printf '%s\n' 'Successfully encoded originals will be moved to the trash.'
