//! A list of results drawn with egui, sorted by clicking a column's header.
//! Like forms, it is data: no app code runs while it is open.
//!
//! [`TableView`] draws a [`Table`] from `egui_mev_data_core`. Each row carries a
//! payload `P`, the app's own value. [`TableView::contents_ui`] returns it when
//! the row is clicked. [`TableView::contents_with_menus_ui`] adds context menus
//! and opens rows on a double click, for tables where a row has more than one
//! thing to do.

use std::borrow::Borrow;

use egui::{
    Align2, Color32, Context, FontId, Id, Painter, Pos2, Rect, RichText, Role, Sense, Shape,
    Stroke, Ui, WidgetInfo, vec2,
};
// The specs are `egui_mev_data_core`'s, still reachable from here.
pub use egui_mev_data_core::table::{
    Cell, ColumnDef, ColumnKind, RowAction, RowClick, RowDef, RowStatus, RowUpdate, SizeFilter,
    SizeUnit, SortDef, SortOrder, Table, TableLabels, TableSpec, cell_text,
};
use egui_mev_theme::{Metrics, Palette};

const VALUE_COLUMN_WIDTH: f32 = 96.0;
/// The space a header's sort arrow takes beside its label (px).
const SORT_ARROW_WIDTH: f32 = 8.0;
const SORT_ARROW_GAP: f32 = 4.0;

/// A [`Table`] drawn with egui, with the text of its built-in menu entries.
#[derive(Debug)]
pub struct TableView<P> {
    table: Table<P>,
    labels: TableLabels,
    payload_text: Option<fn(&P) -> String>,
}

/// An arrow centred at `center`, pointing down for a descending sort.
fn paint_sort_arrow(painter: &Painter, center: Pos2, descending: bool, color: Color32) {
    let stroke = Stroke::new(1.5, color);
    let direction = if descending { 1.0 } else { -1.0 };
    let tip = center + vec2(0.0, direction * 5.0);
    let tail = center - vec2(0.0, direction * 5.0);
    painter.line_segment([tail, tip], stroke);
    let head = vec![
        tip + vec2(-3.5, direction * -3.5),
        tip,
        tip + vec2(3.5, direction * -3.5),
    ];
    painter.add(Shape::line(head, stroke));
}

impl<P> TableView<P> {
    /// A view of `spec`, sorted the way it asks. It counts as running while the
    /// spec reports progress; [`Self::set_running`] says otherwise.
    #[must_use]
    pub fn new(spec: TableSpec<P>) -> Self {
        Self {
            table: Table::new(spec),
            labels: TableLabels::default(),
            payload_text: None,
        }
    }

    /// Sets the text of the built-in row menu entries.
    #[must_use]
    pub fn labels(mut self, labels: TableLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Enables copying a payload through this app-provided formatter.
    #[must_use]
    pub fn payload_text(mut self, format: fn(&P) -> String) -> Self {
        self.payload_text = Some(format);
        self
    }

    /// The table being drawn.
    #[must_use]
    pub const fn table(&self) -> &Table<P> {
        &self.table
    }

    /// The table being drawn, to change.
    pub const fn table_mut(&mut self) -> &mut Table<P> {
        &mut self.table
    }

    /// Sets or clears the status of an existing row, accepting borrowed payloads.
    pub fn set_status<Q>(&mut self, payload: &Q, status: Option<RowStatus>)
    where
        P: Borrow<Q> + Clone,
        Q: PartialEq + ?Sized,
    {
        self.table.set_status(payload, status);
    }

    /// The current status of a row.
    pub fn status<Q>(&self, payload: &Q) -> Option<&RowStatus>
    where
        P: Borrow<Q>,
        Q: PartialEq + ?Sized,
    {
        self.table.status(payload)
    }

    /// The spec's title.
    #[must_use]
    pub fn title(&self) -> &str {
        self.table.title()
    }

    /// The column it is sorted by now.
    #[must_use]
    pub const fn sorted_by(&self) -> Option<SortOrder> {
        self.table.sorted_by()
    }

    /// Sorts the way an earlier table was, if it has that column.
    pub fn apply_sort(&mut self, order: SortOrder) {
        self.table.apply_sort(order);
    }

    /// The smallest size it shows.
    #[must_use]
    pub const fn filter(&self) -> SizeFilter {
        self.table.filter()
    }

    /// Sets the smallest size to show.
    pub const fn set_filter(&mut self, filter: SizeFilter) {
        self.table.set_filter(filter);
    }

    /// The spec's `refresh_action`.
    #[must_use]
    pub fn refresh_action(&self) -> Option<&str> {
        self.table.refresh_action()
    }

    /// Whether a row carries this payload. Takes a `&Path` where `P` is a
    /// `PathBuf`, as it does a `&str` for a `String`.
    pub fn has_row<Q>(&self, payload: &Q) -> bool
    where
        P: Borrow<Q>,
        Q: PartialEq + ?Sized,
    {
        self.table.has_row(payload)
    }

    /// Changes one row, so its cells needn't wait for a whole new table.
    pub fn update_row(&mut self, update: RowUpdate<P>)
    where
        P: PartialEq,
    {
        self.table.update_row(update);
    }

    /// What is still happening, while the job runs.
    #[must_use]
    pub fn progress(&self) -> Option<&str> {
        self.table.progress()
    }

    /// Says whether the job filling the table still runs. Row actions wait for
    /// it to end, and progress left over from a job that stopped says so.
    pub const fn set_running(&mut self, running: bool) {
        self.table.set_running(running);
    }

    /// New contents for the open table. The order is kept, so ties stay as
    /// the user's last sort left them.
    pub fn update(&mut self, spec: TableSpec<P>)
    where
        P: PartialEq,
    {
        self.table.update(spec);
    }

    /// The control for the smallest size to show, if there are sizes at all.
    pub fn filter_ui(&mut self, ui: &mut Ui) {
        if !self.table.has_sizes() {
            return;
        }
        let mut filter = self.table.filter();
        ui.horizontal(|ui| {
            let label = ui.label("Hide smaller than");
            ui.add(
                egui::DragValue::new(&mut filter.amount)
                    .range(0.0..=1_000_000.0)
                    .speed(1.0)
                    .max_decimals(2),
            )
            .labelled_by(label.id);
            let unit = egui::ComboBox::from_id_salt("egui_mev_data::table_size_unit")
                .selected_text(filter.unit.label())
                .width(56.0)
                .show_ui(ui, |ui| {
                    for unit in [SizeUnit::Mb, SizeUnit::Gb] {
                        ui.selectable_value(&mut filter.unit, unit, unit.label());
                    }
                });
            let _ = unit.response.accessible_name("Size unit");
            if let Some(text) = self.table.filter_text() {
                ui.label(RichText::new(text).small().color(Palette::of(ui).text_weak));
            }
        });
        if filter != self.table.filter() {
            self.table.set_filter(filter);
        }
    }

    /// The column rectangles of a row: the first takes what the others leave.
    fn column_rects(&self, row: Rect) -> Vec<Rect> {
        let columns = self.table.spec().columns.len();
        let others = columns.saturating_sub(1) as f32;
        let first = others.mul_add(-VALUE_COLUMN_WIDTH, row.width()).max(80.0);
        let mut left = row.left();
        (0..columns)
            .map(|index| {
                let width = if index == 0 {
                    first
                } else {
                    VALUE_COLUMN_WIDTH
                };
                let rect =
                    Rect::from_min_size(egui::pos2(left, row.top()), vec2(width, row.height()));
                left += width;
                rect.shrink2(vec2(6.0, 0.0))
            })
            .collect()
    }

    fn paint_cell(ui: &Ui, rect: Rect, first: bool, text: &str, font: FontId, color: Color32) {
        let (anchor, position) = if first {
            (Align2::LEFT_CENTER, rect.left_center())
        } else {
            (Align2::RIGHT_CENTER, rect.right_center())
        };
        ui.painter()
            .with_clip_rect(rect.intersect(ui.clip_rect()))
            .text(position, anchor, text, font, color);
    }

    fn header_ui(&mut self, ui: &mut Ui) {
        let p = Palette::of(ui);
        let m = Metrics::of(ui);
        let (row, strip) =
            ui.allocate_exact_size(vec2(ui.available_width(), m.row_height), Sense::hover());
        let rects = self.column_rects(row);
        let mut clicked = None;
        for (index, rect) in rects.iter().enumerate() {
            let column = &self.table.spec().columns[index];
            let descending = match self.table.sorted_by() {
                Some((current, descending)) if current == index => Some(descending),
                _ => None,
            };
            let response = ui.interact(
                rect.expand2(vec2(6.0, 0.0)),
                strip.id.with(("table_header", index)),
                Sense::click(),
            );
            if response.clicked() {
                clicked = Some(index);
            }
            response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &column.label));
            let color = if response.hovered() {
                p.text
            } else {
                p.text_weak
            };
            let galley = ui.painter().layout_no_wrap(
                column.label.clone(),
                FontId::proportional(m.caption),
                color,
            );
            let arrow = if descending.is_some() {
                SORT_ARROW_GAP + SORT_ARROW_WIDTH
            } else {
                0.0
            };
            let left = if index == 0 {
                rect.left()
            } else {
                rect.right() - galley.size().x - arrow
            };
            let top = rect.center().y - galley.size().y / 2.0;
            let text_right = left + galley.size().x;
            ui.painter().galley(egui::pos2(left, top), galley, color);
            // Painted, so a sorted column shows without an icon font.
            if let Some(descending) = descending {
                let x = text_right + SORT_ARROW_GAP + SORT_ARROW_WIDTH / 2.0;
                paint_sort_arrow(
                    ui.painter(),
                    egui::pos2(x, rect.center().y),
                    descending,
                    color,
                );
            }
        }
        if let Some(index) = clicked {
            self.table.click_header(index);
        }
    }
}

impl<P: Clone + PartialEq> TableView<P> {
    /// The context menu of a row with a payload.
    fn row_menu_ui(&self, ui: &mut Ui, row: &RowDef<P>, payload: &P) -> Option<RowClick<P>> {
        let p = Palette::of(ui);
        let mut click = None;
        let busy = self.status(payload).is_some_and(RowStatus::is_busy);
        let enabled = self.table.actions_enabled(payload);
        let disabled = if busy {
            &self.labels.row_busy
        } else {
            &self.labels.job_running
        };
        if ui.button(&self.labels.open).clicked() {
            click = Some(RowClick::Open(payload.clone()));
            ui.close();
        }
        if self.table.refresh_action().is_some() {
            let again = ui
                .add_enabled(enabled, egui::Button::new(&self.labels.refresh))
                .on_disabled_hover_text(disabled);
            if again.clicked() {
                click = Some(RowClick::Refresh(payload.clone()));
                ui.close();
            }
        }
        if !row.menu.is_empty() {
            ui.separator();
        }
        for item in &row.menu {
            let mut text = RichText::new(&item.label);
            if item.danger && enabled {
                text = text.color(p.critical);
            }
            let button = ui
                .add_enabled(enabled, egui::Button::new(text))
                .on_disabled_hover_text(disabled);
            if button.clicked() {
                click = Some(RowClick::Action {
                    action: item.action.clone(),
                    item: item.clone(),
                    payload: payload.clone(),
                });
                ui.close();
            }
        }
        if let Some(format) = self.payload_text {
            ui.separator();
            if ui.button(&self.labels.copy).clicked() {
                ui.ctx().copy_text(format(payload));
                ui.close();
            }
        }
        click
    }

    /// A row's first cell: its name, then what is happening to its payload.
    fn paint_name(ui: &Ui, rect: egui::Rect, name: &str, status: Option<&RowStatus>, dim: f32) {
        let font = egui::TextStyle::Body.resolve(ui.style());
        let color = Palette::of(ui).text.gamma_multiply(dim);
        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        let Some(status) = status else {
            painter.text(rect.left_center(), Align2::LEFT_CENTER, name, font, color);
            return;
        };
        let small = egui::TextStyle::Small.resolve(ui.style());
        let failed = matches!(status, RowStatus::Failed(_));
        let status_color = if failed {
            Palette::of(ui).critical
        } else {
            Palette::of(ui).text_weak
        };
        let status_galley = ui
            .fonts_mut(|fonts| fonts.layout_no_wrap(status.text().to_owned(), small, status_color));
        let status_width = status_galley.size().x + 18.0;
        // The name gives way first, keeping the status readable.
        let name_rect = egui::Rect::from_min_max(
            rect.min,
            egui::pos2(
                (rect.right() - status_width - 8.0).max(rect.left()),
                rect.bottom(),
            ),
        );
        let name_galley = ui.fonts_mut(|fonts| fonts.layout_no_wrap(name.to_owned(), font, color));
        let name_width = name_galley.size().x.min(name_rect.width());
        ui.painter()
            .with_clip_rect(name_rect.intersect(ui.clip_rect()))
            .galley(
                egui::pos2(rect.left(), rect.center().y - name_galley.size().y / 2.0),
                name_galley,
                color,
            );
        let mark = egui::Rect::from_center_size(
            egui::pos2(rect.left() + name_width + 8.0 + 6.0, rect.center().y),
            egui::vec2(12.0, 12.0),
        );
        if failed {
            painter.text(
                mark.center(),
                Align2::CENTER_CENTER,
                "!",
                FontId::proportional(12.0),
                status_color,
            );
        } else {
            egui::Spinner::new()
                .size(12.0)
                .color(status_color)
                .paint_at(ui, mark);
        }
        painter.galley(
            egui::pos2(
                mark.right() + 6.0,
                rect.center().y - status_galley.size().y / 2.0,
            ),
            status_galley,
            status_color,
        );
    }

    fn rows_ui(&self, ui: &mut Ui, visible: &[usize], menus: bool) -> Option<RowClick<P>> {
        let p = Palette::of(ui);
        let m = Metrics::of(ui);
        let mut open = None;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show_rows(ui, m.row_height, visible.len(), |ui, range| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for &index in &visible[range] {
                    let row = &self.table.spec().rows[index];
                    let status = row
                        .payload
                        .as_ref()
                        .and_then(|payload| self.status(payload));
                    let clickable = row.payload.is_some();
                    let (rect, response) = ui.allocate_exact_size(
                        vec2(ui.available_width(), m.row_height),
                        if clickable {
                            Sense::click()
                        } else {
                            Sense::hover()
                        },
                    );
                    // The cells are painted, so screen readers need the row's text.
                    response.widget_info(|| {
                        let mut text: Vec<String> = self
                            .table
                            .spec()
                            .columns
                            .iter()
                            .map(|column| cell_text(column.kind, row.cells.get(&column.id)))
                            .filter(|text| !text.is_empty())
                            .collect();
                        if let Some(status) = status {
                            text.push(status.text().to_owned());
                        }
                        let role = if clickable { Role::Button } else { Role::Label };
                        WidgetInfo::labeled(role, true, text.join(", "))
                    });
                    if response.hovered() {
                        ui.painter()
                            .rect_filled(rect, m.control_radius, p.subtle_hover);
                    }
                    for (position, (cell_rect, column)) in self
                        .column_rects(rect)
                        .into_iter()
                        .zip(&self.table.spec().columns)
                        .enumerate()
                    {
                        let text = cell_text(column.kind, row.cells.get(&column.id));
                        if position == 0 {
                            Self::paint_name(ui, cell_rect, &text, status, 1.0);
                        } else {
                            Self::paint_cell(
                                ui,
                                cell_rect,
                                false,
                                &text,
                                FontId::proportional(m.body),
                                p.text,
                            );
                        }
                    }
                    if let Some(RowStatus::Failed(reason)) = status {
                        response.clone().on_hover_text(reason);
                    }
                    let response = match &row.tooltip {
                        Some(tooltip) => response.on_hover_text(tooltip),
                        None => response,
                    };
                    let Some(payload) = &row.payload else {
                        continue;
                    };
                    let activated = if menus {
                        // With a menu to offer, a click alone asks for nothing.
                        response.double_clicked()
                            || (response.has_focus()
                                && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                    } else {
                        response.clicked()
                    };
                    if activated {
                        open = Some(RowClick::Open(payload.clone()));
                    }
                    if menus {
                        response.context_menu(|ui| {
                            if let Some(click) = self.row_menu_ui(ui, row, payload) {
                                open = Some(click);
                            }
                        });
                    }
                }
            });
        open
    }

    /// Draws the subtitle and update status, without controls or rows.
    pub fn summary_ui(&self, ui: &mut Ui) {
        let weak = Palette::of(ui).text_weak;
        ui.horizontal(|ui| {
            if let Some(subtitle) = &self.table.subtitle() {
                ui.label(RichText::new(subtitle).small().color(weak));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // While running, the app's own progress line says what is happening.
                if let Some(text) = self.table.summary() {
                    ui.label(RichText::new(text).small().color(weak));
                }
            });
        });
    }

    /// Draws the header and rows with context menus, for a custom dialog layout.
    pub fn body_ui(&mut self, ui: &mut Ui) -> Option<RowClick<P>> {
        self.body(ui, true)
    }

    fn body(&mut self, ui: &mut Ui, menus: bool) -> Option<RowClick<P>> {
        ui.add_space(4.0);
        self.header_ui(ui);
        ui.separator();
        // After the controls, so that a change shows this very frame.
        if let Some(text) = self.table.empty_text() {
            ui.label(RichText::new(text).color(Palette::of(ui).text_weak));
            return None;
        }
        let visible = self.table.visible();
        self.rows_ui(ui, &visible, menus)
    }

    fn draw(&mut self, ui: &mut Ui, menus: bool) -> Option<RowClick<P>> {
        self.summary_ui(ui);
        self.filter_ui(ui);
        self.body(ui, menus)
    }

    /// Draws the table. Returns the payload of the row clicked this frame.
    pub fn contents_ui(&mut self, ui: &mut Ui) -> Option<P> {
        match self.draw(ui, false) {
            Some(RowClick::Open(payload)) => Some(payload),
            _ => None,
        }
    }

    /// Draws the table with a context menu on each row that has a payload, built
    /// from "Open", "Refresh" when the spec asks for it, and the row's own
    /// [`RowAction`]s. Rows open on a double click or Enter, since a single click
    /// on a list like this usually isn't meant to act.
    pub fn contents_with_menus_ui(&mut self, ui: &mut Ui) -> Option<RowClick<P>> {
        self.draw(ui, true)
    }

    /// Draws [`Self::contents_ui`] in a window titled from the spec, whose close
    /// button clears `open`. `id` must be unique to this window.
    pub fn window_ui(&mut self, ctx: &Context, id: Id, open: &mut bool) -> Option<P> {
        let mut clicked = None;
        egui::Window::new(self.table.title())
            .id(id)
            .open(open)
            .default_size([560.0, 420.0])
            .show(ctx, |ui| clicked = self.contents_ui(ui));
        clicked
    }
}
