use bevy::{math::VectorSpace, prelude::*};

use crate::common::*;

// --- Visual & UI Systems ---
pub fn update_visuals_system(
    time: Res<Time>,
    mut query: Query<(&AiAgent, &mut Sprite, &mut Transform, Has<Controlled>)>,
) {
    let t = time.elapsed_secs();

    for (agent, mut sprite, mut transform, controlled) in &mut query {
        // Color shifts from base color to Gold as intelligence increases
        let i_factor = (agent.intelligence / 12.0).min(1.0);
        let base_color = Color::hsl((agent.id % 5) as f32 * 72.0, 0.7, 0.5).to_linear();
        let mut final_color = base_color.lerp(Color::srgb(1.0, 0.8, 0.0).to_linear(), i_factor);

        // Pulsing scale effect based on mutation level
        let mut scale = 1.0 + (t * (2.0 + agent.mutation_level * 2.0)).sin() * 0.1;

        // Highlight the player-controlled agent
        if controlled {
            scale *= 1.3;
            final_color.red = (final_color.red + 0.3).min(1.0);
            final_color.green = (final_color.green + 0.3).min(1.0);
            final_color.blue = (final_color.blue + 0.3).min(1.0);
        }

        sprite.color = Color::from(final_color);
        transform.scale = Vec3::splat(scale);
        // Constant rotation for visual flair
        transform.rotate_z(time.delta_secs() * 1.5);
    }
}

/// Updates the on-screen text overlay based on the current GameState.
pub fn ui_system(
    agent_query: Query<(&AiAgent, &HungerTimer, Has<Controlled>)>,
    mut ui_query: Query<&mut Text, With<ScoreText>>,
    // State<GameState> allows us to read the current active state.
    state: Res<State<GameState>>,
) {
    let mut text = String::new();

    // Render different UI depending on the State Machine
    if *state.get() == GameState::GameOver {
        text.push_str("================================\n");
        text.push_str("           GAME OVER            \n");
        text.push_str("================================\n\n");
        text.push_str("The colony has collapsed.\n");
        text.push_str("All agents have perished from starvation.\n\n");
        text.push_str("Press [R] to Restart Simulation\n");
    } else {
        text.push_str("BEVY COLONY SIMULATION\n----------------------\n");

        // Sort agents by ID for a stable UI list
        let mut sorted_agents: Vec<_> = agent_query.iter().collect();
        sorted_agents.sort_by_key(|(a, _, _)| a.id);

        let mut controlled_found = false;
        for (a, h, ctrl) in sorted_agents {
            if ctrl {
                controlled_found = true;
            }

            text.push_str(&format!(
                "{}ID:{} | IQ:{:.1} | Energy:{:.0}%\n",
                if ctrl { "> " } else { "  " },
                a.id,
                a.intelligence,
                h.0.fraction_remaining() * 100.0
            ));
        }

        text.push_str(
            "\nControls:\n[Tab] Cycle Agents | [Space] Toggle AI\n[Arrows] Nudge | [R] Restart\n",
        );

        if !controlled_found {
            text.push_str("\nSTATUS: AI AUTONOMY ACTIVE");
        }
    }

    // Apply the constructed string to the Text component
    for mut t in &mut ui_query {
        t.0 = text.clone();
    }
}

// --- Input Systems ---

pub fn player_control_system(
    keyboard: Res<ButtonInput<KeyCode>>,
    // Has<Grounded> returns a boolean if the entity has that component.
    // With<Controlled> ensures we only move the entity the player is currently "possessing".
    mut query: Query<(&mut Velocity, Has<Grounded>), With<Controlled>>,
) {
    for (mut velocity, grounded) in &mut query {
        if keyboard.pressed(KeyCode::ArrowLeft) {
            velocity.0.x = -NUDGE_IMPULSE;
        } else if keyboard.pressed(KeyCode::ArrowRight) {
            velocity.0.x = NUDGE_IMPULSE;
        }

        // Only allow jumping if the Grounded marker is present
        if keyboard.just_pressed(KeyCode::ArrowUp) && grounded {
            velocity.0.y = NUDGE_IMPULSE;
        }
    }
}

pub fn selection_system(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    current: Query<Entity, With<Controlled>>, // Find the currently controlled entity
    all: Query<Entity, With<AiAgent>>,        // Find all possible agents
) {
    // Tab key cycles through agents
    if keyboard.just_pressed(KeyCode::Tab) {
        let agents: Vec<Entity> = all.iter().collect();
        if agents.is_empty() {
            return;
        }

        let mut current_idx = 0;
        // .single() is used when we expect exactly zero or one entity to match.
        if let Ok(curr_e) = current.single() {
            commands.entity(curr_e).remove::<Controlled>();
            current_idx = agents.iter().position(|&e| e == curr_e).unwrap_or(0);
        }

        let next_idx = (current_idx + 1) % agents.len();
        commands.entity(agents[next_idx]).insert(Controlled);
    }

    // Space key toggles between Player Control and AI Autonomy
    if keyboard.just_pressed(KeyCode::Space) {
        if let Ok(curr_e) = current.single() {
            commands.entity(curr_e).remove::<Controlled>();
        } else if let Some(first_agent) = all.iter().next() {
            commands.entity(first_agent).insert(Controlled);
        }
    }
}