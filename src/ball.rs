use wasm_bindgen::prelude::*;
use crate::constants::BALL_RADIUS;

#[wasm_bindgen]
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Charge {
    Positive,
    Negative,
    Neutral,
}

#[wasm_bindgen]
#[derive(Clone, Debug)]
pub struct Ball {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub radius: f64,
    pub charge: Charge,
    pub charge_magnitude: f64,
    pub pocketed: bool,
    pub is_cue: bool,
    pub spin: f64,      // サイドスピン (左右カーブ)
    pub topspin: f64,    // トップ/バックスピン (+:押し球, -:引き球)
    pub(crate) color_r: u8,
    pub(crate) color_g: u8,
    pub(crate) color_b: u8,
    pub id: u32,
}

impl Ball {
    pub fn new(
        id: u32, x: f64, y: f64,
        charge: Charge, charge_mag: f64,
        r: u8, g: u8, b: u8,
        is_cue: bool,
    ) -> Self {
        Ball {
            x, y, vx: 0.0, vy: 0.0,
            radius: BALL_RADIUS,
            charge,
            charge_magnitude: charge_mag,
            pocketed: false,
            is_cue,
            spin: 0.0,
            topspin: 0.0,
            color_r: r, color_g: g, color_b: b,
            id,
        }
    }

    pub fn speed(&self) -> f64 {
        (self.vx * self.vx + self.vy * self.vy).sqrt()
    }

    pub fn charge_value(&self) -> f64 {
        match self.charge {
            Charge::Positive => self.charge_magnitude,
            Charge::Negative => -self.charge_magnitude,
            Charge::Neutral => 0.0,
        }
    }
}
