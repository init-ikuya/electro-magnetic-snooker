import { Charge, GamePhase } from './pkg/electro_magnetic_snooker.js';

let canvas, ctx, game;

export function initRenderer(canvasEl, gameRef) {
    canvas = canvasEl;
    ctx = canvas.getContext('2d');
    game = gameRef;
}

export function setGame(g) { game = g; }

// ── アナウンスシステム ───────────────────────────────
let announcements = [];

export function announce(text, { subtext = '', color = '#fff', duration = 90, big = false } = {}) {
    announcements.push({
        text, subtext, color, duration,
        timer: 0,
        big,
    });
}

function drawAnnouncements() {
    const cx = canvas.width / 2;
    const cy = canvas.height / 2;

    announcements = announcements.filter(a => {
        a.timer++;
        const t = a.timer / a.duration;
        if (t >= 1) return false;

        let alpha, scale;
        if (t < 0.15) {
            alpha = t / 0.15;
            scale = 0.8 + 0.2 * (t / 0.15);
        } else if (t < 0.75) {
            alpha = 1;
            scale = 1;
        } else {
            alpha = 1 - (t - 0.75) / 0.25;
            scale = 1 + 0.1 * ((t - 0.75) / 0.25);
        }

        const yOff = -20 * (1 - alpha);

        ctx.save();
        ctx.globalAlpha = alpha;
        ctx.translate(cx, cy + yOff);
        ctx.scale(scale, scale);

        const fontSize = a.big ? 42 : 28;
        ctx.font = `bold ${fontSize}px sans-serif`;
        const metrics = ctx.measureText(a.text);
        const pad = 20;
        const boxW = metrics.width + pad * 2;
        const boxH = fontSize + (a.subtext ? 24 : 0) + pad * 2;

        ctx.fillStyle = 'rgba(0,0,0,0.6)';
        ctx.beginPath();
        ctx.roundRect(-boxW/2, -boxH/2, boxW, boxH, 12);
        ctx.fill();

        ctx.fillStyle = a.color;
        ctx.textAlign = 'center';
        ctx.textBaseline = 'middle';
        ctx.fillText(a.text, 0, a.subtext ? -10 : 0);

        if (a.subtext) {
            ctx.font = `16px sans-serif`;
            ctx.fillStyle = 'rgba(255,255,255,0.7)';
            ctx.fillText(a.subtext, 0, fontSize / 2);
        }

        ctx.restore();
        return true;
    });
}

// ── Helpers ──────────────────────────────────────────
function findLowestBallId() {
    const n = game.ball_count();
    let lowest = 999;
    for (let i = 0; i < n; i++) {
        const id = game.ball_id(i);
        if (id === 0) continue;
        if (!game.ball_pocketed(i) && id < lowest) lowest = id;
    }
    return lowest < 999 ? lowest : -1;
}

// ── Table ────────────────────────────────────────────
function drawTable() {
    const tx = game.table_x(), ty = game.table_y();
    const tw = game.table_w(), th = game.table_h();

    ctx.fillStyle = '#5a3a1a';
    ctx.fillRect(tx - 18, ty - 18, tw + 36, th + 36);
    ctx.fillStyle = '#0d6b3a';
    ctx.fillRect(tx, ty, tw, th);

    for (let i = 0; i < game.pocket_count(); i++) {
        ctx.beginPath();
        ctx.arc(game.pocket_x(i), game.pocket_y(i), game.pocket_r(), 0, Math.PI * 2);
        ctx.fillStyle = '#111';
        ctx.fill();
    }
}

// ── Charge fields ────────────────────────────────────
function drawChargeFields(n) {
    for (let i = 0; i < n; i++) {
        if (game.ball_pocketed(i)) continue;
        const charge = game.ball_charge(i);
        if (charge === Charge.Neutral) continue;

        const bx = game.ball_x(i), by = game.ball_y(i);
        const mag = game.ball_charge_magnitude(i);
        const glowR = game.ball_r(i) + 55 * mag;
        const grad = ctx.createRadialGradient(bx, by, game.ball_r(i) * 0.8, bx, by, glowR);
        if (charge === Charge.Positive) {
            grad.addColorStop(0, 'rgba(255,80,80,0.30)');
            grad.addColorStop(0.5, 'rgba(255,60,60,0.12)');
            grad.addColorStop(1, 'rgba(255,50,50,0)');
        } else {
            grad.addColorStop(0, 'rgba(80,80,255,0.30)');
            grad.addColorStop(0.5, 'rgba(60,60,255,0.12)');
            grad.addColorStop(1, 'rgba(50,50,255,0)');
        }
        ctx.beginPath();
        ctx.arc(bx, by, glowR, 0, Math.PI * 2);
        ctx.fillStyle = grad;
        ctx.fill();
    }
}

// ── Force lines ──────────────────────────────────────
function drawForceLines(n) {
    for (let i = 0; i < n; i++) {
        if (game.ball_pocketed(i)) continue;
        const ci = game.ball_charge(i);
        if (ci === Charge.Neutral) continue;
        for (let j = i + 1; j < n; j++) {
            if (game.ball_pocketed(j)) continue;
            const cj = game.ball_charge(j);
            if (cj === Charge.Neutral) continue;
            const dx = game.ball_x(j) - game.ball_x(i);
            const dy = game.ball_y(j) - game.ball_y(i);
            const dist = Math.sqrt(dx * dx + dy * dy);
            if (dist < 120) {
                const alpha = Math.max(0, 0.3 * (1 - dist / 120));
                ctx.beginPath();
                ctx.moveTo(game.ball_x(i), game.ball_y(i));
                ctx.lineTo(game.ball_x(j), game.ball_y(j));
                ctx.strokeStyle = ci === cj
                    ? `rgba(255,255,100,${alpha})`
                    : `rgba(100,255,100,${alpha})`;
                ctx.lineWidth = 1.5;
                ctx.setLineDash([3, 4]);
                ctx.stroke();
                ctx.setLineDash([]);
            }
        }
    }
}

// ── Balls ────────────────────────────────────────────
function drawBalls(n) {
    const lowestId = findLowestBallId();

    for (let i = 0; i < n; i++) {
        if (game.ball_pocketed(i)) continue;
        const bx = game.ball_x(i), by = game.ball_y(i);
        const br = game.ball_r(i);
        const r = game.ball_color_r(i), g = game.ball_color_g(i), b = game.ball_color_b(i);
        const ballId = game.ball_id(i);
        const isStripe = game.ball_is_stripe(i);

        // Shadow
        ctx.beginPath();
        ctx.arc(bx + 2, by + 2, br, 0, Math.PI * 2);
        ctx.fillStyle = 'rgba(0,0,0,0.3)';
        ctx.fill();

        if (isStripe) {
            ctx.beginPath();
            ctx.arc(bx, by, br, 0, Math.PI * 2);
            ctx.fillStyle = '#f0f0f0';
            ctx.fill();
            ctx.save();
            ctx.beginPath();
            ctx.arc(bx, by, br, 0, Math.PI * 2);
            ctx.clip();
            ctx.fillStyle = `rgb(${r},${g},${b})`;
            ctx.fillRect(bx - br, by - br * 0.45, br * 2, br * 0.9);
            ctx.restore();
        } else {
            const ballGrad = ctx.createRadialGradient(bx - br * 0.3, by - br * 0.3, br * 0.1, bx, by, br);
            ballGrad.addColorStop(0, `rgba(${Math.min(255, r + 80)},${Math.min(255, g + 80)},${Math.min(255, b + 80)},1)`);
            ballGrad.addColorStop(1, `rgb(${r},${g},${b})`);
            ctx.beginPath();
            ctx.arc(bx, by, br, 0, Math.PI * 2);
            ctx.fillStyle = ballGrad;
            ctx.fill();
        }

        // Border
        const ch = game.ball_charge(i);
        if (ch === Charge.Positive) {
            ctx.strokeStyle = 'rgba(255,100,100,0.8)';
            ctx.lineWidth = 2;
        } else if (ch === Charge.Negative) {
            ctx.strokeStyle = 'rgba(100,100,255,0.8)';
            ctx.lineWidth = 2;
        } else {
            ctx.strokeStyle = 'rgba(255,255,255,0.3)';
            ctx.lineWidth = 1;
        }
        ctx.beginPath();
        ctx.arc(bx, by, br, 0, Math.PI * 2);
        ctx.stroke();

        // Number & charge
        if (ballId === 0) {
            if (ch !== Charge.Neutral) {
                ctx.fillStyle = '#333';
                ctx.font = 'bold 16px monospace';
                ctx.textAlign = 'center';
                ctx.textBaseline = 'middle';
                ctx.fillText(ch === Charge.Positive ? '+' : '\u2212', bx, by);
            }
        } else {
            ctx.beginPath();
            ctx.arc(bx, by, br * 0.45, 0, Math.PI * 2);
            ctx.fillStyle = '#fff';
            ctx.fill();

            ctx.fillStyle = '#111';
            ctx.font = `bold ${br > 14 ? 13 : 10}px sans-serif`;
            ctx.textAlign = 'center';
            ctx.textBaseline = 'middle';
            ctx.fillText(String(ballId), bx, by + 1);

            if (ch !== Charge.Neutral) {
                const bx2 = bx + br * 0.6;
                const by2 = by - br * 0.6;
                const badgeR = 7;
                ctx.beginPath();
                ctx.arc(bx2, by2, badgeR, 0, Math.PI * 2);
                ctx.fillStyle = ch === Charge.Positive ? '#ee3333' : '#3333ee';
                ctx.fill();
                ctx.strokeStyle = '#fff';
                ctx.lineWidth = 1.5;
                ctx.stroke();
                ctx.fillStyle = '#fff';
                ctx.font = 'bold 12px monospace';
                ctx.textAlign = 'center';
                ctx.textBaseline = 'middle';
                ctx.fillText(ch === Charge.Positive ? '+' : '\u2212', bx2, by2);
            }
        }

        // Spin indicator
        const spin = game.ball_spin(i);
        if (Math.abs(spin) > 0.02) {
            ctx.beginPath();
            const startA = spin > 0 ? -0.3 : Math.PI - 0.3;
            ctx.arc(bx, by, br + 3, startA, startA + Math.min(Math.abs(spin) * 4, 2.5));
            ctx.strokeStyle = 'rgba(255,255,0,0.6)';
            ctx.lineWidth = 2;
            ctx.stroke();
            const endA = startA + Math.min(Math.abs(spin) * 4, 2.5);
            ctx.beginPath();
            ctx.arc(bx + (br + 3) * Math.cos(endA), by + (br + 3) * Math.sin(endA), 2.5, 0, Math.PI * 2);
            ctx.fillStyle = 'rgba(255,255,0,0.6)';
            ctx.fill();
        }
    }

    // LOWマーカーを全ボールの上に描画
    for (let i = 0; i < n; i++) {
        if (game.ball_pocketed(i)) continue;
        const ballId = game.ball_id(i);
        if (ballId === lowestId) {
            const bx = game.ball_x(i), by = game.ball_y(i);
            const br = game.ball_r(i);
            ctx.beginPath();
            ctx.moveTo(bx, by - br - 14);
            ctx.lineTo(bx - 5, by - br - 22);
            ctx.lineTo(bx + 5, by - br - 22);
            ctx.closePath();
            ctx.fillStyle = '#ffdd44';
            ctx.fill();
            ctx.font = 'bold 10px sans-serif';
            ctx.textAlign = 'center';
            ctx.textBaseline = 'bottom';
            ctx.fillText('LOW', bx, by - br - 22);
            break;
        }
    }
}

// ── Aiming UI ────────────────────────────────────────
export function drawAiming(n, powerLabel) {
    if (!game.is_mouse_down() || game.get_phase() !== GamePhase.Aiming) {
        powerLabel.textContent = '';
        return;
    }

    const sx = game.drag_sx(), sy = game.drag_sy();
    let cueX = 0, cueY = 0;
    for (let i = 0; i < n; i++) {
        if (game.ball_is_cue(i) && !game.ball_pocketed(i)) {
            cueX = game.ball_x(i);
            cueY = game.ball_y(i);
            break;
        }
    }

    const tx = game.table_x(), ty = game.table_y(), tw = game.table_w();
    const dx = sx - game.aim_x(), dy = sy - game.aim_y();
    const len = Math.sqrt(dx * dx + dy * dy);

    if (len > 0) {
        const nx = dx / len, ny = dy / len;

        ctx.beginPath();
        ctx.moveTo(cueX, cueY);
        ctx.lineTo(cueX + nx * 100, cueY + ny * 100);
        ctx.strokeStyle = 'rgba(255,255,100,0.7)';
        ctx.lineWidth = 2;
        ctx.setLineDash([6, 4]);
        ctx.stroke();
        ctx.setLineDash([]);

        const backX = cueX - nx * (20 + len * 0.3);
        const backY = cueY - ny * (20 + len * 0.3);
        ctx.beginPath();
        ctx.moveTo(backX, backY);
        ctx.lineTo(backX - nx * 160, backY - ny * 160);
        ctx.strokeStyle = '#c8a96e';
        ctx.lineWidth = 4;
        ctx.lineCap = 'round';
        ctx.stroke();
        ctx.beginPath();
        ctx.arc(backX, backY, 3, 0, Math.PI * 2);
        ctx.fillStyle = '#4682b4';
        ctx.fill();
    }

    const power = Math.min(len * 3, 1200);
    const powerPct = power / 1200;
    ctx.fillStyle = `rgba(255, ${(255 * (1 - powerPct)) | 0}, 0, 0.8)`;
    ctx.fillRect(tx, ty - 14, tw * powerPct, 6);
    ctx.strokeStyle = '#555';
    ctx.lineWidth = 1;
    ctx.strokeRect(tx, ty - 14, tw, 6);
    powerLabel.textContent = `Power: ${(powerPct * 100) | 0}%`;
}

// ── Main draw ────────────────────────────────────────
export function draw(powerLabel) {
    const W = canvas.width, H = canvas.height;
    ctx.clearRect(0, 0, W, H);
    ctx.fillStyle = '#1a1a2e';
    ctx.fillRect(0, 0, W, H);

    const n = game.ball_count();
    drawTable();

    // 現在のプレイヤー表示 (テーブル右上)
    const cur = game.get_current_player();
    const phase = game.get_phase();
    if (phase !== GamePhase.GameOver) {
        const tx = game.table_x(), ty = game.table_y(), tw = game.table_w();
        const label = phase === GamePhase.PlacingCue
            ? `Player ${cur} - Place cue ball`
            : `Player ${cur}'s turn`;
        ctx.font = 'bold 16px sans-serif';
        ctx.textAlign = 'right';
        ctx.textBaseline = 'top';
        ctx.fillStyle = cur === 1 ? 'rgba(78,205,196,0.8)' : 'rgba(255,167,38,0.8)';
        ctx.fillText(label, tx + tw - 8, ty + 8);
    }
    drawChargeFields(n);
    drawForceLines(n);
    drawBalls(n);
    drawAiming(n, powerLabel);

    // PlacingCue: カーソル位置に半透明の手玉を表示
    if (game.get_phase() === GamePhase.PlacingCue) {
        const tx = game.table_x(), ty = game.table_y();
        const tw = game.table_w(), th = game.table_h();
        const mx = game.aim_x(), my = game.aim_y();
        ctx.strokeStyle = 'rgba(255,255,100,0.5)';
        ctx.lineWidth = 3;
        ctx.setLineDash([8, 6]);
        ctx.strokeRect(tx, ty, tw, th);
        ctx.setLineDash([]);
        if (mx >= tx && mx <= tx + tw && my >= ty && my <= ty + th) {
            ctx.beginPath();
            ctx.arc(mx, my, 16, 0, Math.PI * 2);
            ctx.fillStyle = 'rgba(255,255,255,0.4)';
            ctx.fill();
            ctx.strokeStyle = 'rgba(255,255,255,0.6)';
            ctx.lineWidth = 1.5;
            ctx.stroke();
        }
    }

    // PushOutChoice
    if (game.get_phase() === GamePhase.PushOutChoice) {
        const tx = game.table_x(), ty = game.table_y(), tw = game.table_w(), th = game.table_h();
        ctx.fillStyle = 'rgba(0,0,0,0.4)';
        ctx.fillRect(tx, ty + th/2 - 30, tw, 60);
        ctx.font = 'bold 18px sans-serif';
        ctx.textAlign = 'center';
        ctx.textBaseline = 'middle';
        ctx.fillStyle = '#fff';
        ctx.fillText('Push out! Press Y to accept, N to pass back', tx + tw/2, ty + th/2);
    }

    // アナウンスオーバーレイ
    drawAnnouncements();
}
