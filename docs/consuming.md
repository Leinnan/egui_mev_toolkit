# Using the toolkit from a project

## Dependencies

List the crates in the project's `[workspace.dependencies]`, all at one rev:

```toml
egui_mev_theme = { git = "https://github.com/Leinnan/egui_mev_toolkit", rev = "..." }
egui_mev_widgets = { git = "https://github.com/Leinnan/egui_mev_toolkit", rev = "..." }
```

Always use this exact URL. Cargo treats a different spelling as a different source and rejects the `git@github.com:` form.

Use one rev for every toolkit crate. Two revs compile two copies, and their `Palette` types won't match.

## Iced, Crux, and native shells

Use the same Git URL and rev for the new packages as for any existing toolkit dependency.

| Capability | Dependency |
|---|---|
| Background work and FIFO UI notifications | `mev_tasks_core`. Attach your dispatcher callback and drain events on the UI thread. Acknowledge an invalidation before reading the view. |
| App paths and a bounded log buffer | `mev_desktop`. Enable `toml` or `json` for typed settings, or `dialogs` for picker requests and scripted responses. The shell chooses how to show a picker. |
| Shared shortcuts and command availability | `mev_commands_core`. Supply the current platform when matching, and keep your app's saved shortcut format at its boundary. |
| Iced keyboard and command palette | `mev_iced` with `commands`. Use `commands::matches` (or `matches_with_physical` for Option/Shift-composed keys), `palette_rows`, `choose`, and `move_selection`. |
| Iced appearance | `mev_iced` with `theme`. Pass a semantic palette and current light/dark mode to `theme::theme` (or `theme_with_accent`). Read tokens back in style closures with `theme::palette_of`. For native OS accent/contrast watching, enable `mev_theme_core/native` (`mundy`). |
| Iced widget styles and composites | `mev_iced_widgets`. Uses backend-free `iced_widget` and `mev_iced/theme` without pulling in `wgpu` or `tiny-skia`. Icon slots accept caller-supplied elements. |
| Typed Crux effects | `mev_crux`. Send render effects to `ShellInbox::render` and queue other effects with `push`. In the UI callback, `drain` returns effects in order and `take_view` reads a fresh view if one was requested. |
| Panic-safe Crux FFI bridge | `mev_crux` with `bridge`. Wrap your `Core<A>` in `GuardedBridge<A>` (catches unwinding panics, recovers poisoned locks, exposes `take_reset()` and typed `process_event`). Pair with `fnv1a_hex` for startup schema handshake. |
| Crux Swift/Kotlin codegen | `mev_crux_codegen`. Use `SwiftCodegen::new("SharedTypes", out_dir)` to run `facet_typegen`, install zero-copy `Data`+`withData` Swift `Serde` overrides, guard or escape Swift keywords, enable `-O` on `Serde`, and emit FNV-1a fingerprints. |
| Apple client plumbing & widgets | Add `apple/MevAppleKit` as a SwiftPM dependency and link only the targets you use (`MevApplePlatform`, `MevAppleKeychain`, `MevAppleNetwork`, `MevApplePerf`, `MevAppleQR`, `MevAppleCrux`, `MevAppleSwiftUI`, `MevAppleFiles`, `MevAppleTerminal`). Apps embedding `SwiftTerm` also add `apple/MevAppleSwiftTerm`. |

## Installing the theme

Call this once, from the eframe app creator, for every egui context. To look like the OS it runs on, following its light or dark setting:

```rust
use egui_mev_theme::{FontOptions, Theme};

Theme::system().install_with_fonts(&cc.egui_ctx, &FontOptions::default());
```

Enable the `native` feature to read the user's accent colour from the OS. Without it, `Theme::system()` uses the platform's default accent.

Other choices:

- `Theme::for_family(family, accent)`: either look on any OS, which suits a look setting. `ThemeFamily::Graphite` is macOS-style and `ThemeFamily::Fluent` is Windows 11 style.
- `Theme::new(dark, light)`: palettes of your own, drawn like Graphite.
- `Theme::dark_only(palette)`: one palette, whatever the system asks for.
- `.with_metrics(Metrics::COMFORTABLE)`: other sizes, without changing the look.

`Appearance` is a ready-made System, Light or Dark setting. Install `Theme::system()` again to pick up a changed accent. Nothing watches for it.

Widgets take their structure from the family, so a dialog's buttons are listed with the main action first and the look decides where each goes. To use Segoe Fluent Icons where they exist, pass `Glyph::themed(ctx, icon)` to icon widgets. They only appear on Windows under Fluent, and Lucide stands in elsewhere.

After changing fonts at run time, call `egui_mev_widgets::text_fit::clear_pool()`. That cache is per thread, and cached text from the old fonts would come out garbled. Changing colours or metrics alone doesn't need it.

For snapshot tests, use fixed accents and machine-independent fonts, so a result doesn't depend on who runs it:

```rust
fluent::theme(AccentShades::WINDOWS_DEFAULT).install(&ctx);
fonts::install_test(&ctx, &FontOptions::default());
```

## Native window chrome

Fluent looks closest with Windows' rounded corners and a matching caption. Enable `egui_mev_app`'s `chrome` feature, and either wrap an eframe app in `ChromeApp`, or hold a `NativeChrome` per window and call `sync` each frame. Both are no-ops off Windows and off Fluent.

On macOS, `native::unified_titlebar(viewport)` extends content under the title bar, and `title_bar` leaves room for the traffic lights and drags the window. Both follow the platform rather than the look, so Fluent simulated on a Mac gets the Mac's window.

## Mica

Mica needs a transparent DX12 swapchain and `WS_EX_NOREDIRECTIONBITMAP`, which eframe can't set, so eframe apps stay solid. `egui_mev_host` is a raw winit window that can host it, falling back to the opaque look where the OS refuses. It runs a `HostApp` rather than an `eframe::App`, and `run` is the simple way in:

```rust
egui_mev_host::run(MyApp::default(), HostOptions::new("My app"))?;
```

The host doesn't enable `egui/default_fonts`. An app that may run where no system font is found needs `FontOptions::bundled_ui` or that feature.

## Renderers

`ChromeApp` doesn't forward `App::on_exit`, so a wrapped app cleans up in `Drop`.

`egui_mev_app` picks no renderer. Its `eframe` feature doesn't compile on its own, because eframe 0.38 needs one, so the app enables `eframe/glow` or `eframe/wgpu_no_default_features` itself, or uses the `wgpu` feature for per-OS backend presets.

## Icon fonts

`egui-mev-icons-subset --scan src --out assets/fonts/lucide-subset.ttf` cuts a Lucide subset, and `--check` fails when the committed one is stale. Subsets depend on the `lucide-icons` version, so a project moving to this toolkit's version regenerates its subset once.

## Forms and tables without egui

`egui_mev_data_core` holds the form and table specs and their logic: validation, `visible_if` and `enabled_if`, submit labels, sorting, the size filter, row statuses and cell text. A shared core that draws nothing depends on it alone; `egui_mev_data` re-exports the same types and draws them, and `TableView::table` gives the `Table` it draws.

## Trying toolkit changes in a project

From the project's checkout:

```bash
cargo --config "$(/path/to/egui_mev_toolkit/scripts/toolkit-dev-config.sh)" check
```

This rewrites `Cargo.lock`. Restore it before committing, then pin the new rev.

`clippy` and `nextest` are external subcommands, so cargo ignores a `--config` placed before them and silently builds the pinned rev. Put it after: `cargo clippy --config "$config"`, `cargo nextest run --config "$config"`.

## Breaking changes

- **`mev_iced::theme::theme` maps `primary.strong` to `p.accent_hover`.** Previously it mapped `primary.strong` to `p.accent`. Primary button hover/pressed states now follow the palette's hover colour.

- **`PaletteItem` has an `enabled` field.** A struct literal adds `enabled: true`; `PaletteItem::new` sets it. `palette_items` builds the items from a `Menu` table and an `Availability`, so the palette offers and greys out what the menus do.

- **Data dialogs:** `Form` now accepts `danger`, `submit_when`, `blocked` and read-only `paths` fields. `FormState::toolbar_ui` and `message_ui`, and `TableView::filter_ui`, `summary_ui` and `body_ui` let a project compose its own dialog around the shared state. `TableLabels` customizes menu text and `payload_text` enables copying a payload. `RowAction` accepts optional `busy` and `title` metadata; `RowClick::Action` includes the full entry in `item` as well as its existing `action` id. Exhaustive patterns add `item` or `..`, and Rust struct literals for the extended specs add the new fields. Table drawing and whole-table updates now require `P: PartialEq` so row statuses follow payloads rather than display indices. `set_status` and `status` accept borrowed payloads such as `&Path` for a `PathBuf`. Row updates clear their status, removed rows discard it, and busy rows disable actions until their work finishes.

- **`PickerIcon` and `PickerItem` have a lifetime**, so a thumbnail resolver can borrow app state for the frame. A signature naming them changes: `fn items() -> Vec<PickerItem>` becomes `Vec<PickerItem<'static>>`, or `<'_>` when it borrows. Code that only builds them doesn't change.

## Coming from egui 0.37 code

The egui packages now use egui 0.38. Move `egui`, `eframe`, `egui_kittest`, `egui-wgpu` and `egui-winit` together, along with any direct `egui_glow` dependency: a 0.37 crate and a 0.38 crate cannot share egui types. wgpu stays on 30 and winit on 0.30, so the renderer and windowing majors do not change.

The toolkit keeps its own defaults under egui's new table styles. Grids and tables are unstriped, and tables add no space around cells; an explicit `Grid::striped(true)` still stripes that grid. Code that set `Visuals::striped` chooses `Visuals::grid.striped` or `Visuals::table.striped`, and `Visuals::code_bg_color` became `Visuals::code.bg_color`.

egui 0.38 also changes some built-in geometry and timing. Single-line text fields centre and pixel-snap their text, hover highlights and scroll bars fade in, and collapsing headers use atoms. Tests built on `egui_kittest` should use `step` or `run_steps` when they deliberately inspect individual frames: `run` now waits for animations to finish and the last frame to need a single pass. The [egui 0.38 release notes](https://github.com/emilk/egui/releases/tag/0.38.0) cover the changes beyond the toolkit.

## Coming from egui 0.36 code

- `Id::new` is deprecated: use `Id::unique` where the id must be stable and unique across the app.
- `WidgetInfo::labeled` and `selected` take `Role`, not `WidgetType`. `TextEdit` became `TextInput`.
- `Response::accessible_name` is new, and it's the way to name icon-only controls.
