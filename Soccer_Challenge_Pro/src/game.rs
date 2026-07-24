use macroquad::prelude::*;
use crate::types::*;

pub struct GameEngine {
    pub state: GameState,
    pub round_state: RoundState,
    pub ball: Ball,
    pub keeper: Goalkeeper,
    pub obstacle: Obstacle,
    pub keeper_direction: f32,
    pub score: i32,
    pub level: i32,
    pub lives: i32,
    pub message: String,
}

impl GameEngine {
    pub fn new() -> Self {
        Self {
            state: GameState::MainMenu,
            round_state: RoundState::Aiming,
            ball: Ball { x: 0.0, y: 0.0, radius: 14.0, speed_x: 0.0, speed_y: 0.0, power: 0.0, max_power: 900.0, angle_offset: 0.0 },
            keeper: Goalkeeper { x: 0.0, y: 90.0, base_y: 90.0, width: 80.0, height: 20.0, speed: 250.0 },
            obstacle: Obstacle { x: 0.0, y: 0.0, width: 80.0, height: 15.0, speed: 180.0, direction: 1.0 },
            keeper_direction: 1.0,
            score: 0, level: 1, lives: 3,
            message: "Aim: Mouse | Power: Hold Click!".to_string(),
        }
    }

    pub fn reset_round(&mut self) {
        self.round_state = RoundState::Aiming;
        self.ball.x = screen_width() / 2.0;
        self.ball.y = screen_height() - 60.0;
        self.ball.speed_x = 0.0;
        self.ball.speed_y = 0.0;
        self.ball.power = 0.0;

        let goal_x = screen_width() / 4.0;
        let goal_width = screen_width() / 2.0;

        self.keeper.x = goal_x + (goal_width / 2.0) - (self.keeper.width / 2.0);
        self.keeper.y = self.keeper.base_y;

        if self.lives <= 0 { self.state = GameState::GameOver; }
    }

    pub fn update(&mut self) {
        let dt = get_frame_time();
        match self.state {
            GameState::MainMenu => {
                if is_key_pressed(KeyCode::Enter) {
                    self.score = 0; self.level = 1; self.lives = 3;
                    self.state = GameState::Playing;
                    self.reset_round();
                }
            }
            GameState::GameOver => {
                if is_key_pressed(KeyCode::Enter) { self.state = GameState::MainMenu; }
            }
            GameState::Playing => self.update_playing(dt),
        }
    }

    fn update_playing(&mut self, dt: f32) {
        match self.round_state {
            RoundState::Aiming => {
                let (mouse_x, mouse_y) = mouse_position();
                let dx = mouse_x - self.ball.x;
                let dy = mouse_y - self.ball.y;
                let dist = (dx * dx + dy * dy).sqrt().max(1.0);
                self.ball.angle_offset = (dx / dist) * 300.0;

                if is_mouse_button_down(MouseButton::Left) {
                    if self.ball.power < self.ball.max_power { self.ball.power += 1000.0 * dt; }
                }
                if is_mouse_button_released(MouseButton::Left) && self.ball.power > 100.0 {
                    self.round_state = RoundState::Shot;
                    self.ball.speed_x = self.ball.angle_offset;
                    self.ball.speed_y = -self.ball.power;
                }
            }
            RoundState::Shot => {
                self.ball.x += self.ball.speed_x * dt;
                self.ball.y += self.ball.speed_y * dt;
            }
        }
    }
}