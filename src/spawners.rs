use bevy::prelude::*;
use rand::random;

use crate::common::*;

/// The `spawners` module acts as our "Factory" or "Prefab" layer.
/// It encapsulates the complex logic of assembling an Entity with all its required Components.

// We pass `&mut Commands` to queue up ECS mutations.
// Commands are not executed immediately; they are applied at the end of the stage.
pub fn spawn_agent(commands: &mut Commands, id: u32, pos: Vec3, muta: f32) {
    // .spawn() creates a new Entity ID and returns an EntityCommands object.
    // We pass a tuple of components to attach them all at once.
    commands.spawn((
        // Sprite is a built-in Bevy component for 2D rendering.
        Sprite {
            custom_size: Some(Vec2::splat(AGENT_SIZE)),
            ..default() // Fills remaining fields with standard values
        },
        // Transform handles Position, Rotation, and Scale.
        Transform::from_translation(pos),
        // Our custom data components:
        AiAgent {
            id,
            intelligence: 0.0,
            mutation_level: muta,
            direction: if random() { 1.0 } else { -1.0 },
            has_reproduced: false,
        },
        Velocity(Vec2::ZERO),
        // TimerMode::Repeating means it resets automatically.
        ThoughtTimer(Timer::from_seconds(0.4, TimerMode::Repeating)),
        // TimerMode::Once means it runs once and stops (death timer).
        HungerTimer(Timer::from_seconds(18.0, TimerMode::Once)),
    ));
}

pub fn spawn_snack(commands: &mut Commands) {
    commands.spawn((
        Sprite {
            color: Color::srgb(0.1, 0.9, 0.1), // Green
            custom_size: Some(Vec2::splat(SNACK_SIZE)),
            ..default()
        },
        Snack, // Marker component
        Transform::from_xyz(
            (random::<f32>() - 0.5) * ARENA_WIDTH * 0.8, // Random X position
            FLOOR_Y + 30.0,                              // Slightly above ground
            0.0,
        ),
    ));
}

pub fn spawn_poison(commands: &mut Commands) {
    commands.spawn((
        Sprite {
            color: Color::srgb(0.9, 0.1, 0.1), // Red
            custom_size: Some(Vec2::splat(POISON_SIZE)),
            ..default()
        },
        Poison, // Marker component
        Transform::from_xyz(
            (random::<f32>() - 0.5) * ARENA_WIDTH * 0.8,
            FLOOR_Y + 30.0,
            0.0,
        ),
    ));
}

/// ARCHITECTURAL ADDITION: DRY Principle (Don't Repeat Yourself)
/// By centralizing the initial board setup, we guarantee that the game
/// starts and restarts in the exact same deterministic state.
pub fn spawn_initial_board(commands: &mut Commands) {
    spawn_agent(commands, 1, Vec3::new(-150.0, 100.0, 0.0), 1.0);
    spawn_agent(commands, 2, Vec3::new(150.0, 100.0, 0.0), 1.0);
    spawn_snack(commands);
    spawn_poison(commands);
}