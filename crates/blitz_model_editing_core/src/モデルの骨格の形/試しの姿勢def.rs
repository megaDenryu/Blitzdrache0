//! @explain @contract 試しの姿勢: 骨ごとの、骨の局所の軸で表した回転。道具の状態であり、ファイルに書かず、取り消しの対象にしない。

use std::collections::BTreeMap;

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{クォータニオン, 骨の局所};

use super::骨の識別子;

/// @explain @contract @purpose 試しの姿勢とは、骨ごとの、骨の局所の軸で表し骨の根のまわりに回す回転の組のことである。書いていない骨は回さない。骨格に無い骨の回転は、姿勢の計算で無視する。
/// 骨格はバインド姿勢だけを保存し、試しの姿勢は道具の状態として画面の側が持つ。既定(`Default`)は、どの骨も回さない姿勢である。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct 試しの姿勢 {
    骨ごとの回転map: BTreeMap<骨の識別子, クォータニオン<骨の局所, 骨の局所>>,
}

impl M不変Data for 試しの姿勢 {}
impl MValueObject for 試しの姿勢 {}

impl 試しの姿勢 {
    /// @explain 骨の回転。書いていない骨は恒等の回転である。
    pub fn 骨の回転(&self, 骨: 骨の識別子) -> クォータニオン<骨の局所, 骨の局所> {
        self.骨ごとの回転map.get(&骨).copied().unwrap_or_else(クォータニオン::恒等)
    }

    /// @explain 骨の回転を置いた(前の回転があれば置き換えた)姿勢を返す。
    #[must_use]
    pub fn with骨の回転を置いた(mut self, 骨: 骨の識別子, 回転: クォータニオン<骨の局所, 骨の局所>) -> Self {
        self.骨ごとの回転map.insert(骨, 回転);
        self
    }
}
