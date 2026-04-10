use serde::{Deserialize, Serialize};

use crate::config::{GAConfig, WorldConfig};
use crate::entity::Entity;
use crate::environment::Environment;
use crate::food::Food;
use crate::gnome::Genome;
use crate::world::Obstacle;

const REACH_RADIUS: f32 = 10.0;

#[derive(Serialize, Deserialize, Clone)]
pub struct GenerationSnapshot {
    pub generation: u32,
    pub tick: f64,
    pub population: u32,
    pub avg_genome: Genome,
    pub best_fitness: f32,
    pub avg_fitness: f32,
    pub total_deaths: u32,
    pub env: Environment,
}

#[derive(Serialize, Deserialize)]
pub struct SimulationState {
    pub tick: f64,
    pub generation: u32,
    pub entities: Vec<Entity>,
    pub food: Vec<Food>,
    pub obstacles: Vec<Obstacle>,
    pub world: WorldConfig,
    pub ga_config: GAConfig,
    pub env: Environment,
    pub history: Vec<GenerationSnapshot>,
    pub next_id: u64,
    pub rng_seed: u64,
    pub time_since_last_gen: f32,
    pub total_deaths: u32,
}
