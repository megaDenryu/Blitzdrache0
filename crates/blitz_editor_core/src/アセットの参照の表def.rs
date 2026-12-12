use std::collections::{BTreeMap, BTreeSet};

use blitz_design::M共有される不変Data;

use crate::アセットの識別子;

/// アセットの参照の表とは、アセットの識別子から、そのファイルが中に置いてたどるアセットの識別子の集まりへの対応のことである。木のコマンドの値と足せるプレハブの一覧が `Arc` で1つの実体を共有して読むため、`M不変Data` でなく `M共有される不変Data` を名乗る(`MValueObject` は `M不変Data` を上位トレイトに持つので名乗れない)。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct アセットの参照の表 {
    参照先map: BTreeMap<アセットの識別子, BTreeSet<アセットの識別子>>,
}

impl M共有される不変Data for アセットの参照の表 {}

impl アセットの参照の表 {
    pub(crate) fn from保存した参照と開いている参照(
        保存した参照: impl IntoIterator<Item = (アセットの識別子, BTreeSet<アセットの識別子>)>,
        開いている参照: impl IntoIterator<Item = (アセットの識別子, BTreeSet<アセットの識別子>)>,
    ) -> Self {
        let mut 参照先map: BTreeMap<_, _> = 保存した参照.into_iter().collect();
        参照先map.extend(開いている参照);
        Self { 参照先map }
    }

    /// 置く側が置かれる側を参照すると、置く側に戻る閉路ができるか。
    pub fn 参照を足すと閉路ができるか(&self, 置く側: アセットの識別子, 置かれる側: アセットの識別子) -> bool {
        let mut 訪れた識別子set = BTreeSet::from([置かれる側]);
        let mut たどる識別子list = vec![置かれる側];
        while let Some(識別子) = たどる識別子list.pop() {
            if 識別子 == 置く側 {
                return true;
            }
            if let Some(参照先set) = self.参照先map.get(&識別子) {
                for &参照先 in 参照先set {
                    if 訪れた識別子set.insert(参照先) {
                        たどる識別子list.push(参照先);
                    }
                }
            }
        }
        false
    }
}
