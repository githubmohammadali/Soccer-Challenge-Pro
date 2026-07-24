mod types;
mod game;

use macroquad::prelude::*;
use types::{GameState, BallType, Ball, Goalkeeper, Obstacle};
use game::check_collision;

#[macroquad::main("Super Penalty Shootout Pro")]
async fn main() {
    let mut state = GameState::MainMenu;

    let mut ball = Ball {
        x: 0.0,
        y: 0.0,
        radius: 14.0,
        speed_x: 0.0,
        speed_y: 0.0,
        is_shot: false,
        ball_type: BallType::Normal,
        power: 0.0,
        max_power: 15.0,
        angle_offset: 0.0,
    };

    let mut keeper = Goalkeeper {
        x: 0.0,
        y: 90.0,
        width: 80.0,
        height: 20.0,
        speed_x: 4.0,
    };

    let mut obstacle = Obstacle {
        x: 0.0,
        y: 0.0,
        width: 80.0,
        height: 15.0,
        speed_x: 3.0,
    };

    let mut score = 0;
    let mut level = 1;
    let mut message = String::from("Move Mouse to Aim | Hold Left Click to Charge Power");
    let mut is_initialized = false;

    loop {
        let goal_x = screen_width() / 4.0;
        let goal_width = screen_width() / 2.0;
        let goal_y = 80.0;
        let thickness = 10.0;

        if !is_initialized && screen_width() > 0.0 {
            ball.x = screen_width() / 2.0;
            ball.y = screen_height() - 60.0;
            keeper.x = goal_x + (goal_width / 2.0) - (keeper.width / 2.0);
            obstacle.x = goal_x + (goal_width / 2.0) - (obstacle.width / 2.0);
            obstacle.y = screen_height() / 2.0;
            is_initialized = true;
        }

        match state {
            GameState::MainMenu => {
                clear_background(DARKGRAY);
                draw_text("SUPER PENALTY SHOOTOUT PRO", screen_width() / 2.0 - 230.0, screen_height() / 2.0 - 50.0, 35.0, YELLOW);
                draw_text("Press ENTER to Start Match", screen_width() / 2.0 - 150.0, screen_height() / 2.0 + 20.0, 24.0, WHITE);

                if is_key_pressed(KeyCode::Enter) {
                    state = GameState::Playing;
                    score = 0;
                    level = 1;
                    keeper.speed_x = 4.0;
                    obstacle.speed_x = 3.0;
                    ball.ball_type = BallType::Normal;
                    ball.is_shot = false;
                    ball.power = 0.0;
                    ball.angle_offset = 0.0;
                    ball.x = screen_width() / 2.0;
                    ball.y = screen_height() - 60.0;
                    keeper.x = goal_x + (goal_width / 2.0) - (keeper.width / 2.0);
                    obstacle.x = goal_x + (goal_width / 2.0) - (obstacle.width / 2.0);
                }
            }

            GameState::Playing => {
                clear_background(DARKGREEN);

                draw_rectangle(goal_x, goal_y, goal_width, thickness, WHITE);
                draw_rectangle(goal_x, goal_y, thickness, 110.0, WHITE);
                draw_rectangle(goal_x + goal_width - thickness, goal_y, thickness, 110.0, WHITE);

                if is_initialized {
                    if score >= 3 && level == 1 {
                        level = 2;
                        keeper.speed_x = if keeper.speed_x.is_sign_positive() { 5.5 } else { -5.5 };
                    }
                }
                ball.ball_type = if score >= 5 { BallType::Golden } else { BallType::Normal };

                if ball.is_shot && ball.y > keeper.y && ball.speed_y.abs() > 0.5 {
                    if keeper.x + (keeper.width / 2.0) < ball.x {
                        keeper.x += keeper.speed_x.abs() * 0.75;
                    } else {
                        keeper.x -= keeper.speed_x.abs() * 0.75;
                    }
                } else {
                    keeper.x += keeper.speed_x;
                }

                if keeper.x < goal_x + thickness {
                    keeper.x = goal_x + thickness;
                    keeper.speed_x = keeper.speed_x.abs();
                } else if keeper.x + keeper.width > goal_x + goal_width - thickness {
                    keeper.x = goal_x + goal_width - thickness - keeper.width;
                    keeper.speed_x = -keeper.speed_x.abs();
                }

                if level == 2 {
                    obstacle.x += obstacle.speed_x;
                    if obstacle.x < goal_x || obstacle.x + obstacle.width > goal_x + goal_width {
                        obstacle.speed_x *= -1.0;
                    }
                    draw_rectangle(obstacle.x, obstacle.y, obstacle.width, obstacle.height, RED);
                }

                if !ball.is_shot {
                    let (mouse_x, mouse_y) = mouse_position();

                    let dx = mouse_x - ball.x;
                    let dy = mouse_y - ball.y;
                    let distance = (dx * dx + dy * dy).sqrt().max(1.0);

                    ball.angle_offset = (dx / distance) * 5.0;

                    for i in 1..8 {
                        let t = i as f32 / 8.0;
                        let dot_x = ball.x + dx * t;
                        let dot_y = ball.y + dy * t;
                        if dot_y > goal_y {
                            draw_circle(dot_x, dot_y, 3.0, WHITE);
                        }
                    }

                    if is_mouse_button_down(MouseButton::Left) {
                        if ball.power < ball.max_power {
                            ball.power += 0.25;
                        }
                        message = String::from("Charging Kick Power...");
                    }

                    if is_mouse_button_released(MouseButton::Left) && ball.power > 0.5 {
                        ball.is_shot = true;
                        ball.speed_x = ball.angle_offset;
                        ball.speed_y = -ball.power;
                        message = String::from("BALL IS IN THE AIR!");
                    }

                    draw_rectangle(ball.x - 30.0, ball.y - 35.0, 60.0, 6.0, GRAY);
                    let current_power_width = (ball.power / ball.max_power) * 60.0;
                    draw_rectangle(ball.x - 30.0, ball.y - 35.0, current_power_width, 6.0, ORANGE);
                }

                if ball.is_shot {
                    ball.y += ball.speed_y;
                    ball.x += ball.speed_x;

                    if level == 2 && check_collision(&ball, obstacle.x, obstacle.y, obstacle.width, obstacle.height) {
                        state = GameState::GameOver;
                    }

                    if check_collision(&ball, keeper.x, keeper.y, keeper.width, keeper.height) {
                        state = GameState::GameOver;
                    }
                    else if ball.y <= goal_y + thickness {
                        if ball.x > goal_x + thickness && ball.x < goal_x + goal_width - thickness {
                            if ball.ball_type == BallType::Golden { score += 2; } else { score += 1; }
                            message = String::from("GOAL!");
                        } else {
                            state = GameState::GameOver;
                        }

                        ball.y = screen_height() - 60.0;
                        ball.x = screen_width() / 2.0;
                        ball.is_shot = false;
                        ball.power = 0.0;
                        ball.angle_offset = 0.0;
                    }
                }

                draw_rectangle(keeper.x, keeper.y, keeper.width, keeper.height, BLUE);
                let ball_color = if ball.ball_type == BallType::Golden { YELLOW } else { WHITE };
                draw_circle(ball.x, ball.y, ball.radius, ball_color);

                draw_text(&format!("Score: {}", score), 20.0, 40.0, 28.0, WHITE);
                draw_text(&format!("Level: {}", level), 20.0, 75.0, 28.0, YELLOW);
                draw_text(&message, 20.0, screen_height() - 20.0, 18.0, LIGHTGRAY);
            }

            GameState::GameOver => {
                clear_background(RED);
                draw_text("MATCH OVER", screen_width() / 2.0 - 110.0, screen_height() / 2.0 - 50.0, 42.0, WHITE);
                draw_text(&format!("Final Score: {}", score), screen_width() /2.0 - 80.0, screen_height() / 2.0 + 10.0, 25.0, YELLOW);
                draw_text("Press ENTER to Try Again", screen_width() / 2.0 - 140.0, screen_height() / 2.0 + 60.0, 20.0, WHITE);

                if is_key_pressed(KeyCode::Enter) {
                    state = GameState::Playing;
                    score = 0;
                    level = 1;
                    ball.y = screen_height() - 60.0;
                    ball.x = screen_width() / 2.0;
                    ball.is_shot = false;
                    ball.power = 0.0;
                    ball.angle_offset = 0.0;
                    ball.ball_type = BallType::Normal;
                    keeper.speed_x = 4.0;
                    obstacle.speed_x = 3.0;
                    keeper.x = goal_x + (goal_width / 2.0) - (keeper.width / 2.0);
                    obstacle.x = goal_x + (goal_width / 2.0) - (obstacle.width / 2.0);
                }
            }
        }
        next_frame().await;
    }
}