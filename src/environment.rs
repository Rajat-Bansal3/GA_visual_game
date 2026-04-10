use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct Environment {
    pub temperature: f32,
    pub food_scarcity: f32,
    pub predator_pressure: f32,
}
#[derive(Serialize, Deserialize, Clone)]
pub enum EnvEvent {
    Drought,
    Heatwave,
    Abundance,
    PredatorSpike,
}

impl Default for Environment {
    fn default() -> Self {
        Environment {
            temperature: 0.5,
            food_scarcity: 0.5,
            predator_pressure: 0.5,
        }
    }
}

impl Environment {
    pub fn tick(&mut self, delta: f32) {
        self.temperature = (self.temperature + delta * 0.001).clamp(0.0, 1.0);
        self.food_scarcity = (self.food_scarcity + delta * 0.001).clamp(0.0, 1.0);
        self.predator_pressure = (self.predator_pressure + delta * 0.001).clamp(0.0, 1.0);
    }
    pub fn apply_event(&mut self, event: EnvEvent) {
        match event {
            EnvEvent::Abundance => {
                self.food_scarcity = 0.0;
                self.predator_pressure = 0.2;
            }
            EnvEvent::Drought => {
                self.food_scarcity = 0.9;
                self.temperature = self.temperature.min(0.7);
            }
            EnvEvent::Heatwave => {
                self.temperature = 0.9;
            }
            EnvEvent::PredatorSpike => self.predator_pressure = 0.9,
        }
    }
    pub fn energy_drain_multiplier(&self) -> f32 {
        (self.food_scarcity * 1.5) + (self.temperature * 0.5) + 1f32
    }
    pub fn food_spawn_multiplier(&self) -> f32 {
        1f32 - self.food_scarcity
    }
    pub fn combat_multiplier(&self) -> f32 {
        self.predator_pressure.min(0.5) + 1f32
    }
}
