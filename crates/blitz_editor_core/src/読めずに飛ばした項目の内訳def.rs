//! @explain @purpose プロジェクトフォルダーの下をたどったときに、読めずに飛ばした項目の数を、自動保存のファイルの復旧の候補になり得たものと、そうでないものに分けて持つ値。
//!
//! 復旧は、自動保存のファイルとは無関係な項目の読めなさを知らされても、探せなかった自動保存のファイルがあるかを判断できない。そのため、復旧は前者だけを読み、エクスプローラーの中身は合計を読む。

use blitz_design::{MValueObject, M不変Data};

/// @explain 読めずに飛ばした項目の内訳とは、読めずに飛ばした項目の数を、自動保存のファイルの復旧の候補になり得たものの数と、そうでないものの数に分けたもののことである。候補になり得たものは、読めなかったディレクトリと、名前が自動保存のファイルなのに実体を確認できなかったファイルである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct 読めずに飛ばした項目の内訳 {
    自動保存の候補になり得た数: usize,
    それ以外の数: usize,
}

impl M不変Data for 読めずに飛ばした項目の内訳 {}
impl MValueObject for 読めずに飛ばした項目の内訳 {}

impl 読めずに飛ばした項目の内訳 {
    #[must_use]
    pub(crate) fn with自動保存の候補になり得た数(self, 数: usize) -> Self {
        Self {
            自動保存の候補になり得た数: 数, ..self
        }
    }

    #[must_use]
    pub(crate) fn withそれ以外の数(self, 数: usize) -> Self {
        Self { それ以外の数: 数, ..self }
    }

    // @explain 復旧が読む数。探せなかった自動保存のファイルがありうるかを判断するために使う。
    pub(crate) fn 自動保存の候補になり得た数(&self) -> usize {
        self.自動保存の候補になり得た数
    }

    // @explain エクスプローラーの中身が読む数。見せていない項目がありうるかを判断するために使う。
    pub(crate) fn calc合計(&self) -> usize {
        self.自動保存の候補になり得た数 + self.それ以外の数
    }
}
