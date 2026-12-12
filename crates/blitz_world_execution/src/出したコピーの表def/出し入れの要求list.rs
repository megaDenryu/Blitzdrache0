//! 出し入れの要求List。出したコピーの表が受けた順に要求を溜め、世界実行がまとめて描画の側へ渡す。

use super::出し入れの要求def::出し入れの要求;

/// 出し入れの要求Listとは、出したコピーの表が受けた順に並べた出し入れの要求のことである。
/// 同じ刻みで出して消したコピーも、出す要求と消す要求の両方が順に残る。描画の側は先頭から順に処理する。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct 出し入れの要求List {
    要求list: Vec<出し入れの要求>,
}

impl 出し入れの要求List {
    pub(super) fn 末尾に足す(&mut self, 要求: 出し入れの要求) {
        self.要求list.push(要求);
    }

    /// 受けた順の要求。
    pub fn 要求list(&self) -> &[出し入れの要求] {
        &self.要求list
    }

    /// 要求が1件も無いか。
    pub fn 空か(&self) -> bool {
        self.要求list.is_empty()
    }
}
