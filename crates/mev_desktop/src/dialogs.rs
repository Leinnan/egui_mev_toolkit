//! Picker requests shared by shells that have different dialog backends.

use std::{collections::VecDeque, path::PathBuf};

/// The kind of path the app asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickerKind {
    OpenFile,
    SaveFile,
    OpenFolder,
}

/// A named filter such as Images, with extensions such as `png` and `jpg`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileFilter {
    pub label: String,
    pub extensions: Vec<String>,
}

/// Options the shell can pass to its picker backend.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickerRequest {
    pub kind: PickerKind,
    pub title: String,
    pub directory: Option<PathBuf>,
    pub file_name: Option<String>,
    pub filters: Vec<FileFilter>,
}

impl PickerRequest {
    #[must_use]
    pub fn new(kind: PickerKind, title: impl Into<String>) -> Self {
        Self {
            kind,
            title: title.into(),
            directory: None,
            file_name: None,
            filters: Vec::new(),
        }
    }
}

/// A FIFO script of picker results. A scripted `None` means cancellation.
#[derive(Debug, Default)]
pub struct ScriptedPicker {
    answers: VecDeque<Option<PathBuf>>,
    requests: Vec<PickerRequest>,
}

impl ScriptedPicker {
    pub fn respond(&mut self, answer: Option<PathBuf>) {
        self.answers.push_back(answer);
    }

    /// Record a request and consume the next response.
    ///
    /// # Panics
    /// When the test did not script a response for this request.
    pub fn pick(&mut self, request: PickerRequest) -> Option<PathBuf> {
        self.requests.push(request);
        self.answers
            .pop_front()
            .expect("picker response was not scripted")
    }

    #[must_use]
    pub fn requests(&self) -> &[PickerRequest] {
        &self.requests
    }
}
