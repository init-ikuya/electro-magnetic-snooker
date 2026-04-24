use crate::ball::Ball;
use crate::pocket::Pocket;
use crate::constants::*;

pub fn apply_coulomb_forces(balls: &mut [Ball], dt: f64) {
    let n = balls.len();
    let mut forces = vec![(0.0f64, 0.0f64); n];

    for i in 0..n {
        if balls[i].pocketed { continue; }
        for j in (i + 1)..n {
            if balls[j].pocketed { continue; }
            let qi = balls[i].charge_value();
            let qj = balls[j].charge_value();
            if qi.abs() < 1e-9 || qj.abs() < 1e-9 { continue; }

            let dx = balls[j].x - balls[i].x;
            let dy = balls[j].y - balls[i].y;
            let dist_sq = dx * dx + dy * dy;
            let dist = dist_sq.sqrt().max(BALL_RADIUS);

            // F = k * q1 * q2 / r^2
            let force_mag = COULOMB_K * qi * qj / dist_sq.max(BALL_RADIUS * BALL_RADIUS);
            let fx = force_mag * dx / dist;
            let fy = force_mag * dy / dist;

            forces[i].0 -= fx;
            forces[i].1 -= fy;
            forces[j].0 += fx;
            forces[j].1 += fy;
        }
    }

    for (i, ball) in balls.iter_mut().enumerate() {
        if ball.pocketed { continue; }
        ball.vx += forces[i].0 * dt;
        ball.vy += forces[i].1 * dt;
    }
}

pub fn apply_spin(ball: &mut Ball, dt: f64) {
    let speed = ball.speed();

    // サイドスピン → 横方向の力 (カーブ)
    if speed > 1.0 && ball.spin.abs() > 0.001 {
        let nvx = ball.vx / speed;
        let nvy = ball.vy / speed;
        let lateral_force = ball.spin * SPIN_FORCE_FACTOR * speed;
        ball.vx += -nvy * lateral_force * dt;
        ball.vy += nvx * lateral_force * dt;
    }

    // トップ/バックスピン → 進行方向の力
    // topspin > 0: 表面が前に回ってる → 摩擦が前向きに作用 (押し球)
    // topspin < 0: 表面が逆回転 → 摩擦が後ろ向きに作用 (引き球/ブレーキ)
    if ball.topspin.abs() > 0.01 {
        let topspin_force = ball.topspin * 300.0; // 摩擦→回転の伝達力
        if speed > 1.0 {
            let nvx = ball.vx / speed;
            let nvy = ball.vy / speed;
            ball.vx += nvx * topspin_force * dt;
            ball.vy += nvy * topspin_force * dt;
            // スピンと並進速度が釣り合うとスピンが減る
            ball.topspin *= SPIN_DECAY;
        } else {
            // ほぼ停止状態でtopspinが残ってたら転がり出す
            // 最後の進行方向を使いたいが、速度0なので直前の向きを使う
            // topspin > 0 → 元の方向に進む、< 0 → 逆方向に進む
            // 停止後のバックスピンは方向情報が必要なので、速度が残ってる間に処理する
            ball.topspin *= 0.95;
        }
    }

    ball.spin *= SPIN_DECAY;
}

pub fn apply_friction(ball: &mut Ball, dt: f64) {
    let speed = ball.speed();
    if speed <= 0.0 { return; }

    let friction = if speed < FRICTION_THRESHOLD {
        STATIC_FRICTION
    } else {
        DYNAMIC_FRICTION
    };
    let decel = friction * 980.0 * dt;
    if decel >= speed {
        ball.vx = 0.0;
        ball.vy = 0.0;
    } else {
        let factor = 1.0 - decel / speed;
        ball.vx *= factor;
        ball.vy *= factor;
    }
}

pub fn apply_wall_collision(ball: &mut Ball) {
    let left = TABLE_X + ball.radius;
    let right = TABLE_X + TABLE_W - ball.radius;
    let top = TABLE_Y + ball.radius;
    let bottom = TABLE_Y + TABLE_H - ball.radius;

    if ball.x < left {
        ball.x = left;
        ball.vx = ball.vx.abs() * WALL_RESTITUTION;
        ball.vy += ball.spin * ball.speed() * 0.3;
        ball.spin *= 0.5;
    }
    if ball.x > right {
        ball.x = right;
        ball.vx = -ball.vx.abs() * WALL_RESTITUTION;
        ball.vy -= ball.spin * ball.speed() * 0.3;
        ball.spin *= 0.5;
    }
    if ball.y < top {
        ball.y = top;
        ball.vy = ball.vy.abs() * WALL_RESTITUTION;
        ball.vx -= ball.spin * ball.speed() * 0.3;
        ball.spin *= 0.5;
    }
    if ball.y > bottom {
        ball.y = bottom;
        ball.vy = -ball.vy.abs() * WALL_RESTITUTION;
        ball.vx += ball.spin * ball.speed() * 0.3;
        ball.spin *= 0.5;
    }
}

/// ボール同士の衝突処理。手玉が衝突した相手のIDリストを返す。
pub fn apply_ball_collisions(balls: &mut [Ball]) -> Vec<u32> {
    let n = balls.len();
    let mut cue_contacts = Vec::new();

    for i in 0..n {
        if balls[i].pocketed { continue; }
        for j in (i + 1)..n {
            if balls[j].pocketed { continue; }
            let dx = balls[j].x - balls[i].x;
            let dy = balls[j].y - balls[i].y;
            let dist = (dx * dx + dy * dy).sqrt();
            let min_dist = balls[i].radius + balls[j].radius;

            if dist < min_dist && dist > 0.0 {
                let nx = dx / dist;
                let ny = dy / dist;

                let overlap = min_dist - dist;
                balls[i].x -= nx * overlap * 0.5;
                balls[i].y -= ny * overlap * 0.5;
                balls[j].x += nx * overlap * 0.5;
                balls[j].y += ny * overlap * 0.5;

                let dvx = balls[i].vx - balls[j].vx;
                let dvy = balls[i].vy - balls[j].vy;
                let dv_normal = dvx * nx + dvy * ny;

                if dv_normal > 0.0 {
                    let impulse = dv_normal * RESTITUTION;
                    balls[i].vx -= impulse * nx;
                    balls[i].vy -= impulse * ny;
                    balls[j].vx += impulse * nx;
                    balls[j].vy += impulse * ny;

                    // サイドスピン伝達
                    let spin_transfer = balls[i].spin * 0.2;
                    balls[j].spin += spin_transfer;
                    balls[i].spin -= spin_transfer;

                    // トップスピン効果: 衝突後に手玉が走る/戻る
                    // topspin > 0 (押し球): 衝突法線方向に前進力
                    // topspin < 0 (引き球): 衝突法線の逆方向に後退力
                    for &idx in &[i, j] {
                        if balls[idx].topspin.abs() > 0.05 {
                            let ts = balls[idx].topspin;
                            let follow_speed = ts * 120.0;
                            // 衝突前の進行方向に沿って力を加える
                            // (法線方向 nx,ny は i→j なので、iにとっては逆)
                            let sign = if idx == i { -1.0 } else { 1.0 };
                            balls[idx].vx += sign * nx * follow_speed;
                            balls[idx].vy += sign * ny * follow_speed;
                            balls[idx].topspin *= 0.3; // 衝突で大部分消費
                        }
                    }

                    // 手玉との衝突を記録
                    if balls[i].is_cue {
                        cue_contacts.push(balls[j].id);
                    } else if balls[j].is_cue {
                        cue_contacts.push(balls[i].id);
                    }
                }
            }
        }
    }

    cue_contacts
}

pub fn check_pockets(balls: &mut [Ball], pockets: &[Pocket]) -> (bool, u32) {
    let mut cue_pocketed = false;
    let mut score_gained = 0;

    for ball in balls.iter_mut() {
        if ball.pocketed { continue; }
        for pocket in pockets {
            let dx = ball.x - pocket.x;
            let dy = ball.y - pocket.y;
            if (dx * dx + dy * dy).sqrt() < POCKET_RADIUS {
                ball.pocketed = true;
                ball.vx = 0.0;
                ball.vy = 0.0;
                ball.spin = 0.0;
                ball.topspin = 0.0;
                if ball.is_cue {
                    cue_pocketed = true;
                } else {
                    score_gained += 10;
                }
                break;
            }
        }
    }

    (cue_pocketed, score_gained)
}
