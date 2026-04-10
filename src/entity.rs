use nalgebra::{Point2, Vector2};
use serde::{Deserialize, Serialize};

use crate::gnome::Genome;

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub enum EntityState {
    Idle,
    SeekingFood,
    Fleeing { from_id: u64 },
    Hunting { target_id: u64 },
    Reproducing,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Entity {
    pub id: u64,
    pub position: Point2<f32>,
    pub velocity: Vector2<f32>,
    pub heading: f32,
    pub energy: f32,
    pub max_energy: f32,
    pub age: f32,
    pub genome: Genome,
    pub state: EntityState,
    pub fitness: f32,
    pub generation: u32,
    pub kills: u32,
    pub food_eaten: u32,
}
impl Entity {}
