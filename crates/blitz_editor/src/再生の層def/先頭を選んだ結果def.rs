//! @explain 先頭を選んだ結果: 選んでいた名前が一覧に無く、先頭を選んだことの、選んでいた名前と選んだ名前の組。
use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::再生の選択肢の名前;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 先頭を選んだ結果 {
    選んでいた名前: 再生の選択肢の名前,
    選んだ名前: 再生の選択肢の名前,
}
impl M不変Data for 先頭を選んだ結果 {}
impl MValueObject for 先頭を選んだ結果 {}

impl 先頭を選んだ結果 {
    pub(crate) fn from選んでいた名前と選んだ名前(選んでいた名前: 再生の選択肢の名前, 選んだ名前: 再生の選択肢の名前) -> Self {
        Self { 選んでいた名前, 選んだ名前 }
    }

    pub(crate) fn 選んでいた名前(&self) -> &再生の選択肢の名前 {
        &self.選んでいた名前
    }

    /// @explain 選んだ(先頭の)名前。
    pub(crate) fn 選んだ名前(&self) -> &再生の選択肢の名前 {
        &self.選んだ名前
    }
}
