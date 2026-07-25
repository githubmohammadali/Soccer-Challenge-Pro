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
    pub level: i32,
    pub lives: i32,
    pub message: String,
    pub reset_timer: f32,
    pub high_score: i32,
    pub combo: i32,
    pub total_goals: i32,
    pub consecutive_goals: i32,
    pub power_up: Option<PowerUp>,
    pub keeper_freeze_timer: f32,
    pub tutorial_step: i32,
}

impl GameEngine {
    pub fn new() -> Self {
        let save_data = SaveData::load();
        Self {
            state: GameState::MainMenu,
            round_state: RoundState::Aiming,
            ball: Ball { x: 0.0, y: 0.0, radius: 14.0, speed_x: 0.0, speed_y: 0.0, ball_type: BallType::Normal, power: 0.0, max_power: 900.0, angle_offset: 0.0 },
            keeper: Goalkeeper { x: 0.0, y: 90.0, base_y: 90.0, width: 80.0, height: 20.0, speed: 250.0 },
            obstacle: Obstacle { x: 0.0, y: 0.0, width: 80.0, height: 15.0, speed: 180.0, direction: 1.0 },
            keeper_direction: 1.0,
            effects: EffectManager::new(),
            score: 0, level: 1, lives: 3,
            message: "Aim: Mouse | Power: Hold Click!".to_string(),
            reset_timer: 0.0,
            high_score: save_data.high_score,
            combo: 0,
            total_goals: 0,
            consecutive_goals: 0,
            power_up: None,
            keeper_freeze_timer: 0.0,
            tutorial_step: 0,
        }
    }

    pub fn reset_round(&mut self) {
        self.round_state = RoundState::Aiming;
        self.ball.x = screen_width() / 2.0;
        self.ball.y = screen_height() - 60.0;
        self.ball.speed_x = 0.0;
        self.ball.speed_y = 0.0;
        self.ball.power = 0.0;

        self.ball.ball_type = if self.consecutive_goals >= 3 { BallType::Golden } else { BallType::Normal };

        let goal_x = screen_width() / 4.0;
        let goal_width = screen_width() / 2.0;

        self.keeper.x = goal_x + (goal_width / 2.0) - (self.keeper.width / 2.0);
        self.keeper.y = self.keeper.base_y;
        self.obstacle.y = screen_height() / 2.0;

        if self.state != GameState::Tutorial && rand::gen_range(0.0, 1.0) < 0.35 {
            let kind = if rand::gen_range(0.0, 1.0) < 0.5 { PowerUpKind::ExtraLife } else { PowerUpKind::FreezeKeeper };
            self.power_up = Some(PowerUp {
                x: goal_x + rand::gen_range(20.0, goal_width - 40.0),
                y: rand::gen_range(130.0, 320.0),
                width: 25.0, height: 25.0,
                kind,
            });
        } else {
            self.power_up = None;
        }

        if self.lives <= 0 && self.state != GameState::Tutorial { self.state = GameState::GameOver; }
    }

    pub fn update(&mut self) {
        let dt = get_frame_time();
        self.effects.update(dt);

        if self.keeper_freeze_timer > 0.0 {
            self.keeper_freeze_timer -= dt;
        }

        match self.state {
            GameState::MainMenu => {
                if is_key_pressed(KeyCode::Enter) {
                    self.score = 0; self.level = 1; self.lives = 3; self.combo = 0;
                    self.total_goals = 0; self.consecutive_goals = 0;
                    self.keeper_freeze_timer = 0.0;
                    self.state = GameState::Playing;
                    self.reset_round();
                } else if is_key_pressed(KeyCode::T) {
                    self.state = GameState::Tutorial;
                    self.tutorial_step = 1;
                    self.lives = 3;
                    self.score = 0;
                    self.level = 1;
                    self.combo = 0;
                    self.consecutive_goals = 0;
                    self.total_goals = 0;
                    self.reset_round();
                } else if is_key_pressed(KeyCode::Escape) {
                    std::process::exit(0);
                }
            }
            GameState::GameOver => {
                if is_key_pressed(KeyCode::Enter) { self.state = GameState::MainMenu; }
            }
            GameState::Tutorial => {
                if is_key_pressed(KeyCode::Escape) {
                    self.state = GameState::MainMenu;
                }
                self.update_tutorial(dt);
            }
            GameState::Playing => self.update_playing(dt),
            GameState::Paused => {
                if is_key_pressed(KeyCode::C) || is_key_pressed(KeyCode::Escape) {
                    self.state = GameState::Playing;
                } else if is_key_pressed(KeyCode::R) {
                    self.score = 0;
                    self.level = 1;
                    self.lives = 3;
                    self.combo = 0;
                    self.total_goals = 0;
                    self.consecutive_goals = 0;
                    self.keeper_freeze_timer = 0.0;
                    self.state = GameState::Playing;
                    self.reset_round();
                } else if is_key_pressed(KeyCode::Q) {
                    std::process::exit(0);
                }
            }
        }
    }

    fn update_tutorial(&mut self, dt: f32) {
        match self.tutorial_step {
            1 => {
                self.message = "[TUTORIAL]: Aim with Mouse & Hold Click to Shoot! (ESC to Exit)".to_string();
                let (mx, my) = mouse_position();
                let dx = mx - self.ball.x;
                let dy = my - self.ball.y;
                let dist = (dx * dx + dy * dy).sqrt().max(1.0);
                self.ball.angle_offset = (dx / dist) * 300.0;

                if is_mouse_button_down(MouseButton::Left) {
                    if self.ball.power < self.ball.max_power { self.ball.power += 1000.0 * dt; }
                }
                if is_mouse_button_released(MouseButton::Left) && self.ball.power > 100.0 {
                    self.round_state = RoundState::Shot;
                    self.ball.speed_x = self.ball.angle_offset;
                    self.ball.speed_y = -self.ball.power;
                    self.tutorial_step = 2;
                }
            }
            2 => {
                self.message = "[TUTORIAL]: Good Job! Press ENTER to Return to Menu.".to_string();
                self.update_playing(dt);
                if is_key_pressed(KeyCode::Enter) {
                    self.state = GameState::MainMenu;
                }
            }
            _ => {}
        }
    }

    fn update_playing(&mut self, dt: f32) {
        let goal_x = screen_width() / 4.0;
        let goal_width = screen_width() / 2.0;
        let goal_y = 80.0;

        if is_key_pressed(KeyCode::Escape) {
            self.state = GameState::Paused;
            return;
        }

        self.level = if self.state == GameState::Tutorial {
            1
        } else if self.total_goals < 4 {
            1
        } else if self.total_goals < 8 {
            2
        } else {
            3
        };

        let diff_mult = 1.0 + (self.level as f32 - 1.0) * 0.25;
        let current_keeper_speed = self.keeper.speed * diff_mult;
        let current_obstacle_speed = self.obstacle.speed * diff_mult;

        if self.keeper_freeze_timer <= 0.0 {
            // رفع باگ دروازه‌بان: هوش مصنوعی از مرحله ۲ به بعد فعال می‌شود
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
            } else if self.round_state == RoundState::Aiming || self.level < 2 {
                self.keeper.x += current_keeper_speed * dt * self.keeper_direction;
                self.keeper.y = self.keeper.base_y;
            }

            let min_limit = goal_x + 10.0;
            let max_limit = goal_x + goal_width - 10.0 - self.keeper.width;
            if self.keeper.x < min_limit { self.keeper.x = min_limit; self.keeper_direction = 1.0; }
            else if self.keeper.x > max_limit { self.keeper.x = max_limit; self.keeper_direction = -1.0; }
        }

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
                    if self.state != GameState::Tutorial { self.message = "Good Shot!".to_string(); }
                }
            }
            RoundState::Shot => {
                self.ball.x += self.ball.speed_x * dt;
                self.ball.y += self.ball.speed_y * dt;

                if let Some(ref p) = self.power_up {
                    if p.check_hit(&self.ball) {
                        match p.kind {
                            PowerUpKind::ExtraLife => { self.lives += 1; self.effects.spawn_explosion(self.ball.x, self.ball.y, 25, MAGENTA); }
                            PowerUpKind::FreezeKeeper => { self.keeper_freeze_timer = 5.0; self.effects.spawn_explosion(self.ball.x, self.ball.y, 25, SKYBLUE); }
                        }
                        self.power_up = None;
                    }
                }

                if self.level >= 2 && self.obstacle.check_hit(&self.ball) {
                    self.trigger_bounce("HIT OBSTACLE!", false);
                } else if self.keeper.check_hit(&self.ball) {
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

                if self.state != GameState::Tutorial {
                    self.message = "CLANG! Unlucky Post Hit!".to_string();
                    self.round_state = RoundState::Bouncing;
                    self.lives -= 1;
                    self.combo = 0;
                    self.consecutive_goals = 0;
                }
                self.reset_timer = 1.5;
                return true;
            }
        }
        false
    }

    fn trigger_bounce(&mut self, msg: &str, is_goal: bool) {
        if self.state != GameState::Tutorial { self.message = msg.to_string(); }

        if is_goal {
            self.round_state = RoundState::GoalScored;
            if self.state != GameState::Tutorial {
                self.total_goals += 1;
                self.consecutive_goals += 1;
                self.combo = self.consecutive_goals;

                let multiplier = if self.level >= 2 { self.combo.min(3) } else { 1 };
                let base_pts = if self.ball.ball_type == BallType::Golden { 2 } else { 1 };
                self.score += base_pts * multiplier;

                if self.score > self.high_score {
                    self.high_score = self.score;
                    SaveData { high_score: self.high_score }.save();
                }
            }

            let color = if self.ball.ball_type == BallType::Golden { YELLOW } else { WHITE };
            self.effects.spawn_explosion(self.ball.x, self.ball.y, 100, color);
            self.effects.shake(3.0, 0.2);
            self.ball.speed_y = 100.0;
            self.ball.speed_x = 0.0;
        } else {
            self.round_state = RoundState::Bouncing;
            if self.state != GameState::Tutorial {
                self.lives -= 1;
                self.combo = 0;
                self.consecutive_goals = 0;
            }
            self.effects.shake(8.0, 0.3);
            self.effects.spawn_explosion(self.ball.x, self.ball.y, 20, RED);
            self.ball.speed_y = -self.ball.speed_y * 0.4;
            self.ball.speed_x = (rand::gen_range(-1.0, 1.0)) * 200.0;
        }
        self.reset_timer = 1.5;
    }
}