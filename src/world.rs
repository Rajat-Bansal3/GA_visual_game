use nalgebra::Point2;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct Obstacle {
    pub position: Point2<f32>,
    pub width: f32,
    pub height: f32,
}
impl Obstacle {
    pub fn contains(&self, pos: &Point2<f32>) -> bool {
        pos.x >= self.position.x
            && pos.x <= self.position.x + self.width
            && pos.y >= self.position.y
            && pos.y <= self.position.y + self.height
    }
    pub fn blocks_vision(&self, from: Point2<f32>, to: Point2<f32>) -> bool {
        let dir = to - from;
        let t_max = dir.norm();
        let dir = dir.normalize();
        if dir.x == 0.0 || dir.y == 0.0 {
            return false;
        }
        let tx1 = (self.position.x - from.x) / dir.x;
        let tx2 = (self.position.x + self.width - from.x) / dir.x;
        let ty1 = (self.position.y - from.y) / dir.y;
        let ty2 = (self.position.y + self.height - from.y) / dir.y;

        let t_enter = tx1.min(tx2).max(ty1.min(ty2));
        let t_exit = tx1.max(tx2).min(ty1.max(ty2));

        t_exit >= 0.0 && t_enter <= t_exit && t_enter <= t_max
    }
}
