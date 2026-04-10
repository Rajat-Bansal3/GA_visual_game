use rand::{
    Rng, RngExt,
    rngs::{StdRng, ThreadRng},
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct Genome {
    pub speed: f32,
    pub vision_range: f32,
    pub vision_angle: f32,
    pub aggression: f32,
    pub efficiency: f32,
    pub size: f32,
    pub fertility_threshold: f32,
}

impl Default for Genome {
    fn default() -> Self {
        Genome {
            speed: 0.5,
            vision_range: 0.5,
            vision_angle: 0.5,
            aggression: 0.5,
            efficiency: 0.5,
            size: 0.5,
            fertility_threshold: 0.5,
        }
    }
}
impl Genome {
    pub fn random<R: Rng>(rng: &mut R) -> Genome {
        Self {
            speed: rng.random_range(0.0..1.0),
            vision_range: rng.random_range(0.0..1.0),
            vision_angle: rng.random_range(0.0..1.0),
            aggression: rng.random_range(0.0..1.0),
            efficiency: rng.random_range(0.0..1.0),
            size: rng.random_range(0.0..1.0),
            fertility_threshold: rng.random_range(0.0..1.0),
        }
    }
    pub fn crossover<R: Rng>(&self, other: &Genome, rng: &mut R) -> Genome {
        Genome {
            speed: if rng.random::<bool>() {
                self.speed
            } else {
                other.speed
            },
            vision_range: if rng.random::<bool>() {
                self.vision_range
            } else {
                other.vision_range
            },
            vision_angle: if rng.random::<bool>() {
                self.vision_angle
            } else {
                other.vision_angle
            },
            aggression: if rng.random::<bool>() {
                self.aggression
            } else {
                other.aggression
            },
            efficiency: if rng.random::<bool>() {
                self.efficiency
            } else {
                other.efficiency
            },
            size: if rng.random::<bool>() {
                self.size
            } else {
                other.size
            },
            fertility_threshold: if rng.random::<bool>() {
                self.fertility_threshold
            } else {
                other.fertility_threshold
            },
        }
    }
    pub fn mutate<R: Rng>(&mut self, rate: f32, strength: f32, rng: &mut R) {
        let mut maybe_mutate = |gene: f32| -> f32 {
            if rng.random_bool(rate as f64) {
                let noise = rng.random_range(-strength..strength);
                (gene + noise).clamp(0.0, 1.0)
            } else {
                gene
            }
        };

        self.speed = maybe_mutate(self.speed);
        self.vision_range = maybe_mutate(self.vision_range);
        self.vision_angle = maybe_mutate(self.vision_angle);
        self.aggression = maybe_mutate(self.aggression);
        self.efficiency = maybe_mutate(self.efficiency);
        self.size = maybe_mutate(self.size);
        self.fertility_threshold = maybe_mutate(self.fertility_threshold);
    }
    pub fn clamp_all(&mut self) {
        self.speed = self.speed.clamp(0.0, 1.0);
        self.vision_range = self.vision_range.clamp(0.0, 1.0);
        self.vision_angle = self.vision_angle.clamp(0.0, 1.0);
        self.aggression = self.aggression.clamp(0.0, 1.0);
        self.efficiency = self.efficiency.clamp(0.0, 1.0);
        self.size = self.size.clamp(0.0, 1.0);
        self.fertility_threshold = self.fertility_threshold.clamp(0.0, 1.0);
    }
    pub fn movement_energy_cost(&self) -> f32 {
        self.speed * self.size
    }
    pub fn idle_energy_cost(&self) -> f32 {
        self.aggression * self.size
    }
    pub fn combat_power(&self) -> f32 {
        self.aggression * self.size
    }
}
