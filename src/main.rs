// =============================================================================
// BEVY COLONY SIMULATION - ARCHITECTURAL REFERENCE IMPLEMENTATION
// =============================================================================
// This codebase demonstrates Data-Oriented Design using Bevy ECS.
// We strictly separate Data (Components), Logic (Systems), and Flow (States/Sets).

// 'prelude' brings in the most commonly used Bevy types (App, Commands, Query, etc.)
use bevy::prelude::*;

mod common;
mod spawners;
mod ui;
mod game_engine;

use crate::common::*;
use crate::game_engine::*;
use crate::spawners::*;

// =============================================================================
// 5. APPLICATION BOOTSTRAPPING
// =============================================================================
fn main() {
    // Helper for Linux users (Wayland/X11 compatibility)
    fix_linux_env();

    App::new()
        // DefaultPlugins includes the Renderer, Window manager, Input handling, etc.
        .add_plugins(DefaultPlugins)
        // Initialize our State Machine
        .init_state::<GameState>()
        // Define the order of our SystemSets
        .configure_sets(
            Update,
            (
                SimulationSet::Input,
                SimulationSet::AiLogic,
                SimulationSet::Physics,
                SimulationSet::Lifecycle,
            )
                .chain(), // This ensures Input runs before AI, AI before Physics, etc.
        )
        // Register our custom plugins
        .add_plugins((
            PhysicsPlugin,
            PlayerControlPlugin,
            AiBrainPlugin,
            LifecyclePlugin,
            VisualsPlugin,
        ))
        // Startup systems run exactly once when the app launches
        .add_systems(Startup, setup)
        // Start the game loop
        .run();
}

fn setup(mut commands: Commands) {
    // Spawn the 2D camera so we can actually see the world
    commands.spawn(Camera2d::default());

    // Spawn the Floor entity
    commands.spawn((
        Sprite {
            color: Color::srgb(0.4, 0.4, 0.4),
            custom_size: Some(Vec2::new(ARENA_WIDTH, FLOOR_THICKNESS)),
            ..default()
        },
        Transform::from_xyz(0.0, FLOOR_Y, 0.0),
    ));

    // Initialize the agents and items
    spawn_initial_board(&mut commands);

    // Spawn the UI Text Node
    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: 16.0,
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(10.0),
            ..default()
        },
        ScoreText, // Marker to find this text later in ui_system
    ));
}

/// Technical shim for Linux environments to ensure the window opens correctly.
fn fix_linux_env() {
    if std::env::var("WAYLAND_DISPLAY").is_ok()
        && !std::path::Path::new(&std::env::var("XDG_RUNTIME_DIR").unwrap_or_default()).exists()
    {
        unsafe {
            std::env::set_var("WINIT_UNIX_BACKEND", "x11");
            std::env::remove_var("WAYLAND_DISPLAY");
            std::env::set_var("XDG_RUNTIME_DIR", "/tmp");
        }
    }
}
