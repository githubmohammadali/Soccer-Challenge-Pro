mod types;
mod effects;
mod game;

use macroquad::prelude::*;
use game::GameEngine;
use types::{GameState, RoundState};

#[macroquad::main("Super Penalty Shootout Pro")]
async fn main() {
    let mut engine = GameEngine::new();

    loop {
        engine.update();

        let (cam_x, cam_y) = engine.effects.get_camera_offset();

        clear_background(DARKGREEN);

        let offset = vec2(cam_x, cam_y);

        match engine.state {
            GameState::MainMenu => {
                draw_text("SUPER PENALTY SHOOTOUT PRO", screen_width()/2.0 - 230.0, screen_height()/2.0 - 60.0, 35.0, YELLOW);
                if engine.high_score > 0 {
                    draw_text(&format!("BEST RECORD: {}", engine.high_score), screen_width()/2.0 - 90.0, screen_height()/2.0 - 10.0, 24.0, GOLD);
                }
                draw_text("Press ENTER to Start Match", screen_width()/2.0 - 150.0, screen_height()/2.0 + 40.0, 24.0, WHITE);
            }
            GameState::GameOver => {
                clear_background(RED);
                draw_text("MATCH OVER", screen_width()/2.0 - 110.0, screen_height()/2.0 - 60.0, 42.0, WHITE);
                draw_text(&format!("Final Score: {}", engine.score), screen_width()/2.0 - 80.0, screen_height()/2.0, 25.0, YELLOW);
                draw_text(&format!("High Score: {}", engine.high_score), screen_width()/2.0 - 75.0, screen_height()/2.0 + 35.0, 22.0, GOLD);
                draw_text("Press ENTER to Try Again", screen_width()/2.0 - 140.0, screen_height()/2.0 + 80.0, 20.0, WHITE);
            }
            GameState::Playing => {
                let goal_x = screen_width() / 4.0;
                let goal_width = screen_width() / 2.0;
                let goal_y = 80.0;

                draw_rectangle(goal_x + offset.x, goal_y + offset.y, goal_width, 10.0, WHITE);
                draw_rectangle(goal_x + offset.x, goal_y + offset.y, 10.0, 110.0, WHITE);
                draw_rectangle(goal_x + goal_width - 10.0 + offset.x, goal_y + offset.y, 10.0, 110.0, WHITE);

                draw_rectangle(engine.keeper.x + offset.x, engine.keeper.y + offset.y, engine.keeper.width, engine.keeper.height, BLUE);

                if engine.level >= 2 {
                    draw_rectangle(engine.obstacle.x + offset.x, engine.obstacle.y + offset.y, engine.obstacle.width, engine.obstacle.height, RED);
                }

                draw_circle(engine.ball.x + offset.x, engine.ball.y + offset.y, engine.ball.radius, WHITE);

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

                draw_text(&format!("Score: {}", engine.score), 20.0, 40.0, 28.0, WHITE);
                draw_text(&format!("Best: {}", engine.high_score), 20.0, 75.0, 22.0, GOLD);

                if engine.combo > 1 {
                    draw_text(&format!("Combo: {}x", engine.combo), 20.0, 105.0, 24.0, ORANGE);
                    draw_text(&format!("Level: {}", engine.level), 20.0, 135.0, 28.0, YELLOW);
                    draw_text(&format!("Lives: {}", engine.lives), 20.0, 170.0, 28.0, RED);
                } else {
                    draw_text(&format!("Level: {}", engine.level), 20.0, 110.0, 28.0, YELLOW);
                    draw_text(&format!("Lives: {}", engine.lives), 20.0, 145.0, 28.0, RED);
                }

                draw_text(&engine.message, 20.0, screen_height() - 20.0, 22.0, LIGHTGRAY);
            }
        }
        next_frame().await;
    }
}