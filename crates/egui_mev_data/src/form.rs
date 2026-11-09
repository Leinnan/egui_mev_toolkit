//! Forms drawn with egui: [`FormState`] shows a [`Form`] from
//! `egui_mev_data_core` and keeps what is typed.

use std::collections::BTreeMap;

use egui::{Id, Key, Margin, RichText, Ui};
// The specs are `egui_mev_data_core`'s, still reachable from here.
pub use egui_mev_data_core::form::{
    BAD_TIME, ChoiceOption, Condition, FieldDef, FieldType, Form, Outcome, PathMode, PathRow,
    SubmitVariant, Values, format_time, parse_time,
};
use egui_mev_theme::{Metrics, Palette};
use egui_mev_widgets::{ButtonKind, DialogButton, card_frame, dialog_buttons, text_field};
use serde_json::Value;

/// The margin of a text field, for the multi-line one the widgets crate doesn't
/// build. It matches [`egui_mev_widgets::text_field`].
fn text_field_margin(ui: &Ui) -> Margin {
    Margin::symmetric(Metrics::of(ui).text_field_margin, 2)
}

/// An open form dialog.
#[derive(Debug, Clone)]
pub struct FormState {
    /// The form being shown.
    pub form: Form,
    /// The current values. A time field whose text can't be read holds null, so
    /// that [`Form::validate`] refuses it.
    pub values: Values,
    /// Errors to show beside their fields, by id.
    pub errors: BTreeMap<String, String>,
    /// An error for the whole form, from the app's own checks or a failed call.
    pub message: Option<String>,
    /// Text being typed into time fields, by id.
    time_text: BTreeMap<String, String>,
    /// The app is checking the values: submitting is off and a spinner shows.
    pub busy: bool,
}

/// The `paths` field: each path on the left, its size lined up on the right.
fn paths_ui(ui: &mut egui::Ui, rows: &[PathRow]) {
    card_frame(ui).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 4.0;
        let height = ui.spacing().interact_size.y;
        for row in rows {
            // A set height: a right-to-left layout would take all there is.
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), height),
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    if let Some(size) = &row.size {
                        ui.strong(size);
                    }
                    ui.allocate_ui_with_layout(
                        egui::vec2(ui.available_width(), height),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.add(egui::Label::new(row.path.as_str()).truncate())
                                .on_hover_text(row.path.as_str());
                        },
                    );
                },
            );
        }
    });
}

/// A segmented choice (a radio group) of text labels: one of `choices`
/// (label, enabled, tooltip) is on. Returns the newly clicked one.
fn segmented_text(
    ui: &mut egui::Ui,
    choices: &[(&str, bool, &str)],
    selected: usize,
) -> Option<usize> {
    let mut next = None;
    // In a right-aligned row the buttons are laid out right to left, so add
    // them last first to keep them reading left to right.
    let mut order: Vec<usize> = (0..choices.len()).collect();
    if ui.layout().prefer_right_to_left() {
        order.reverse();
    }
    egui::Frame::new()
        .fill(Palette::of(ui).card_bg)
        .corner_radius(Metrics::of(ui).control_radius)
        .inner_margin(2)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for index in order {
                    let (label, enabled, tip) = choices[index];
                    let on = index == selected;
                    let mut response = ui.add_enabled(enabled, egui::Button::selectable(on, label));
                    if !tip.is_empty() {
                        response = response.on_hover_text(tip).on_disabled_hover_text(tip);
                    }
                    response.widget_info(|| {
                        egui::WidgetInfo::selected(egui::Role::RadioButton, enabled, on, label)
                    });
                    if response.clicked() && !on {
                        next = Some(index);
                    }
                }
            });
        });
    next
}

impl FormState {
    /// Opens `form` with its starting values.
    #[must_use]
    pub fn new(form: Form, remembered: Option<&Values>) -> Self {
        let values = form.initial_values(remembered);
        Self {
            form,
            values,
            errors: BTreeMap::new(),
            message: None,
            time_text: BTreeMap::new(),
            busy: false,
        }
    }

    /// The fields in their grid.
    fn grid_ui(&mut self, ui: &mut Ui) {
        let fields = std::mem::take(&mut self.form.fields);
        egui::Grid::new("egui_mev_data::form")
            .num_columns(2)
            .spacing([12.0, 8.0])
            .show(ui, |ui| self.fields_ui(ui, &fields, true));
        self.form.fields = fields;
    }

    /// Draws the fields in one row, for a toolbar: radio fields as segmented
    /// buttons, which need no label of their own.
    pub fn toolbar_ui(&mut self, ui: &mut egui::Ui) {
        let fields = std::mem::take(&mut self.form.fields);
        for field in &fields {
            if !field.visible(&self.values) {
                continue;
            }
            if field.kind == FieldType::Radio {
                let current = self
                    .values
                    .get(field.id())
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let selected = field
                    .options
                    .iter()
                    .position(|option| option.value() == current)
                    .unwrap_or(0);
                let tip = field.help.as_deref().unwrap_or_default();
                let choices: Vec<(&str, bool, &str)> = field
                    .options
                    .iter()
                    .map(|option| (option.label(), field.enabled(&self.values), tip))
                    .collect();
                if let Some(index) = segmented_text(ui, &choices, selected) {
                    self.values.insert(
                        field.id().to_owned(),
                        Value::from(field.options[index].value()),
                    );
                }
            } else if field.kind.is_input() {
                let label = ui.label(field.label());
                ui.add_enabled_ui(field.enabled(&self.values), |ui| {
                    self.input_ui(ui, field, label.id);
                });
            }
        }
        self.form.fields = fields;
    }

    /// Draws the current form message, if any.
    pub fn message_ui(&self, ui: &mut Ui) {
        if let Some(message) = &self.message {
            ui.colored_label(Palette::of(ui).critical, message);
        }
    }

    /// Draws only the fields and any message, for a dialog with its own
    /// buttons.
    pub fn fields_only(&mut self, ui: &mut Ui) {
        self.grid_ui(ui);
        self.message_ui(ui);
    }

    /// The submit button's text and kind for the values now.
    fn submit_button(&self) -> (String, ButtonKind) {
        let (label, danger) = self.form.submit_label(&self.values);
        let kind = if danger {
            ButtonKind::Danger
        } else {
            ButtonKind::Primary
        };
        (label, kind)
    }

    /// Draws the dialog's fields and buttons.
    pub fn ui(&mut self, ui: &mut Ui, default_title: &str) -> Outcome {
        // A key pressed while a drop-down is open belongs to the drop-down. The
        // fields below close it, so look now.
        let popup_open = egui::Popup::is_any_open(ui.ctx());
        let title = self
            .form
            .title
            .clone()
            .unwrap_or_else(|| default_title.to_owned());
        let color = Palette::of(ui).text;
        ui.label(RichText::new(title).heading().strong().color(color));
        ui.add_space(6.0);
        egui::ScrollArea::vertical()
            .max_height((ui.ctx().content_rect().height() - 200.0).max(160.0))
            .show(ui, |ui| self.grid_ui(ui));
        self.message_ui(ui);
        ui.separator();
        let (submit, kind) = self.submit_button();
        let clicked = ui
            .horizontal(|ui| {
                if self.busy {
                    ui.spinner();
                }
                if self.form.blocked {
                    dialog_buttons(ui, false, &[DialogButton::plain("Close")]).map(|_| 1)
                } else {
                    dialog_buttons(
                        ui,
                        false,
                        &[
                            DialogButton {
                                label: &submit,
                                kind,
                                enabled: !self.busy,
                            },
                            DialogButton::plain("Cancel"),
                        ],
                    )
                }
            })
            .inner;
        // A focused control takes Enter for itself; a text field gives up its
        // focus on Enter, so that one still submits.
        let enter = !self.form.blocked
            && !popup_open
            && !self.busy
            && ui.input(|i| i.key_pressed(Key::Enter) && !i.modifiers.shift)
            && ui.memory(|memory| memory.focused().is_none());
        let escape =
            !popup_open && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape));
        match clicked {
            Some(1) => Outcome::Cancel,
            _ if escape => Outcome::Cancel,
            Some(_) => Outcome::Submit,
            None if enter => Outcome::Submit,
            None => Outcome::Open,
        }
    }

    fn fields_ui(&mut self, ui: &mut Ui, fields: &[FieldDef], parent_enabled: bool) {
        let p = Palette::of(ui);
        for field in fields {
            if !field.visible(&self.values) {
                continue;
            }
            let enabled = parent_enabled && field.enabled(&self.values);
            match field.kind {
                FieldType::Info => {
                    if let Some(text) = field.text.as_deref().filter(|text| !text.is_empty()) {
                        ui.label("");
                        ui.add(egui::Label::new(RichText::new(text).color(p.text_weak)).wrap());
                        ui.end_row();
                    }
                }
                FieldType::Paths => {
                    ui.label("");
                    paths_ui(ui, &field.rows);
                    ui.end_row();
                }
                FieldType::Separator => {
                    ui.separator();
                    ui.separator();
                    ui.end_row();
                }
                FieldType::Group => {
                    ui.label(RichText::new(field.label()).strong().color(p.text));
                    ui.label("");
                    ui.end_row();
                    self.fields_ui(ui, &field.fields, enabled);
                }
                _ => {
                    let label = ui.label(RichText::new(field.label()).color(p.text_label));
                    let label_id = label.id;
                    if let Some(help) = &field.help {
                        label.on_hover_text(help);
                    }
                    ui.add_enabled_ui(enabled, |ui| self.input_ui(ui, field, label_id));
                    ui.end_row();
                    // On a row of its own, so the label stays beside its control.
                    if let Some(error) = self.errors.get(field.id()) {
                        ui.label("");
                        ui.colored_label(p.critical, error);
                        ui.end_row();
                    }
                }
            }
        }
    }

    fn input_ui(&mut self, ui: &mut Ui, field: &FieldDef, label: Id) {
        let id = field.id().to_owned();
        let value = self.values.get(&id).cloned().unwrap_or(Value::Null);
        let changed = match field.kind {
            FieldType::Text | FieldType::Path => {
                let mut text = value.as_str().unwrap_or_default().to_owned();
                let mut edit = text_field(ui, &mut text).desired_width(260.0);
                if let Some(hint) = &field.placeholder {
                    edit = edit.hint_text(hint.as_str());
                }
                let changed = ui.add(edit).labelled_by(label).changed();
                changed.then_some(Value::String(text))
            }
            FieldType::Multiline => {
                let mut text = value.as_str().unwrap_or_default().to_owned();
                let mut edit = egui::TextEdit::multiline(&mut text)
                    .margin(text_field_margin(ui))
                    .desired_width(260.0)
                    .desired_rows(4);
                if let Some(hint) = &field.placeholder {
                    edit = edit.hint_text(hint.as_str());
                }
                let changed = ui.add(edit).labelled_by(label).changed();
                changed.then_some(Value::String(text))
            }
            FieldType::Bool => {
                let mut on = value.as_bool().unwrap_or(false);
                ui.checkbox(&mut on, "")
                    .labelled_by(label)
                    .changed()
                    .then_some(Value::Bool(on))
            }
            FieldType::Int => {
                let mut number = value.as_i64().unwrap_or(0);
                let min = field.min.map_or(i64::MIN, |min| min.ceil() as i64);
                let max = field.max.map_or(i64::MAX, |max| max.floor() as i64);
                let response = if field.slider && field.min.is_some() && field.max.is_some() {
                    ui.add(egui::Slider::new(&mut number, min..=max))
                } else {
                    ui.add(
                        egui::DragValue::new(&mut number)
                            .range(min..=max)
                            .speed(field.step.unwrap_or(1.0)),
                    )
                };
                let changed = response.labelled_by(label).changed();
                changed.then(|| Value::from(number))
            }
            FieldType::Float => {
                let mut number = value.as_f64().unwrap_or(0.0);
                let min = field.min.unwrap_or(f64::MIN);
                let max = field.max.unwrap_or(f64::MAX);
                let response = if field.slider && field.min.is_some() && field.max.is_some() {
                    ui.add(egui::Slider::new(&mut number, min..=max))
                } else {
                    ui.add(
                        egui::DragValue::new(&mut number)
                            .range(min..=max)
                            .speed(field.step.unwrap_or(0.1)),
                    )
                };
                let changed = response.labelled_by(label).changed();
                changed.then(|| Value::from(number))
            }
            FieldType::Choice => {
                let current = value.as_str().unwrap_or_default().to_owned();
                let selected = field
                    .options
                    .iter()
                    .find(|option| option.value() == current)
                    .map_or(current.as_str(), ChoiceOption::label)
                    .to_owned();
                let mut picked = None;
                let combo = egui::ComboBox::from_id_salt(("egui_mev_data::choice", &id))
                    .selected_text(selected)
                    .width(200.0)
                    .show_ui(ui, |ui| {
                        for option in &field.options {
                            if ui
                                .selectable_label(option.value() == current, option.label())
                                .clicked()
                            {
                                picked = Some(Value::from(option.value()));
                            }
                        }
                    });
                let _ = combo.response.labelled_by(label);
                picked
            }
            FieldType::Radio => {
                let current = value.as_str().unwrap_or_default().to_owned();
                let mut picked = None;
                ui.horizontal_wrapped(|ui| {
                    for option in &field.options {
                        if ui
                            .radio(option.value() == current, option.label())
                            .clicked()
                        {
                            picked = Some(Value::from(option.value()));
                        }
                    }
                });
                picked
            }
            FieldType::Time => {
                let seconds = value.as_f64().unwrap_or(0.0);
                let text = self
                    .time_text
                    .entry(id.clone())
                    .or_insert_with(|| format_time(seconds));
                let edit = text_field(ui, text)
                    .desired_width(120.0)
                    .hint_text("hh:mm:ss.mmm");
                // As tall as the field from the start, or the grid would centre a
                // shorter row and the field would hang below its label.
                let row = egui::vec2(ui.available_width(), Metrics::of(ui).control_height);
                let response = ui
                    .allocate_ui_with_layout(
                        row,
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            let response = ui.add(edit).labelled_by(label);
                            if let Some(max) = field.max {
                                let color = Palette::of(ui).text_weak;
                                let text = format!("of {}", format_time(max));
                                ui.label(RichText::new(text).color(color));
                            }
                            response
                        },
                    )
                    .inner;
                let mut result = None;
                if response.changed() {
                    match parse_time(text) {
                        Some(parsed) => {
                            self.errors.remove(&id);
                            result = Some(Value::from(parsed));
                        }
                        None => {
                            self.errors.insert(id.clone(), BAD_TIME.into());
                            // The last good value must not be submitted in its
                            // place, with no sign that it was.
                            result = Some(Value::Null);
                        }
                    }
                }
                if response.lost_focus() && parse_time(text).is_some() {
                    *text = format_time(field.clamp(parse_time(text).unwrap_or(seconds)));
                }
                result
            }
            FieldType::Info | FieldType::Paths | FieldType::Separator | FieldType::Group => None,
        };
        if let Some(value) = changed {
            if field.kind != FieldType::Time {
                self.errors.remove(&id);
            }
            self.values.insert(id, value);
            self.message = None;
        }
    }
}
