// Column layout engine - one source of truth for all table layouts.
// Used by header and every row with the same width.

use egui::{Align, Rect, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnAlign {
    Left,
    Right,
    Center,
}

impl ColumnAlign {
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
    pub width: f32, // 0 = flex, >0 = exact/max width
    pub min_width: f32,
    pub priority: usize, // Lower = higher priority
    pub align: ColumnAlign,
    pub fixed: bool, // Never hidden regardless of priority
    pub flex: bool,  // Expands to fill remaining space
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
            flex: false,
        }
    }

    pub fn right_aligned(mut self) -> Self {
        self.align = ColumnAlign::Right;
        self
    }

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

    pub fn flex(mut self) -> Self {
        self.flex = true;
        self
    }
}

#[derive(Debug, Clone)]
pub struct ColumnLayout {
    pub columns: Vec<Column>,
    pub gutter: f32,
    pub actions_width: f32,
}

impl ColumnLayout {
    pub fn new(columns: Vec<Column>) -> Self {
        Self {
            columns,
            gutter: 16.0,
            actions_width: 220.0,
        }
    }

    /// Calculate visible columns given available width (content area only).
    /// Priority decides only which columns are hidden, never their order: the
    /// declared order is the visual order. Returns (visible_columns, rects).
    pub fn calculate(&self, available_width: f32) -> (Vec<Column>, Vec<Rect>) {
        let actions_x = (available_width - self.actions_width).max(0.0);
        let mut visible: Vec<bool> = vec![true; self.columns.len()];

        // Hide the lowest-priority optional column until the rest fit.
        loop {
            let shown: Vec<&Column> = self
                .columns
                .iter()
                .zip(visible.iter())
                .filter(|(_, v)| **v)
                .map(|(c, _)| c)
                .collect();
            let fixed_total: f32 = shown
                .iter()
                .filter(|c| !c.flex)
                .map(|c| c.width + self.gutter)
                .sum();
            let flex_min: f32 = shown
                .iter()
                .filter(|c| c.flex)
                .map(|c| c.min_width + self.gutter)
                .sum();
            if fixed_total + flex_min <= actions_x + self.gutter {
                break;
            }
            let candidate = self
                .columns
                .iter()
                .enumerate()
                .filter(|(i, c)| visible[*i] && !c.fixed)
                .max_by_key(|(_, c)| c.priority);
            match candidate {
                Some((i, _)) => visible[i] = false,
                None => break,
            }
        }

        // Flex columns share the remaining space evenly.
        let shown: Vec<&Column> = self
            .columns
            .iter()
            .zip(visible.iter())
            .filter(|(_, v)| **v)
            .map(|(c, _)| c)
            .collect();
        let fixed_total: f32 = shown
            .iter()
            .filter(|c| !c.flex)
            .map(|c| c.width + self.gutter)
            .sum();
        let flex_count = shown.iter().filter(|c| c.flex).count();
        let flex_width = if flex_count > 0 {
            ((actions_x - fixed_total) / flex_count as f32).max(0.0)
        } else {
            0.0
        };

        // Lay out in declared order.
        let mut cols = Vec::new();
        let mut rects = Vec::new();
        let mut x = 0.0;
        for (i, col) in self.columns.iter().enumerate() {
            if !visible[i] {
                continue;
            }
            let w = if col.flex { flex_width } else { col.width };
            rects.push(Rect::from_min_size(egui::pos2(x, 0.0), Vec2::new(w, 0.0)));
            cols.push(col.clone());
            x += w + self.gutter;
        }

        (cols, rects)
    }
}

/// Overview page columns (48px row height)
/// Priority: Name, Memory, Actions, State, CPU
pub fn overview_columns() -> Vec<Column> {
    vec![
        Column::new("swatch", "", 22.0, 0).fixed(), // 10px swatch + 12px gap
        Column::new("name", "App", 0.0, 1)
            .with_min_width(160.0)
            .flex()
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
        Column::new("name", "App", 0.0, 1)
            .with_min_width(160.0)
            .flex()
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
pub const SIDEBAR_NARROW: f32 = 200.0;
/// Content padding (wide)
pub const CONTENT_PADDING_WIDE: f32 = 32.0;
/// Content padding (narrow)
pub const CONTENT_PADDING_NARROW: f32 = 24.0;
#[cfg(test)]
mod tests {
    use super::*;

    const WIDTHS: [f32; 5] = [700.0, 900.0, 1000.0, 1280.0, 1920.0];

    fn check(layout: &ColumnLayout, width: f32, expected_order: &[&str]) {
        let (cols, rects) = layout.calculate(width);
        let ids: Vec<&str> = cols.iter().map(|c| c.id).collect();
        // declared order is preserved (only a suffix of optional columns may drop)
        let mut filtered: Vec<&str> = expected_order
            .iter()
            .copied()
            .filter(|id| ids.contains(id))
            .collect();
        assert_eq!(ids, filtered, "order at {width}");

        // no overlap, all inside the actions boundary, gutter respected
        for i in 0..rects.len() {
            assert!(
                rects[i].width() >= cols[i].min_width - 0.01,
                "{} min width at {width}",
                cols[i].id
            );
            if i + 1 < rects.len() {
                let gap = rects[i + 1].min.x - rects[i].max.x;
                assert!((gap - 16.0).abs() < 0.01, "gutter {} at {width}", gap);
            }
            assert!(
                rects[i].max.x <= width - layout.actions_width + 0.01,
                "{} exceeds actions at {width}",
                cols[i].id
            );
        }

        // name column stays at least 160 wide whenever shown
        if let Some((idx, _)) = cols.iter().enumerate().find(|(_, c)| c.id == "name") {
            assert!(rects[idx].width() >= 160.0 - 0.01, "name width at {width}");
        }
        filtered.clear();
    }

    #[test]
    fn overview_keeps_declared_order() {
        let layout = ColumnLayout::new(overview_columns());
        for w in WIDTHS {
            check(&layout, w, &["swatch", "name", "state", "memory", "cpu"]);
        }
    }

    #[test]
    fn apps_keeps_declared_order() {
        let layout = ColumnLayout::new(apps_columns());
        for w in WIDTHS {
            check(
                &layout,
                w,
                &[
                    "swatch",
                    "name",
                    "behavior",
                    "typical",
                    "peak",
                    "standby",
                    "last_wake",
                ],
            );
        }
    }

    #[test]
    fn drops_low_priority_first() {
        let layout = ColumnLayout::new(overview_columns());
        let (cols, _) = layout.calculate(700.0);
        let ids: Vec<&str> = cols.iter().map(|c| c.id).collect();
        // cpu and then state have the lowest priority; memory stays
        assert_eq!(ids, vec!["swatch", "name", "memory"]);
    }

    #[test]
    fn flex_fills_remaining_space() {
        let layout = ColumnLayout::new(overview_columns());
        let (cols, rects) = layout.calculate(1280.0);
        let name = cols.iter().position(|c| c.id == "name").unwrap();
        let expected = 1280.0 - 220.0 - (22.0 + 200.0 + 96.0 + 64.0) - 4.0 * 16.0;
        assert!((rects[name].width() - expected).abs() < 0.01);
    }
}

#[cfg(test)]
mod assertions {
    use super::*;

    #[test]
    fn all_columns_stay_out_of_actions_area() {
        for w in [700.0, 900.0, 1000.0, 1280.0, 1920.0] {
            let layout = ColumnLayout::new(overview_columns());
            let (_, rects) = layout.calculate(w);
            let actions_x = w - 220.0;
            for r in &rects {
                assert!(r.max.x <= actions_x + 0.01, "column exceeds actions at {w}");
                assert!(r.min.x >= 0.0);
            }
        }
    }

    #[test]
    fn row_heights_match_contract() {
        assert_eq!(HEADER_HEIGHT, 32.0);
        assert_eq!(OVERVIEW_ROW_HEIGHT, 48.0);
        assert_eq!(APPS_ROW_HEIGHT, 44.0);
    }

    #[test]
    fn apps_columns_fit_at_wide_width() {
        let layout = ColumnLayout::new(apps_columns());
        let (cols, rects) = layout.calculate(1920.0);
        let ids: Vec<&str> = cols.iter().map(|c| c.id).collect();
        assert_eq!(
            ids,
            vec![
                "swatch",
                "name",
                "behavior",
                "typical",
                "peak",
                "standby",
                "last_wake"
            ]
        );
        for pair in rects.windows(2) {
            let gap = pair[1].min.x - pair[0].max.x;
            assert!((gap - 16.0).abs() < 0.01);
        }
    }
}
