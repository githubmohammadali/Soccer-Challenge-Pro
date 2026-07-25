use macroquad::prelude::*;

pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub max_life: f32,
    pub color: Color,
}

pub struct EffectManager {
    particles: Vec<Particle>,
    shake_duration: f32,
    shake_intensity: f32,
}

impl EffectManager {
    pub fn new() -> Self {
        Self {
            particles: Vec::new(),
            shake_duration: 0.0,
            shake_intensity: 0.0,
        }
    }

    pub fn shake(&mut self, intensity: f32, duration: f32) {
        self.shake_intensity = intensity;
        self.shake_duration = duration;
    }

    pub fn spawn_explosion(&mut self, x: f32, y: f32, count: i32, color: Color) {
        for _ in 0..count {
            let angle = rand::gen_range(0.0, std::f32::consts::PI * 2.0);
            let speed = rand::gen_range(50.0, 300.0);
            self.particles.push(Particle {
                x,
                y,
                vx: angle.cos() * speed,
                vy: angle.sin() * speed,
                life: 1.0,
                max_life: 1.0,
                color,
            });
        }
    }

    pub fn update(&mut self, dt: f32) {
        if self.shake_duration > 0.0 {
            self.shake_duration -= dt;
        }

        for p in &mut self.particles {
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.life -= dt;
        }
        self.particles.retain(|p| p.life > 0.0);
    }

    pub fn draw(&self) {
        for p in &self.particles {
            let alpha = p.life / p.max_life;
            let mut c = p.color;
            c.a = alpha;
            draw_circle(p.x, p.y, 3.0, c);
        }
    }

    pub fn get_camera_offset(&self) -> (f32, f32) {
        if self.shake_duration > 0.0 {
            (
                rand::gen_range(-self.shake_intensity, self.shake_intensity),
                rand::gen_range(-self.shake_intensity, self.shake_intensity),
            )
        } else {
            (0.0, 0.0)
        }
    }
}