//! ギズモの操作Kind: シーンビューへ描く、選んだ物を動かす・回す・大きさを変えるギズモの3つの操作の種類。キーかメニューで選び、道具の画面が持つ。
//! 工程: 入力。どの種類のギズモを描くかの区別である。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「ギズモ」の2。

use blitz_design::{MValueObject, M不変Data};

/// ギズモの操作Kindとは、ギズモが選んだ物の位置を動かす矢印か、回転を変える輪か、大きさを変える線のどれを出すかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ギズモの操作Kind {
    /// 3本の矢印で位置を動かす。
    #[default]
    動かす,
    /// 輪で回転を変える。
    回す,
    /// 先に立方体を付けた線で大きさを変える。
    大きさを変える,
}

impl M不変Data for ギズモの操作Kind {}
impl MValueObject for ギズモの操作Kind {}
