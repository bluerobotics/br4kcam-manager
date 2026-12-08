use indexmap::IndexMap;

use crate::{
    manager::{
        Manager,
        plan::{Change, Planner},
    },
    parameters::{ActuatorsParameters, CameraType, ParamType, Setup},
};

impl Manager {
    fn enabled_camera_type_value(setup: Setup) -> ParamType {
        ParamType::UINT8(match setup {
            Setup::Shared => CameraType::Servo,
            Setup::PerCamera => CameraType::Scripting,
        } as u8)
    }
}

/// `CAM{n}_TYPE`: the camera's id gets the servo camera backend, or the scripting one where the
/// firmware routes each command to its camera. Returns whether the type is written.
pub(super) fn plan(planner: &mut Planner, change: &Change) -> bool {
    let Change {
        current,
        next,
        incoming,
        overwrite,
        setup,
        ..
    } = *change;
    let mut written = overwrite;

    // The camera id the camera leaves is released by `plan_apply`.
    if incoming.camera_id.is_some() {
        written |= planner.write_if_needed(
            format!("CAM{}_TYPE", next.camera_id as u8),
            Manager::enabled_camera_type_value(setup),
            overwrite,
        );
    }

    // A camera id the camera moves to has none of its speeds yet.
    let force = written || change.camera_moved;
    for ((name, next_speed), (_, current_speed)) in speeds(next).into_iter().zip(speeds(current)) {
        // Hidden ones are written after the reboot, see `Manager::finalize_config_after_reboot`.
        if planner.autopilot_has(&name) {
            planner.write_if_changed(
                name,
                current_speed,
                next_speed,
                ParamType::REAL32(next_speed),
                force,
            );
        }
    }

    written
}

/// `CAM{n}_ZOM_RAT_MAX` and `CAM{n}_FOC_RAT_MAX` with the saved speeds. Only firmware from
/// ArduSub 4.7.3 has them, and ArduPilot hides them while `CAM{n}_TYPE` is 0.
pub(super) fn speeds(parameters: &ActuatorsParameters) -> [(String, f32); 2] {
    let camera = parameters.camera_id as u8;
    [
        (format!("CAM{camera}_ZOM_RAT_MAX"), parameters.zoom_speed),
        (format!("CAM{camera}_FOC_RAT_MAX"), parameters.focus_speed),
    ]
}

pub(super) fn push_owned_expectations(
    parameters: &ActuatorsParameters,
    setup: Setup,
    map: &mut IndexMap<String, ParamType>,
) {
    let camera = parameters.camera_id as u8;
    map.insert(
        format!("CAM{camera}_TYPE"),
        Manager::enabled_camera_type_value(setup),
    );
    for (name, speed) in speeds(parameters) {
        map.insert(name, ParamType::REAL32(speed));
    }
}
