//! Forms and tables described as data, so an app can read them from JSON or a
//! plugin instead of writing a screen for each.
//!
//! The specs and their logic are `egui_mev_data_core`'s, re-exported here: a
//! [`Form`] is checked and validated there, and a [`Table`] sorts and filters
//! its rows. This crate draws them: [`FormState`] shows a form, and
//! [`TableView`] a table, handing back the clicked row's payload, which is
//! whatever type the app gave the row.

pub mod form;
pub mod table;

pub use egui_mev_data_core::form::{
    ChoiceOption, Condition, FieldDef, FieldType, Form, Outcome, PathMode, PathRow, SubmitVariant,
    Values, format_time, parse_time,
};
pub use egui_mev_data_core::table::{
    Cell, ColumnDef, ColumnKind, RowAction, RowClick, RowDef, RowStatus, RowUpdate, SizeFilter,
    SizeUnit, SortDef, SortOrder, Table, TableLabels, TableSpec, cell_text,
};
pub use form::FormState;
pub use table::TableView;
