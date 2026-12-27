# Hyprswitch

A small [iced](https://iced.rs) app for searching running processes, then focusing or killing them, styled with [Rosé Pine](https://rosepinetheme.com).

## Features

- Search running processes as you type
- Focus a process’s window on Hyprland, or kill the process
- Rosé Pine theme

## Requirements

- A recent stable Rust toolchain
- iced 0.13
- Hyprland, with `hyprctl`

## Build and run

```sh
cargo run --release
```

## Usage

Open the app, type to filter the list, and act on the selected process. Press <kbd>Esc</kbd> to close.

Focusing only works for processes that own a window. A command running inside a terminal usually has none of its own.
