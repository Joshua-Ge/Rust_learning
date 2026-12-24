use std::fs::File;
use std::io::Write;
use std::ops::AddAssign;

fn main() {
    let mut f = File::create("traj.csv").unwrap();
    let starting_position: Vec2 = Vec2 { x: 2.0, y: 3000.0 };
    let starting_velocity: Vec2 = Vec2 { x: 1.0, y: 2.0 };
    let acceleration: Vec2 = Vec2 { x: 0.0, y: -9.81 };
    let time: f64 = 30.0;
    writeln!(f, "t,x,y").unwrap();
    for t in FloatIterator::new(0.0, time, 0.1) {
        let end_pos: Vec2 = simulate(starting_position, starting_velocity, acceleration, t);
        if end_pos.y < 0.0 {
            break;
        }
        writeln!(f, "{:.3},{:.3},{:.3}", t, end_pos.x, end_pos.y).unwrap();
    }
}

#[derive(Clone, Copy)]
struct Vec2 {
    x: f64,
    y: f64,
}

impl Vec2 {
    fn new(x: f64, y: f64) -> Self {
        Vec2 { x, y }
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, other: Vec2) {
        self.x += other.x;
        self.y += other.y;
    }
}

struct FloatIterator {
    start: f64,
    end: f64,
    step: f64,
    index: usize,
}

impl FloatIterator {
    fn new(start: f64, end: f64, step: f64) -> Self {
        Self {
            start,
            end,
            step,
            index: 0,
        }
    }
}

impl Iterator for FloatIterator {
    type Item = f64;

    fn next(&mut self) -> Option<Self::Item> {
        let current = self.start + (self.index as f64) * self.step;

        // Use `<` for exclusive end, or `<=` for inclusive end
        if current < self.end {
            self.index += 1;
            Some(current)
        } else {
            None
        }
    }
}

fn simulate(pos0: Vec2, vel0: Vec2, accel: Vec2, time: f64) -> Vec2 {
    let time2: f64 = time * time;
    let y: f64 = 0.5 * accel.y * time2 + vel0.y * time + pos0.y;
    let x: f64 = 0.5 * accel.x * time2 + vel0.x * time + pos0.x;
    Vec2::new(x, y)
}
