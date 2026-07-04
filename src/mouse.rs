use enigo::{
    Button,
    Coordinate,
    Direction,
    Enigo,
    Mouse,
    Settings,
};

pub struct MouseController {
    enigo: Enigo,
}

impl MouseController {
    pub fn new() -> Self {
        let enigo = Enigo::new(&Settings::default())
            .expect("Failed to initialize Enigo");

        Self { enigo }
    }

    pub fn move_relative(&mut self, dx: f64, dy: f64) {
        let speed = 2.0;

        let x = (dx * speed) as i32;
        let y = (dy * speed) as i32;

        let _ = self
            .enigo
            .move_mouse(x, y, Coordinate::Rel);
    }

    pub fn left_click(&mut self) {
        let _ = self
            .enigo
            .button(Button::Left, Direction::Click);
    }

    pub fn right_click(&mut self) {
        let _ = self
            .enigo
            .button(Button::Right, Direction::Click);
    }
}