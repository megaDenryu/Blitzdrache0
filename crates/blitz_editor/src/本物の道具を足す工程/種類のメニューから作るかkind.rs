//! @explain 種類のメニューから作るかKind: このエディターで編集する種類が、種類のメニューから単独で作る種類かの区別。

use blitz_design::{MValueObject, M不変Data};

/// @proof @purpose 種類のメニューから作るかKindとは、このエディターで編集する種類を、種類のメニューから単独で作るか作らないかに分けた区別のことである。骨格のファイルは、モデル編集のパネルの骨格の欄から、プレハブが指す形で作るので作らない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 種類のメニューから作るかKind {
    作る,
    /// @explain 別の入口で作る。種類のメニューに出さない。
    作らない,
}

impl M不変Data for 種類のメニューから作るかKind {}
impl MValueObject for 種類のメニューから作るかKind {}
