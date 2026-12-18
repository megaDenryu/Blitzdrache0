//! @explain @see 再描画の要求が、eguiの待ち時間を直ちにと待つと要求なしへ変え、早い方を選ぶことをテストする。
//! 参照: `_doc/設計/エンジンのAPI/blitz_displayのAPI.md`「3. 出来事と再描画の要求」
//! 参照: `_doc/設計/エンジンのAPI/blitz_displayのAPI.md`「4. 画面を描いて成果と失敗を受け取る」

use std::time::Duration;

use crate::アプリのウインドウdef::{UIを描いた範囲の計算の有無, UIを描く画面, UI描画の変換器, 再描画の要求, 画面の応答};

// @explain 指定があれば、その待ち時間の後の描画をeguiへ求める画面。
struct 描画を求める画面 {
    待ち時間: Option<Duration>,
}

impl UIを描く画面 for 描画を求める画面 {
    type 操作 = ();

    fn render_ui(&mut self, コンテキスト: &egui::Context) -> 画面の応答<Self::操作> {
        if let Some(待ち時間) = self.待ち時間 {
            コンテキスト.request_repaint_after(待ち時間);
        }
        画面の応答::new(Vec::new(), 再描画の要求::要求なし)
    }
}

// @explain @purpose 予測した1描画の秒数を0にし、求めた待ち時間が予測の分だけ縮まないようにした入力。
fn 予測の無い入力() -> egui::RawInput {
    egui::RawInput {
        predicted_dt: 0.0,
        ..egui::RawInput::default()
    }
}

// @explain 画面を1回描き、変換の成果を公開の境界へ通して再描画の要求を読む。
fn 描画の要求を読む(変換器: &mut UI描画の変換器, 待ち時間: Option<Duration>) -> 再描画の要求 {
    let mut 画面 = 描画を求める画面 { 待ち時間 };
    let 成果 = 変換器.try_画面を描いて変換する(&mut 画面, 予測の無い入力()).unwrap_or_else(|エラー| panic!("{エラー}"));
    成果.into_uiの描画出力(blitz_render::ウインドウ寸法::new(800, 600)).再描画の要求()
}

// @explain @purpose @external 画面が求めた待ち時間を、変換の成果を公開の境界へ通して再描画の要求として読む。
// 新しい Context は、初期値の未処理の要求(egui の ViewportRepaintInfo の outstanding = 1)のため、最初の描画の要求を直ちにする。そのため、何も求めない描画を要求なしになるまで(多くて3回)通してから、画面の求めを渡した描画を読む。
fn 再描画の要求を読む(待ち時間: Option<Duration>) -> 再描画の要求 {
    let mut 変換器 = UI描画の変換器::new(egui::Context::default(), UIを描いた範囲の計算の有無::計算しない);
    for _ in 0..3 {
        if 描画の要求を読む(&mut 変換器, None) == 再描画の要求::要求なし {
            return 描画の要求を読む(&mut 変換器, 待ち時間);
        }
    }
    panic!("何も求めない描画の再描画の要求が3回の描画でも要求なしにならなかった");
}

#[test]
fn 再描画の要求はeguiの待ち時間を直ちにと待つと要求なしへ変え早い方を選ぶ() {
    let 待つ = 再描画の要求を読む(Some(Duration::from_millis(10)));
    let 待つ三ミリ秒 = 再描画の要求を読む(Some(Duration::from_millis(3)));
    let 見本 = [
        ("求めない描画は要求なしになる", 再描画の要求を読む(None) == 再描画の要求::要求なし),
        ("ゼロの待ち時間は直ちになる", 再描画の要求を読む(Some(Duration::ZERO)) == 再描画の要求::直ちに),
        ("10ミリ秒の待ち時間は待つになる", matches!(待つ, 再描画の要求::待つ(長さ) if 長さ.長さ() == Duration::from_millis(10))),
        ("要求なしは他方の待ちを妨げない", 再描画の要求::要求なし.早い方を選ぶ(待つ) == 待つ),
        ("直ちには待つより早い", 待つ.早い方を選ぶ(再描画の要求::直ちに) == 再描画の要求::直ちに),
        ("短い待ちを選ぶ", 待つ.早い方を選ぶ(待つ三ミリ秒) == 待つ三ミリ秒),
    ];
    let 失敗: Vec<&str> = 見本.into_iter().filter(|(_, 成り立つ)| !成り立つ).map(|(名前, _)| 名前).collect();
    assert!(失敗.is_empty(), "再描画の要求の見本が落ちた: {失敗:?}");
}
