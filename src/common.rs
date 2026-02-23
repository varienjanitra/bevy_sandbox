// =============================================================================
// 1. DOMAIN MODULES (Data Encapsulation & Configuration)
// =============================================================================

/// The `config` module holds our "Magic Numbers".
/// Architecturally, hardcoding values inside logic systems makes tuning difficult.
/// Centralizing them here allows game designers to easily tweak the simulation.

// PXM (Pixels per Meter) is a scaling factor. In Bevy, 1.0 unit = 1 pixel by default.
// Using a multiplier allows us to think in "real world" sizes.
pub const PXM: f32 = 28.0;
pub const GRAVITY_MPS2: f32 = 9.81; // Standard Earth gravity
pub const FRICTION_COEFF: f32 = 4.0; // How fast agents slow down on the X axis
pub const ARENA_WIDTH: f32 = 27.0 * PXM; // Total horizontal play area
pub const FLOOR_Y: f32 = -250.0; // The vertical coordinate of the ground
pub const FLOOR_THICKNESS: f32 = 1.0 * PXM;
pub const AGENT_SIZE: f32 = 1.8 * PXM; // Size of the AI "creatures"
pub const BASE_SPEED: f32 = 12.0 * PXM; // Movement speed
pub const JUMP_IMPULSE: f32 = 10.0 * PXM; // Upward force for jumping
pub const EVADE_JUMP: f32 = 12.0 * PXM; // Higher jump for dodging poison
pub const NUDGE_IMPULSE: f32 = 15.0 * PXM; // Force applied by player input
pub const SNACK_SIZE: f32 = 0.5 * PXM;
pub const POISON_SIZE: f32 = 0.3 * PXM;
pub const REPRODUCTION_IQ: f32 = 5.0; // Threshold for spawning a child

/// The `core` module defines our ECS Data Schema.
/// In ECS, Components should be pure data (structs/enums) with NO logic.
// We bring the parent scope into this module to access Bevy types.
use bevy::prelude::*;

// States define the global macro-flow of the application.
// We use this to switch between active gameplay and the Game Over screen.
// The 'States' derive macro allows Bevy to use this as a driver for system execution.
#[derive(States, Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    Playing, // Normal simulation loop
    GameOver, // Simulation paused/stopped
}

// Components are attached to Entities to give them traits/data.
// The #[derive(Component)] macro registers this struct with the ECS engine.

#[derive(Component)]
pub struct AiAgent {
    pub id: u32,
    pub intelligence: f32,    // Increases when eating snacks
    pub mutation_level: f32,  // Affects speed and visual pulse
    pub direction: f32,       // 1.0 for Right, -1.0 for Left
    pub has_reproduced: bool, // Prevents infinite spawning
}

// A simple wrapper for 2D velocity.
// Using a distinct component instead of putting this in AiAgent allows
// us to apply physics to ANY entity with a Velocity, not just agents.
// This is the "Composition over Inheritance" principle.
#[derive(Component)]
pub struct Velocity(pub Vec2);

// Timers wrapped in Components allow entities to track their own local time.
// ThoughtTimer: How often the AI re-evaluates its surroundings.
#[derive(Component)]
pub struct ThoughtTimer(pub Timer);

// HungerTimer: If this reaches zero, the entity is despawned (dies).
#[derive(Component)]
pub struct HungerTimer(pub Timer);

// "Marker Components" (Zero-sized types).
// These contain no data. They are used as "tags" to filter queries.
// They are incredibly fast to query and act as boolean flags in ECS.
#[derive(Component)]
pub struct Grounded; // Tag for entities currently touching the floor

#[derive(Component, Default)]
pub struct Controlled; // Tag for the entity currently being moved by the player

#[derive(Component)]
pub struct Snack; // Tag for food items

#[derive(Component)]
pub struct Poison; // Tag for harmful items

#[derive(Component)]
pub struct ScoreText; // Tag for the UI element