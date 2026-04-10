use std::ops::Sub;

use nalgebra::Point2;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct Food {
    pub id: u64,
    pub position: Point2<f32>,
    pub energy_value: f32,
}

impl Food {
    pub fn new(id: u64, position: Point2<f32>, energy_value: f32) -> Self {
        Food {
            id,
            position,
            energy_value,
        }
    }
    pub fn within_reach(&self, entity_pos: Point2<f32>, radius: f32) -> bool {
        let vec = self.position.sub(entity_pos);
        let norm_vec = vec.norm_squared();

        if norm_vec <= radius * radius {
            return true;
        } else {
            return false;
        }
    }
}
