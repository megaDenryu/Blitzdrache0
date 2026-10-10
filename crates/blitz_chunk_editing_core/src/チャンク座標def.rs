//! チャンク編集の道具のコアが持つチャンク座標。エンジンの `チャンク座標` は blitz_engine にあり、blitz_engine は blitz_render に依存するため、
//! この層は自分の型で持つ。エンジンの型との変換は、層5の画面か層6の1か所で行う(`_doc/設計/ネイティブ版エディター基盤.md`「判断17」の依存の制約)。

use blitz_design::{MValueObject, M不変Data};

/// チャンク座標とは、大域世界の格子上で1チャンクを指す、東西の番号と南北の番号の組のことである。東と南へ増え、負の番号も取る。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct チャンク座標 {
    東西の番号: i32,
    南北の番号: i32,
}

impl M不変Data for チャンク座標 {}
impl MValueObject for チャンク座標 {}

impl チャンク座標 {
    /// 東西の番号も南北の番号も0のチャンク座標。
    pub const fn 原点() -> Self {
        Self { 東西の番号: 0, 南北の番号: 0 }
    }

    /// 東西の番号だけを置き換えたチャンク座標。
    #[must_use]
    pub const fn with東西の番号(self, 東西の番号: i32) -> Self {
        Self { 東西の番号, ..self }
    }

    /// 南北の番号だけを置き換えたチャンク座標。
    #[must_use]
    pub const fn with南北の番号(self, 南北の番号: i32) -> Self {
        Self { 南北の番号, ..self }
    }

    /// 東西の番号。東へ増える。
    pub fn 東西の番号(&self) -> i32 {
        self.東西の番号
    }

    /// 南北の番号。南へ増える。
    pub fn 南北の番号(&self) -> i32 {
        self.南北の番号
    }
}
