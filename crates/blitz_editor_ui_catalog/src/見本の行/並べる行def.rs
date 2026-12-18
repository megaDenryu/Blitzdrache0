//! @explain 並べる行: カタログの表の行。入力の行・表示の行・容器の行・エディターのボタンの行・役割のボタンの行・エディターの部品の組み合わせの行の6つの列挙のどれか1つである。
//! 行は、SengenEgui の部品の3つの分類(`入力の部品`・`表示の部品`・`容器`)と、エディターが装飾を上書きしたボタンと、ボタンの役割と、エディターの代表的な部品の組み合わせごとに、節に分けて並べる。

use blitz_design::{MValueObject, M不変Data};

use super::インスペクターの見本の行def::インスペクターの見本の行;
use super::エディターのボタンの行def::エディターのボタンの行;
use super::エディターの部品の組み合わせの行def::エディターの部品の組み合わせの行;
use super::ファイルの種類の記号の行def::ファイルの種類の記号の行;
use super::値の欄の見本の行def::値の欄の見本の行;
use super::入力の行def::入力の行;
use super::容器の行def::容器の行;
use super::役割のボタンの行def::役割のボタンの行;
use super::表示の行def::表示の行;
use super::記号の行def::記号の行;

/// @explain 並べる行とは、カタログの表の行であり、SengenEgui の部品の選択肢1つか、エディターが装飾を上書きしたボタンの種類1つか、ボタンの役割1つか、エディターの代表的な部品の組み合わせ1つか、記号の見本1つか、値の欄の見本1つに当たる行のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum 並べる行 {
    入力(入力の行),
    表示(表示の行),
    容器(容器の行),
    エディターのボタン(エディターのボタンの行),
    役割のボタン(役割のボタンの行),
    エディターの部品の組み合わせ(エディターの部品の組み合わせの行),
    記号(記号の行),
    役割の記号のボタン(役割のボタンの行),
    ファイルの種類の記号(ファイルの種類の記号の行),
    値の欄(値の欄の見本の行),
    インスペクターの見本(インスペクターの見本の行),
}
impl M不変Data for 並べる行 {}
impl MValueObject for 並べる行 {}

impl 並べる行 {
    /// @explain 行の名前。SengenEgui の部品の選択肢の名前か、エディターのボタンの種類の名前か、部品の組み合わせの名前である。
    pub(crate) const fn 名前(self) -> &'static str {
        match self {
            Self::入力(行) => 行.名前(),
            Self::表示(行) => 行.名前(),
            Self::容器(行) => 行.名前(),
            Self::エディターのボタン(行) => 行.名前(),
            Self::役割のボタン(行) => 行.名前(),
            Self::エディターの部品の組み合わせ(行) => 行.名前(),
            Self::記号(行) => 行.名前(),
            Self::役割の記号のボタン(行) => 行.記号のボタンの行の名前(),
            Self::ファイルの種類の記号(行) => 行.名前(),
            Self::値の欄(行) => 行.名前(),
            Self::インスペクターの見本(行) => 行.名前(),
        }
    }

    /// @explain 表の行の見出しに出す文。役割のボタンの行は、役割の名前と何の操作に使う役割かを書いた文を出し、ほかの行は行の名前を出す。
    pub(crate) const fn 見出し(self) -> &'static str {
        match self {
            Self::役割のボタン(行) => 行.見出し(),
            Self::役割の記号のボタン(行) => 行.記号のボタンの行の見出し(),
            Self::入力(_) | Self::表示(_) | Self::容器(_) | Self::エディターのボタン(_) | Self::エディターの部品の組み合わせ(_) | Self::記号(_) | Self::ファイルの種類の記号(_) | Self::値の欄(_) | Self::インスペクターの見本(_) => {
                self.名前()
            }
        }
    }

    /// @explain マスの見本のパネルを並べる容器へ、画面の描き手の組の枠の描き手を当てる行か。この行のマスの注記には、枠の描き手を当てた旨を添える。
    pub(crate) const fn 枠の描き手を当てる行か(self) -> bool {
        match self {
            Self::入力(_) | Self::表示(_) | Self::エディターのボタン(_) | Self::役割のボタン(_) | Self::記号(_) | Self::役割の記号のボタン(_) | Self::ファイルの種類の記号(_) | Self::値の欄(_) => false,
            Self::容器(行) => 行.枠の描き手を当てる行か(),
            Self::エディターの部品の組み合わせ(行) => 行.枠の描き手を当てる行か(),
            Self::インスペクターの見本(_) => true,
        }
    }

    /// @explain @purpose マスの見本の下に、描き手の呼ばれ方と文字の計測結果の注記を出す行か。インスペクターの見本の行は、評価の絵として読まれるため出さない(注記が見本の一部と読まれ、頁に収まらない原因にもなるため)。部品ごとの計測は、ほかの節の行が出している。
    pub(crate) const fn 計測の注記を出す行か(self) -> bool {
        match self {
            Self::入力(_)
            | Self::表示(_)
            | Self::容器(_)
            | Self::エディターのボタン(_)
            | Self::役割のボタン(_)
            | Self::エディターの部品の組み合わせ(_)
            | Self::記号(_)
            | Self::役割の記号のボタン(_)
            | Self::ファイルの種類の記号(_)
            | Self::値の欄(_) => true,
            Self::インスペクターの見本(_) => false,
        }
    }

    /// @explain マスの見本へ、画面のデザインの部品の描き手を当てる行か。ランチャーのボタンの行は、ランチャーが部品の描き手を当てないため偽である。部品の描き手を当てる頁(ミュシャ風)では、偽の行のマスに見本を置かず、理由を出す。
    pub(crate) const fn 部品の描き手を当てる行か(self) -> bool {
        match self {
            Self::入力(_)
            | Self::表示(_)
            | Self::容器(_)
            | Self::役割のボタン(_)
            | Self::エディターの部品の組み合わせ(_)
            | Self::記号(_)
            | Self::役割の記号のボタン(_)
            | Self::ファイルの種類の記号(_)
            | Self::値の欄(_)
            | Self::インスペクターの見本(_) => true,
            Self::エディターのボタン(行) => 行.種類().部品の描き手を当てる画面のボタンか(),
        }
    }
    /// @explain @contract 分類ごとの節に分けた全部の行。表の上から並べる順である。
    pub(crate) fn 節list() -> Vec<行の節> {
        vec![
            行の節::from見出しと行("入力の部品", 入力の行::全部.iter().copied().map(Self::入力).collect()),
            行の節::from見出しと行("表示の部品", 表示の行::全部.iter().copied().map(Self::表示).collect()),
            行の節::from見出しと行("容器", 容器の行::全部.iter().copied().map(Self::容器).collect()),
            行の節::from見出しと行("エディターのボタン", エディターのボタンの行::全部.iter().copied().map(Self::エディターのボタン).collect()),
            行の節::from見出しと行("役割のボタン", 役割のボタンの行::全部.iter().copied().map(Self::役割のボタン).collect()),
            行の節::from見出しと行("エディターの部品の組み合わせ", エディターの部品の組み合わせの行::全部.iter().copied().map(Self::エディターの部品の組み合わせ).collect()),
            行の節::from見出しと行("記号", Self::記号の節の行list()),
            行の節::from見出しと行("値の欄", 値の欄の見本の行::全部.iter().copied().map(Self::値の欄).collect()),
            行の節::from見出しと行("インスペクターの見本", インスペクターの見本の行::全部.iter().copied().map(Self::インスペクターの見本).collect()),
        ]
    }

    // @explain 記号の節の行。記号の一覧とツールバーの見え方、役割ごとの記号のボタン、ファイルの種類ごとの記号の順に並べる。
    fn 記号の節の行list() -> Vec<Self> {
        記号の行::全部
            .iter()
            .copied()
            .map(Self::記号)
            .chain(役割のボタンの行::全部.iter().copied().map(Self::役割の記号のボタン))
            .chain(ファイルの種類の記号の行::全部.iter().copied().map(Self::ファイルの種類の記号))
            .collect()
    }
}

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

    pub(crate) const fn 見出し(&self) -> &'static str {
        self.見出し
    }

    pub(crate) fn 行list(&self) -> &[並べる行] {
        &self.行list
    }
}
