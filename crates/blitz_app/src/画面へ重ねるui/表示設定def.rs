//! @explain @purpose 開発用の画面が編集し、ゲームが描画入力を組むときに読む、露出とアニメーションのブレンドの組。
//! 2つは常に一緒に起動指定から作られ、一緒に開発用の画面へ渡り、一緒に編集の結果を受けるため、1つの値として持つ。

use super::表示設定の操作;

/// @explain @contract 露出とアニメーションのブレンドの組。開発用の画面へは読み出しだけを見せ、書き換えは`表示設定の操作`で返してもらう。
#[derive(Clone, Copy)]
pub struct 表示設定 {
    露出: blitz_appearance::露出倍率,
    ブレンド: crate::cli::アニメーションのブレンド係数,
}

impl 表示設定 {
    /// @explain @coupled 起動指定の露出とブレンドから作る。ゲームの描画入力はこの露出を見え方の基準露出として読む。
    pub(crate) fn new(露出: blitz_appearance::露出倍率, ブレンド: crate::cli::アニメーションのブレンド係数) -> Self {
        Self { 露出, ブレンド }
    }

    /// @explain 明るさの圧縮前にHDR輝度へ掛ける露出倍率。
    pub fn 露出(&self) -> blitz_appearance::露出倍率 {
        self.露出
    }

    /// @explain アニメーションクリップ2本のブレンド係数。
    pub fn ブレンド(&self) -> crate::cli::アニメーションのブレンド係数 {
        self.ブレンド
    }

    pub(crate) fn 適用する(&mut self, 操作: 表示設定の操作) {
        match 操作 {
            表示設定の操作::露出を書き換える(値) => self.露出 = 値,
            表示設定の操作::ブレンドを書き換える(値) => self.ブレンド = 値,
        }
    }
}
