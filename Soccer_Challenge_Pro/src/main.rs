mod types;
mod game;

use macroquad::prelude::*;
use game::GameEngine;
use types::{GameState, RoundState};

#[macroquad::main("Super Penalty Shootout Pro")]
async fn main() {
    let mut engine = GameEngine::new();

    loop {
        engine.update();
        clear_background(DARKGREEN);

        match engine.state {
            GameState::MainMenu => {
                draw_text("SUPER PENALTY SHOOTOUT PRO", screen_width()/2.0 - 230.0, screen_height()/2.0 - 50.0, 35.0, YELLOW);
                draw_text("Press ENTER to Start Match", screen_width()/2.0 - 150.0, screen_height()/2.0 + 30.0, 24.0, WHITE);
            }
            GameState::GameOver => {
                clear_background(RED);
                draw_text("MATCH OVER", screen_width()/2.0 - 110.0, screen_height()/2.0 - 50.0, 42.0, WHITE);
                draw_text(&format!("Final Score: {}", engine.score), screen_width()/2.0 - 80.0, screen_height()/2.0 + 10.0, 25.0, YELLOW);
                draw_text("Press ENTER to Try Again", screen_width()/2.0 - 140.0, screen_height()/2.0 + 60.0, 20.0, WHITE);
            }
            GameState::Playing => {
                let goal_x = screen_width() / 4.0;
                let goal_width = screen_width() / 2.0;
                let goal_y = 80.0;

                // رسم دروازه
                draw_rectangle(goal_x, goal_y, goal_width, 10.0, WHITE);
                draw_rectangle(goal_x, goal_y, 10.0, 110.0, WHITE);
                draw_rectangle(goal_x + goal_width - 10.0, goal_y, 10.0, 110.0, WHITE);

                // رسم دروازه‌بان
                draw_rectangle(engine.keeper.x, engine.keeper.y, engine.keeper.width, engine.keeper.height, BLUE);

                // رسم مانع
                if engine.level >= 2 {
                    draw_rectangle(engine.obstacle.x, engine.obstacle.y, engine.obstacle.width, engine.obstacle.height, RED);
                }

                // رسم توپ
                draw_circle(engine.ball.x, engine.ball.y, engine.ball.radius, WHITE);

                // راهنمای شوت و نوار قدرت
                if engine.round_state == RoundState::Aiming {
                    let preview_power = if engine.ball.power > 10.0 { engine.ball.power } else { engine.ball.max_power * 0.5 };
                    for i in 1..8 {
                        let t = i as f32 * 0.05;
                        let dot_x = engine.ball.x + engine.ball.angle_offset * t;
                        let dot_y = engine.ball.y - preview_power * t;
                        if dot_y > goal_y { draw_circle(dot_x, dot_y, 3.0, WHITE); }
                    }

                    draw_rectangle(engine.ball.x - 30.0, engine.ball.y - 35.0, 60.0, 6.0, GRAY);
                    let power_width = (engine.ball.power / engine.ball.max_power) * 60.0;
                    draw_rectangle(engine.ball.x - 30.0, engine.ball.y - 35.0, power_width, 6.0, ORANGE);
                }

                // نمایش وضعیت بازی (HUD)
                draw_text(&format!("Score: {}", engine.score), 20.0, 40.0, 28.0, WHITE);
                draw_text(&format!("Level: {}", engine.level), 20.0, 75.0, 28.0, YELLOW);
                draw_text(&format!("Lives: {}", engine.lives), 20.0, 110.0, 28.0, RED);
                draw_text(&engine.message, 20.0, screen_height() - 20.0, 22.0, LIGHTGRAY);
            }
        }
        next_frame().await;
    }
}