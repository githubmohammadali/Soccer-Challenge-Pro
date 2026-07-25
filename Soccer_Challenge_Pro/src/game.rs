use macroquad::prelude::*;
use crate::types::*;
use crate::effects::EffectManager;

pub struct GameEngine {
    pub state: GameState,
    pub round_state: RoundState,
    pub ball: Ball,
    pub keeper: Goalkeeper,
    pub obstacle: Obstacle,
    pub keeper_direction: f32,
    pub effects: EffectManager,
    pub score: i32,
    pub high_score: i32,
    pub combo: i32,
    pub level: i32,
    pub lives: i32,
    pub message: String,
    pub reset_timer: f32,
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
            effects: EffectManager::new(),
            score: 0,
            high_score: 0,
            combo: 0,
            level: 1,
            lives: 3,
            message: "Aim: Mouse | Power: Hold Click!".to_string(),
            reset_timer: 0.0,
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
        self.obstacle.y = screen_height() / 2.0;

        if self.lives <= 0 { self.state = GameState::GameOver; }
    }

    pub fn update(&mut self) {
        let dt = get_frame_time();
        self.effects.update(dt);

        match self.state {
            GameState::MainMenu => {
                if is_key_pressed(KeyCode::Enter) {
                    self.score = 0; self.combo = 0; self.level = 1; self.lives = 3;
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
        let goal_x = screen_width() / 4.0;
        let goal_width = screen_width() / 2.0;
        let goal_y = 80.0;

        self.level = 1 + (self.score / 3);
        let diff_mult = 1.0 + (self.level as f32 - 1.0) * 0.25;
        let current_keeper_speed = self.keeper.speed * diff_mult;
        let current_obstacle_speed = self.obstacle.speed * diff_mult;

        if self.round_state == RoundState::Shot && self.ball.y > self.keeper.base_y && self.level >= 2 {
            let min_keeper_x = goal_x + 10.0;
            let max_keeper_x = goal_x + goal_width - 10.0 - self.keeper.width;
            let target_x = (self.ball.x - (self.keeper.width / 2.0)).clamp(min_keeper_x, max_keeper_x);
            let distance = target_x - self.keeper.x;

            if distance.abs() > 2.0 {
                let max_step = current_keeper_speed * dt;
                let actual_step = max_step.min(distance.abs());
                self.keeper.x += distance.signum() * actual_step;
            }
            if self.ball.y < self.keeper.base_y + 150.0 {
                self.keeper.y -= 120.0 * dt;
                if self.keeper.y < self.keeper.base_y - 45.0 { self.keeper.y = self.keeper.base_y - 45.0; }
            }
        } else if self.round_state == RoundState::Aiming || self.level == 1 {
            self.keeper.x += current_keeper_speed * dt * self.keeper_direction;
            self.keeper.y = self.keeper.base_y;
        }

        let min_limit = goal_x + 10.0;
        let max_limit = goal_x + goal_width - 10.0 - self.keeper.width;
        if self.keeper.x < min_limit { self.keeper.x = min_limit; self.keeper_direction = 1.0; }
        else if self.keeper.x > max_limit { self.keeper.x = max_limit; self.keeper_direction = -1.0; }

        if self.level == 2 {
            self.obstacle.x = goal_x + (goal_width / 2.0) - (self.obstacle.width / 2.0);
        } else if self.level >= 3 {
            self.obstacle.x += current_obstacle_speed * dt * self.obstacle.direction;
            if self.obstacle.x < goal_x { self.obstacle.x = goal_x; self.obstacle.direction = 1.0; }
            else if self.obstacle.x + self.obstacle.width > goal_x + goal_width {
                self.obstacle.x = goal_x + goal_width - self.obstacle.width;
                self.obstacle.direction = -1.0;
            }
        }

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
                    self.message = "Good Shot!".to_string();
                }
            }
            RoundState::Shot => {
                self.ball.x += self.ball.speed_x * dt;
                self.ball.y += self.ball.speed_y * dt;

                if self.level >= 2 && self.obstacle.collides_with(&self.ball) {
                    self.trigger_bounce("HIT OBSTACLE!", false);
                } else if self.keeper.collides_with(&self.ball) {
                    self.trigger_bounce("SAVED!", false);
                } else if self.check_post_collisions() {
                } else if self.ball.y <= goal_y + 10.0 {
                    if self.ball.x > goal_x + 15.0 && self.ball.x < goal_x + goal_width - 15.0 {
                        self.trigger_bounce("GOAL!", true);
                    } else {
                        self.trigger_bounce("OUT!", false);
                    }
                }
            }
            RoundState::Bouncing | RoundState::GoalScored => {
                self.ball.speed_y += 500.0 * dt;
                self.ball.x += self.ball.speed_x * dt;
                self.ball.y += self.ball.speed_y * dt;

                self.reset_timer -= dt;
                if self.reset_timer <= 0.0 { self.reset_round(); }
            }
        }
    }

    fn check_post_collisions(&mut self) -> bool {
        let goal_x = screen_width() / 4.0;
        let goal_width = screen_width() / 2.0;
        let goal_y = 80.0;
        let post_radius = 8.0;
        let left_post_x = goal_x + 10.0;
        let right_post_x = goal_x + goal_width - 10.0;

        let posts = [(left_post_x, goal_y), (right_post_x, goal_y)];

        for &post in &posts {
            let dx = self.ball.x - post.0;
            let dy = self.ball.y - post.1;
            let dist = (dx * dx + dy * dy).sqrt().max(0.1);
            let min_dist = self.ball.radius + post_radius;

            if dist < min_dist {
                let overlap = min_dist - dist;
                self.ball.x += (dx / dist) * overlap;
                self.ball.y += (dy / dist) * overlap;

                let nx = dx / dist;
                let ny = dy / dist;
                let dot = self.ball.speed_x * nx + self.ball.speed_y * ny;

                self.ball.speed_x = (self.ball.speed_x - 2.0 * dot * nx) * 0.7;
                self.ball.speed_y = (self.ball.speed_y - 2.0 * dot * ny) * 0.7;

                self.effects.spawn_explosion(self.ball.x, self.ball.y, 25, WHITE);
                self.effects.shake(8.0, 0.3);

                self.message = "CLANG! Unlucky Post Hit!".to_string();
                self.round_state = RoundState::Bouncing;
                self.combo = 0;
                self.lives -= 1;
                self.reset_timer = 1.5;
                return true;
            }
        }
        false
    }

    fn trigger_bounce(&mut self, msg: &str, is_goal: bool) {
        if is_goal {
            self.round_state = RoundState::GoalScored;
            self.combo += 1;
            let earned_points = 1 * self.combo;
            self.score += earned_points;

            if self.combo > 1 {
                self.message = format!("GOAL! {}x COMBO (+{})!", self.combo, earned_points);
            } else {
                self.message = msg.to_string();
            }

            if self.score > self.high_score {
                self.high_score = self.score;
            }
            self.effects.spawn_explosion(self.ball.x, self.ball.y, 100, WHITE);
            self.effects.shake(3.0, 0.2);
            self.ball.speed_y = 100.0;
            self.ball.speed_x = 0.0;
        } else {
            self.round_state = RoundState::Bouncing;
            self.combo = 0;
            self.lives -= 1;
            self.message = msg.to_string();
            self.effects.shake(8.0, 0.3);
            self.effects.spawn_explosion(self.ball.x, self.ball.y, 20, RED);
            self.ball.speed_y = -self.ball.speed_y * 0.4;
            self.ball.speed_x = (rand::gen_range(-1.0, 1.0)) * 200.0;
        }
        self.reset_timer = 1.5;
    }
}