//! @explain @see 画面が1回の描画で複数回実行されたとき、最後の実行の操作だけが返ることをテストする。
//! 参照: `_doc/設計/エンジンのAPI/blitz_displayのAPI.md`「4. 画面を描いて成果と失敗を受け取る」

use crate::アプリのウインドウdef::{UIを描いた範囲の計算の有無, UIを描く画面, UI描画の変換器, 再描画の要求, 画面の応答};

struct 複数回描く画面 {
    実行回数: u32,
}

impl UIを描く画面 for 複数回描く画面 {
    type 操作 = u32;

    fn render_ui(&mut self, コンテキスト: &egui::Context) -> 画面の応答<Self::操作> {
        self.実行回数 += 1;
        if self.実行回数 == 1 {
            コンテキスト.request_discard("最後の応答を使うテスト");
        }
        画面の応答::new(vec![self.実行回数], 再描画の要求::要求なし)
    }
}

#[test]
fn 画面が複数回実行された描画は最後の実行の操作だけを返す() {
    let mut 変換器 = UI描画の変換器::new(egui::Context::default(), UIを描いた範囲の計算の有無::計算しない);
    let mut 画面 = 複数回描く画面 { 実行回数: 0 };
    let 成果 = 変換器.try_画面を描いて変換する(&mut 画面, egui::RawInput::default()).unwrap_or_else(|失敗| panic!("{失敗}"));
    assert_eq!(画面.実行回数, 2);
    assert_eq!(成果.into画面の応答().into操作(), vec![2]);
}
