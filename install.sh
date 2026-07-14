#!/usr/bin/env sh
set -e

# Install Lumen into ~/.local and add ~/.local/bin to PATH.
INSTALL_ROOT="$HOME/.local"
BIN_DIR="$INSTALL_ROOT/bin"

mkdir -p "$BIN_DIR"
cargo install --path . --root "$INSTALL_ROOT"

update_path_file() {
    PROFILE_FILE="$1"
    PATH_LINE="export PATH=\"$BIN_DIR:\$PATH\""

    if [ ! -f "$PROFILE_FILE" ]; then
        touch "$PROFILE_FILE"
    fi

    if ! grep -Fqx "$PATH_LINE" "$PROFILE_FILE" 2>/dev/null; then
        echo "$PATH_LINE" >> "$PROFILE_FILE"
        echo "Added $BIN_DIR to PATH in $PROFILE_FILE."
    fi
}

update_fish_path() {
    FISH_FILE="$HOME/.config/fish/config.fish"
    PATH_LINE="set -gx PATH $BIN_DIR \$PATH"

    mkdir -p "$(dirname "$FISH_FILE")"
    if [ ! -f "$FISH_FILE" ]; then
        touch "$FISH_FILE"
    fi

    if ! grep -Fxq "$PATH_LINE" "$FISH_FILE" 2>/dev/null; then
        echo "$PATH_LINE" >> "$FISH_FILE"
        echo "Added $BIN_DIR to PATH in $FISH_FILE."
    fi
}

if [ -n "$SHELL" ] && echo "$SHELL" | grep -q "fish$"; then
    update_fish_path
else
    if [ -f "$HOME/.bashrc" ]; then
        update_path_file "$HOME/.bashrc"
    elif [ -f "$HOME/.zshrc" ]; then
        update_path_file "$HOME/.zshrc"
    else
        update_path_file "$HOME/.profile"
    fi
fi

echo "Lumen installed. Run 'lumen' after restarting your shell or sourcing your profile."
