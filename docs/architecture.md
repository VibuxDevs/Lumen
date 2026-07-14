# Lumen architecture

Lumen is organized as a small Rust TUI application with clear module boundaries:

- app: application state and document history
- editor: cursor and editing state
- renderer: terminal UI rendering with Ratatui
- commands/keymap: keyboard handling
- explorer/search/themes/plugins/lsp/git: future feature modules

The current milestone focuses on a friendly, discoverable editing experience with a status bar, keyboard shortcuts, and undo/redo support.
