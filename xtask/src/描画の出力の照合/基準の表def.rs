//! @explain @purpose 基準Map: 書き出した検収の入口ごとに、2回の実行で一致した出力を持つ表。照合はこの表の全件を相手に突き合わせる。
//!
//! 入口から出力への対応を名前のある型にするのは、表のファイルへ書く側と読み戻す側と照合する側の3つが同じ形を受け渡すためである。

use std::collections::BTreeMap;

use super::入口の出力def::入口の出力;
use super::検収の入口def::検収の入口;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 基準Map(BTreeMap<検収の入口, 入口の出力>);

impl 基準Map {
    pub(crate) fn new(入口ごとの出力: BTreeMap<検収の入口, 入口の出力>) -> Self {
        Self(入口ごとの出力)
    }

    // @contract 入口の基準の出力。表に無い入口は無いことを返し、照合する側が違反にする。
    pub(super) fn 入口の出力(&self, 入口: 検収の入口) -> Option<&入口の出力> {
        self.0.get(&入口)
    }

    pub(super) fn 入口を並べる(&self) -> impl Iterator<Item = (検収の入口, &入口の出力)> {
        self.0.iter().map(|(入口, 出力)| (*入口, 出力))
    }

    pub(super) fn ファイルの本数(&self) -> usize {
        self.0.values().map(入口の出力::ファイルの本数).sum()
    }

    pub(super) fn 報告の項目の件数(&self) -> usize {
        self.0.values().map(入口の出力::報告の項目の件数).sum()
    }
}
