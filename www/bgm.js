// ── Procedural Lofi Jazz BGM ─────────────────────────
// Web Audio API でリアルタイム生成するオシャレBGM

let audioCtx = null;
let masterGain = null;
let isPlaying = false;
let timers = [];
let activeNodes = []; // 生成したOsc/BufferSourceを追跡

// コード進行 (ジャズっぽい ii-V-I + 代理コード)
const CHORDS = [
    [62, 65, 69, 72], // Dm7
    [60, 64, 67, 70], // Cmaj7
    [65, 69, 72, 76], // Fmaj7
    [64, 67, 71, 74], // Em7
    [60, 64, 67, 71], // Cmaj7
    [62, 65, 69, 72], // Dm7
    [67, 71, 74, 77], // G7
    [60, 64, 67, 71], // Cmaj7
];

const BASS_NOTES = [50, 48, 53, 52, 48, 50, 55, 48]; // ルート音

function midiToFreq(midi) {
    return 440 * Math.pow(2, (midi - 69) / 12);
}

function createReverb() {
    const convolver = audioCtx.createConvolver();
    const rate = audioCtx.sampleRate;
    const length = rate * 2;
    const impulse = audioCtx.createBuffer(2, length, rate);
    for (let ch = 0; ch < 2; ch++) {
        const data = impulse.getChannelData(ch);
        for (let i = 0; i < length; i++) {
            data[i] = (Math.random() * 2 - 1) * Math.pow(1 - i / length, 2.5);
        }
    }
    convolver.buffer = impulse;
    return convolver;
}

// ── パッドシンセ (やわらかいコード) ──────────────────
function playPad(notes, startTime, duration) {
    notes.forEach((note, idx) => {
        const osc = audioCtx.createOscillator();
        const gain = audioCtx.createGain();
        const filter = audioCtx.createBiquadFilter();

        osc.type = 'sine';
        osc.frequency.value = midiToFreq(note);
        // 微妙にデチューンでアナログ感
        osc.detune.value = (Math.random() - 0.5) * 8;

        filter.type = 'lowpass';
        filter.frequency.value = 800 + idx * 100;
        filter.Q.value = 0.5;

        gain.gain.setValueAtTime(0, startTime);
        gain.gain.linearRampToValueAtTime(0.04, startTime + 0.3);
        gain.gain.setValueAtTime(0.04, startTime + duration - 0.4);
        gain.gain.linearRampToValueAtTime(0, startTime + duration);

        osc.connect(filter);
        filter.connect(gain);
        gain.connect(masterGain);

        osc.start(startTime);
        osc.stop(startTime + duration + 0.1);
        activeNodes.push(osc);
    });
}

// ── ベース (三角波でウォーム) ─────────────────────────
function playBass(note, startTime, duration) {
    const osc = audioCtx.createOscillator();
    const gain = audioCtx.createGain();
    const filter = audioCtx.createBiquadFilter();

    osc.type = 'triangle';
    osc.frequency.value = midiToFreq(note);

    filter.type = 'lowpass';
    filter.frequency.value = 400;

    gain.gain.setValueAtTime(0, startTime);
    gain.gain.linearRampToValueAtTime(0.12, startTime + 0.05);
    gain.gain.setValueAtTime(0.1, startTime + duration * 0.6);
    gain.gain.linearRampToValueAtTime(0, startTime + duration);

    osc.connect(filter);
    filter.connect(gain);
    gain.connect(masterGain);

    osc.start(startTime);
    osc.stop(startTime + duration + 0.1);
    activeNodes.push(osc);
}

// ── ハイハット (ノイズベース) ─────────────────────────
function playHihat(startTime, accent) {
    const bufferSize = audioCtx.sampleRate * 0.05;
    const buffer = audioCtx.createBuffer(1, bufferSize, audioCtx.sampleRate);
    const data = buffer.getChannelData(0);
    for (let i = 0; i < bufferSize; i++) {
        data[i] = (Math.random() * 2 - 1);
    }

    const source = audioCtx.createBufferSource();
    source.buffer = buffer;

    const filter = audioCtx.createBiquadFilter();
    filter.type = 'highpass';
    filter.frequency.value = 8000;

    const gain = audioCtx.createGain();
    const vol = accent ? 0.06 : 0.025;
    gain.gain.setValueAtTime(vol, startTime);
    gain.gain.exponentialRampToValueAtTime(0.001, startTime + 0.08);

    source.connect(filter);
    filter.connect(gain);
    gain.connect(masterGain);

    source.start(startTime);
    source.stop(startTime + 0.1);
    activeNodes.push(source);
}

// ── メロディ (ときどきランダムに鳴るフレーズ) ────────
function playMelodyNote(note, startTime, duration) {
    const osc = audioCtx.createOscillator();
    const gain = audioCtx.createGain();
    const filter = audioCtx.createBiquadFilter();

    osc.type = 'sine';
    osc.frequency.value = midiToFreq(note + 12); // 1オクターブ上

    filter.type = 'lowpass';
    filter.frequency.value = 2000;

    gain.gain.setValueAtTime(0, startTime);
    gain.gain.linearRampToValueAtTime(0.05, startTime + 0.05);
    gain.gain.setValueAtTime(0.04, startTime + duration * 0.5);
    gain.gain.linearRampToValueAtTime(0, startTime + duration);

    osc.connect(filter);
    filter.connect(gain);
    gain.connect(masterGain);

    osc.start(startTime);
    osc.stop(startTime + duration + 0.1);
    activeNodes.push(osc);
}

// ── メインループ ─────────────────────────────────────
function scheduleBar(barIndex, startTime) {
    const chordIdx = barIndex % CHORDS.length;
    const chord = CHORDS[chordIdx];
    const bass = BASS_NOTES[chordIdx];
    const barDur = 3.2; // 1小節の長さ(秒)
    const beatDur = barDur / 4;

    // パッド (小節全体)
    playPad(chord, startTime, barDur);

    // ベース (各拍)
    for (let beat = 0; beat < 4; beat++) {
        const t = startTime + beat * beatDur;
        const note = beat === 0 ? bass : beat === 2 ? bass + 7 : bass + (Math.random() > 0.5 ? 3 : 5);
        playBass(note, t, beatDur * 0.85);
    }

    // ハイハット (8分音符、スウィング)
    for (let i = 0; i < 8; i++) {
        const swing = i % 2 === 1 ? beatDur * 0.15 : 0;
        const t = startTime + i * (beatDur / 2) + swing;
        playHihat(t, i % 2 === 0);
    }

    // メロディ (確率で鳴る)
    if (Math.random() > 0.35) {
        const scale = [0, 2, 3, 5, 7, 8, 10]; // ナチュラルマイナー
        const beats = [0, 1, 2, 3].filter(() => Math.random() > 0.4);
        beats.forEach(beat => {
            const deg = scale[Math.floor(Math.random() * scale.length)];
            const note = chord[0] + deg;
            const t = startTime + beat * beatDur + Math.random() * beatDur * 0.3;
            const dur = beatDur * (0.4 + Math.random() * 0.5);
            playMelodyNote(note, t, dur);
        });
    }
}

let nextBarTime = 0;
let barCounter = 0;

function scheduler() {
    if (!isPlaying) return;
    const BAR_DUR = 3.2;

    // 2小節先までスケジュール
    while (nextBarTime < audioCtx.currentTime + 4) {
        scheduleBar(barCounter, nextBarTime);
        barCounter++;
        nextBarTime += BAR_DUR;
    }

    timers.push(setTimeout(scheduler, 200));
}

// ── 公開API ──────────────────────────────────────────
export function startBGM() {
    if (isPlaying) return;

    audioCtx = new AudioContext();
    masterGain = audioCtx.createGain();
    masterGain.gain.value = 0.5;

    const reverb = createReverb();
    const reverbGain = audioCtx.createGain();
    reverbGain.gain.value = 0.3;

    masterGain.connect(audioCtx.destination);
    masterGain.connect(reverb);
    reverb.connect(reverbGain);
    reverbGain.connect(audioCtx.destination);

    isPlaying = true;
    nextBarTime = audioCtx.currentTime + 0.1;
    barCounter = 0;
    scheduler();
}

export function stopBGM() {
    isPlaying = false;
    timers.forEach(t => clearTimeout(t));
    timers = [];
    activeNodes.forEach(node => {
        try { node.stop(0); } catch (_) {}
    });
    activeNodes = [];
    if (audioCtx) {
        audioCtx.close();
        audioCtx = null;
        masterGain = null;
    }
}

export function toggleBGM() {
    if (isPlaying) {
        stopBGM();
    } else {
        startBGM();
    }
    return isPlaying;
}

export function setVolume(v) {
    if (masterGain) masterGain.gain.value = Math.max(0, Math.min(1, v));
}
