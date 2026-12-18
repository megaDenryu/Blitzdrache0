//! @explain @see 旅行者のキーボード入力と、その解釈(Issue #137)。
//!
//! キーボードに固有の形のままの生入力(MRawInput: キーボード歩行入力)から、ゲーム内のコマンド(MCommand: 旅行者の意図)を
//! 導出する純粋計算(M解釈関数)を、入力自身のメソッドとして持つ。

use blitz_design::{MRawInput, MUninterpretedInput, M不変Data, M解釈関数};

use crate::旅行者::旅行者の意図Command;
use crate::歩行方向def::歩行方向;

/// @explain @contract @purpose キーボードの上下左右キー押下状態を表す生シグナルDTO。ゲーム意味論を持たず、物理的な押下状態のみを保持する。
/// 同じ真偽の4つを位置の引数で受けるコンストラクタを置かず、何も押していない既定の値からキーごとのメソッドで1つずつ置き換えるのは、取り違えても型が通るためである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct キーボード歩行入力 {
    上: bool,
    下: bool,
    左: bool,
    右: bool,
}

impl M不変Data for キーボード歩行入力 {}
impl MUninterpretedInput for キーボード歩行入力 {}
impl MRawInput for キーボード歩行入力 {}

impl キーボード歩行入力 {
    #[must_use]
    pub fn with上を押しているか(self, 押しているか: bool) -> Self {
        Self { 上: 押しているか, ..self }
    }

    #[must_use]
    pub fn with下を押しているか(self, 押しているか: bool) -> Self {
        Self { 下: 押しているか, ..self }
    }

    #[must_use]
    pub fn with左を押しているか(self, 押しているか: bool) -> Self {
        Self { 左: 押しているか, ..self }
    }

    #[must_use]
    pub fn with右を押しているか(self, 押しているか: bool) -> Self {
        Self { 右: 押しているか, ..self }
    }

    pub fn 上を押しているか(&self) -> bool {
        self.上
    }

    pub fn 下を押しているか(&self) -> bool {
        self.下
    }

    pub fn 左を押しているか(&self) -> bool {
        self.左
    }

    pub fn 右を押しているか(&self) -> bool {
        self.右
    }

    // @explain 東西の軸の倒し量(-1・0・1)。右が正であり、左右が両方押されていれば相殺して0である。
    pub(crate) fn 東西の倒し量(&self) -> f32 {
        match (self.右, self.左) {
            (true, false) => 1.0,
            (false, true) => -1.0,
            _ => 0.0,
        }
    }

    // @explain 南北の軸の倒し量(-1・0・1)。上(北)が正であり、上下が両方押されていれば相殺して0である。
    pub(crate) fn 南北の倒し量(&self) -> f32 {
        match (self.上, self.下) {
            (true, false) => 1.0,
            (false, true) => -1.0,
            _ => 0.0,
        }
    }

    /// @explain @contract キーの押下状態から旅行者の歩行の意図を導く。向きが導けなければ静止である。
    pub fn to旅行者の意図(&self) -> 旅行者の意図Command {
        match 歩行方向::fromキー入力(self) {
            Some(方向) => 旅行者の意図Command::歩く { 方向 },
            None => 旅行者の意図Command::静止,
        }
    }
}

// @purpose to旅行者の意図 が解釈の役割(MUninterpretedInput から MCommand)を満たすことをコンパイラに検査させる。
const _: M解釈関数<キーボード歩行入力, 旅行者の意図Command> = M解釈関数::new(キーボード歩行入力::to旅行者の意図);
