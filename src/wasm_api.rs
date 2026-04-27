use wasm_bindgen::prelude::*;
use crate::ball::Charge;
use crate::constants::*;
use crate::game::{Game, GamePhase};

#[wasm_bindgen]
impl Game {
    // ── 描画用ゲッタ ──────────────────────────────────
    pub fn ball_count(&self) -> usize { self.balls.len() }
    pub fn ball_x(&self, i: usize) -> f64 { self.balls[i].x }
    pub fn ball_y(&self, i: usize) -> f64 { self.balls[i].y }
    pub fn ball_r(&self, i: usize) -> f64 { self.balls[i].radius }
    pub fn ball_color_r(&self, i: usize) -> u8 { self.balls[i].color_r }
    pub fn ball_color_g(&self, i: usize) -> u8 { self.balls[i].color_g }
    pub fn ball_color_b(&self, i: usize) -> u8 { self.balls[i].color_b }
    pub fn ball_pocketed(&self, i: usize) -> bool { self.balls[i].pocketed }
    pub fn ball_is_cue(&self, i: usize) -> bool { self.balls[i].is_cue }
    pub fn ball_charge(&self, i: usize) -> Charge { self.balls[i].charge }
    pub fn ball_charge_magnitude(&self, i: usize) -> f64 { self.balls[i].charge_magnitude }
    pub fn ball_spin(&self, i: usize) -> f64 { self.balls[i].spin }
    pub fn ball_id(&self, i: usize) -> u32 { self.balls[i].id }

    pub fn ball_is_stripe(&self, i: usize) -> bool {
        self.balls[i].id == 9 // ナインボールでは9番だけ縞
    }

    pub fn get_phase(&self) -> GamePhase { self.phase }
    pub fn get_message(&self) -> String { self.message.clone() }
    pub fn get_current_player(&self) -> u8 { self.current_player }
    pub fn get_player1_score(&self) -> u32 { self.player1_score }
    pub fn get_player2_score(&self) -> u32 { self.player2_score }
    pub fn get_player1_fouls(&self) -> u8 { self.player1_fouls }
    pub fn get_player2_fouls(&self) -> u8 { self.player2_fouls }
    pub fn get_winner(&self) -> u8 { self.winner }
    pub fn get_push_out_available(&self) -> bool { self.push_out_available }

    pub fn is_mouse_down(&self) -> bool { self.mouse_down }
    pub fn drag_sx(&self) -> f64 { self.drag_start_x }
    pub fn drag_sy(&self) -> f64 { self.drag_start_y }
    pub fn aim_x(&self) -> f64 { self.aim_x }
    pub fn aim_y(&self) -> f64 { self.aim_y }

    pub fn table_x(&self) -> f64 { TABLE_X }
    pub fn table_y(&self) -> f64 { TABLE_Y }
    pub fn table_w(&self) -> f64 { TABLE_W }
    pub fn table_h(&self) -> f64 { TABLE_H }
    pub fn pocket_count(&self) -> usize { self.pockets.len() }
    pub fn pocket_x(&self, i: usize) -> f64 { self.pockets[i].x }
    pub fn pocket_y(&self, i: usize) -> f64 { self.pockets[i].y }
    pub fn pocket_r(&self) -> f64 { POCKET_RADIUS }

    pub fn cue_charge_label(&self) -> String {
        if let Some(cue) = self.balls.iter().find(|b| b.is_cue && !b.pocketed) {
            match cue.charge {
                Charge::Positive => String::from("+"),
                Charge::Negative => String::from("\u{2212}"),
                Charge::Neutral => String::from("0"),
            }
        } else {
            String::from("?")
        }
    }
}
