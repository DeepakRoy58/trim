// Layout assertions for both tables at every width, headless. The pixel
// rendering half needs a window; this proves the rectangles.
use trim_window::columns::{apps_columns, overview_columns, ColumnLayout};

const WIDTHS: [f32; 6] = [700.0, 900.0, 1000.0, 1280.0, 1920.0, 2560.0];

fn check(layout: &ColumnLayout, width: f32, expected: &[&str]) -> serde_json::Value {
    let (cols, rects) = layout.calculate(width);
    let ids: Vec<&str> = cols.iter().map(|c| c.id).collect();
    let kept: Vec<&str> = expected
        .iter()
        .copied()
        .filter(|id| ids.contains(id))
        .collect();
    assert_eq!(ids, kept, "declared order at {width}");

    let actions_x = width - layout.actions_width;
    for (i, (col, rect)) in cols.iter().zip(rects.iter()).enumerate() {
        assert!(
            rect.max.x <= actions_x + 0.01,
            "{} crosses the actions area at {width}",
            col.id
        );
        assert!(
            rect.width() >= col.min_width - 0.01,
            "{} too narrow at {width}",
            col.id
        );
        if i > 0 {
            let gap = rect.min.x - rects[i - 1].max.x;
            assert!((gap - 16.0).abs() < 0.01, "gutter {gap} at {width}");
        }
    }

    serde_json::json!({
        "width": width,
        "columns": ids,
        "rects": rects.iter().map(|r| serde_json::json!({
            "x": r.min.x, "w": r.width(),
        })).collect::<Vec<_>>(),
    })
}

#[test]
fn overview_columns_hold_at_every_width() {
    let layout = ColumnLayout::new(overview_columns());
    let mut report = Vec::new();
    for width in WIDTHS {
        report.push(check(
            &layout,
            width,
            &["swatch", "name", "state", "memory", "cpu"],
        ));
    }
    if let Ok(dir) = std::env::var("TRIM_UI_CHECK_OUT") {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            format!("{dir}/overview.json"),
            serde_json::to_string_pretty(&report).unwrap(),
        )
        .unwrap();
    }
}

#[test]
fn apps_columns_hold_at_every_width() {
    let layout = ColumnLayout::new(apps_columns());
    let mut report = Vec::new();
    for width in WIDTHS {
        report.push(check(
            &layout,
            width,
            &[
                "swatch",
                "name",
                "behavior",
                "typical",
                "peak",
                "standby",
                "last_wake",
            ],
        ));
    }
    if let Ok(dir) = std::env::var("TRIM_UI_CHECK_OUT") {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            format!("{dir}/apps.json"),
            serde_json::to_string_pretty(&report).unwrap(),
        )
        .unwrap();
    }
}
