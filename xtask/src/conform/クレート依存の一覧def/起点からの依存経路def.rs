// @explain @purpose 起点からの依存経路は、探索対象の一覧と起点を固定し、終点までの経路を探す。
// 起点と終点を同型の隣り合う引数へ並べず、探索の起点を受け手に持たせる。
use std::collections::BTreeSet;

use super::{クレート依存の一覧, クレート名};

pub(in crate::conform) struct 起点からの依存経路<'一覧> {
    一覧: &'一覧 クレート依存の一覧,
    起点: クレート名,
}

impl<'一覧> 起点からの依存経路<'一覧> {
    pub(super) fn 起点を指定する(一覧: &'一覧 クレート依存の一覧, 起点: &クレート名) -> Self {
        Self { 一覧, 起点: 起点.clone() }
    }

    pub(in crate::conform) fn find終点までの経路(&self, 終点: &クレート名) -> Option<Vec<クレート名>> {
        let mut 待つ経路 = vec![vec![self.起点.clone()]];
        let mut 調べたクレート = BTreeSet::new();
        while let Some(経路) = 待つ経路.pop() {
            let Some(現在) = 経路.last() else { continue };
            if 現在 == 終点 {
                return Some(経路);
            }
            if !調べたクレート.insert(現在.clone()) {
                continue;
            }
            if let Some(宣言) = self.一覧.宣言一覧.get(現在) {
                for 依存 in 宣言.依存一覧() {
                    if 依存 == 終点 || self.一覧.宣言一覧.contains_key(依存) {
                        let mut 次の経路 = 経路.clone();
                        次の経路.push(依存.clone());
                        待つ経路.push(次の経路);
                    }
                }
            }
        }
        None
    }
}
