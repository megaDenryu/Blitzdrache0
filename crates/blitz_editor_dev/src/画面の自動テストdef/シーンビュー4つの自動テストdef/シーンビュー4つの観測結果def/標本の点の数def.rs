//! @explain @purpose @rejected 標本の点の数: 残しておいた絵の標本の1回の比べで比べた点の数とUIの下で除いた点の数の組と、一致した比べのそれをシーンビューごとに足し合わせた対応。
//! 合格したときも報告の行に出すのは、UIを描いた範囲が欄の大部分を覆うようになって少ない点で合格している状態を、editor-smoke の出力から読めるようにするためである。比べた点の割合の下限は、根拠のある値が無いため置かない。

use std::collections::BTreeMap;

use blitz_design::{MValueObject, M不変Data, M観測結果};
use blitz_editor_view::シーンビューの番号;

/// @explain 標本の点の数とは、残しておいた絵の標本の比べで比べた点の数と、覚えた描画か比べた描画のUIの下にあって除いた点の数の組のことである。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct 標本の点の数 {
    比べた: usize,
    除いた: usize,
}

impl M不変Data for 標本の点の数 {}
impl MValueObject for 標本の点の数 {}

impl 標本の点の数 {
    #[must_use]
    pub(crate) fn with比べた(self, 比べた: usize) -> Self {
        Self { 比べた, ..self }
    }

    #[must_use]
    pub(crate) fn with除いた(self, 除いた: usize) -> Self {
        Self { 除いた, ..self }
    }

    // @explain 2つの比べの点の数を足し合わせた点の数。
    #[must_use]
    fn calc和(self, 相手: Self) -> Self {
        Self {
            比べた: self.比べた + 相手.比べた,
            除いた: self.除いた + 相手.除いた,
        }
    }
}

/// @explain 標本の点の数Mapとは、シーンビューの番号ごとに、一致した比べの標本の点の数を足し合わせた対応のことである。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct 標本の点の数Map {
    点の数: BTreeMap<シーンビューの番号, 標本の点の数>,
}

impl M不変Data for 標本の点の数Map {}
impl M観測結果 for 標本の点の数Map {}

impl 標本の点の数Map {
    /// @explain 番号のシーンビューの1回の比べの点の数を足し合わせた対応。
    #[must_use]
    pub(crate) fn apply一回の比べの点の数(self, 番号: シーンビューの番号, 一回: 標本の点の数) -> Self {
        let mut 点の数 = self.点の数;
        let 足した = 点の数.get(&番号).copied().unwrap_or_default().calc和(一回);
        点の数.insert(番号, 足した);
        Self { 点の数 }
    }

    /// @explain @contract 報告の行に入れる、シーンビューごとの比べた点とUIの下で除いた点の数。シーンビューは、利用者がタブで読む題名(`シーンビューの番号::題名`)で書く。
    pub(crate) fn 表記(&self) -> String {
        if self.点の数.is_empty() {
            return "標本を比べたシーンビューが無い".to_string();
        }
        self.点の数
            .iter()
            .map(|(番号, 点の数)| format!("{}は比べた点{}・UIの下で除いた点{}", 番号.題名(), 点の数.比べた, 点の数.除いた))
            .collect::<Vec<_>>()
            .join("、")
    }
}
