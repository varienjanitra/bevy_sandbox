use bevy::prelude::*;
use rand::random;

use crate::ui::*;
use crate::common::*;
use crate::spawners::*;

// =============================================================================
// 2. ARCHITECTURAL SCHEDULING (Deterministic Execution)
// =============================================================================

/// SystemSets allow us to group systems and define their execution order.
/// By defining a strict pipeline (Input -> AI -> Physics -> Lifecycle),
/// we prevent race conditions and 1-frame delays in logic.
/// Without this, Bevy might run Physics before Input, causing "jittery" movement.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum SimulationSet {
    Input,     // 1. Read user input
    AiLogic,   // 2. Calculate AI intentions
    Physics,   // 3. Apply movements and resolve collisions
    Lifecycle, // 4. Handle births and deaths
}

// =============================================================================
// 3. BEVY PLUGINS (Feature Modularity)
// =============================================================================

// Plugins are the building blocks of Bevy apps. They group related systems together.
pub struct PhysicsPlugin;
impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update, // Run every frame
            (apply_physics_system, floor_collision_system)
                .chain() // Run these two in the specific order listed
                .in_set(SimulationSet::Physics) // Assign to our custom schedule set
                .run_if(in_state(GameState::Playing)), // Condition: Only run if game is active
        );
    }
}

pub struct PlayerControlPlugin;
impl Plugin for PlayerControlPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (player_control_system, selection_system)
                .chain()
                .in_set(SimulationSet::Input)
                .run_if(in_state(GameState::Playing)),
        );
    }
}

pub struct AiBrainPlugin;
impl Plugin for AiBrainPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (ai_brain_system, item_interaction_system, reproduction_logic)
                .chain()
                .in_set(SimulationSet::AiLogic)
                .run_if(in_state(GameState::Playing)), // AI freezes on Game Over
        );
    }
}

pub struct LifecyclePlugin;
impl Plugin for LifecyclePlugin {
    fn build(&self, app: &mut App) {
        // ARCHITECTURAL FIX: We split the lifecycle logic.
        // Deaths only happen during gameplay...
        app.add_systems(
            Update,
            life_cycle_logic
                .in_set(SimulationSet::Lifecycle)
                .run_if(in_state(GameState::Playing)),
        );

        // ...but the Reset system must run UNCONDITIONALLY (in any state)
        // so the player can press 'R' to escape the GameOver state!
        app.add_systems(Update, reset_system.in_set(SimulationSet::Lifecycle));
    }
}

pub struct VisualsPlugin;
impl Plugin for VisualsPlugin {
    fn build(&self, app: &mut App) {
        // Visual updates (spinning/pulsing) freeze on Game Over for dramatic effect
        app.add_systems(
            Update,
            update_visuals_system.run_if(in_state(GameState::Playing)),
        );

        // ARCHITECTURAL FIX: The UI system must run in ALL states so it can
        // dynamically switch between the "Scoreboard" and the "Game Over" screen.
        app.add_systems(Update, ui_system);
    }
}

// =============================================================================
// 4. SYSTEM IMPLEMENTATIONS (The "Logic" Layer)
// =============================================================================

// --- Physics Systems ---

// Systems take "Arguments" which Bevy injects automatically via Dependency Injection.
// Res<Time> provides the time elapsed since the last frame.
// Query<(&mut Transform, &mut Velocity)> finds every entity that has BOTH components.
fn apply_physics_system(time: Res<Time>, mut query: Query<(&mut Transform, &mut Velocity)>) {
    let dt = time.delta_secs(); // Delta time (e.g., 0.016s for 60fps)
    let gravity_step = Vec2::new(0.0, -GRAVITY_MPS2 * PXM * dt);

    for (mut transform, mut velocity) in &mut query {
        // 1. Apply Gravity
        velocity.0 += gravity_step;
        // 2. Apply Friction (Horizontal deceleration)
        velocity.0.x -= velocity.0.x * FRICTION_COEFF * dt;
        // 3. Update Position based on Velocity
        // .extend(0.0) converts Vec2 to Vec3 (adding Z-axis)
        transform.translation += velocity.0.extend(0.0) * dt;

        // 4. Arena Boundary Check (Bounce off walls)
        let half_width = ARENA_WIDTH / 2.0;
        if transform.translation.x.abs() > half_width {
            transform.translation.x = transform.translation.x.signum() * half_width;
            velocity.0.x *= -0.5; // Lose half energy on impact
        }
    }
}

fn floor_collision_system(
    mut commands: Commands,
    // With<AiAgent> is a filter: only find entities that have an AiAgent component.
    mut query: Query<(Entity, &mut Transform, &mut Velocity), With<AiAgent>>,
) {
    let floor_top = FLOOR_Y + (FLOOR_THICKNESS / 2.0);
    let half_agent = AGENT_SIZE / 2.0;

    for (entity, mut transform, mut velocity) in &mut query {
        // Check if agent's bottom edge is below the floor top
        if transform.translation.y - half_agent <= floor_top {
            // Snap to floor surface
            transform.translation.y = floor_top + half_agent;
            velocity.0.y = 0.0;
            // Add the Grounded marker component so other systems know we can jump
            commands.entity(entity).insert(Grounded);
        } else {
            // Remove the marker if we are in the air
            commands.entity(entity).remove::<Grounded>();
        }
    }
}

// --- AI Systems ---

fn ai_brain_system(
    time: Res<Time>,
    mut agent_q: Query<(
        &AiAgent,
        &mut Velocity,
        &Transform,
        &mut ThoughtTimer,
        Has<Grounded>,
        Has<Controlled>,
    )>,
    snack_q: Query<&Transform, With<Snack>>,
    // Without<Snack> is used to ensure we don't query the same entity twice if it had both.
    poison_q: Query<&Transform, (With<Poison>, Without<Snack>)>,
) {
    for (agent, mut velocity, trans, mut timer, grounded, controlled) in &mut agent_q {
        // If the player is controlling this agent, the AI "brain" is disabled.
        if controlled {
            continue;
        }

        // Tick the timer by the time passed this frame.
        timer.0.tick(time.delta());
        // Only "think" every 0.4 seconds (optimization and behavior realism).
        if !timer.0.just_finished() || !grounded {
            continue;
        }

        let current_x = trans.translation.x;
        let move_speed = BASE_SPEED * agent.mutation_level;

        // 1. EVASION LOGIC: If poison is close and agent is smart enough, jump away.
        if let Some(p) = poison_q
            .iter()
            .min_by_key(|t| (t.translation.x - current_x).abs() as i32)
        {
            if (p.translation.x - current_x).abs() < (3.0 * PXM) && agent.intelligence > 1.5 {
                velocity.0.x = (current_x - p.translation.x).signum() * move_speed;
                velocity.0.y = EVADE_JUMP;
                continue;
            }
        }

        // 2. FORAGING LOGIC: Find the nearest snack.
        if let Some(s) = snack_q
            .iter()
            .min_by_key(|t| (t.translation.x - current_x).abs() as i32)
        {
            let dist = s.translation.x - current_x;
            // If snack is within "smell" range (affected by intelligence)
            if dist.abs() < (5.0 + agent.intelligence) * PXM {
                velocity.0.x = dist.signum() * move_speed;
                // Randomly jump while chasing food
                if dist.abs() < (2.0 * PXM) || random::<f32>() > 0.8 {
                    velocity.0.y = JUMP_IMPULSE;
                }
                continue;
            }
        }

        // 3. WANDER LOGIC: If no food/danger, just walk in the current direction.
        velocity.0.x = agent.direction * (move_speed * 0.6);
        if random::<f32>() > 0.95 {
            velocity.0.y = JUMP_IMPULSE;
        }
    }
}

fn item_interaction_system(
    mut commands: Commands,
    mut agent_q: Query<(&Transform, &mut AiAgent, &mut HungerTimer)>,
    snack_q: Query<(Entity, &Transform), With<Snack>>,
    poison_q: Query<(Entity, &Transform), With<Poison>>,
) {
    for (a_trans, mut agent, mut hunger) in &mut agent_q {
        // Check for Snack collisions
        for (e, s_trans) in &snack_q {
            if a_trans.translation.distance(s_trans.translation) < (2.0 * PXM) {
                agent.intelligence += 1.0;
                agent.mutation_level += 0.05;
                hunger.0.reset(); // Eating resets the death timer

                // Despawn the eaten snack and spawn a new one elsewhere
                if let Ok(mut entity_cmd) = commands.get_entity(e) {
                    entity_cmd.despawn();
                    spawn_snack(&mut commands);

                    // 20% chance to spawn poison when a snack is eaten (difficulty scaling)
                    if random::<f32>() < 0.2 {
                        spawn_poison(&mut commands);
                    }
                }
            }
        }

        // Check for Poison collisions
        for (e, p_trans) in &poison_q {
            if a_trans.translation.distance(p_trans.translation) < (1.5 * PXM) {
                agent.intelligence = (agent.intelligence - 1.0).max(0.0);
                // Poison reduces the time remaining on the hunger timer (hurts the agent)
                let current = hunger.0.elapsed();
                hunger
                    .0
                    .set_elapsed(current + std::time::Duration::from_secs(2));

                if let Ok(mut entity_cmd) = commands.get_entity(e) {
                    entity_cmd.despawn();
                    spawn_poison(&mut commands);
                }
            }
        }
    }
}

fn reproduction_logic(mut commands: Commands, mut query: Query<(&Transform, &mut AiAgent)>) {
    let mut births = Vec::new();

    for (trans, mut agent) in &mut query {
        // If agent is smart enough and hasn't had a child yet
        if agent.intelligence >= REPRODUCTION_IQ && !agent.has_reproduced {
            agent.has_reproduced = true;
            // Queue the birth data (we can't spawn inside the loop because of borrow checker)
            births.push((
                agent.id * 10 + (random::<u32>() % 10), // Child ID
                trans.translation + Vec3::Y * 50.0,     // Spawn slightly above parent
                agent.mutation_level + (random::<f32>() - 0.5) * 0.2, // Inherit mutation with variance
            ));
        }
    }

    // Execute the queued births
    for (id, pos, muta) in births {
        spawn_agent(&mut commands, id, pos, muta);
    }
}

// --- Lifecycle Systems ---

fn life_cycle_logic(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut HungerTimer)>,
    // NextState is a resource used to request a transition in the State Machine.
    mut state: ResMut<NextState<GameState>>,
    agents: Query<&AiAgent>,
) {
    for (e, mut t) in &mut q {
        t.0.tick(time.delta());
        // If the hunger timer finishes, the entity "starves"
        if t.0.just_finished() {
            commands.entity(e).despawn();
        }
    }

    // ARCHITECTURAL NOTE: This is where we trigger the state transition.
    // Once this is called, Bevy will queue the state change for the next frame.
    if agents.is_empty() {
        state.set(GameState::GameOver);
    }
}

/// Allows the player to restart the simulation at any time (even during Game Over).
fn reset_system(
    mut commands: Commands,
    kbd: Res<ButtonInput<KeyCode>>,
    // Or<(...)> allows us to find entities that have ANY of these components.
    q: Query<Entity, Or<(With<AiAgent>, With<Snack>, With<Poison>)>>,
    mut state: ResMut<NextState<GameState>>,
) {
    if kbd.just_pressed(KeyCode::KeyR) {
        // 1. Clear the entire board of dynamic entities
        for e in &q {
            commands.entity(e).despawn();
        }

        // 2. Re-populate the board using our DRY spawner function
        spawn_initial_board(&mut commands);

        // 3. Force the state machine back to Playing
        state.set(GameState::Playing);
    }
}
