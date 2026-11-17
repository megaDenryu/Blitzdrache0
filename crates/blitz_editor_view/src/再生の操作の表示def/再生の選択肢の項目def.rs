//! 再生の選択肢の項目: 選択肢のメニューの一覧の1行。名前と説明の組である。
use super::{再生の選択肢の名前, 再生の選択肢の説明};
use blitz_design::{MValueObject, M不変Data};

/// 再生の選択肢の項目とは、選択肢のメニューの一覧の1行であり、再生の選択肢の名前と説明の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 再生の選択肢の項目 {
    名前: 再生の選択肢の名前,
    説明: 再生の選択肢の説明,
}
impl M不変Data for 再生の選択肢の項目 {}
impl MValueObject for 再生の選択肢の項目 {}
impl 再生の選択肢の項目 {
    /// 項目は名前と説明を受ける。
    pub fn from名前と説明(名前: 再生の選択肢の名前, 説明: 再生の選択肢の説明) -> Self {
        Self { 名前, 説明 }
    }
    /// 項目の名前。
    pub fn 名前(&self) -> &再生の選択肢の名前 {
        &self.名前
    }
    /// 項目の説明。
    pub fn 説明(&self) -> &再生の選択肢の説明 {
        &self.説明
    }
}
