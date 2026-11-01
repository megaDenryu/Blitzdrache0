//! 再生を始める準備: 再生を始める前の手順の列を通して渡し、各手順が書き足し、最後に世界を作る処理へ渡す値。feature に依らない値だけを持つ。
//! この単位では、確認の答えだけを持つ。保存していない編集を書き出す手順は、書き出した置き場をこの値へ書き足す。
//! 参照: `_doc/設計/試遊のエディターの再生の実装の設計.md` の3.3。
use blitz_design::{MValueObject, M不変Data};

use super::再生前の確認の答え;

/// 再生を始める準備とは、再生を始める前の手順の列が書き足していく、確認の答えなどの値のことである。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct 再生を始める準備 {
    確認の答え: 再生前の確認の答え,
}
impl M不変Data for 再生を始める準備 {}
impl MValueObject for 再生を始める準備 {}

impl 再生を始める準備 {
    /// 確認の答えを替えた値を返す。
    #[must_use]
    pub(crate) fn with確認の答え(self, 確認の答え: 再生前の確認の答え) -> Self {
        Self { 確認の答え, ..self }
    }

    /// 確認の答え。
    pub(crate) fn 確認の答え(&self) -> 再生前の確認の答え {
        self.確認の答え
    }
}
