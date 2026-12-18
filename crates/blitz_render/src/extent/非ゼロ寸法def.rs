//! @explain 幅と高さがともに1以上であることを検証済みのウインドウ寸法を表す値オブジェクト。

use super::ウインドウ寸法;

/// @external @explain スワップチェーンを作れる寸法だけを表す型。生成時の検証を通った値しかこの型にならないため、
/// この型を要求する側はゼロ寸法（Windowsが最小化時に送る寸法）を受け取りえない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 非ゼロ寸法(ウインドウ寸法);

impl 非ゼロ寸法 {
    /// @explain @contract 幅・高さのどちらかが0なら生成しない。呼び出し側はこの`None`で最小化を判別する。
    pub(crate) fn fromウインドウ寸法(寸法: ウインドウ寸法) -> Option<Self> {
        if 寸法.ゼロ寸法か() { None } else { Some(Self(寸法)) }
    }

    pub(crate) fn ウインドウ寸法へ(&self) -> ウインドウ寸法 {
        self.0
    }
}
