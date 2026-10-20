//! 再描画の要求が、eguiの待ち時間を直ちにと待つと要求なしへ変え、早い方を選ぶことを確かめるテスト。
//! 参照: `_doc/設計/エンジンのAPI/blitz_displayのAPI.md`「3. 出来事と再描画の要求」

use std::time::Duration;

use crate::アプリのウインドウdef::{UIへ描く画面, UIを描いた範囲の計算の有無, UI描画の変換器, 再描画の要求, 画面の応答};

// 指定があれば、その待ち時間の後の描画をeguiへ求める画面。
struct 描画を求める画面 {
    待ち時間: Option<Duration>,
}

impl UIへ描く画面 for 描画を求める画面 {
    type 操作 = ();

    fn uiを描く(&mut self, コンテキスト: &egui::Context) -> 画面の応答<Self::操作> {
        if let Some(待ち時間) = self.待ち時間 {
            コンテキスト.request_repaint_after(待ち時間);
        }
        画面の応答::new(Vec::new(), 再描画の要求::要求なし)
    }
}

// 画面が求めた待ち時間を、変換の成果を公開の境界へ通して再描画の要求として読む。予測した1描画の秒数を0にし、求めた待ち時間が予測の分だけ縮まないようにする。
fn 再描画の要求を読む(待ち時間: Option<Duration>) -> 再描画の要求 {
    let mut 変換器 = UI描画の変換器::new(egui::Context::default(), UIを描いた範囲の計算の有無::計算しない);
    let mut 画面 = 描画を求める画面 { 待ち時間 };
    let 入力 = egui::RawInput {
        predicted_dt: 0.0,
        ..egui::RawInput::default()
    };
    let 成果 = 変換器.try_画面を描いて変換する(&mut 画面, 入力).unwrap_or_else(|誤り| panic!("{誤り}"));
    成果.into_uiの描画成果(blitz_render::ウィンドウ寸法::new(800, 600)).再描画の要求()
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
