# egui_mev_toolkit

Shared foundations for Rust desktop apps, with adapters for egui 0.38, Iced 0.14, and Crux 0.20.

| Crate | What it holds |
|---|---|
| `egui_mev_core` | Pure logic with no egui: undo/edit history, atomic files, weighted LRU, list selection, splines, line diff, Unicode text search, civil dates, byte formatting |
| `egui_mev_theme` | Windows and macOS system themes, palette, metrics, light/dark, fonts, icon glyphs |
| `egui_mev_widgets` | Buttons drawn per OS look, cards, form rows, dialogs, toasts, text fitting, `SearchPicker` |
| `egui_mev_data_core` | Forms and tables as serde specs with no egui: validation, conditions, sorting, filtering, row statuses |
| `egui_mev_data` | `FormState` and `TableView`: `egui_mev_data_core`'s forms and tables drawn with egui |
| `egui_mev_graphics` | Curve editor, color editor, rulers |
| `egui_mev_commands` | Shortcuts, keymaps, command queue, menus, command palette, native macOS menu |
| `egui_mev_tasks` | Worker-to-UI plumbing: repaint waker, event inbox, mailbox, keyed worker, poller |
| `egui_mev_app` | App shell: native window chrome, title bar, window drag, settings, paths, startup timing, log viewer, eframe presets |
| `egui_mev_host` | A raw winit window for what eframe can't host, such as Mica |
| `egui_mev_test` | `egui_kittest` helpers, used as a dev-dependency |
| `egui_mev_icons_subset` | A tool that cuts a Lucide font subset from the icons an app uses |
| `egui_mev_inspect` | Reflect-driven editor over `bevy_reflect`, without the `bevy` crate |
| `mev_tasks_core` | Callback-driven workers, polling, mailboxes, FIFO events, render invalidation, and frame-paced `RenderGate` |
| `mev_desktop` | App paths, log buffers, opt-in settings and picker requests, and macOS Dock icon helper (`native`) |
| `mev_commands_core` | Platform-aware shortcuts (with display formatting and physical-key fallback), availability, and command ranking |
| `mev_theme_core` | Semantic sRGBA colors, contrast-enforcing accent adjustment, high-contrast mode, Graphite presets, spacing, appearance, and optional `mundy` OS preference watcher (`native`) |
| `mev_iced` | Opt-in `iced_core`-only shortcut, palette, font bundle, and theme adapters for Iced |
| `mev_iced_widgets` | Theme-driven Iced widget styles and reusable UI composites using backend-free `iced_widget` |
| `mev_crux` | Typed shell effect delivery, coalesced renders, FNV-1a schema hashing, and optional panic-safe `CoreBridge`/`GuardedBridge` (`bridge` feature) for Crux |
| `mev_crux_codegen` | Shared Crux `facet_typegen` Swift/Kotlin post-processing, canonical zero-copy `Serde` overrides, and schema fingerprinting |
| `apple/MevAppleKit` | Modular SwiftPM package (iOS 17+ / macOS 14+, zero ext deps): `MevApplePlatform`, `MevAppleKeychain`, `MevAppleNetwork`, `MevApplePerf`, `MevAppleQR`, `MevAppleCrux`, `MevAppleSwiftUI`, `MevAppleFiles`, `MevAppleTerminal` |
| `apple/MevAppleSwiftTerm` | Separate optional SwiftPM package wrapping `SwiftTerm` with persistent session management and iOS/macOS host views |

Read [docs/crate-rules.md](docs/crate-rules.md) before adding a crate or a dependency and [docs/consuming.md](docs/consuming.md) for how a project uses these crates.

Projects on egui 0.36, including everything on `bevy_egui`, can use the shared foundations and adapters that have no egui dependency.

## Commands

```sh
just check        # fmt, clippy -D warnings, crate boundaries
just test         # all tests, with nextest when installed
just check-alone  # each crate alone with no default features
just check-web    # crates meant to run on the web
just check-windows # Windows code, which only compiles from other OSes
just ci           # everything CI runs
```

## License

MIT OR Apache-2.0, at your option. Bundled fonts keep their own licenses: see the `assets/fonts` directories.
