# Electro-Magnetic Snooker

Rust (WebAssembly) + Canvas で動く、**帯電ナインボール**ゲーム。

すべてのボールが電荷を帯びており、クーロン力によって軌道が曲がる。通常の9ボールのルールに加えて、電荷の戦略的な活用が求められる。

## 遊び方

- **ナインボール**のルールに準拠（1-9番、最小番号ファーストコンタクト必須、9番ポケットで勝利）
- すべてのボール（手玉含む）がランダムに **正(+) または 負(-)** に帯電
- 同符号 → 斥力、異符号 → 引力（クーロン力: F = kq1q2/r^2）
- 手玉の電荷は **Q キー**で切り替え可能
- つく位置を変えることで **押し球(follow)・引き球(draw)・カーブ(english)** が可能
- ファウル時は相手にフリーボール（手玉自由配置）
- 3連続ファウルでラック没収
- ブレイク直後のプッシュアウトに対応

## 技術スタック

- **Rust** + **wasm-bindgen** — 物理エンジン・ゲームロジック
- **HTML5 Canvas** + **JavaScript** — 描画・UI・入力
- **Web Audio API** — プロシージャルBGM生成（lofi jazz）
- **GitHub Actions** — wasm-packビルド → GitHub Pagesデプロイ

## ローカルで実行

```bash
# ビルド
wasm-pack build --target web --out-dir www/pkg

# サーバー起動
cd www && python3 -m http.server 8080
```

http://localhost:8080 でアクセス。

## テスト

```bash
cargo test
```

ナインボールのルール判定に関するユニットテスト (14テスト)。

## プロジェクト構成

```
src/
  lib.rs          — モジュール定義・re-export
  constants.rs    — 物理定数・テーブルサイズ
  ball.rs         — Ball構造体 (位置, 速度, 電荷, スピン)
  pocket.rs       — ポケット定義
  physics.rs      — クーロン力, 摩擦, スピン, 衝突, ポケット判定
  game.rs         — ゲームロジック (ナインボールルール, ターン管理, ファウル)
  rules_test.rs   — ルールのユニットテスト
www/
  index.html      — HTML + How to Playオーバーレイ
  style.css       — スタイル
  game.js         — Canvas描画, UI, 入力, アナウンス
  bgm.js          — Web Audio APIプロシージャルBGM
.github/
  workflows/
    deploy.yml    — GitHub Pages自動デプロイ
```
