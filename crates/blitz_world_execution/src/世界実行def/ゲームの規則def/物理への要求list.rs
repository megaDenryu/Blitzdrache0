//! @explain @see 物理への要求List: 物理の前の処理がその刻みに物理へ渡す要求の一覧。世界実行が1つ持ち、刻みごとに空にして使い回す。
//! 物理へ要求を書くメソッドは、要求の種類ができるまで持たない。
//! 参照: `_doc/設計/ゲームの実行の形の作り直しの実装の設計.md`「この刻み・物理の境目・周期・描画への供給」。

use super::物理への要求def::物理への要求;

/// @explain 各刻みで空にして使い回す、ゲームから物理への要求の一覧。
pub struct 物理への要求List {
    要求list: Vec<物理への要求>,
}

impl 物理への要求List {
    pub(in crate::世界実行def) fn new() -> Self {
        Self { 要求list: Vec::new() }
    }

    /// @explain 刻みの初めに前の刻みの要求を捨てる。確保した領域は残し、刻みごとの確保を起こさない。
    pub(in crate::世界実行def) fn 空にする(&mut self) {
        self.要求list.clear();
    }

    /// @explain 先頭の要求。要求の種類がまだ無いため、一覧は必ず空である。
    pub(in crate::世界実行def) fn 先頭の要求(&self) -> Option<&物理への要求> {
        self.要求list.first()
    }
}
