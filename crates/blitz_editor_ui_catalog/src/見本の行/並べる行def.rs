//! 並べる行: カタログの表の行。入力の行・表示の行・容器の行・エディターのボタンの行・エディターの並びの行の5つの列挙のどれか1つである。
//! 行は、SengenEgui の部品の3つの分類(`入力の部品`・`表示の部品`・`容器`)と、エディターが装飾を上書きしたボタンと、エディターの代表の並びごとに、節に分けて並べる。

use blitz_design::{MValueObject, M不変Data};

use super::エディターのボタンの行def::エディターのボタンの行;
use super::エディターの並びの行def::エディターの並びの行;
use super::入力の行def::入力の行;
use super::容器の行def::容器の行;
use super::表示の行def::表示の行;

/// 並べる行とは、カタログの表の行であり、SengenEgui の部品の選択肢1つか、エディターが装飾を上書きしたボタンの種類1つか、エディターの代表の並び1つに当たる行のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum 並べる行 {
    /// `入力の部品` の選択肢に当たる行。
    入力(入力の行),
    /// `表示の部品` の選択肢に当たる行。
    表示(表示の行),
    /// `容器` の選択肢に当たる行。
    容器(容器の行),
    /// エディターが装飾を上書きしたボタンの種類に当たる行。
    エディターのボタン(エディターのボタンの行),
    /// エディターの代表の並びに当たる行。
    エディターの並び(エディターの並びの行),
}
impl M不変Data for 並べる行 {}
impl MValueObject for 並べる行 {}

impl 並べる行 {
    /// 行の名前。SengenEgui の部品の選択肢の名前か、エディターのボタンの種類の名前か、並びの名前である。
    pub(crate) const fn 名前(self) -> &'static str {
        match self {
            Self::入力(行) => 行.名前(),
            Self::表示(行) => 行.名前(),
            Self::容器(行) => 行.名前(),
            Self::エディターのボタン(行) => 行.名前(),
            Self::エディターの並び(行) => 行.名前(),
        }
    }

    /// マスの見本のパネルを並べる容器へ、画面の描き手の組の枠の描き手を当てる行か。マスの注記は、枠の描き手を当てたことを添える。
    pub(crate) const fn 枠の描き手を当てる行か(self) -> bool {
        matches!(self, Self::容器(容器の行::パネルを並べる) | Self::エディターの並び(エディターの並びの行::タブの行))
    }

    /// 分類ごとの節に分けた全部の行。表の上から並べる順である。
    pub(crate) fn 節list() -> Vec<行の節> {
        vec![
            行の節::from見出しと行("入力の部品", 入力の行::全部.iter().copied().map(Self::入力).collect()),
            行の節::from見出しと行("表示の部品", 表示の行::全部.iter().copied().map(Self::表示).collect()),
            行の節::from見出しと行("容器", 容器の行::全部.iter().copied().map(Self::容器).collect()),
            行の節::from見出しと行("エディターのボタン", エディターのボタンの行::全部.iter().copied().map(Self::エディターのボタン).collect()),
            行の節::from見出しと行("エディターの並び", エディターの並びの行::全部.iter().copied().map(Self::エディターの並び).collect()),
        ]
    }
}

/// 行の節とは、同じ分類の行を、分類の名前の見出しと並べたもののことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 行の節 {
    見出し: &'static str,
    行list: Vec<並べる行>,
}
impl M不変Data for 行の節 {}
impl MValueObject for 行の節 {}

impl 行の節 {
    fn from見出しと行(見出し: &'static str, 行list: Vec<並べる行>) -> Self {
        Self { 見出し, 行list }
    }

    /// 分類の名前の見出し。
    pub(crate) const fn 見出し(&self) -> &'static str {
        self.見出し
    }

    /// 節の行。
    pub(crate) fn 行list(&self) -> &[並べる行] {
        &self.行list
    }
}
