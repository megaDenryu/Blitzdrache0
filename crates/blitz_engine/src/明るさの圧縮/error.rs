//! @explain @purpose @rejected 明るさの圧縮の純関数層が受け付けない値を表す型付きエラー。
//!
//! 時間再構成と自動露出のエラーと別の型にするのは、こちらが圧縮の入力(露出と覆いの割合と背景の色)の値域を守るためである。同じ型へ混ぜると、どの層の入力が値域を外れたかを呼び出し側が見分けられなくなる。

use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Error)]
pub enum 明るさの圧縮の計算Error {
    #[error("{項目}が値域を外れた: {値}")]
    値域外 { 項目: &'static str, 値: f32 },
}

impl 明るさの圧縮の計算Error {
    pub(super) fn 値域外(項目: &'static str, 値: f32) -> Self {
        Self::値域外 { 項目, 値 }
    }
}
