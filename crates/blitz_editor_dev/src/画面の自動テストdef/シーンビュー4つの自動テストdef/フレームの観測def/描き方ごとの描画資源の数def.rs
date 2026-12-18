//! @explain @contract 描き方ごとの描画資源の数の観測結果: シーンビュー4つのフレームの観測結果が、レンダラーの描き方ごとの視点ごとの描画資源の数を取り出して持つ値。判定は、開いているシーンビューを描き方ごとに数えた同じ型の値と比べる。
//!
//! 材料から観測を取り出す場所は `描いた後の材料からの組み立て` の1か所である。

use blitz_design::{M不変Data, M観測結果};

use super::super::シーンビュー4つの観測結果def::シーンビュー4つの自動テストError;
use super::開いているシーンビューの様子list::開いているシーンビューの様子List;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct 描き方ごとの描画資源の数の観測結果 {
    完全な描き方: usize,
    簡単な描き方: usize,
}

impl M不変Data for 描き方ごとの描画資源の数の観測結果 {}
impl M観測結果 for 描き方ごとの描画資源の数の観測結果 {}

impl 描き方ごとの描画資源の数の観測結果 {
    pub(crate) fn with完全な描き方(self, 完全な描き方: usize) -> Self {
        Self { 完全な描き方, ..self }
    }

    pub(crate) fn with簡単な描き方(self, 簡単な描き方: usize) -> Self {
        Self { 簡単な描き方, ..self }
    }

    /// @explain @purpose レンダラーの描画資源の数が、開いているシーンビューを描き方ごとに数えた数と同じかを確認し、違えば説明を項目の失敗にして返す。項目はフレームごとに違うため、失敗の選択肢を呼び出し側が渡す。
    pub(crate) fn check開いているシーンビューの描き方ごとの数(
        &self,
        シーンビュー: &開いているシーンビューの様子List,
        失敗にする: fn(String) -> シーンビュー4つの自動テストError,
    ) -> Result<(), シーンビュー4つの自動テストError> {
        let 期待 = シーンビュー.calc描き方ごとの数();
        if *self == 期待 {
            return Ok(());
        }
        Err(失敗にする(format!("レンダラーの描画資源は{self:?}、開いているシーンビューは{期待:?}")))
    }
}
