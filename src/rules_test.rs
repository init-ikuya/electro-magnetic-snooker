#[cfg(test)]
mod tests {
    use crate::ball::{Ball, Charge};
    use crate::constants::*;
    use crate::game::{Game, GamePhase};
    use crate::pocket::create_pockets;

    fn make_test_game(ball_ids: &[u32]) -> Game {
        let mut balls = Vec::new();
        let cx = TABLE_X + TABLE_W * 0.25;
        let cy = TABLE_Y + TABLE_H / 2.0;
        balls.push(Ball::new(0, cx, cy, Charge::Positive, 1.0, 255, 200, 200, true));

        for (i, &id) in ball_ids.iter().enumerate() {
            let x = TABLE_X + TABLE_W * 0.5 + i as f64 * BALL_RADIUS * 3.0;
            let y = TABLE_Y + TABLE_H / 2.0;
            let r = if id == 9 { 230 } else { 100 };
            balls.push(Ball::new(id, x, y, Charge::Positive, 1.0, r, 100, 100, false));
        }

        Game::from_test_state(balls, create_pockets())
    }

    // ── lowest_ball_id ──────────────────────────────────

    #[test]
    fn lowest_ball_with_all_present() {
        let game = make_test_game(&[1, 2, 3, 9]);
        assert_eq!(game.test_lowest_ball_id(), Some(1));
    }

    #[test]
    fn lowest_ball_after_1_pocketed() {
        let mut game = make_test_game(&[1, 2, 3, 9]);
        game.test_pocket_ball(1);
        assert_eq!(game.test_lowest_ball_id(), Some(2));
    }

    #[test]
    fn lowest_ball_after_2_pocketed_1_remains() {
        let mut game = make_test_game(&[1, 2, 3, 9]);
        game.test_pocket_ball(2);
        assert_eq!(game.test_lowest_ball_id(), Some(1));
    }

    #[test]
    fn lowest_includes_nine() {
        let mut game = make_test_game(&[1, 2, 9]);
        game.test_pocket_ball(1);
        game.test_pocket_ball(2);
        assert_eq!(game.test_lowest_ball_id(), Some(9));
    }

    // ── ファーストコンタクト ─────────────────────────────

    #[test]
    fn foul_when_hitting_wrong_ball_first() {
        let mut game = make_test_game(&[1, 2, 3]);
        game.test_set_break_done();
        game.test_simulate_shot(Some(3), &[]);
        assert_eq!(game.test_phase(), GamePhase::PlacingCue);
    }

    #[test]
    fn no_foul_when_hitting_lowest_first() {
        let mut game = make_test_game(&[1, 2, 3]);
        game.test_set_break_done();
        game.test_simulate_shot(Some(1), &[]);
        assert_eq!(game.test_phase(), GamePhase::Aiming);
    }

    #[test]
    fn foul_when_no_ball_contacted() {
        let mut game = make_test_game(&[1, 2, 3]);
        game.test_set_break_done();
        game.test_simulate_shot(None, &[]);
        assert_eq!(game.test_phase(), GamePhase::PlacingCue);
    }

    #[test]
    fn no_foul_hitting_3_when_1_and_2_pocketed() {
        let mut game = make_test_game(&[1, 2, 3, 9]);
        game.test_set_break_done();
        game.test_pocket_ball(1);
        game.test_pocket_ball(2);
        game.test_simulate_shot(Some(3), &[]);
        assert_eq!(game.test_phase(), GamePhase::Aiming);
    }

    // ── スクラッチ ──────────────────────────────────────

    #[test]
    fn foul_on_cue_scratch() {
        let mut game = make_test_game(&[1, 2, 3]);
        game.test_set_break_done();
        game.test_simulate_shot_with_scratch(Some(1), &[]);
        assert_eq!(game.test_phase(), GamePhase::PlacingCue);
    }

    // ── 9番ポケット (勝利) ──────────────────────────────

    #[test]
    fn win_when_legally_pocketing_nine() {
        let mut game = make_test_game(&[1, 9]);
        game.test_set_break_done();
        game.test_simulate_shot(Some(1), &[9]);
        assert_eq!(game.test_phase(), GamePhase::GameOver);
        assert_eq!(game.test_winner(), 1);
    }

    #[test]
    fn nine_respawns_on_foul() {
        let mut game = make_test_game(&[1, 2, 9]);
        game.test_set_break_done();
        game.test_simulate_shot(Some(2), &[9]);
        assert_eq!(game.test_phase(), GamePhase::PlacingCue);
        assert_eq!(game.test_winner(), 0);
    }

    // ── ターン交代 ──────────────────────────────────────

    #[test]
    fn turn_switches_when_nothing_pocketed() {
        let mut game = make_test_game(&[1, 2, 3]);
        game.test_set_break_done();
        assert_eq!(game.test_current_player(), 1);
        game.test_simulate_shot(Some(1), &[]);
        assert_eq!(game.test_current_player(), 2);
    }

    #[test]
    fn turn_continues_when_ball_pocketed() {
        let mut game = make_test_game(&[1, 2, 3, 9]);
        game.test_set_break_done();
        assert_eq!(game.test_current_player(), 1);
        game.test_simulate_shot(Some(1), &[1]);
        assert_eq!(game.test_current_player(), 1);
    }

    #[test]
    fn can_pocket_any_ball_legally() {
        let mut game = make_test_game(&[1, 5, 9]);
        game.test_set_break_done();
        game.test_simulate_shot(Some(1), &[5]);
        assert_eq!(game.test_phase(), GamePhase::Aiming);
        assert_eq!(game.test_current_player(), 1);
    }

    // ── ファウルでポケットされた球の扱い ─────────────────

    #[test]
    fn foul_pocketed_non_nine_stays_pocketed() {
        // ファウルで落ちた的球(9番以外)はそのまま
        let mut game = make_test_game(&[1, 3, 5, 9]);
        game.test_set_break_done();
        // 間違って#3に当たり、#5が落ちた → ファウル、#5はそのまま
        game.test_simulate_shot(Some(3), &[5]);
        assert_eq!(game.test_phase(), GamePhase::PlacingCue);
        assert!(game.test_is_ball_pocketed(5));
    }

    #[test]
    fn foul_pocketed_nine_gets_spotted() {
        // ファウルで落ちた9番はスポットされる
        let mut game = make_test_game(&[1, 3, 9]);
        game.test_set_break_done();
        // 間違って#3に当たり、#9が落ちた → ファウル、#9はスポット
        game.test_simulate_shot(Some(3), &[9]);
        assert_eq!(game.test_phase(), GamePhase::PlacingCue);
        assert!(!game.test_is_ball_pocketed(9)); // 9番は復活してるはず
    }

    #[test]
    fn scratch_pocketed_nine_gets_spotted() {
        // スクラッチで9番も落ちた → 9番スポット
        let mut game = make_test_game(&[1, 9]);
        game.test_set_break_done();
        game.test_simulate_shot_with_scratch(Some(1), &[9]);
        assert_eq!(game.test_phase(), GamePhase::PlacingCue);
        assert!(!game.test_is_ball_pocketed(9));
    }

    // ── 最初の1打目 (ブレイク) ──────────────────────────

    #[test]
    fn break_foul_when_not_hitting_one_first() {
        // 最初の1打目でも1番に最初に当てないとファウル
        let mut game = make_test_game(&[1, 2, 3, 9]);
        // is_break_shot = true (デフォルト)
        game.test_simulate_shot(Some(3), &[]); // 3番に先に当たった
        assert_eq!(game.test_phase(), GamePhase::PlacingCue);
    }

    #[test]
    fn break_ok_when_hitting_one_first() {
        // 最初の1打目で1番に当てて何か落とした → OK
        let mut game = make_test_game(&[1, 2, 3, 9]);
        game.test_simulate_shot(Some(1), &[2]);
        assert_eq!(game.test_phase(), GamePhase::Aiming);
        assert_eq!(game.test_current_player(), 1); // 続行
    }

    #[test]
    fn break_foul_insufficient_cushion() {
        // 最初の1打目で1番に当てたが4個以上クッションに到達しなかった
        let mut game = make_test_game(&[1, 2, 3, 4, 5, 9]);
        game.test_set_cushion_count(2); // 2個しかクッションに到達してない
        game.test_simulate_shot(Some(1), &[]); // 何も落ちてない
        assert_eq!(game.test_phase(), GamePhase::PlacingCue);
    }

    #[test]
    fn break_ok_with_pocketed_ball_even_few_cushions() {
        // 最初の1打目で何か落ちたらクッション数は問わない
        let mut game = make_test_game(&[1, 2, 3, 9]);
        game.test_set_cushion_count(1); // クッション少ないけど
        game.test_simulate_shot(Some(1), &[2]); // 何か落ちた → OK
        assert_eq!(game.test_phase(), GamePhase::Aiming);
    }
}
