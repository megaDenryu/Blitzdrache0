//! @explain @coupled ブラシの強さ: パネルで決める、盛る押し当てと削る押し当てが1回に足し引きする中心の高さ。盛ると削るの両方が同じ値を使う(ブラウザ版の造成の強さと同じ)。

use blitz_chunk_editing_core::{一回に削る高さ, 一回に盛る高さ};
use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

/// @explain @contract ブラシの強さとは、1回の押し当てでブラシの中心の格子点へ足すか引く高さのことであり、正の有限値である。
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(transparent)]
pub struct ブラシの強さ(メートル);

impl M不変Data for ブラシの強さ {}
impl MValueObject for ブラシの強さ {}

impl ブラシの強さ {
    /// @contract 高さが正の有限値であることを確認して作る。満たさなければ無い。
    pub fn new(高さ: メートル) -> Option<Self> {
        (高さ.値().is_finite() && 高さ.値() > 0.0).then_some(Self(高さ))
    }

    /// @explain 中心で足し引きする高さ。
    pub fn 高さ(&self) -> メートル {
        self.0
    }

    /// @contract 盛る押し当ての一回に盛る高さ。正の有限値は一回に盛る高さの検査(0以上の有限値)を必ず通る。
    pub fn 一回に盛る高さ(&self) -> 一回に盛る高さ {
        一回に盛る高さ::try_new(self.0).unwrap_or_else(|エラー| panic!("正の有限値のブラシの強さが一回に盛る高さの検査に落ちた: {エラー}"))
    }

    /// @contract 削る押し当ての一回に削る高さ。正の有限値は一回に削る高さの検査(0以上の有限値)を必ず通る。
    pub fn 一回に削る高さ(&self) -> 一回に削る高さ {
        一回に削る高さ::try_new(self.0).unwrap_or_else(|エラー| panic!("正の有限値のブラシの強さが一回に削る高さの検査に落ちた: {エラー}"))
    }
}
