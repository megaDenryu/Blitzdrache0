//! @explain @purpose 描画対象の添字: 1つの描画束(または描画シーン素材)の中での描画対象の並び順。
//! 名前付きのフィールドにするのは、タプル構造体の構築子が値の名前空間を占め、同じ名前の引数を書けなくなるためである。
//! 裸の`usize`で受けないのは、描画対象の並び順と個体の並び順と詳細段の番号がどれも`usize`であり、取り違えても型が通るためである。

/// @explain 1つの描画束の中での描画対象の並び順。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 描画対象の添字 {
    並び順: usize,
}

impl 描画対象の添字 {
    /// @contract @explain 並び順をそのまま包む。範囲の検査は、描画対象の一覧を持つ側が名指された時点で行う。
    pub const fn new(並び順: usize) -> Self {
        Self { 並び順 }
    }

    /// @explain 一覧の参照と報告に使う並び順を返す。
    pub const fn 並び順を返す(self) -> usize {
        self.並び順
    }
}
