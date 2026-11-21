use super::*;

#[test]
fn canvas_and_inspector_fit_small_portrait_landscape_and_desktop_windows() {
    for size in [
        vec2(480.0, 320.0),
        vec2(640.0, 360.0),
        vec2(360.0, 640.0),
        vec2(480.0, 720.0),
        vec2(1280.0, 720.0),
    ] {
        for inspector in [true, false] {
            let layout = BoothLayout::new(size, inspector);
            let panel = layout.inspector;
            for (_, rw, rh) in RATIOS {
                let aspect = rw as f32 / rh as f32;
                let canvas = layout.canvas(aspect);
                if inspector {
                    assert!(!canvas.overlaps(&panel));
                }
                assert!(!layout.equipment.overlaps(&canvas));
                assert!(!layout.ratio.overlaps(&canvas));
                assert!((canvas.w / canvas.h - aspect).abs() < 0.001);
                for (rect, max_bottom) in [
                    (canvas, layout.footer.y - MARGIN),
                    (
                        panel,
                        if panel.x > MARGIN {
                            size.y - 8.0
                        } else {
                            layout.footer.y - GAP
                        },
                    ),
                ] {
                    assert!(rect.w > 0.0 && rect.h > 0.0);
                    assert!(rect.x >= 0.0 && rect.y >= TOPBAR_HEIGHT);
                    assert!(rect.right() <= size.x && rect.bottom() <= max_bottom + 0.001);
                }
                if inspector {
                    assert!(!layout.footer.overlaps(&panel));
                }
            }
        }
    }
}
