use nalgebra::Point2;
use rand::{RngExt, rngs::StdRng};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct WorldConfig {
    pub width: f32,
    pub height: f32,
    pub max_food: u32,
    pub max_population: u32,
    pub food_spawn_rate: f32,
    pub obstacle_count: u32,
}
#[derive(Serialize, Deserialize, Clone)]
pub struct GAConfig {
    pub mutation_rate: f32,
    pub mutation_strength: f32,
    pub elitism_pct: f32,
    pub tournament_size: u32,
    pub generation_duration: f32,
}
impl Default for WorldConfig {
    fn default() -> Self {
        Self {
            width: 1920f32,
            height: 1080f32,
            max_food: 500,
            max_population: 5000,
            food_spawn_rate: 0.5,
            obstacle_count: 5,
        }
    }
}
impl Default for GAConfig {
    fn default() -> Self {
        GAConfig {
            mutation_rate: 0.01f32,
            mutation_strength: 0.2f32,
            elitism_pct: 0.2f32,
            tournament_size: 20,
            generation_duration: 10f32,
        }
    }
}

impl WorldConfig {
    pub fn in_bounds(&self, pos: &Point2<f32>) -> bool {
        pos.x >= 0.0 && pos.x <= self.width && pos.y >= 0.0 && pos.y <= self.height
    }
    pub fn clamp(&self, pos: &Point2<f32>) -> Point2<f32> {
        Point2::new(pos.x.clamp(0.0, self.width), pos.y.clamp(0.0, self.height))
    }
    pub fn random_position(&self, rng: &mut StdRng) -> Point2<f32> {
        let x = rng.random_range(0.0..self.width.ceil());
        let y = rng.random_range(0.0..self.height.ceil());
        Point2::new(x, y)
    }
}
