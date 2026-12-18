//! @explain @purpose 見た目の持ち主Kind: 見た目のプレハブが、部品・建物・動物のどれの見た目かの区別。書く先のフォルダーと、報告の見出しを決める。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 見た目の持ち主Kind {
    /// @explain 部品1種類の見た目。建物の見た目のプレハブの中から、インスタンスとして指される。
    部品,
    /// @explain @coupled 置ける建物1件の見た目。層3の置ける建物の表の識別子から指される。
    建物 { 置いた部品の数: usize },
    /// @explain @coupled 置ける動物1件の見た目。層3の置ける動物の表の識別子から指される。
    動物,
}

impl M不変Data for 見た目の持ち主Kind {}
impl MValueObject for 見た目の持ち主Kind {}

impl 見た目の持ち主Kind {
    pub(crate) fn 報告の名前(self) -> &'static str {
        match self {
            Self::部品 => "部品",
            Self::建物 { .. } => "建物",
            Self::動物 => "動物",
        }
    }
}
