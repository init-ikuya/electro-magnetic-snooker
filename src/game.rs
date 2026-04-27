use wasm_bindgen::prelude::*;
use crate::ball::{Ball, Charge};
use crate::constants::*;
use crate::physics;
use crate::pocket::{Pocket, create_pockets};

#[wasm_bindgen]
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum GamePhase {
    WaitingToStart,
    Setup,
    Aiming,
    Rolling,
    PlacingCue,
    PushOutChoice, // プッシュアウト後の選択待ち
    GameOver,
}

#[wasm_bindgen]
pub struct Game {
    pub(crate) balls: Vec<Ball>,
    pub(crate) pockets: Vec<Pocket>,
    pub(crate) phase: GamePhase,
    pub(crate) aim_x: f64,
    pub(crate) aim_y: f64,
    pub(crate) mouse_down: bool,
    pub(crate) drag_start_x: f64,
    pub(crate) drag_start_y: f64,
    pub(crate) message: String,
    pub(crate) strike_x: f64,
    pub(crate) strike_y: f64,

    // ── ナインボールルール状態 ───────────��─────────────
    pub(crate) current_player: u8,
    pub(crate) pocketed_this_turn: Vec<u32>,
    pub(crate) first_contact: Option<u32>,
    pub(crate) lowest_at_shot: Option<u32>,
    pub(crate) cue_pocketed: bool,
    pub(crate) cushion_hit_after_contact: bool,
    pub(crate) balls_reached_cushion: Vec<u32>,
    pub(crate) is_break_shot: bool,
    pub(crate) is_push_out: bool,
    pub(crate) push_out_available: bool,
    pub(crate) winner: u8,
    pub(crate) player1_score: u32,
    pub(crate) player2_score: u32,
    pub(crate) player1_fouls: u8,
    pub(crate) player2_fouls: u8,

    // ── セットアップアニメ ─────────────────────────────
    pub(crate) target_positions: Vec<(f64, f64)>,
    pub(crate) setup_progress: f64,
}

#[wasm_bindgen]
impl Game {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Game {
        let mut balls = Self::create_initial_balls();

        let target_positions: Vec<(f64, f64)> = balls.iter().map(|b| (b.x, b.y)).collect();
        for ball in &mut balls {
            ball.x = TABLE_X + js_sys::Math::random() * TABLE_W;
            ball.y = TABLE_Y - 60.0 - js_sys::Math::random() * 100.0;
        }

        Game {
            balls,
            pockets: create_pockets(),
            phase: GamePhase::WaitingToStart,
            aim_x: 0.0,
            aim_y: 0.0,
            mouse_down: false,
            drag_start_x: 0.0,
            drag_start_y: 0.0,
            message: String::new(),
            strike_x: 0.0,
            strike_y: 0.0,
            current_player: 1,
            pocketed_this_turn: Vec::new(),
            first_contact: None,
            lowest_at_shot: None,
            cue_pocketed: false,
            cushion_hit_after_contact: false,
            balls_reached_cushion: Vec::new(),
            is_break_shot: true,
            is_push_out: false,
            push_out_available: false,
            winner: 0,
            player1_score: 0,
            player2_score: 0,
            player1_fouls: 0,
            player2_fouls: 0,
            target_positions,
            setup_progress: 0.0,
        }
    }

    fn create_initial_balls() -> Vec<Ball> {
        let mut balls = Vec::new();
        let cx = TABLE_X + TABLE_W * 0.25;
        let cy = TABLE_Y + TABLE_H / 2.0;

        // 手玉
        let (cue_charge, cue_r, cue_g, cue_b) = if js_sys::Math::random() < 0.5 {
            (Charge::Positive, 255, 200, 200)
        } else {
            (Charge::Negative, 200, 200, 255)
        };
        balls.push(Ball::new(0, cx, cy, cue_charge, 1.0, cue_r, cue_g, cue_b, true));

        // ナインボール: ダイヤ型ラック
        //     1
        //    2 3
        //   4 9 5
        //    6 7
        //     8
        let rack_order: [u32; 9] = [1, 2, 3, 4, 9, 5, 6, 7, 8];
        let rack_x = TABLE_X + TABLE_W * 0.7;
        let rack_y = TABLE_Y + TABLE_H / 2.0;
        let spacing = BALL_RADIUS * 2.2;

        let ball_colors: [(u8,u8,u8); 9] = [
            (230, 200, 30),  // 1: 黄
            (30, 60, 200),   // 2: 青
            (220, 40, 30),   // 3: 赤
            (100, 20, 140),  // 4: 紫
            (230, 120, 30),  // 5: オレンジ
            (20, 120, 50),   // 6: 緑
            (140, 30, 30),   // 7: えび茶
            (30, 30, 30),    // 8: 黒
            (230, 200, 30),  // 9: 黄縞
        ];

        // ダイヤ型配置の行定義: (row_x_offset, [y_offsets])
        let diamond: [(f64, &[f64]); 5] = [
            (0.0, &[0.0]),           // row 0: 1球
            (1.0, &[-0.5, 0.5]),     // row 1: 2球
            (2.0, &[-1.0, 0.0, 1.0]),// row 2: 3球 (9番は中央)
            (3.0, &[-0.5, 0.5]),     // row 3: 2球
            (4.0, &[0.0]),           // row 4: 1球
        ];

        let mut idx = 0;
        for (row_off, y_offs) in &diamond {
            for &y_off in *y_offs {
                let x = rack_x + row_off * spacing * 0.866;
                let y = rack_y + y_off * spacing;
                let ball_id = rack_order[idx];
                idx += 1;

                let (r, g, b) = ball_colors[(ball_id - 1) as usize];

                let (charge, mag) = if js_sys::Math::random() < 0.5 {
                    (Charge::Positive, 1.0)
                } else {
                    (Charge::Negative, 1.0)
                };

                balls.push(Ball::new(ball_id, x, y, charge, mag, r, g, b, false));
            }
        }

        balls
    }

    pub fn start_setup(&mut self) {
        if self.phase == GamePhase::WaitingToStart {
            self.phase = GamePhase::Setup;
            self.setup_progress = 0.0;
        }
    }

    // ── つく位置 ───────────────────────────────────────
    pub fn set_strike_point(&mut self, x: f64, y: f64) {
        let len = (x * x + y * y).sqrt();
        if len > 1.0 {
            self.strike_x = x / len;
            self.strike_y = y / len;
        } else {
            self.strike_x = x;
            self.strike_y = y;
        }
    }

    pub fn get_strike_x(&self) -> f64 { self.strike_x }
    pub fn get_strike_y(&self) -> f64 { self.strike_y }

    // ── 入力ハンドラ ───────────────────────────────────
    pub fn on_mouse_down(&mut self, x: f64, y: f64) {
        if self.phase == GamePhase::PlacingCue {
            self.place_cue_at(x, y);
            return;
        }
        if self.phase != GamePhase::Aiming { return; }
        if let Some(cue) = self.balls.iter().find(|b| b.is_cue && !b.pocketed) {
            let dx = x - cue.x;
            let dy = y - cue.y;
            if (dx * dx + dy * dy).sqrt() < cue.radius * 3.0 {
                self.mouse_down = true;
                self.drag_start_x = x;
                self.drag_start_y = y;
            }
        }
    }

    pub fn on_mouse_move(&mut self, x: f64, y: f64) {
        self.aim_x = x;
        self.aim_y = y;
    }

    pub fn on_mouse_up(&mut self, x: f64, y: f64) {
        if !self.mouse_down || self.phase != GamePhase::Aiming { return; }
        self.mouse_down = false;

        if let Some(cue) = self.balls.iter_mut().find(|b| b.is_cue && !b.pocketed) {
            let dx = self.drag_start_x - x;
            let dy = self.drag_start_y - y;
            let power = (dx * dx + dy * dy).sqrt().min(MAX_SHOT_POWER / 3.0) * 3.0;
            let angle = dy.atan2(dx);
            cue.vx = power * angle.cos();
            cue.vy = power * angle.sin();

            let shot_nx = angle.cos();
            let shot_ny = angle.sin();
            let power_ratio = (power / MAX_SHOT_POWER).min(1.0);
            let lateral = -self.strike_x * shot_ny + self.strike_y * shot_nx;
            cue.spin = lateral * power_ratio;
            let forward = self.strike_x * shot_nx + self.strike_y * shot_ny;
            cue.topspin = -forward * power_ratio;

            if power > 10.0 {
                self.phase = GamePhase::Rolling;
                self.pocketed_this_turn.clear();
                self.first_contact = None;
                self.lowest_at_shot = self.lowest_ball_id();
                self.cue_pocketed = false;
                self.cushion_hit_after_contact = false;
                self.balls_reached_cushion.clear();
                self.is_push_out = self.push_out_available;
                self.push_out_available = false;
                self.message = if self.is_push_out {
                    String::from("Push out!")
                } else {
                    String::from("Rolling...")
                };
            }
        }
    }

    // ── プッシュ���ウト選択 ─────────────────────────────
    pub fn declare_push_out(&mut self) {
        if self.phase == GamePhase::Aiming && self.push_out_available {
            self.message = String::from("Push out declared! Shoot anywhere.");
        }
    }

    /// プッシ���アウト後: 相手がそのまま打つか、パスするか
    pub fn push_out_accept(&mut self) {
        if self.phase != GamePhase::PushOutChoice { return; }
        self.phase = GamePhase::Aiming;
        self.message = format!("Player {} plays the table.", self.current_player);
    }

    pub fn push_out_pass(&mut self) {
        if self.phase != GamePhase::PushOutChoice { return; }
        self.switch_turn();
        self.phase = GamePhase::Aiming;
        self.message = format!("Passed back. Player {}'s turn.", self.current_player);
    }

    // ── 手玉の電荷切り替え ─────────────────────────────
    pub fn cycle_cue_charge(&mut self) {
        if self.phase != GamePhase::Aiming { return; }
        if let Some(cue) = self.balls.iter_mut().find(|b| b.is_cue && !b.pocketed) {
            match cue.charge {
                Charge::Positive | Charge::Neutral => {
                    cue.charge = Charge::Negative;
                    cue.charge_magnitude = 1.0;
                    cue.color_r = 200; cue.color_g = 200; cue.color_b = 255;
                }
                Charge::Negative => {
                    cue.charge = Charge::Positive;
                    cue.charge_magnitude = 1.0;
                    cue.color_r = 255; cue.color_g = 200; cue.color_b = 200;
                }
            }
        }
    }

    // ── 物理シミュレーション ─���───────���─────────────────
    pub fn update(&mut self) {
        if self.phase == GamePhase::WaitingToStart
            || self.phase == GamePhase::GameOver
            || self.phase == GamePhase::PlacingCue
            || self.phase == GamePhase::PushOutChoice
        {
            return;
        }

        // Setup
        if self.phase == GamePhase::Setup {
            self.setup_progress += 0.02;
            for (i, ball) in self.balls.iter_mut().enumerate() {
                if i < self.target_positions.len() {
                    let (tx, ty) = self.target_positions[i];
                    ball.x += (tx - ball.x) * 0.08;
                    ball.y += (ty - ball.y) * 0.08;
                }
            }
            if self.setup_progress >= 1.0 {
                for (i, ball) in self.balls.iter_mut().enumerate() {
                    if i < self.target_positions.len() {
                        let (tx, ty) = self.target_positions[i];
                        ball.x = tx;
                        ball.y = ty;
                    }
                }
                self.phase = GamePhase::Aiming;
                self.message = String::from("Player 1: Break shot!");
            }
            return;
        }

        let prev_pocketed: Vec<bool> = self.balls.iter().map(|b| b.pocketed).collect();

        for _ in 0..SUB_STEPS {
            let dt = DT / SUB_STEPS as f64;

            physics::apply_coulomb_forces(&mut self.balls, dt);

            for ball in &mut self.balls {
                if ball.pocketed { continue; }
                physics::apply_spin(ball, dt);
                physics::apply_friction(ball, dt);
                ball.x += ball.vx * dt;
                ball.y += ball.vy * dt;
            }

            // 壁衝突 & クッションヒット追跡
            for ball in &mut self.balls {
                if ball.pocketed { continue; }
                let prev_x = ball.x;
                let prev_y = ball.y;
                physics::apply_wall_collision(ball);
                if self.phase == GamePhase::Rolling {
                    if (ball.x - prev_x).abs() > 0.01 || (ball.y - prev_y).abs() > 0.01 {
                        if self.first_contact.is_some() {
                            self.cushion_hit_after_contact = true;
                        }
                        if self.is_break_shot && !self.balls_reached_cushion.contains(&ball.id) {
                            self.balls_reached_cushion.push(ball.id);
                        }
                    }
                }
            }

            let cue_contacts = physics::apply_ball_collisions(&mut self.balls);

            if self.phase == GamePhase::Rolling && self.first_contact.is_none() {
                if let Some(&first) = cue_contacts.first() {
                    self.first_contact = Some(first);
                    if !self.is_break_shot && !self.is_push_out {
                        if let Some(low) = self.lowest_at_shot {
                            if first == low {
                                self.message = format!("Hit #{} - correct!", first);
                            } else {
                                self.message = format!(
                                    "Hit #{} - FOUL! Must hit #{} first!", first, low);
                            }
                        }
                    }
                }
            }

            let (cue_pocketed, _) = physics::check_pockets(&mut self.balls, &self.pockets);
            if cue_pocketed && !self.cue_pocketed {
                self.cue_pocketed = true;
                if self.phase == GamePhase::Rolling {
                    self.message = String::from("Scratch! Cue ball pocketed!");
                }
            }
        }

        // 新しくポケットされたボールを記録 + 即時メッセージ
        if self.phase == GamePhase::Rolling {
            for (i, ball) in self.balls.iter().enumerate() {
                if ball.pocketed && !prev_pocketed[i] && !ball.is_cue {
                    let id = ball.id;
                    self.pocketed_this_turn.push(id);
                    if id == 9 {
                        self.message = format!("9-ball pocketed!");
                    } else if !self.cue_pocketed {
                        self.message = format!("#{} pocketed! Player {} continues.", id, self.current_player);
                    }
                }
            }
        }

        if self.phase == GamePhase::Rolling {
            let all_stopped = self.balls.iter()
                .filter(|b| !b.pocketed)
                .all(|b| b.speed() < STOP_SPEED && b.spin.abs() < 0.01 && b.topspin.abs() < 0.01);

            if all_stopped {
                for ball in &mut self.balls {
                    if !ball.pocketed {
                        ball.vx = 0.0;
                        ball.vy = 0.0;
                        ball.spin = 0.0;
                        ball.topspin = 0.0;
                    }
                }
                self.resolve_turn();
            }
        }
    }

    pub fn reset(&mut self) {
        *self = Game::new();
    }
}

// ── テスト用ヘルパー ──────────────────────────────────
#[cfg(test)]
impl Game {
    pub fn from_test_state(balls: Vec<Ball>, pockets: Vec<crate::pocket::Pocket>) -> Self {
        Game {
            balls,
            pockets,
            phase: GamePhase::Aiming,
            aim_x: 0.0,
            aim_y: 0.0,
            mouse_down: false,
            drag_start_x: 0.0,
            drag_start_y: 0.0,
            message: String::new(),
            strike_x: 0.0,
            strike_y: 0.0,
            current_player: 1,
            pocketed_this_turn: Vec::new(),
            first_contact: None,
            lowest_at_shot: None,
            cue_pocketed: false,
            cushion_hit_after_contact: true,
            balls_reached_cushion: vec![0, 1, 2, 3, 4],
            is_break_shot: true,
            is_push_out: false,
            push_out_available: false,
            winner: 0,
            player1_score: 0,
            player2_score: 0,
            player1_fouls: 0,
            player2_fouls: 0,
            target_positions: Vec::new(),
            setup_progress: 1.0,
        }
    }

    pub fn test_lowest_ball_id(&self) -> Option<u32> {
        self.lowest_ball_id()
    }

    pub fn test_pocket_ball(&mut self, id: u32) {
        if let Some(ball) = self.balls.iter_mut().find(|b| b.id == id) {
            ball.pocketed = true;
        }
    }

    pub fn test_is_ball_pocketed(&self, id: u32) -> bool {
        self.balls.iter().find(|b| b.id == id).map_or(false, |b| b.pocketed)
    }

    pub fn test_set_break_done(&mut self) {
        self.is_break_shot = false;
    }

    pub fn test_set_cushion_count(&mut self, count: usize) {
        self.balls_reached_cushion.clear();
        for i in 0..count {
            self.balls_reached_cushion.push(i as u32);
        }
    }

    pub fn test_phase(&self) -> GamePhase {
        self.phase
    }

    pub fn test_current_player(&self) -> u8 {
        self.current_player
    }

    pub fn test_winner(&self) -> u8 {
        self.winner
    }

    pub fn test_simulate_shot(&mut self, first_contact: Option<u32>, pocketed_ids: &[u32]) {
        self.phase = GamePhase::Rolling;
        self.first_contact = first_contact;
        self.lowest_at_shot = self.lowest_ball_id();
        self.cue_pocketed = false;
        self.cushion_hit_after_contact = true;
        self.pocketed_this_turn.clear();

        for &id in pocketed_ids {
            self.test_pocket_ball(id);
            self.pocketed_this_turn.push(id);
        }

        self.resolve_turn();
    }

    pub fn test_simulate_shot_with_scratch(&mut self, first_contact: Option<u32>, pocketed_ids: &[u32]) {
        self.phase = GamePhase::Rolling;
        self.first_contact = first_contact;
        self.lowest_at_shot = self.lowest_ball_id();
        self.cue_pocketed = true;
        self.cushion_hit_after_contact = true;
        self.pocketed_this_turn.clear();

        for &id in pocketed_ids {
            self.test_pocket_ball(id);
            self.pocketed_this_turn.push(id);
        }

        self.resolve_turn();
    }
}
