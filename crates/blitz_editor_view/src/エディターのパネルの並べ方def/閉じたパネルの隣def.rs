//! @explain @purpose @see 閉じたパネルの隣: 閉じたパネルごとに、閉じたときに同じ枠にあったパネルを覚え、閉じたパネルを開き直す枠を答える表(説明書「2.6 パネルを置き直す」の、閉じたパネルは最後に置いていた枠へ戻す規則)。
//! 枠そのものでなく同じ枠にあったパネルで覚えるのは、並べ方の容器が枠に番号を持たず、枠の木が変わっても隣のパネルが開いている限りその枠を指せるためである。

use std::collections::BTreeMap;

use sengen_egui::パネルの並べ方;

use crate::パネルの番号;

/// @proof 閉じたパネルの隣Mapとは、閉じたパネルごとの、閉じたときに同じ枠にあったパネルの表のことである。
#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct 閉じたパネルの隣Map {
    隣: BTreeMap<パネルの番号, パネルの番号>,
}

impl 閉じたパネルの隣Map {
    /// @explain @contract 閉じたパネルを開き直す枠にある、閉じたときに同じ枠にあったパネル。覚えていなければ無い。
    pub(super) fn 隣(&self, 閉じたパネル: パネルの番号) -> Option<パネルの番号> {
        self.隣.get(&閉じたパネル).copied()
    }

    /// @contract @rejected @purpose @see 閉じたパネルごとに、閉じる前の並べ方で同じ枠にあったパネルのうち、一緒に閉じなかったものを覚えた値。そのようなパネルが無かったら、そのパネルの覚えを消す。
    /// 一緒に閉じたパネルを隣に選ばないのは、メインでないウインドウを閉じて中のパネルが全部閉じたとき、開き直したパネルを、もう無い枠でなくメインのウインドウのいちばん広い枠へ入れるためである(説明書「2.6 パネルを置き直す」の、最後に置いていた枠が無くなっていたとき)。
    #[must_use]
    pub(super) fn with閉じたパネル(&self, 閉じる前: &パネルの並べ方<パネルの番号>, 閉じたパネル: &[パネルの番号]) -> Self {
        let mut 隣 = self.隣.clone();
        for 閉じた in 閉じたパネル {
            let 同じ枠のパネル = 閉じる前.iter枠().find(|枠| 枠.パネルを持つか(閉じた)).and_then(|枠| 枠.タブ().iter().find(|タブ| !閉じたパネル.contains(タブ)).copied());
            match 同じ枠のパネル {
                Some(残ったパネル) => 隣.insert(*閉じた, 残ったパネル),
                None => 隣.remove(閉じた),
            };
        }
        Self { 隣 }
    }

    /// @explain 開き直したパネルの覚えを消した値。
    #[must_use]
    pub(super) fn with開いたパネル(&self, 開いた: パネルの番号) -> Self {
        let mut 隣 = self.隣.clone();
        隣.remove(&開いた);
        Self { 隣 }
    }
}
