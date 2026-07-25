use macroquad::prelude::*;
use serde::{Serialize, Deserialize};
use std::fs;

#[derive(PartialEq, Clone, Copy)]
pub enum GameState {
    MainMenu,
    Playing,
    Paused,
    GameOver,
    Tutorial,
}

#[derive(PartialEq, Clone, Copy)]
pub enum BallType { Normal, Golden }

#[derive(PartialEq, Clone, Copy)]
pub enum RoundState { Aiming, Shot, Bouncing, GoalScored }

#[derive(PartialEq, Clone, Copy)]
pub enum PowerUpKind { ExtraLife, FreezeKeeper }

pub struct Ball {
    pub x: f32, pub y: f32,
    pub radius: f32,
    pub speed_x: f32, pub speed_y: f32,
    pub ball_type: BallType,
    pub power: f32, pub max_power: f32,
    pub angle_offset: f32,
}

pub struct Goalkeeper {
    pub x: f32, pub y: f32, pub base_y: f32,
    pub width: f32, pub height: f32,
    pub speed: f32,
}

pub struct Obstacle {
    pub x: f32, pub y: f32,
    pub width: f32, pub height: f32,
    pub speed: f32, pub direction: f32,
}

pub struct PowerUp {
    pub x: f32, pub y: f32,
    pub width: f32, pub height: f32,
    pub kind: PowerUpKind,
}

pub trait Collidable {
    fn get_rect(&self) -> (f32, f32, f32, f32);
    fn check_hit(&self, ball: &Ball) -> bool {
        let (rx, ry, rw, rh) = self.get_rect();
        let test_x = ball.x.clamp(rx, rx + rw);
        let test_y = ball.y.clamp(ry, ry + rh);
        let dist_x = ball.x - test_x;
        let dist_y = ball.y - test_y;
        (dist_x * dist_x + dist_y * dist_y) <= (ball.radius * ball.radius)
    }
}

impl Collidable for Goalkeeper { fn get_rect(&self) -> (f32, f32, f32, f32) { (self.x, self.y, self.width, self.height) } }
impl Collidable for Obstacle { fn get_rect(&self) -> (f32, f32, f32, f32) { (self.x, self.y, self.width, self.height) } }
impl Collidable for PowerUp { fn get_rect(&self) -> (f32, f32, f32, f32) { (self.x, self.y, self.width, self.height) } }

#[derive(Serialize, Deserialize)]
pub struct SaveData {
    pub high_score: i32,
}
impl SaveData {
    pub fn load() -> Self {
        if let Ok(data) = fs::read_to_string("save.json") {
            if let Ok(save) = serde_json::from_str(&data) { return save; }
        }
        SaveData { high_score: 0 }
    }
    pub fn save(&self) {
        if let Ok(data) = serde_json::to_string(self) {
            let _ = fs::write("save.json", data);
        }
    }
}