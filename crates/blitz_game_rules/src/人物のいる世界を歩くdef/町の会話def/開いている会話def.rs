//! @explain @contract @see 開いている会話: 町の会話が開いている会話1つの、相手の人物と、会話の行のListと、今読んでいる行の位置。
//! 会話の行のListは空でなく、行の位置はその中にある。この2つを、作り方(最初の行を必ず受け取る)と進め方(最後の行から先へは進めた会話を返さない)で保ち、位置がListの外へ出る値を作れなくする。
//! 参照: `_doc/設計/会話の台本の実行時の形とベイクの実装の設計.md`「判断6」

use blitz_design::{MModelState, M不変Data};
use blitz_person::{人物の識別子, 台本の台詞の行};

use super::super::開いている会話の様子def::開いている会話の様子;

/// @explain 開いている会話とは、話している人物と、話す順の会話の行のListと、今読んでいる行の位置(0から数える)の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 開いている会話 {
    人物: 人物の識別子,
    行list: Vec<台本の台詞の行>, // 空でない
    行の位置: usize,             // 行listの中にある
}

impl M不変Data for 開いている会話 {}
impl MModelState for 開いている会話 {}

impl 開いている会話 {
    /// @explain 人物と、最初の行と、続きの行から、最初の行を読む位置で開いた会話を作る。行は、台本が持つ行からここで1回だけ複製する。
    pub(super) fn new(人物: 人物の識別子, 最初の行: &台本の台詞の行, 続きの行list: &[台本の台詞の行]) -> Self {
        let 行list = std::iter::once(最初の行).chain(続きの行list).cloned().collect();
        Self { 人物, 行list, 行の位置: 0 }
    }

    /// @explain 次の行を読む位置へ進めた会話。今が最後の行なら、続く会話は無い。
    #[must_use]
    pub(super) fn 次の行へ進む(self) -> Option<Self> {
        let 次の位置 = self.行の位置.saturating_add(1);
        (次の位置 < self.行list.len()).then_some(Self { 行の位置: 次の位置, ..self })
    }

    /// @explain 相手と会話の行のListと今の位置を、借りて見せる値にする。
    pub(super) fn to様子(&self) -> 開いている会話の様子<'_> {
        開いている会話の様子::from人物と行listと行の位置(&self.人物, &self.行list, self.行の位置)
    }
}
