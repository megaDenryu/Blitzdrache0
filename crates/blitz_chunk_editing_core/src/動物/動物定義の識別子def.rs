//! @proof @contract @see 動物定義の識別子: 置ける動物定義の表にある1種類を指す名前。表の1件(キツネ)だけを選択肢に持つため、この型の値を持つ配置は、必ず表にある定義を指す。
//! 保存の形の名前は `表記` が返し、一覧とインスペクターと棚に出す名前は `表示名` が返す。
//! 保存の形から読むときに表に無い名前を見つけたら、未知の動物定義として開くのを拒む(`_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「動物」)。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::アセットの識別子;

use crate::動物定義;

/// @proof 動物定義の識別子とは、置ける動物定義の表にある、キツネのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum 動物定義の識別子 {
    /// @explain キツネ(`fox`)。
    キツネ,
}

impl M不変Data for 動物定義の識別子 {}
impl MValueObject for 動物定義の識別子 {}

impl 動物定義の識別子 {
    /// @explain 全部の識別子を、棚に並べる順に並べたもの。
    pub const 全部: [Self; 1] = [Self::キツネ];

    /// @explain 名前の表記。保存の形へ書くときと、動物の識別子を組むときに使う。
    pub fn 表記(self) -> &'static str {
        match self {
            Self::キツネ => "fox",
        }
    }

    /// @explain 一覧とインスペクターと棚に出す表示名。動物の画面に出す名前を組むときにも使う。
    pub fn 表示名(self) -> &'static str {
        match self {
            Self::キツネ => "キツネ",
        }
    }

    /// @contract その識別子の動物の定義の、見た目のプレハブのアセットの識別子。置いた動物の見た目のプレハブのアセットの識別子は、この1か所から導く。見た目のプレハブがプロジェクトにあるかは、この値を知っているだけでは分からない。
    pub fn 見た目のプレハブのアセットの識別子(self) -> アセットの識別子 {
        動物定義::from識別子(self).見た目のプレハブのアセットの識別子()
    }

    /// @explain 表記が表のどれかの名前と同じなら、その識別子。表に無い表記なら無い。保存の形から読むときに使う。
    pub fn find表記(表記: &str) -> Option<Self> {
        Self::全部.into_iter().find(|識別子| 識別子.表記() == 表記)
    }
}
