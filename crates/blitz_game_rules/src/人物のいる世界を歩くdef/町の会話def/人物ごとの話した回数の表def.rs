//! 人物ごとの話した回数の表: 人物の識別子ごとに、次に話しかけたときの話した回数を持つ表。表に無い人物は1回目である。
//! 回数を数えるのは会話を開いた時であり、場面が変わった人物を1回目へ戻すのは時点を変える町の会話である。この表はどちらの判断も持たない。
//! 参照: `_doc/設計/会話の台本の実行時の形とベイクの実装の設計.md`「判断5」「判断6」

use std::collections::BTreeMap;

use blitz_design::{MModelState, M不変Data};
use blitz_person::人物の識別子;
use blitz_rpg_conversation::話した回数;

/// 人物ごとの話した回数の表とは、人物の識別子ごとに、その人物に次に話しかけたときの話した回数を持つ表のことである。
/// 表に載るのは、話しかけてから1回目へ戻されていない人物だけであり、載っていない人物は1回目である。
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct 人物ごとの話した回数の表 {
    次に話す回数: BTreeMap<人物の識別子, 話した回数>,
}

impl M不変Data for 人物ごとの話した回数の表 {}
impl MModelState for 人物ごとの話した回数の表 {}

impl 人物ごとの話した回数の表 {
    /// 人物に次に話しかけたときの話した回数。表に無ければ1回目である。
    pub(super) fn 次に話すときの回数(&self, 人物: &人物の識別子) -> 話した回数 {
        self.次に話す回数.get(人物).copied().unwrap_or_default()
    }

    /// 人物に話しかけたので、次に話しかけたときの話した回数を1つ進めた表。
    #[must_use]
    pub(super) fn with話した回数を進めた(self, 人物: &人物の識別子) -> Self {
        let 次の回数 = self.次に話すときの回数(人物).次の回数();
        let mut 次に話す回数 = self.次に話す回数;
        次に話す回数.insert(人物.clone(), 次の回数);
        Self { 次に話す回数 }
    }

    /// 渡した人物たちの話した回数を1回目へ戻した表。渡さなかった人物の回数は保つ。
    #[must_use]
    pub(super) fn with一回目へ戻した<'人物>(self, 人物list: impl IntoIterator<Item = &'人物 人物の識別子>) -> Self {
        let mut 次に話す回数 = self.次に話す回数;
        for 人物 in 人物list {
            次に話す回数.remove(人物);
        }
        Self { 次に話す回数 }
    }
}
