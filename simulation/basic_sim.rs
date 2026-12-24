use macroquad::prelude::*;

#[macroquad::main("BasicShapes")]
async fn main() {
    let scale: f32 = 20.0;

    let mut particle: Object = Object {
        x: (screen_width() / 2.0),
        y: (screen_height() / 2.0),
        dx: 0.0,
        dy: 0.0,
        d2dx: 0.0,
        d2dy: -9.81,
        radius: 1.0 * scale,
        colour: RED,
    };

    loop {
        clear_background(GREEN);

        particle.draw();

        particle.update();

        next_frame().await
    }
}

#[derive(Clone, Copy)]
struct Object {
    x: f32,
    y: f32,
    dx: f32,
    dy: f32,
    d2dx: f32,
    d2dy: f32,
    radius: f32,
    colour: Color,
}

impl Object {
    fn update(&mut self) {
        if (self.y + self.radius) >= screen_height() {
            self.dy = 0.0;
            self.d2dy = 0.0;
        }

        if (self.x + self.radius) >= screen_width() {
            self.dx = 0.0;
            self.d2dx = 0.0;
        }

        if (self.x - self.radius) <= 0.0 {
            self.dx = 0.0;
            self.d2dx = 0.0;
        }

        if (self.y - self.radius) <= 0.0 {
            self.dy = 0.0;
            self.d2dy = 0.0;
        }

        let dt = get_frame_time();
        self.dx += self.d2dx * dt;
        self.dy += self.d2dy * dt;

        self.x += self.dx * dt;
        self.y += self.dy * dt;
    }

    fn draw(&self) {
        draw_circle(self.x, self.y, self.radius, self.colour);
    }
}
