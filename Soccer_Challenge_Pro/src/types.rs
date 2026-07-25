use macroquad::prelude::*;

#[derive(PartialEq, Clone, Copy)]
pub enum GameState {
    MainMenu,
    Playing,
    GameOver,
}

#[derive(PartialEq, Clone, Copy)]
pub enum RoundState {
    Aiming,
    Shot,
    Bouncing,
    GoalScored,
}

pub trait Collidable {
    fn collides_with(&self, ball: &Ball) -> bool;
}

pub struct Ball {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub speed_x: f32,
    pub speed_y: f32,
    pub power: f32,
    pub max_power: f32,
    pub angle_offset: f32,
}

pub struct Goalkeeper {
    pub x: f32,
    pub y: f32,
    pub base_y: f32,
    pub width: f32,
    pub height: f32,
    pub speed: f32,
}

impl Collidable for Goalkeeper {
    fn collides_with(&self, ball: &Ball) -> bool {
        let test_x = ball.x.clamp(self.x, self.x + self.width);
        let test_y = ball.y.clamp(self.y, self.y + self.height);
        let dist_x = ball.x - test_x;
        let dist_y = ball.y - test_y;
        (dist_x * dist_x + dist_y * dist_y) <= (ball.radius * ball.radius)
    }
}

pub struct Obstacle {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub speed: f32,
    pub direction: f32,
}

impl Collidable for Obstacle {
    fn collides_with(&self, ball: &Ball) -> bool {
        let test_x = ball.x.clamp(self.x, self.x + self.width);
        let test_y = ball.y.clamp(self.y, self.y + self.height);
        let dist_x = ball.x - test_x;
        let dist_y = ball.y - test_y;
        (dist_x * dist_x + dist_y * dist_y) <= (ball.radius * ball.radius)
    }
}