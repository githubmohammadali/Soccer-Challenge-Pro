use crate::types::Ball;

pub fn check_collision(ball: &Ball, rect_x: f32, rect_y: f32, rect_w: f32, rect_h: f32) -> bool {
    // محاسبه دقیق هم‌پوشانی لبه‌های دایره با مستطیل
    let closest_x = ball.x.clamp(rect_x, rect_x + rect_w);
    let closest_y = ball.y.clamp(rect_y, rect_y + rect_h);

    let distance_x = ball.x - closest_x;
    let distance_y = ball.y - closest_y;

    let distance_squared = (distance_x * distance_x) + (distance_y * distance_y);
    distance_squared < (ball.radius * ball.radius)
}