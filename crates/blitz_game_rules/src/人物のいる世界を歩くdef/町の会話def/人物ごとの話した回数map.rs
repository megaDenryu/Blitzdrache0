//! @contract @see 人物ごとの話した回数Map: 人物の識別子ごとに、次に話しかけたときの話した回数を持つ Map。登録されていない人物は1回目である。
//! 回数を数えるのは会話を開いた時であり、場面が変わった人物を1回目へ戻すのは時点を変える町の会話である。この Map はどちらの判断も持たない。
//! 参照: `_doc/設計/会話の台本の実行時の形とベイクの実装の設計.md`「判断5」「判断6」

use std::collections::BTreeMap;

use blitz_design::{MModelState, M不変Data};
use blitz_person::人物の識別子;
use blitz_rpg_conversation::話した回数;

/// @explain @contract 人物ごとの話した回数Mapとは、人物の識別子ごとに、その人物に次に話しかけたときの話した回数を持つ Map のことである。
/// 載るのは、話しかけてから1回目へ戻されていない人物だけであり、載っていない人物は1回目である。
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct 人物ごとの話した回数Map {
    次に話す回数map: BTreeMap<人物の識別子, 話した回数>,
}

impl M不変Data for 人物ごとの話した回数Map {}
impl MModelState for 人物ごとの話した回数Map {}

impl 人物ごとの話した回数Map {
    /// @explain 人物に次に話しかけたときの話した回数。載っていなければ1回目である。
    pub(super) fn 次に話すときの回数(&self, 人物: &人物の識別子) -> 話した回数 {
        self.次に話す回数map.get(人物).copied().unwrap_or_default()
    }

    #[must_use]
    pub(super) fn with話した回数を進めた(self, 人物: &人物の識別子) -> Self {
        let 次の回数 = self.次に話すときの回数(人物).次の回数();
        let mut 次に話す回数map = self.次に話す回数map;
        次に話す回数map.insert(人物.clone(), 次の回数);
        Self { 次に話す回数map }
    }

    #[must_use]
    pub(super) fn with1回目へ戻した<'人物>(self, 人物list: impl IntoIterator<Item = &'人物 人物の識別子>) -> Self {
        let mut 次に話す回数map = self.次に話す回数map;
        for 人物 in 人物list {
            次に話す回数map.remove(人物);
        }
        Self { 次に話す回数map }
    }
}
