use super::*;

#[test]
fn preview_preserves_previous_size_and_foot_anchor_without_upscaling() {
    let reference = Bounds {
        min_x: -1.0,
        max_x: 1.0,
        min_y: -3.0,
        max_y: 1.0,
    };
    let preview = macroquad::prelude::Rect::new(260.0, 100.0, 560.0, 550.0);
    let (matrix, scale) =
        preview_framing(reference, reference, [1280.0, 720.0], preview, 1.0, false);
    assert!((scale * 4.0 - 720.0 * 0.42).abs() < 0.001);
    let foot = matrix.transform_point3(Vec3::new(0.0, -3.0, 0.0));
    assert!((foot.x + 640.0 - 540.0).abs() < 0.001);
    assert!((360.0 - foot.y - 576.0).abs() < 0.001);
    let content = Bounds {
        max_y: 8.0,
        ..reference
    };
    let (_, with_accessory) =
        preview_framing(reference, content, [1280.0, 720.0], preview, 1.0, false);
    assert!(with_accessory < scale);
}

fn bone_pose(controller: &SkeletonController) -> Vec<[f32; 7]> {
    controller
        .skeleton
        .bones()
        .map(|bone| {
            [
                bone.x(),
                bone.y(),
                bone.rotation(),
                bone.scale_x(),
                bone.scale_y(),
                bone.shear_x(),
                bone.shear_y(),
            ]
        })
        .collect()
}

#[test]
fn returning_to_idle_does_not_depend_on_previous_animation() {
    // Exercise the actual exported timelines without creating a graphics context.
    let config = &CHARACTERS[0];
    let atlas = Arc::new(Atlas::new_from_file(config.atlas_path).unwrap());
    let data = Arc::new(
        SkeletonBinary::new(atlas)
            .read_skeleton_data_file(config.skeleton_path)
            .unwrap(),
    );
    let state_data = Arc::new(AnimationStateData::new(data.clone()));
    let mut controller = SkeletonController::new(data.clone(), state_data);
    controller
        .skeleton
        .set_skin_by_name(config.skin.unwrap())
        .unwrap();
    replace_animation(&mut controller, "idle/idle").unwrap();
    let expected = bone_pose(&controller);

    for name in usable_animations(&data) {
        replace_animation(&mut controller, &name).unwrap();
        for _ in 0..30 {
            controller.update(1.0 / 60.0, Physics::Update);
        }
        replace_animation(&mut controller, "idle/idle").unwrap();
        for (index, (actual, expected)) in bone_pose(&controller).iter().zip(&expected).enumerate()
        {
            for (actual, expected) in actual.iter().zip(expected) {
                assert!(
                    (actual - expected).abs() < 0.0001,
                    "bone {index} retained pose after {name}: {actual} != {expected}"
                );
            }
        }
    }
}
