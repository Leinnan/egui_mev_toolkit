# Crate rules

`scripts/check-boundaries.sh` enforces what a dependency tree can prove. The rest is for review.

1. **Admission.** A crate or item needs two or more projects that have that code today and no app types, or a place on the list below. One project's code stays in that project until a second one wants it.
2. **Features.**
   - The workspace has `egui` and `eframe` with no default features. Each crate lists the minimum it needs.
   - No crate requires a renderer, except `egui_mev_host`, which is a window. Only `egui_mev_app`'s `eframe` feature pulls in `eframe`, and its `wgpu` feature picks that backend. The app chooses otherwise.
   - OS calls in `egui_mev_theme` stay behind `native`, so a look can be rendered anywhere without them.
   - Optional integrations stay behind features, off by default. Iced uses renderer-free dependencies and the Crux dependency belongs to its dedicated adapter.
3. **No umbrella crate.** Projects depend on crates directly.
4. **Configuration comes from the app.** Palette, fonts, IDs, app names and env var names are passed in.
5. **No globals.** Per-app state lives in `Context` data, so parallel test harnesses stay isolated and one process can hold two looks. Caches are the exception: `text_fit` keeps its galley pool per thread.
6. **Naming.** `*_core` has no UI framework or Crux dependency. New framework-independent packages and other adapters use `mev_*`. Existing package names remain available.
7. **Not here:** app screens, document models, file-format loaders, and anything that needs an app type to make sense.

## Admitted by decision

These have one source project today, and were included on purpose on 2026-11-04:

- `egui_mev_core`: `selection`, `spline`
- `egui_mev_widgets`: `text_fit`, breadcrumb `fit`, `SearchPicker`
- `egui_mev_data`: `FormState`, `TableView`, with their specs and logic in `egui_mev_data_core` (2026-11-09) for an app whose shared core has no egui
- `egui_mev_graphics`: curve editor, color editor, rulers
- `egui_mev_host`: raw winit window

- `mev_tasks_core`, `mev_commands_core`, `mev_desktop` and `mev_theme_core` extract shared behavior from the egui packages, Gitrs and DirFleet.
- `mev_iced` and `mev_crux` are explicit adapters for the Gitrs and DirFleet pilots.
- `mev_iced_widgets`: theme-driven Iced widget styles and composites using backend-free `iced_widget`.
- `mev_theme_core`: `native` (`mundy`) OS preference watcher, `adjust_accent` WCAG solver, `with_high_contrast`, `group_palette`.
- `mev_tasks_core`: `RenderGate` (16 ms coalescing window).
- `egui_mev_core`: `EditHistory` (byte budget + run merging), `diff::changed_lines`, `text` (`find_matches`, `ellipsize`), `time` (`civil_date`, date/relative formatters).
- `mev_desktop`: `native` macOS Dock icon helper (`set_macos_app_icon`).
- `mev_crux` (`bridge` feature), `mev_crux_codegen`, `apple/MevAppleKit`, and `apple/MevAppleSwiftTerm`: shared Apple client plumbing, zero-copy Swift `Serde` overrides, Crux FFI bridge/codegen, and SwiftUI widgets extracted from other projects.

## Parked

- **Not adopted from upstream yet:** dock style (`egui_dock`) and Phosphor constants (`egui-phosphor`) now support egui 0.38; puffin helpers (`puffin_egui`) still target an earlier egui. Phosphor already works through `IconFont::Custom`.
- **Out of scope for system themes:** vibrancy and native materials on macOS (no source has them), automatic accent-change detection (install `Theme::system()` again instead), Linux native looks (Linux gets Graphite), tray icons by OS theme.
- **One consumer:** Lucide picker, `ViewTransform`, `TileCache`, panel-state repair, `RotatingLog`, `FailureRecord`.
- **App-bound:** `chip_input`, `path_editor`, breadcrumb `show`, `JobScheduler`, `AssetManager`, multi-window docking, `TrayController`, pen input, pixel undo.
