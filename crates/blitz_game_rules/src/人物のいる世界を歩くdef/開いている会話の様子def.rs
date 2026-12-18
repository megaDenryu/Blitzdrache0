//! @explain @see 開いている会話の様子: 町の会話が開いている会話の、相手の人物と、読んでいる行の位置と、今の行を借りて見せる値。
//! 参照: `_doc/設計/会話の台本の実行時の形とベイクの実装の設計.md`「判断6」

use blitz_person::{人物の識別子, 台本の台詞の行};

/// @explain @contract 開いている会話の様子とは、町の会話が開いている会話について、話している人物と、会話の行のListと、今読んでいる行の位置(0から数える)を借りて見せる値のことである。
/// 町の会話が持つ値を借りるだけで、所有しない。参照を持つため `M不変Data` を名乗らない。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 開いている会話の様子<'会話> {
    人物: &'会話 人物の識別子,
    行list: &'会話 [台本の台詞の行],
    行の位置: usize,
}

impl<'会話> 開いている会話の様子<'会話> {
    // @contract 行の位置が会話の行のListの中にあることを、呼ぶ側(町の会話)が保証する。開いている会話の行のListは空でない。
    pub(super) fn from人物と行listと行の位置(人物: &'会話 人物の識別子, 行list: &'会話 [台本の台詞の行], 行の位置: usize) -> Self {
        Self { 人物, 行list, 行の位置 }
    }

    pub fn 人物(&self) -> &'会話 人物の識別子 {
        self.人物
    }

    /// @explain 開いている会話の行のList(話す順)。
    pub fn 行list(&self) -> &'会話 [台本の台詞の行] {
        self.行list
    }

    /// @explain 今読んでいる行の、会話の行のListでの位置(0から数える)。
    pub fn 行の位置(&self) -> usize {
        self.行の位置
    }

    pub fn 今の行(&self) -> &'会話 台本の台詞の行 {
        match self.行list.get(self.行の位置) {
            Some(行) => 行,
            None => panic!("開いている会話の行の位置 {} が行の数 {} の外にある。町の会話が行の位置を会話の行のListの中に保つ約束を破った", self.行の位置, self.行list.len()),
        }
    }
}
