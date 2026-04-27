import { GamePhase } from './pkg/electro_magnetic_snooker.js';
import { toggleBGM } from './bgm.js';
import { announce } from './renderer.js';

// ── DOM elements ─────────────────────────────────────
const msgEl = document.getElementById('message');
const btnCharge = document.getElementById('btn-charge');
const btnReset = document.getElementById('btn-reset');
const btnBGM = document.getElementById('btn-bgm');
const btnCenter = document.getElementById('btn-center');
const p1Info = document.getElementById('p1-info');
const p2Info = document.getElementById('p2-info');
const logEntries = document.getElementById('log-entries');
const winOverlay = document.getElementById('win-overlay');
const winTitle = document.getElementById('win-title');
const winSub = document.getElementById('win-sub');
const btnRematch = document.getElementById('btn-rematch');

let game;
let getPosFn;
let onStrikeClickFn;
let drawStrikePointFn;
let resetGameFn;

export function initUI(gameRef, { getPos, onStrikeClick, drawStrikePoint, resetGame }) {
    game = gameRef;
    getPosFn = getPos;
    onStrikeClickFn = onStrikeClick;
    drawStrikePointFn = drawStrikePoint;
    resetGameFn = resetGame;
}

export function setGame(g) { game = g; }

// ── Player info ──────────────────────────────────────
export function updatePlayerInfo() {
    const cur = game.get_current_player();
    const s1 = game.get_player1_score();
    const s2 = game.get_player2_score();
    const f1 = game.get_player1_fouls();
    const f2 = game.get_player2_fouls();

    const foul1 = f1 > 0 ? ` (F:${f1})` : '';
    const foul2 = f2 > 0 ? ` (F:${f2})` : '';

    p1Info.textContent = `P1: ${s1}${foul1}`;
    p2Info.textContent = `P2: ${s2}${foul2}`;
    p1Info.style.opacity = cur === 1 ? '1' : '0.35';
    p2Info.style.opacity = cur === 2 ? '1' : '0.35';
    p1Info.className = `player-info ${cur === 1 ? 'active' : ''}`;
    p2Info.className = `player-info ${cur === 2 ? 'active' : ''}`;
}

// ── Message & Log ────────────────────────────────────
let lastLogMsg = '';

export function updateMessage() {
    const msg = game.get_message();
    if (msg && msg !== msgEl.textContent) {
        msgEl.textContent = msg;
        addLog(msg);

        // ボールポケット時のアナウンス
        const lower = msg.toLowerCase();
        if (lower.includes('scratch') || lower.includes('cue ball pocketed')) {
            announce('Scratch!', {
                subtext: 'Cue ball pocketed',
                color: '#ff6b6b',
                duration: 120,
            });
        } else if (lower.includes('9-ball pocketed')) {
            announce('9-Ball Pocketed!', {
                color: '#ffd700',
                duration: 150,
                big: true,
            });
        } else if (lower.includes('pocketed') && lower.includes('continues')) {
            const match = msg.match(/#(\d+)/);
            const ballId = match ? match[1] : '?';
            announce(`#${ballId} Pocketed!`, {
                subtext: 'Nice shot!',
                color: '#4ecdc4',
                duration: 90,
            });
        } else if (lower.includes('3 fouls')) {
            announce('3 FOULS!', {
                subtext: msg.split('.')[0],
                color: '#ff6b6b',
                duration: 180,
                big: true,
            });
        }
    }
    btnCharge.textContent = `Cue Charge: ${game.cue_charge_label()}`;
}

function addLog(text) {
    if (!text || text === lastLogMsg) return;
    lastLogMsg = text;
    const el = document.createElement('div');
    el.className = 'log-entry';
    const lower = text.toLowerCase();
    if (lower.includes('foul') || lower.includes('scratch')) el.className += ' foul';
    else if (lower.includes('win')) el.className += ' win';
    else if (lower.includes('correct') || lower.includes('pocketed') || lower.includes('continues')) el.className += ' good';
    el.textContent = text;
    logEntries.prepend(el);
    while (logEntries.children.length > 30) logEntries.lastChild.remove();
}

// ── Announcements ────────────────────────────────────
let prevPhase = null;
let prevPlayer = 0;
let prevWinner = 0;

export function checkAnnouncements() {
    const phase = game.get_phase();
    const player = game.get_current_player();
    const winner = game.get_winner();

    // 勝利 → DOMオーバーレイ表示
    if (winner !== 0 && winner !== prevWinner) {
        const color = winner === 1 ? '#4ecdc4' : '#ffa726';
        winTitle.textContent = `Player ${winner} Wins!`;
        winTitle.style.color = color;
        winSub.textContent = 'Congratulations!';
        winOverlay.classList.remove('hidden');
    }

    // ターン交代
    if (phase === GamePhase.Aiming && prevPhase === GamePhase.Rolling && player !== prevPlayer) {
        const color = player === 1 ? '#4ecdc4' : '#ffa726';
        announce(`Player ${player}'s Turn`, { color, duration: 120 });
    }

    // フリーボール
    if (phase === GamePhase.PlacingCue && prevPhase !== GamePhase.PlacingCue) {
        announce('Ball in Hand', {
            subtext: `Player ${player} - click to place`,
            color: '#ff6b6b',
            duration: 150,
        });
    }

    // プッシュアウト選択
    if (phase === GamePhase.PushOutChoice && prevPhase !== GamePhase.PushOutChoice) {
        announce('Push Out', {
            subtext: 'Y = Accept / N = Pass',
            color: '#ffd700',
            duration: 180,
        });
    }

    // ゲーム開始
    if (phase === GamePhase.Aiming && prevPhase === GamePhase.Setup) {
        announce('Break!', { color: '#4ecdc4', duration: 100, big: true });
    }

    prevPhase = phase;
    prevPlayer = player;
    prevWinner = winner;
}

export function resetUIState() {
    prevPhase = null;
    prevPlayer = 0;
    prevWinner = 0;
    msgEl.textContent = '';
    lastLogMsg = '';
    logEntries.innerHTML = '';
}

// ── Events ───────────────────────────────────────────
export function bindEvents(canvas, strikeCanvas) {
    canvas.addEventListener('mousedown', e => {
        const [x, y] = getPosFn(e);
        game.on_mouse_down(x, y);
    });
    document.addEventListener('mousemove', e => { const [x, y] = getPosFn(e); game.on_mouse_move(x, y); });
    document.addEventListener('mouseup', e => { const [x, y] = getPosFn(e); game.on_mouse_up(x, y); });

    canvas.addEventListener('touchstart', e => { e.preventDefault(); const [x, y] = getPosFn(e.touches[0]); game.on_mouse_down(x, y); }, { passive: false });
    canvas.addEventListener('touchmove', e => { e.preventDefault(); const [x, y] = getPosFn(e.touches[0]); game.on_mouse_move(x, y); }, { passive: false });
    canvas.addEventListener('touchend', e => { e.preventDefault(); const [x, y] = getPosFn(e.changedTouches[0]); game.on_mouse_up(x, y); }, { passive: false });

    let strikeDragging = false;
    strikeCanvas.addEventListener('mousedown', e => { strikeDragging = true; onStrikeClickFn(e); });
    strikeCanvas.addEventListener('mousemove', e => { if (strikeDragging) onStrikeClickFn(e); });
    document.addEventListener('mouseup', () => { strikeDragging = false; });
    strikeCanvas.addEventListener('touchstart', e => { e.preventDefault(); onStrikeClickFn(e.touches[0]); }, { passive: false });
    strikeCanvas.addEventListener('touchmove', e => { e.preventDefault(); onStrikeClickFn(e.touches[0]); }, { passive: false });

    document.addEventListener('keydown', e => {
        if (e.key === 'q' || e.key === 'Q') game.cycle_cue_charge();
        if (e.key === 'p' || e.key === 'P') game.declare_push_out();
        if (e.key === 'y' || e.key === 'Y') game.push_out_accept();
        if (e.key === 'n' || e.key === 'N') game.push_out_pass();
        if (e.key === 'r' || e.key === 'R') resetGameFn();
    });

    btnCharge.addEventListener('click', () => game.cycle_cue_charge());
    btnReset.addEventListener('click', resetGameFn);
    btnBGM.addEventListener('click', () => {
        const on = toggleBGM();
        btnBGM.textContent = on ? 'BGM: ON' : 'BGM: OFF';
    });
    btnCenter.addEventListener('click', () => { game.set_strike_point(0, 0); drawStrikePointFn(); });
    btnRematch.addEventListener('click', () => {
        winOverlay.classList.add('hidden');
        resetGameFn();
    });
}
