// UI verification instruments: layout dump, hover diff, click log, assertions.

use egui::Rect;
use serde::{Deserialize, Serialize};

/// Serializable rectangle: x, y, width, height.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct RectD {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl From<Rect> for RectD {
    fn from(r: Rect) -> Self {
        Self {
            x: r.min.x,
            y: r.min.y,
            w: r.width(),
            h: r.height(),
        }
    }
}

/// Stable ID for every cell, widget and text
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutNode {
    pub id: String,
    pub rect: RectD,
    pub text: Option<String>,
    pub children: Vec<LayoutNode>,
}

impl LayoutNode {
    pub fn new(id: impl Into<String>, rect: Rect) -> Self {
        Self {
            id: id.into(),
            rect: rect.into(),
            text: None,
            children: Vec::new(),
        }
    }

    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    pub fn add_child(mut self, child: LayoutNode) -> Self {
        self.children.push(child);
        self
    }
}

/// Layout dump for a page - collects all rectangles
#[derive(Debug, Serialize)]
pub struct LayoutDump {
    pub page: String,
    pub width: f32,
    pub theme: String,
    pub scale: f32,
    pub nodes: Vec<LayoutNode>,
    pub timestamp: String,
}

impl LayoutDump {
    pub fn new(page: impl Into<String>, width: f32, scale: f32, theme: &str) -> Self {
        Self {
            page: page.into(),
            width,
            theme: theme.to_string(),
            scale,
            nodes: Vec::new(),
            timestamp: chrono::Utc::now().to_rfc3339(),
        }
    }

    pub fn add_node(&mut self, node: LayoutNode) {
        self.nodes.push(node);
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
}

/// Hover diff entry
#[derive(Debug, Serialize)]
pub struct HoverDiff {
    pub frame: u64,
    pub node_id: String,
    pub old_rect: RectD,
    pub new_rect: RectD,
    pub diff_x: f32,
    pub diff_y: f32,
}

/// Hover diff log for a session
pub struct HoverDiffLog {
    pub entries: Vec<HoverDiff>,
    pub frame: u64,
}

impl Default for HoverDiffLog {
    fn default() -> Self {
        Self::new()
    }
}

impl HoverDiffLog {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            frame: 0,
        }
    }

    pub fn record(&mut self, node_id: String, old: Rect, new: Rect) {
        let diff_x = new.min.x - old.min.x;
        let diff_y = new.min.y - old.min.y;
        self.entries.push(HoverDiff {
            frame: self.frame,
            node_id,
            old_rect: old.into(),
            new_rect: new.into(),
            diff_x,
            diff_y,
        });
    }

    pub fn next_frame(&mut self) {
        self.frame += 1;
    }

    pub fn has_movement(&self) -> bool {
        self.entries
            .iter()
            .any(|e| e.diff_x.abs() > 0.5 || e.diff_y.abs() > 0.5)
    }

    pub fn summary(&self) -> String {
        if self.entries.is_empty() {
            "No movement".to_string()
        } else {
            format!("{} rectangles moved", self.entries.len())
        }
    }
}

/// Click instrumentation entry
#[derive(Debug, Serialize)]
pub struct ClickEntry {
    pub timestamp: String,
    pub node_id: String,
    pub request: String,
    pub app_id: String,
    pub response_ok: bool,
    pub response_ms: u64,
}

/// Click log for a session
pub struct ClickLog {
    pub entries: Vec<ClickEntry>,
}

impl Default for ClickLog {
    fn default() -> Self {
        Self::new()
    }
}

impl ClickLog {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub fn record(&mut self, node_id: String, request: String, app_id: String, ok: bool, ms: u64) {
        self.entries.push(ClickEntry {
            timestamp: chrono::Utc::now().to_rfc3339(),
            node_id,
            request,
            app_id,
            response_ok: ok,
            response_ms: ms,
        });
    }
}

/// Layout assertion results
#[derive(Debug, Serialize)]
pub struct LayoutAssertions {
    pub page: String,
    pub width: f32,
    pub theme: String,
    pub scale: f32,
    pub passed: bool,
    pub failures: Vec<String>,
}

impl LayoutAssertions {
    pub fn new(page: impl Into<String>, width: f32, theme: &str, scale: f32) -> Self {
        Self {
            page: page.into(),
            width,
            theme: theme.to_string(),
            scale,
            passed: true,
            failures: Vec::new(),
        }
    }

    pub fn assert(&mut self, condition: bool, message: impl Into<String>) {
        if !condition {
            self.passed = false;
            self.failures.push(message.into());
        }
    }

    pub fn check_header_alignment(
        &mut self,
        header_rect: Rect,
        cell_rect: Rect,
        align: crate::columns::ColumnAlign,
    ) {
        match align {
            crate::columns::ColumnAlign::Left => {
                self.assert(
                    (header_rect.min.x - cell_rect.min.x).abs() < 0.5,
                    format!(
                        "Header left edge {:.1} != cell left edge {:.1}",
                        header_rect.min.x, cell_rect.min.x
                    ),
                );
            }
            crate::columns::ColumnAlign::Right => {
                self.assert(
                    (header_rect.max.x - cell_rect.max.x).abs() < 0.5,
                    format!(
                        "Header right edge {:.1} != cell right edge {:.1}",
                        header_rect.max.x, cell_rect.max.x
                    ),
                );
            }
            crate::columns::ColumnAlign::Center => {
                let header_center = header_rect.center().x;
                let cell_center = cell_rect.center().x;
                self.assert(
                    (header_center - cell_center).abs() < 0.5,
                    format!(
                        "Header center {:.1} != cell center {:.1}",
                        header_center, cell_center
                    ),
                );
            }
        }
    }

    pub fn check_no_overlap(&mut self, rect1: Rect, rect2: Rect, id1: &str, id2: &str) {
        if rect1.intersects(rect2) {
            self.passed = false;
            self.failures.push(format!("{} overlaps {}", id1, id2));
        }
    }

    pub fn check_no_clipping_without_ellipsis(&mut self, text: &str, rect: Rect, _font_size: f32) {
        let text_width = text.len() as f32 * 8.0; // rough estimate
        if text_width > rect.width() + 2.0 {
            self.passed = false;
            self.failures.push(format!(
                "Text '{}' clipped without ellipsis in rect {:?}",
                text, rect
            ));
        }
    }

    pub fn check_content_within_window(&mut self, content_width: f32, window_width: f32) {
        if content_width > window_width + 1.0 {
            self.passed = false;
            self.failures.push(format!(
                "Content width {:.1} > window width {:.1}",
                content_width, window_width
            ));
        }
    }

    pub fn check_row_heights(&mut self, rects: &[egui::Rect], expected: f32, page: &str) {
        for (i, rect) in rects.iter().enumerate() {
            if (rect.height() - expected).abs() > 0.5 {
                self.passed = false;
                self.failures.push(format!(
                    "{} row {}: height {:.1} != expected {:.1}",
                    page,
                    i,
                    rect.height(),
                    expected
                ));
            }
        }
    }
}
