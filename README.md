# ROB RUN Companion

A modular, standalone Windows companion application for **ROB RUN** built with `egui` and `eframe` (`wgpu` backend), compiled into a single `ROBRUN_Companion.exe` with embedded icon, Windows metadata, and static CRT linking.

## Safety & Compatibility

- **No memory modification**: Never reads or writes game process memory.
- **No code injection**: Runs as a completely independent desktop application.
- **No anti-cheat bypass**: Uses only officially exported JSON data, user-logged records, or built-in simulated feeds.
- **Honest statistics**: Loot analysis never claims to know unrevealed random rewards, and roulette statistics explicitly treat each spin as independent.

## Workspace Structure

```text
rob-run-companion/
├── .cargo/config.toml              # Static CRT (+crt-static) for standalone Windows EXE
├── Cargo.toml                      # Workspace + size-optimized [profile.release]
├── config.example.toml             # Example TOML configuration
├── README.md
└── crates/
    ├── rob_core/                   # Shared types, error handling, TOML config & PresetManager
    ├── rob_radar/                  # Real-time player radar & player information table
    ├── rob_items/                  # Searchable equipment viewer & item information card
    ├── rob_loot/                   # Loot database & historical opening statistics
    ├── rob_aim/                    # Independent aim-training sandbox & FOV visualization
    ├── rob_roulette/               # Roulette outcome tracker & frequency dashboard
    └── rob_app/                    # Main egui/wgpu desktop app, HOME menu, build.rs & icon
```

## Prerequisites (Windows 10/11)

1. Install **Rust** (1.78+ recommended) via [rustup](https://rustup.rs/).
2. Install **Visual Studio Build Tools** with the **Desktop development with C++** workload (MSVC linker + Windows SDK for `winresource`).
3. DirectX 12 or Vulkan GPU drivers (used by `wgpu`).

## Build the Standalone EXE

Run from the workspace root (`rob-run-companion`):

```powershell
cargo build -p rob_app --release
```

### Generated Executable Location

```text
target\release\ROBRUN_Companion.exe
```

You can copy `ROBRUN_Companion.exe` anywhere and run it standalone—no extra DLLs or VC++ redistributable installers are required.

## Running Tests

```powershell
cargo test --workspace
```

## Usage

1. **Launch `ROBRUN_Companion.exe` first**, before starting ROB RUN. The status bar confirms `● RUNNING` and stays active in the background.
2. **Press `HOME`** to show or hide the **ROB RUN Companion Menu** (position and size are automatically remembered).
3. **Feature Toggles**: Toggle each of the 9 modules independently (`Player Radar`, `Player Information`, `Item Information`, `Equipment Viewer`, `Loot Database`, `Loot Statistics`, `Aim Training`, `FOV Visualization`, `Roulette Statistics`).
4. **Settings & Presets**: Customize colors, UI scale, hotkeys, save/load `config.toml`, manage `.toml` presets, or click **Restore Default Settings**.
