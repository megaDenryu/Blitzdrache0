//! 欄の名前と旧名: 欄1つの今の名前と、前に使っていた名前の列。プレハブに保存した欄の名前が今の名前か旧名に当たれば、同じ欄とみなす(判断11)。
//! 同じ記述の中で名前と旧名が重ならないことは、ゲームの物の型の記述とゲームのコンポーネントの記述を作るときに見る。
//! 注意: この型の形を変えたら、目録の開発バージョンを上げる。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::欄の名前;

/// 欄の名前と旧名とは、欄1つの今の名前と、derive の旧名の属性で書いた前の名前の列の組のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct 欄の名前と旧名 {
    名前: 欄の名前,
    旧名list: Vec<欄の名前>, // 属性で書いた順
}

impl M不変Data for 欄の名前と旧名 {}
impl MValueObject for 欄の名前と旧名 {}

impl 欄の名前と旧名 {
    /// 今の名前から作る。旧名は持たない。
    pub fn from名前(名前: 欄の名前) -> Self {
        Self { 名前, 旧名list: Vec::new() }
    }

    /// 旧名を1つ追加した `欄の名前と旧名` を返す。
    #[must_use]
    pub fn with旧名(mut self, 旧名: 欄の名前) -> Self {
        self.旧名list.push(旧名);
        self
    }

    /// 今の名前。
    pub fn 名前(&self) -> &欄の名前 {
        &self.名前
    }

    /// 旧名の列。
    pub fn 旧名list(&self) -> &[欄の名前] {
        &self.旧名list
    }

    /// 名前が、今の名前か旧名のどれかに当たるか。
    pub fn 名前または旧名に当たるか(&self, 名前: &欄の名前) -> bool {
        self.iter名前と旧名().any(|持っている名前| 持っている名前 == 名前)
    }

    /// 今の名前と旧名を、今の名前から順に取り出す。
    pub fn iter名前と旧名(&self) -> impl Iterator<Item = &欄の名前> {
        std::iter::once(&self.名前).chain(self.旧名list.iter())
    }
}
