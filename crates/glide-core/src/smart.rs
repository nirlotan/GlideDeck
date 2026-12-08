//! Tables and charts. Each is a group of ordinary objects (boxes, text,
//! lines) that GlideDeck builds from a small description, so every export
//! and the show draw them like anything else. Editing the data rebuilds the
//! group in place.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChartKind {
    #[default]
    Column,
    Bar,
    Line,
}

impl ChartKind {
    pub const ALL: [ChartKind; 3] = [ChartKind::Column, ChartKind::Bar, ChartKind::Line];
    pub fn label(self) -> &'static str {
        match self {
            ChartKind::Column => "Columns",
            ChartKind::Bar => "Bars",
            ChartKind::Line => "Line",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Chart {
    #[serde(default)]
    pub kind: ChartKind,
    pub labels: Vec<String>,
    pub values: Vec<f64>,
}

impl Chart {
    pub fn sample() -> Self {
        Chart { kind: ChartKind::Column, labels: ["Q1", "Q2", "Q3", "Q4"].map(String::from).to_vec(), values: vec![12.0, 19.0, 15.0, 27.0] }
    }

    /// The number of data points (labels and values kept the same length).
    pub fn len(&self) -> usize {
        self.labels.len().min(self.values.len())
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// A table's shape. The cell texts live in the cells' text boxes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Table {
    pub rows: usize,
    pub cols: usize,
    /// The first row is a header.
    #[serde(default)]
    pub header: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SmartKind {
    Chart(Chart),
    Table(Table),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Smart {
    /// The group id shared by the objects this was built into. The group's
    /// backing box has the same id as the group.
    pub group: String,
    #[serde(flatten)]
    pub kind: SmartKind,
}

/// The id of a table cell's text box.
pub fn cell_id(group: &str, row: usize, col: usize) -> String {
    format!("{group}-r{row}c{col}")
}
