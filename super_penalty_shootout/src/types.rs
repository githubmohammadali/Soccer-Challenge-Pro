#[derive(PartialEq)]
pub enum BallType {
    Normal,
    Golden,
}

pub enum GameState {
    MainMenu,
    Playing,
    GameOver,
}

pub struct Ball {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub speed_x: f32,
    pub speed_y: f32,
    pub is_shot: bool,
    pub ball_type: BallType,
    pub power: f32,
    pub max_power: f32,
    pub angle_offset: f32,
}

pub struct Goalkeeper {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub speed_x: f32,
}

pub struct Obstacle {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub speed_x: f32,
}