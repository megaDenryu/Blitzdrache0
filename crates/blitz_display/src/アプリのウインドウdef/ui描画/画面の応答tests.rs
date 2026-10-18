use super::super::{UIへ描く画面, UIを描いた範囲の計算の有無, UI描画の変換器, 再描画の要求, 画面の応答};
use std::time::Duration;

struct 複数回描く画面 {
    実行回数: u32,
}

impl UIへ描く画面 for 複数回描く画面 {
    type 操作 = u32;

    fn uiを描く(&mut self, コンテキスト: &egui::Context) -> 画面の応答<Self::操作> {
        self.実行回数 += 1;
        if self.実行回数 == 1 {
            コンテキスト.request_discard("最後の応答を使うテスト");
        }
        画面の応答::new(vec![self.実行回数], 再描画の要求::要求なし)
    }
}

#[test]
fn 複数回の実行の操作を連結せず最後の応答だけを返す() {
    let mut 変換器 = UI描画の変換器::new(egui::Context::default(), UIを描いた範囲の計算の有無::計算しない);
    let mut 画面 = 複数回描く画面 { 実行回数: 0 };
    let 成果 = 変換器.try_画面を描いて変換する(&mut 画面, egui::RawInput::default()).unwrap_or_else(|失敗| panic!("{失敗}"));
    assert_eq!(画面.実行回数, 2);
    assert_eq!(成果.into画面の応答().into操作(), vec![2]);
}

#[test]
fn 再描画の要求はeguiの特別な待ち時間を選択肢へ写し早い要求を選ぶ() {
    let 待つ = 再描画の要求::from_eguiの待ち時間(Duration::from_millis(10));
    assert!(matches!(待つ, 再描画の要求::待つ(_)));
    assert_eq!(再描画の要求::from_eguiの待ち時間(Duration::MAX), 再描画の要求::要求なし);
    assert_eq!(再描画の要求::from_eguiの待ち時間(Duration::ZERO), 再描画の要求::直ちに);
    assert_eq!(再描画の要求::要求なし.早い方を選ぶ(待つ), 待つ);
    assert_eq!(待つ.早い方を選ぶ(再描画の要求::直ちに), 再描画の要求::直ちに);
    assert_eq!(待つ.早い方を選ぶ(再描画の要求::from_eguiの待ち時間(Duration::from_millis(3))), 再描画の要求::from_eguiの待ち時間(Duration::from_millis(3)));
}
