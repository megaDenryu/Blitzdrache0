//! 足せるゲームオブジェクトKind: 木を持つファイルが、木の一覧の「足す」で足せると答えるゲームオブジェクトの種類。

use blitz_design::{MValueObject, M不変Data};

/// 足せるゲームオブジェクトKindとは、木を持つファイルへ木の一覧の「足す」で足せるゲームオブジェクトの種類のことである。足せない種類の項目を、木の一覧はメニューに出さない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum 足せるゲームオブジェクトKind {
    /// 整理用ゲームオブジェクト。
    整理用,
    /// 形を持たない Transform付きゲームオブジェクト。
    形を持たないTransform付き,
    /// 基本形の形を持つ Transform付きゲームオブジェクト。
    形を持つTransform付き,
    /// プレハブのインスタンス。
    プレハブのインスタンス,
}

impl M不変Data for 足せるゲームオブジェクトKind {}
impl MValueObject for 足せるゲームオブジェクトKind {}
