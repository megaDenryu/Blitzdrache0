//! @explain @contract 一覧内の選択位置を表す値オブジェクト。0始まりの添字を裸のusizeのまま呼び出し側へ持ち出させず、
//! 上下移動が一覧の境界を超えないことをこの型のメソッドだけで保証する。

#[derive(Clone, Copy)]
pub(crate) struct カーソル位置 {
    位置: usize,
    件数: usize,
}

impl カーソル位置 {
    pub(crate) fn new(件数: usize) -> Self {
        Self { 位置: 0, 件数: 件数.max(1) }
    }

    pub(crate) fn 位置(&self) -> usize {
        self.位置
    }

    pub(crate) fn 上へ移動する(self) -> Self {
        Self { 位置: self.位置.saturating_sub(1), ..self }
    }

    pub(crate) fn 下へ移動する(self) -> Self {
        Self {
            位置: (self.位置 + 1).min(self.件数 - 1),
            ..self
        }
    }

    pub(crate) fn 指定数だけ上へ移動する(self, 個数: usize) -> Self {
        Self {
            位置: self.位置.saturating_sub(個数), ..self
        }
    }

    pub(crate) fn 指定数だけ下へ移動する(self, 個数: usize) -> Self {
        Self {
            位置: (self.位置 + 個数).min(self.件数 - 1),
            ..self
        }
    }
}
