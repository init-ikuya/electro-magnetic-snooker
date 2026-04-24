// ── 物理定数 ──────────────────────────────────────────
pub const COULOMB_K: f64 = 150000.0;        // クーロン定数(ゲーム用スケール)
pub const STATIC_FRICTION: f64 = 0.04;      // 静止摩擦係数
pub const DYNAMIC_FRICTION: f64 = 0.02;     // 動摩擦係数
pub const FRICTION_THRESHOLD: f64 = 0.5;    // 静止摩擦が効く速度閾値
pub const RESTITUTION: f64 = 0.92;          // 反発係数
pub const WALL_RESTITUTION: f64 = 0.8;      // 壁反発係数
pub const DT: f64 = 1.0 / 120.0;           // 物理ステップ(120Hz)
pub const SUB_STEPS: usize = 4;             // 1フレームあたりのサブステップ
pub const BALL_RADIUS: f64 = 16.0;
pub const POCKET_RADIUS: f64 = 28.0;
pub const STOP_SPEED: f64 = 0.3;            // これ以下で停止とみなす
pub const MAX_SHOT_POWER: f64 = 1200.0;
pub const SPIN_FORCE_FACTOR: f64 = 0.6;     // スピンによる横力係数(マグヌス的)
pub const SPIN_DECAY: f64 = 0.98;           // スピン減衰率(毎サブステップ)

// ── テーブルサイズ ─────────────────────────────────────
pub const TABLE_X: f64 = 30.0;
pub const TABLE_Y: f64 = 30.0;
pub const TABLE_W: f64 = 900.0;
pub const TABLE_H: f64 = 450.0;
