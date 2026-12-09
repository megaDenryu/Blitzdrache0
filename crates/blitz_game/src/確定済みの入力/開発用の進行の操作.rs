//! 開発用の進行の操作(章と時間帯を進める・戻す)を押した瞬間かで持つ値。試遊のためのゲームが、物語の進行の無い間に章と時間帯を変えるために読む。全部のゲームが使う押した瞬間の操作と型を分けるのは、物語の進行を作るときにこの操作だけを外すためである。

use blitz_design::{MNormalizedInput, MUninterpretedInput, M不変Data};

/// 開発用の進行の操作を、それぞれ押した瞬間かで持つ値。
///
/// 押しているかでなく押した瞬間かで持つのは、押しっぱなしの間ずっと章が進むと、章と時間帯が描画ごとに変わってしまうためである。
/// 同じ真偽の4つを位置の引数で受ける生成の関数を置かず、`無操作` から操作ごとのメソッドで1つずつ置き換えるのは、取り違えても型が通るためである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct 開発用の進行の操作の入力 {
    章を戻す操作を押した瞬間か: bool,
    章を進める操作を押した瞬間か: bool,
    時間帯を戻す操作を押した瞬間か: bool,
    時間帯を進める操作を押した瞬間か: bool,
}

impl M不変Data for 開発用の進行の操作の入力 {}
impl MUninterpretedInput for 開発用の進行の操作の入力 {}
impl MNormalizedInput for 開発用の進行の操作の入力 {}

impl 開発用の進行の操作の入力 {
    /// どの操作も押されていない値。
    pub fn 無操作() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn 章を戻す操作を押した瞬間かを置き換えた入力(self, 章を戻す操作を押した瞬間か: bool) -> Self {
        Self {
            章を戻す操作を押した瞬間か,
            ..self
        }
    }

    #[must_use]
    pub fn 章を進める操作を押した瞬間かを置き換えた入力(self, 章を進める操作を押した瞬間か: bool) -> Self {
        Self {
            章を進める操作を押した瞬間か,
            ..self
        }
    }

    #[must_use]
    pub fn 時間帯を戻す操作を押した瞬間かを置き換えた入力(self, 時間帯を戻す操作を押した瞬間か: bool) -> Self {
        Self {
            時間帯を戻す操作を押した瞬間か,
            ..self
        }
    }

    #[must_use]
    pub fn 時間帯を進める操作を押した瞬間かを置き換えた入力(self, 時間帯を進める操作を押した瞬間か: bool) -> Self {
        Self {
            時間帯を進める操作を押した瞬間か,
            ..self
        }
    }

    pub fn 章を戻す操作を押した瞬間か(&self) -> bool {
        self.章を戻す操作を押した瞬間か
    }

    pub fn 章を進める操作を押した瞬間か(&self) -> bool {
        self.章を進める操作を押した瞬間か
    }

    pub fn 時間帯を戻す操作を押した瞬間か(&self) -> bool {
        self.時間帯を戻す操作を押した瞬間か
    }

    pub fn 時間帯を進める操作を押した瞬間か(&self) -> bool {
        self.時間帯を進める操作を押した瞬間か
    }
}
