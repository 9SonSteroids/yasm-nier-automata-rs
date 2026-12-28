# YASM — Yet Another Save Manager for NieR: Automata (Rust / GPUI)

A Rust and [GPUI](https://gpui.rs) rewrite of [Eveldee/YASM.NieRAutomata](https://github.com/Eveldee/YASM.NieRAutomata) (originally written in C# / .NET 8 with ImGui).

![YASM — Saves Loader](screenshots/main.png)
![YASM — Save Editor](screenshots/editor.png)

YASM helps you organize, back up, import, and swap *NieR: Automata* save files while automatically preserving your Steam ID, game settings, and controls across saves.

## Features

- **Settings Importer** — Extracts your Steam ID, game settings, and controls from `SlotData_0.dat`, `SlotData_1.dat`, or `SlotData_2.dat` and stores them in `BaseSaveInfo.json` (compatible with the original C# YASM JSON format).
- **Save Loader** — Organizes saves stored in `Saves/` into group tabs (`|Default` for root-level saves, subdirectory names for grouped saves), supports inline renaming for both saves (`Ren`) and groups (`Rename`), persistent drag-and-drop and `◀` / `▶` category reordering (saved in `Options.json`), and one-click loading into Slot 0, 1, or 2.
- **Save Editor** — Edit any save slot (`S0`/`S1`/`S2`) or custom save directly from **Saves Loader** (`Edit` button): Money & EXP granular text inputs with live in-game Level display and direct Level input (`Lv 1–99`), Chapter Select dropdown with in-game chapter numbers/names (e.g. `Ch. 05-03 Alien Ship`), Difficulty, Partner AI, Play Time, Volumes, all 39 Weapons & levels with equip dropdown menus, Pods with ownership checkboxes (`own_podB`/`own_podC`) & 17 Pod Programs, Plug-in Chips (exact in-game cost ranges, **All Min ♦**, OS Chip protection, A/B/C repacking), Items (Consumables, Materials, single-unlock checkbox tabs for Keys & Cosmetics, and a **Fish** tab for all 41 fish), Cosmetics dropdown menus with accurate names (e.g. Blue Ribbon, hair color names, Pod skin names; auto-grants required items), Endings (`A–Z`, `△`), detailed individual menus for Archives (61), Picture Books (11), Fishing Encyclopedia (41), Unit Data, and Tutorials, plus Radar Map, Novels, Access Keys, and Debug Menu / Chapter Select / Trophy Shop flags.
- **Linux & Wine/Proton Support** — Auto-detects NieR: Automata's save folder inside Steam/Proton `compatdata/524220/pfx/...` (including Flatpak Steam and `libraryfolders.vdf`), `$WINEPREFIX`, and `~/.wine`. Use **Browse** / **Auto** in **Settings Importer** to select any custom prefix or save folder.
- **Create Save** — Snapshot any active game save slot (`SlotData_0.dat`–`SlotData_2.dat`) into a named group under `Saves/`.
- **Drag-and-Drop & Archive Import** — Drag and drop `.zip` archives or individual `235,980`-byte `.dat` save files directly onto the YASM window from anywhere in the app to import them immediately (`.zip` extracts into a group named after the archive; `.dat` imports into the active group or `|Default`). You can also use **Import from zip** via the native file dialog.
- **Global Toggle Hotkey** — Show/hide the window at any time (default `Ctrl + Backspace`). Modifiers and key are configurable from the **Options** panel and persisted in `Options.json`.
- **Always on Top & Resize Toggle** — Keep the window above the game and toggle resizability dynamically.
- **Native GPUI Interface** — GPU-accelerated dark UI with full Unicode/IME text input support, clipboard shortcuts (`Ctrl+C`, `Ctrl+X`, `Ctrl+V`, `Ctrl+A`), and selection.

## Paths

- **Game save directory**: `%USERPROFILE%\Documents\My Games\NieR_Automata` (`SlotData_0.dat`, `SlotData_1.dat`, `SlotData_2.dat`)
- **Custom saves directory**: `Saves\` next to the executable
- **Configuration**: `Options.json` and `BaseSaveInfo.json` next to the executable

## Usage

1. Run `yasm-nier-automata.exe`.
2. On first launch, open **Settings Importer** and click **Import** on one of your existing game save slots.
   - If you later change your in-game settings or controls, re-import from an updated save.
3. Switch to **Saves Loader** (selected automatically after importing):
   - Use **Create Save** to snapshot an existing slot with a custom name and group.
   - Drag and drop `.zip` archives or single `.dat` save files directly onto the window to import them, or use **Import from zip**.
   - Or manually drop `.dat` files (`235,980` bytes) into `Saves\` or `Saves\<Group>\` and click **Refresh Saves**.
4. Click **Slot 0**, **Slot 1**, or **Slot 2** on any save to copy it into the game save folder with your settings, Steam ID, and controls injected.
5. Press `Ctrl + Backspace` (or your configured shortcut) to hide/show YASM. Click **Quit** to save options and exit cleanly.

> Note: Swapping saves works while the game is running, though the in-game slot preview may not refresh immediately; loading the slot will still load the newly copied save.

## Building from Source

Requires Rust (2024 edition) on Windows:

```powershell
cargo test
cargo build --release
```

The compiled executable will be written to `target\release\yasm-nier-automata.exe`.

## Attribution & License

- Rewrite of [Eveldee/YASM.NieRAutomata](https://github.com/Eveldee/YASM.NieRAutomata) — MIT License, Copyright (c) 2024 Eveldee.
- Built with [gpui](https://github.com/zed-industries/zed) — Apache-2.0 License.
- This repository is licensed under the [MIT License](LICENSE).
