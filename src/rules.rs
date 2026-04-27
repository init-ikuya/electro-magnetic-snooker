use crate::ball::{Ball, Charge};
use crate::constants::*;
use crate::game::{Game, GamePhase};

fn is_nine_ball(id: u32) -> bool { id == 9 }

impl Game {
    pub(crate) fn lowest_ball_id(&self) -> Option<u32> {
        self.balls.iter()
            .filter(|b| !b.pocketed && !b.is_cue)
            .map(|b| b.id)
            .min()
    }

    pub(crate) fn current_fouls(&self) -> u8 {
        if self.current_player == 1 { self.player1_fouls } else { self.player2_fouls }
    }

    pub(crate) fn add_foul(&mut self) {
        if self.current_player == 1 {
            self.player1_fouls += 1;
        } else {
            self.player2_fouls += 1;
        }
    }

    pub(crate) fn reset_fouls(&mut self) {
        if self.current_player == 1 {
            self.player1_fouls = 0;
        } else {
            self.player2_fouls = 0;
        }
    }

    pub(crate) fn foul_and_give_free_ball(&mut self, reason: &str) {
        // ファウル時に9番が落ちていたらスポット (9番だけ特別扱い)
        if self.pocketed_this_turn.contains(&9) {
            self.respawn_nine();
        }

        self.add_foul();

        // 3ファウルチェック
        if self.current_fouls() >= 3 {
            let opponent = self.opponent();
            if opponent == 1 {
                self.player1_score += 1;
            } else {
                self.player2_score += 1;
            }
            self.reset_fouls();
            self.switch_turn();
            self.hide_cue_for_placement();
            self.phase = GamePhase::PlacingCue;
            self.message = format!(
                "3 FOULS! {} Player {} loses the rack. Player {}'s turn.",
                reason, self.opponent(), self.current_player);
            return;
        }

        self.switch_turn();
        self.reset_fouls(); // 相手のファウルカウントはリセット
        self.hide_cue_for_placement();
        self.phase = GamePhase::PlacingCue;
        self.message = format!("Foul! {} Player {} gets ball-in-hand.",
            reason, self.current_player);
    }

    pub(crate) fn hide_cue_for_placement(&mut self) {
        if let Some(cue) = self.balls.iter_mut().find(|b| b.is_cue) {
            cue.pocketed = true;
            cue.vx = 0.0;
            cue.vy = 0.0;
            cue.spin = 0.0;
            cue.topspin = 0.0;
            Self::randomize_cue_charge(cue);
        }
    }

    pub(crate) fn randomize_cue_charge(cue: &mut Ball) {
        #[cfg(not(test))]
        let positive = js_sys::Math::random() < 0.5;
        #[cfg(test)]
        let positive = true;

        if positive {
            cue.charge = Charge::Positive;
            cue.charge_magnitude = 1.0;
            cue.color_r = 255; cue.color_g = 200; cue.color_b = 200;
        } else {
            cue.charge = Charge::Negative;
            cue.charge_magnitude = 1.0;
            cue.color_r = 200; cue.color_g = 200; cue.color_b = 255;
        }
    }

    pub(crate) fn place_cue_at(&mut self, x: f64, y: f64) {
        let left = TABLE_X + BALL_RADIUS;
        let right = TABLE_X + TABLE_W - BALL_RADIUS;
        let top = TABLE_Y + BALL_RADIUS;
        let bottom = TABLE_Y + TABLE_H - BALL_RADIUS;
        let px = x.clamp(left, right);
        let py = y.clamp(top, bottom);

        let overlaps = self.balls.iter().any(|b| {
            if b.pocketed || b.is_cue { return false; }
            let dx = b.x - px;
            let dy = b.y - py;
            (dx * dx + dy * dy).sqrt() < BALL_RADIUS * 2.5
        });
        if overlaps {
            self.message = format!("Can't place there! Player {} click elsewhere.", self.current_player);
            return;
        }

        if let Some(cue) = self.balls.iter_mut().find(|b| b.is_cue) {
            cue.pocketed = false;
            cue.x = px;
            cue.y = py;
            cue.vx = 0.0;
            cue.vy = 0.0;
            cue.spin = 0.0;
            cue.topspin = 0.0;
        }
        self.phase = GamePhase::Aiming;
        self.message = format!("Player {}'s turn. Drag to shoot.", self.current_player);
    }

    pub(crate) fn resolve_turn(&mut self) {
        let pocketed = self.pocketed_this_turn.clone();
        let cue_foul = self.cue_pocketed;
        let first_contact = self.first_contact;

        // 9番が落ちたかチェック
        let nine_pocketed = pocketed.iter().any(|&id| is_nine_ball(id));

        // プッシュアウトの場合: ファウル判定なし
        if self.is_push_out {
            self.is_push_out = false;
            // 手玉スクラッチだけはファウル
            if cue_foul {
                self.foul_and_give_free_ball("Scratched on push out!");
                return;
            }
            // 9番が落ちたらスポット(戻す)
            if nine_pocketed {
                self.respawn_nine();
            }
            // 相手がプレーするかパスするか選択
            self.switch_turn();
            self.phase = GamePhase::PushOutChoice;
            self.message = format!(
                "Push out. Player {}: Accept (play) or Pass?", self.current_player);
            return;
        }

        // 9番ポケット (合法なら勝ち)
        if nine_pocketed {
            if cue_foul || (first_contact.is_some() && first_contact != self.lowest_at_shot) {
                // ファウルで9番落とした → foul_and_give_free_ball内で9番スポットされる
                self.foul_and_give_free_ball("Pocketed 9-ball on a foul!");
                return;
            }
            // 合法的に9番ポケット → 勝ち！
            self.winner = self.current_player;
            if self.current_player == 1 {
                self.player1_score += 1;
            } else {
                self.player2_score += 1;
            }
            self.phase = GamePhase::GameOver;
            self.message = format!("Player {} wins the rack!", self.current_player);
            return;
        }

        // 手玉スクラッチ
        if cue_foul {
            self.foul_and_give_free_ball("Scratched!");
            return;
        }

        // ファーストコンタクト判定 (ブレイクでも通常でも必須)
        let lowest = self.lowest_at_shot;
        match (first_contact, lowest) {
            (None, Some(low)) => {
                self.foul_and_give_free_ball(
                    &format!("No ball contacted. Must hit #{} first.", low));
                return;
            }
            (Some(contact), Some(low)) if contact != low => {
                self.foul_and_give_free_ball(
                    &format!("Hit #{} first, must hit #{} first.", contact, low));
                return;
            }
            _ => {}
        }

        // ブレイク固有: 1番に当たった後、4個以上のボールがクッションに到達しないとファウル
        if self.is_break_shot {
            let cushion_count = self.balls_reached_cushion.len();
            if pocketed.is_empty() && cushion_count < 4 {
                self.foul_and_give_free_ball(
                    &format!("Break foul! Only {} balls reached cushion (need 4).", cushion_count));
                return;
            }
        }

        // 通常ショット: ノークッションファウル
        if !self.is_break_shot {
            if first_contact.is_some() && !self.cushion_hit_after_contact && pocketed.is_empty() {
                self.foul_and_give_free_ball("No cushion after contact.");
                return;
            }
        }

        // ファウルなし → 連続ファウルリセット
        self.reset_fouls();

        // ブレイクショット後の処理
        if self.is_break_shot {
            self.is_break_shot = false;
            if pocketed.is_empty() {
                self.switch_turn();
                self.message = format!("No ball pocketed. Player {}'s turn.", self.current_player);
            } else {
                self.push_out_available = true;
                self.message = format!("Player {} continues. Push out available (P key).", self.current_player);
            }
            self.phase = GamePhase::Aiming;
            return;
        }

        // 通常ターン判定
        if !pocketed.is_empty() {
            self.message = format!("Nice! Player {} continues.", self.current_player);
        } else {
            self.switch_turn();
            self.message = format!("Player {}'s turn.", self.current_player);
        }

        self.phase = GamePhase::Aiming;
    }

    pub(crate) fn respawn_nine(&mut self) {
        // 9番をフットスポット(ラック先頭位置)に戻す
        let foot_x = TABLE_X + TABLE_W * 0.7;
        let foot_y = TABLE_Y + TABLE_H / 2.0;
        if let Some(nine) = self.balls.iter_mut().find(|b| b.id == 9) {
            nine.pocketed = false;
            nine.x = foot_x;
            nine.y = foot_y;
            nine.vx = 0.0;
            nine.vy = 0.0;
        }
    }

    pub(crate) fn opponent(&self) -> u8 {
        if self.current_player == 1 { 2 } else { 1 }
    }

    pub(crate) fn switch_turn(&mut self) {
        self.current_player = self.opponent();
    }

    pub(crate) fn respawn_cue(&mut self) {
        if let Some(cue) = self.balls.iter_mut().find(|b| b.is_cue) {
            cue.pocketed = false;
            cue.x = TABLE_X + TABLE_W * 0.25;
            cue.y = TABLE_Y + TABLE_H / 2.0;
            cue.vx = 0.0;
            cue.vy = 0.0;
            cue.spin = 0.0;
            cue.topspin = 0.0;
            Self::randomize_cue_charge(cue);
        }
    }
}
