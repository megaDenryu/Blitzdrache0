//! @explain @see @contract ギズモの取っ手: つかんで動かせる矢印・輪・線の1つを、ギズモの操作の種類と取っ手の軸(x・y・z)の組で名指す値。
//! 工程: 入力。上の層が渡す、取っ手1つの名指しである。
//! 取っ手の軸がワールドのどの向きを向くかは、この値でなく図形の軸の向きの組(`ギズモの軸の向きの組`)が決める。物のローカルの軸に沿う取っ手でも、取っ手の名指しは同じ x・y・z である。
//! 取っ手listは、配置情報の回転と大きさの型が決める(層5のチャンク編集の画面の `ギズモで回せる回転`・`ギズモで変えられる大きさ`)。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「ギズモ」の3。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::座標軸;

use crate::ギズモの操作Kind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ギズモの取っ手 {
    種類: ギズモの操作Kind,
    軸: 座標軸,
}

impl M不変Data for ギズモの取っ手 {}
impl MValueObject for ギズモの取っ手 {}

impl ギズモの取っ手 {
    pub fn new(種類: ギズモの操作Kind, 軸: 座標軸) -> Self {
        Self { 種類, 軸 }
    }

    pub fn 操作の種類(&self) -> ギズモの操作Kind {
        self.種類
    }

    /// @explain 取っ手の軸。ワールドの向きは図形の軸の向きの組が答える。
    pub fn 軸(&self) -> 座標軸 {
        self.軸
    }
}
