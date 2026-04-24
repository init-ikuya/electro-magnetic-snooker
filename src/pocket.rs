use crate::constants::*;

pub struct Pocket {
    pub x: f64,
    pub y: f64,
}

pub fn create_pockets() -> Vec<Pocket> {
    vec![
        Pocket { x: TABLE_X, y: TABLE_Y },
        Pocket { x: TABLE_X + TABLE_W / 2.0, y: TABLE_Y },
        Pocket { x: TABLE_X + TABLE_W, y: TABLE_Y },
        Pocket { x: TABLE_X, y: TABLE_Y + TABLE_H },
        Pocket { x: TABLE_X + TABLE_W / 2.0, y: TABLE_Y + TABLE_H },
        Pocket { x: TABLE_X + TABLE_W, y: TABLE_Y + TABLE_H },
    ]
}
