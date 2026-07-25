mod types;
mod effects;
mod game;

use macroquad::prelude::*;
use game::GameEngine;
use types::{GameState, BallType, RoundState, PowerUpKind};

#[macroquad::main("Soccer Challenge Pro")]
async fn main() {
    let mut engine = GameEngine::new();

    loop {
        engine.update();

        let (cam_x, cam_y) = engine.effects.get_camera_offset();

        clear_background(DARKGREEN);

        let offset = vec2(cam_x, cam_y);

        match engine.state {
            GameState::MainMenu => {
                draw_text("Soccer Challenge Pro", screen_width()/2.0 - 170.0, screen_height()/2.0 - 50.0, 35.0, YELLOW);
                draw_text(&format!("HIGH SCORE: {}", engine.high_score), screen_width()/2.0 - 80.0, screen_height()/2.0 - 10.0, 24.0, GOLD);
                draw_text("Press ENTER to Start Match", screen_width()/2.0 - 150.0, screen_height()/2.0 + 30.0, 24.0, WHITE);
                draw_text("Press T for Tutorial", screen_width()/2.0 - 100.0, screen_height()/2.0 + 70.0, 20.0, SKYBLUE);
                draw_text("Press ESC to Exit", screen_width()/2.0 - 80.0, screen_height()/2.0 + 110.0, 18.0, RED);
            }
            GameState::Paused => {
                clear_background(Color::new(0.0, 0.0, 0.0, 1.0));

                draw_text(
                    "GAME PAUSED",
                    screen_width()/2.0 - 120.0,
                    screen_height()/2.0 - 80.0,
                    40.0,
                    YELLOW
                );

                draw_text(
                    "C / ESC - Continue",
                    screen_width()/2.0 - 120.0,
                    screen_height()/2.0 - 10.0,
                    30.0,
                    WHITE
                );

                draw_text(
                    "R - Restart Match",
                    screen_width()/2.0 - 110.0,
                    screen_height()/2.0 + 40.0,
                    30.0,
                    ORANGE
                );

                draw_text(
                    "Q - Exit Game",
                    screen_width()/2.0 - 90.0,
                    screen_height()/2.0 + 90.0,
                    30.0,
                    RED
                );
            }
            GameState::GameOver => {
                clear_background(RED);
                draw_text("MATCH OVER", screen_width()/2.0 - 110.0, screen_height()/2.0 - 50.0, 42.0, WHITE);
                draw_text(&format!("Final Score: {}", engine.score), screen_width()/2.0 - 80.0, screen_height()/2.0 + 10.0, 25.0, YELLOW);
                draw_text("Press ENTER to Try Again", screen_width()/2.0 - 140.0, screen_height()/2.0 + 60.0, 20.0, WHITE);
            }
            GameState::Playing | GameState::Tutorial => {
                let goal_x = screen_width() / 4.0;
                let goal_width = screen_width() / 2.0;
                let goal_y = 80.0;

                draw_rectangle(goal_x + offset.x, goal_y + offset.y, goal_width, 10.0, WHITE);
                draw_rectangle(goal_x + offset.x, goal_y + offset.y, 10.0, 110.0, WHITE);
                draw_rectangle(goal_x + goal_width - 10.0 + offset.x, goal_y + offset.y, 10.0, 110.0, WHITE);

                let keeper_color = if engine.keeper_freeze_timer > 0.0 { SKYBLUE } else { BLUE };
                draw_rectangle(engine.keeper.x + offset.x, engine.keeper.y + offset.y, engine.keeper.width, engine.keeper.height, keeper_color);

                if engine.level >= 2 {
                    draw_rectangle(engine.obstacle.x + offset.x, engine.obstacle.y + offset.y, engine.obstacle.width, engine.obstacle.height, RED);
                }

                if let Some(ref p) = engine.power_up {
                    let px = p.x + offset.x + p.width / 2.0;
                    let py = p.y + offset.y + p.height / 2.0;

                    if p.kind == PowerUpKind::ExtraLife {
                        draw_circle(px - 5.0, py - 3.0, 7.0, MAGENTA);
                        draw_circle(px + 5.0, py - 3.0, 7.0, MAGENTA);
                        draw_triangle(
                            vec2(px - 12.0, py - 1.0),
                            vec2(px + 12.0, py - 1.0),
                            vec2(px, py + 12.0),
                            MAGENTA,
                        );
                    } else {
                        draw_poly(px, py, 5, 12.0, 0.0, SKYBLUE);
                    }
                }

                let ball_color = if engine.ball.ball_type == BallType::Golden { YELLOW } else { WHITE };
                draw_circle(engine.ball.x + offset.x, engine.ball.y + offset.y, engine.ball.radius, ball_color);

                engine.effects.draw();

                if engine.round_state == RoundState::Aiming {
                    let preview_power = if engine.ball.power > 10.0 { engine.ball.power } else { engine.ball.max_power * 0.5 };
                    for i in 1..8 {
                        let t = i as f32 * 0.05;
                        let dot_x = engine.ball.x + engine.ball.angle_offset * t;
                        let dot_y = engine.ball.y - preview_power * t;
                        if dot_y > goal_y { draw_circle(dot_x + offset.x, dot_y + offset.y, 3.0, WHITE); }
                    }

                    draw_rectangle(engine.ball.x - 30.0 + offset.x, engine.ball.y - 35.0 + offset.y, 60.0, 6.0, GRAY);
                    let power_width = (engine.ball.power / engine.ball.max_power) * 60.0;
                    draw_rectangle(engine.ball.x - 30.0 + offset.x, engine.ball.y - 35.0 + offset.y, power_width, 6.0, ORANGE);
                }

                if engine.state == GameState::Playing {
                    draw_text(&format!("Score: {}", engine.score), 20.0, 40.0, 28.0, WHITE);
                    draw_text(&format!("Level: {}", engine.level), 20.0, 75.0, 28.0, YELLOW);
                    draw_text(&format!("Lives: {}", engine.lives), 20.0, 110.0, 28.0, RED);
                    if engine.level >= 2 && engine.combo > 1 {
                        draw_text(&format!("COMBO x{}!", engine.combo.min(3)), screen_width() - 140.0, 40.0, 28.0, ORANGE);
                    }
                }

                draw_text(&engine.message, 20.0, screen_height() - 20.0, 22.0, LIGHTGRAY);
            }
        }
        next_frame().await;
    }
}