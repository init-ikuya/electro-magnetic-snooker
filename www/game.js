import init, { Game, GamePhase } from './pkg/electro_magnetic_snooker.js';
import { startBGM } from './bgm.js';
import { initRenderer, setGame as setRendererGame, draw } from './renderer.js';
import { initUI, setGame as setUIGame, bindEvents, checkAnnouncements, updatePlayerInfo, updateMessage, resetUIState } from './ui.js';

// ── DOM elements ─────────────────────────────────────
const canvas = document.getElementById('canvas');
const strikeCanvas = document.getElementById('strike-canvas');
const sctx = strikeCanvas.getContext('2d');
const powerLabel = document.getElementById('power-label');
const strikeLabel = document.getElementById('strike-label');

const SC = 90;
const SR = 38;

let game;

// ── Helpers ──────────────────────────────────────────
function getPos(e) {
    const rect = canvas.getBoundingClientRect();
    const scaleX = canvas.width / rect.width;
    const scaleY = canvas.height / rect.height;
    return [
        (e.clientX - rect.left) * scaleX,
        (e.clientY - rect.top) * scaleY,
    ];
}

// ── Strike point UI ──────────────────────────────────
function drawStrikePoint() {
    sctx.clearRect(0, 0, SC, SC);
    const cx = SC / 2, cy = SC / 2;

    const grad = sctx.createRadialGradient(cx - 5, cy - 5, 4, cx, cy, SR);
    grad.addColorStop(0, '#eee');
    grad.addColorStop(1, '#aaa');
    sctx.beginPath();
    sctx.arc(cx, cy, SR, 0, Math.PI * 2);
    sctx.fillStyle = grad;
    sctx.fill();
    sctx.strokeStyle = '#666';
    sctx.lineWidth = 1.5;
    sctx.stroke();

    sctx.strokeStyle = 'rgba(0,0,0,0.15)';
    sctx.lineWidth = 1;
    sctx.beginPath();
    sctx.moveTo(cx - SR, cy); sctx.lineTo(cx + SR, cy);
    sctx.moveTo(cx, cy - SR); sctx.lineTo(cx, cy + SR);
    sctx.stroke();

    const sx = game.get_strike_x();
    const sy = game.get_strike_y();
    const mx = cx + sx * SR * 0.85;
    const my = cy + sy * SR * 0.85;
    sctx.beginPath();
    sctx.arc(mx, my, 5, 0, Math.PI * 2);
    sctx.fillStyle = '#ff4444';
    sctx.fill();
    sctx.strokeStyle = '#fff';
    sctx.lineWidth = 1.5;
    sctx.stroke();

    const effects = [];
    if (sy < -0.15) effects.push('Follow');
    if (sy > 0.15) effects.push('Draw');
    if (sx < -0.15) effects.push('Left');
    if (sx > 0.15) effects.push('Right');
    strikeLabel.textContent = effects.length > 0 ? effects.join(' + ') : 'Center';
}

function onStrikeClick(e) {
    if (game.get_phase() !== GamePhase.Aiming) return;
    const rect = strikeCanvas.getBoundingClientRect();
    const px = e.clientX - rect.left;
    const py = e.clientY - rect.top;
    const cx = SC / 2, cy = SC / 2;
    game.set_strike_point((px - cx) / (SR * 0.85), (py - cy) / (SR * 0.85));
    drawStrikePoint();
}

// ── Game lifecycle ───────────────────────────────────
function resetGame() {
    game.free();
    game = new Game();
    game.start_setup();
    setRendererGame(game);
    setUIGame(game);
    drawStrikePoint();
    resetUIState();
}

function loop() {
    game.update();
    checkAnnouncements();
    draw(powerLabel);
    updatePlayerInfo();
    updateMessage();
    drawStrikePoint();
    requestAnimationFrame(loop);
}

export async function start() {
    await init();
    game = new Game();
    initRenderer(canvas, game);
    initUI(game, { getPos, onStrikeClick, drawStrikePoint, resetGame });
    bindEvents(canvas, strikeCanvas);
    drawStrikePoint();
    document.getElementById('message').textContent = '';
    loop();
}

export function startSetup() {
    if (game) game.start_setup();
}

let bgmStarted = false;
export function startBGMOnce() {
    if (bgmStarted) return;
    bgmStarted = true;
    startBGM();
    document.getElementById('btn-bgm').textContent = 'BGM: ON';
}
