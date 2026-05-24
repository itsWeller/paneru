use bevy::math::IRect;
use bevy::prelude::*;
use objc2_core_foundation::CGPoint;

use crate::commands::{Command, Operation};
use crate::config::{Config, MainOptions, WindowParams};
use crate::ecs::{AutoFloating, FocusedMarker, Unmanaged};
use crate::events::Event;
use crate::manager::{Origin, Window};
use crate::platform::{Modifiers, WinID};
use crate::{
    assert_focused, assert_not_on_workspace, assert_on_workspace, assert_window_at,
    assert_window_size,
};

use super::*;

const FLOATING_SUBROLE: &str = "AXFloatingWindow";
const STANDARD_SUBROLE: &str = "AXStandardWindow";
const DIALOG_SUBROLE: &str = "AXDialog";

fn temp_frame() -> IRect {
    IRect::from_corners(Origin::new(123, 234), Origin::new(443, 414))
}

fn normal_frame() -> IRect {
    IRect::from_corners(
        Origin::new(0, 0),
        Origin::new(TEST_WINDOW_WIDTH, TEST_WINDOW_HEIGHT),
    )
}

fn mock_window(
    id: WinID,
    frame: IRect,
    subrole: &str,
    normal_window_level: bool,
    event_queue: EventQueue,
    app: MockApplication,
) -> Window {
    let mut window = MockWindow::new(id, frame, event_queue, app);
    window.subrole = subrole.to_string();
    window.normal_window_level = normal_window_level;
    Window::new(Box::new(window))
}

fn harness_with_windows(
    windows: impl Fn(EventQueue, MockApplication) -> Vec<Window> + Send + Sync + 'static,
) -> TestHarness {
    let mut harness = TestHarness::new();
    let app = setup_process(harness.app.world_mut());
    let event_queue = harness.internal_queue.clone();
    let spawner: TestWindowSpawner = Box::new(move |_| windows(event_queue.clone(), app.clone()));
    harness.with_wm(MockWindowManager {
        windows: spawner,
        workspaces: vec![TEST_WORKSPACE_ID],
    })
}

fn assert_auto_floating(world: &mut World, window_id: WinID) {
    let entity = find_window_entity(window_id, world);
    assert!(
        matches!(
            world.entity(entity).get::<Unmanaged>(),
            Some(Unmanaged::Floating)
        ),
        "window {window_id} should be marked floating"
    );
    assert!(
        world.entity(entity).get::<AutoFloating>().is_some(),
        "window {window_id} should be marked auto-floating"
    );
    assert_not_on_workspace!(world, window_id, TEST_WORKSPACE_ID);
}

fn assert_tiled(world: &mut World, window_id: WinID) {
    let entity = find_window_entity(window_id, world);
    assert!(
        world.entity(entity).get::<Unmanaged>().is_none(),
        "window {window_id} should be managed"
    );
    assert!(
        world.entity(entity).get::<AutoFloating>().is_none(),
        "window {window_id} should not be marked auto-floating"
    );
    assert_on_workspace!(world, window_id, TEST_WORKSPACE_ID);
}

#[test]
fn ax_floating_window_auto_floats_and_keeps_frame() {
    let harness = harness_with_windows(|event_queue, app| {
        vec![
            mock_window(
                0,
                temp_frame(),
                FLOATING_SUBROLE,
                true,
                event_queue.clone(),
                app.clone(),
            ),
            mock_window(1, normal_frame(), STANDARD_SUBROLE, true, event_queue, app),
        ]
    });

    harness
        .on_iteration(0, |world| {
            assert_auto_floating(world, 0);
            assert_window_at!(world, 0, 123, 234);
            assert_window_size!(world, 0, 320, 180);
            assert_tiled(world, 1);
        })
        .run(vec![Event::Command {
            command: Command::PrintState,
        }]);
}

#[test]
fn ax_dialog_window_auto_floats() {
    let harness = harness_with_windows(|event_queue, app| {
        vec![mock_window(
            0,
            temp_frame(),
            DIALOG_SUBROLE,
            true,
            event_queue,
            app,
        )]
    });

    harness
        .on_iteration(0, |world| assert_auto_floating(world, 0))
        .run(vec![Event::Command {
            command: Command::PrintState,
        }]);
}

#[test]
fn standard_normal_movable_window_still_tiles() {
    let harness = harness_with_windows(|event_queue, app| {
        vec![mock_window(
            0,
            normal_frame(),
            STANDARD_SUBROLE,
            true,
            event_queue,
            app,
        )]
    });

    harness
        .on_iteration(0, |world| assert_tiled(world, 0))
        .run(vec![Event::Command {
            command: Command::PrintState,
        }]);
}

#[test]
fn non_normal_layer_standard_window_auto_floats() {
    let harness = harness_with_windows(|event_queue, app| {
        vec![mock_window(
            0,
            temp_frame(),
            STANDARD_SUBROLE,
            false,
            event_queue,
            app,
        )]
    });

    harness
        .on_iteration(0, |world| assert_auto_floating(world, 0))
        .run(vec![Event::Command {
            command: Command::PrintState,
        }]);
}

#[test]
fn floating_false_config_forces_auto_float_candidate_to_tile() {
    let mut params = WindowParams::new(".*", Some("test".to_string()));
    params.floating = Some(false);
    let config: Config = (MainOptions::default(), vec![params]).into();

    let harness = harness_with_windows(|event_queue, app| {
        vec![mock_window(
            0,
            normal_frame(),
            FLOATING_SUBROLE,
            true,
            event_queue,
            app,
        )]
    })
    .with_config(config);

    harness
        .on_iteration(0, |world| assert_tiled(world, 0))
        .run(vec![Event::Command {
            command: Command::PrintState,
        }]);
}

#[test]
fn focus_follows_mouse_does_not_activate_auto_floating_window() {
    let mut harness = TestHarness::new();
    let app = setup_process(harness.app.world_mut());
    let app_for_focus = app.clone();
    let event_queue = harness.internal_queue.clone();
    let spawner: TestWindowSpawner = Box::new(move |_| {
        vec![
            mock_window(
                0,
                temp_frame(),
                FLOATING_SUBROLE,
                true,
                event_queue.clone(),
                app.clone(),
            ),
            mock_window(
                1,
                normal_frame(),
                STANDARD_SUBROLE,
                true,
                event_queue.clone(),
                app.clone(),
            ),
        ]
    });
    harness = harness.with_wm(MockWindowManager {
        windows: spawner,
        workspaces: vec![TEST_WORKSPACE_ID],
    });

    harness
        .on_iteration(0, move |world| {
            let focused = find_window_entity(1, world);
            world.entity_mut(focused).insert(FocusedMarker);
            app_for_focus.inner.write().unwrap().focused_id = Some(1);
        })
        .on_iteration(1, |world| {
            assert_focused!(world, 1);
        })
        .run(vec![
            Event::Command {
                command: Command::Window(Operation::FocusManaged),
            },
            Event::MouseMoved {
                point: CGPoint { x: 200.0, y: 260.0 },
                modifiers: Modifiers::empty(),
            },
        ]);
}
