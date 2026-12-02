// Column layout system for consistent table rendering across pages.
// This replaces ad-hoc positioning with a single source of truth for column definitions.

use egui::{Align, Rect, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnAlign {
    Left,
    Right,
    Center,
}

impl ColumnAlign {
    #[allow(dead_code)]
    pub fn egui_align(self) -> Align {
        match self {
            ColumnAlign::Left => Align::LEFT,
            ColumnAlign::Right => Align::RIGHT,
            ColumnAlign::Center => Align::Center,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Column {
    pub id: &'static str,
    pub header: &'static str,
    pub width: f32,
    pub min_width: f32,
    pub priority: usize, // Lower = higher priority (shown first when space is tight)
    pub align: ColumnAlign,
    pub fixed: bool, // If true, never hidden regardless of priority
}

impl Column {
    pub fn new(id: &'static str, header: &'static str, width: f32, priority: usize) -> Self {
        Self {
            id,
            header,
            width,
            min_width: width,
            priority,
            align: ColumnAlign::Left,
            fixed: false,
        }
    }

    pub fn right_aligned(mut self) -> Self {
        self.align = ColumnAlign::Right;
        self
    }

    #[allow(dead_code)]
    pub fn center_aligned(mut self) -> Self {
        self.align = ColumnAlign::Center;
        self
    }

    pub fn with_min_width(mut self, min_width: f32) -> Self {
        self.min_width = min_width;
        self
    }

    pub fn fixed(mut self) -> Self {
        self.fixed = true;
        self
    }
}

#[derive(Debug, Clone)]
pub struct ColumnLayout {
    pub columns: Vec<Column>,
    #[allow(dead_code)]
    pub content_width: f32,
    pub gutter: f32,
    pub actions_width: f32,
}

impl ColumnLayout {
    pub fn new(columns: Vec<Column>, content_width: f32) -> Self {
        Self {
            columns,
            content_width,
            gutter: 16.0,
            actions_width: 220.0,
        }
    }

    /// Calculate visible columns given available width.
    /// Returns (visible_columns, column_rects) where rects are absolute positions.
    pub fn calculate(&self, available_width: f32, sidebar_width: f32) -> (Vec<Column>, Vec<Rect>) {
        let mut visible = Vec::new();
        let mut rects = Vec::new();

        // Reserve space for actions area at the right
        let actions_x = available_width - self.actions_width;

        // Start after the sidebar
        let mut x = sidebar_width;

        // Sort columns by priority (fixed columns always shown)
        let mut sorted_columns = self.columns.clone();
        sorted_columns.sort_by_key(|c| (c.fixed, c.priority));

        for col in sorted_columns {
            let col_width = col
                .width
                .min(available_width - x - self.actions_width - self.gutter);

            if col_width < col.min_width && !col.fixed {
                // Not enough space for this column at minimum width
                continue;
            }

            let rect = Rect::from_min_size(
                egui::pos2(x, 0.0),
                Vec2::new(col_width, 0.0), // height set by row
            );

            visible.push(col);
            rects.push(rect);

            x += col_width + self.gutter;
        }

        // Actions column is always at the far right
        let _actions_rect = Rect::from_min_size(
            egui::pos2(actions_x, 0.0),
            Vec2::new(self.actions_width, 0.0),
        );

        (visible, rects)
    }
}

/// Overview page columns (48px row height)
/// Priority: Name, Memory, Actions, State, CPU
pub fn overview_columns() -> Vec<Column> {
    vec![
        Column::new("swatch", "", 22.0, 0).fixed(), // 10px swatch + 12px gap
        Column::new("name", "App", 200.0, 1)
            .with_min_width(160.0)
            .fixed(),
        Column::new("state", "State", 200.0, 4),
        Column::new("memory", "Memory", 96.0, 2).right_aligned(),
        Column::new("cpu", "CPU", 64.0, 5).right_aligned(),
    ]
}

/// Apps page columns (44px row height)
/// Priority: Name, Behavior, Typical, Actions, Peak, Standby (7d), Last wake
pub fn apps_columns() -> Vec<Column> {
    vec![
        Column::new("swatch", "", 22.0, 0).fixed(),
        Column::new("name", "App", 200.0, 1)
            .with_min_width(160.0)
            .fixed(),
        Column::new("behavior", "Behavior", 168.0, 2).with_min_width(144.0),
        Column::new("typical", "Typical", 96.0, 3).right_aligned(),
        Column::new("peak", "Peak", 96.0, 4).right_aligned(),
        Column::new("standby", "Standby (7d)", 104.0, 5).right_aligned(),
        Column::new("last_wake", "Last wake", 112.0, 6),
    ]
}

/// Header row height
pub const HEADER_HEIGHT: f32 = 32.0;
/// Overview row height
pub const OVERVIEW_ROW_HEIGHT: f32 = 48.0;
/// Apps page row height
pub const APPS_ROW_HEIGHT: f32 = 44.0;
/// Sidebar width (wide)
pub const SIDEBAR_WIDE: f32 = 240.0;
/// Sidebar width (narrow)
#[allow(dead_code)]
pub const SIDEBAR_NARROW: f32 = 200.0;
/// Content padding (wide)
#[allow(dead_code)]
pub const CONTENT_PADDING_WIDE: f32 = 32.0;
/// Content padding (narrow)
#[allow(dead_code)]
pub const CONTENT_PADDING_NARROW: f32 = 24.0;
