//! 記録した面から離れた位置と、面が無いときの値の選び方。

use blitz_design::M不変Data;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum 範囲の外の扱い<値> {
    記録の範囲から遠ければ既定の値 { 既定の値: 値 },
    一番近い面の値 { 面が無いときの値: 値 },
}

impl<値: Clone> M不変Data for 範囲の外の扱い<値> {}

impl<値> 範囲の外の扱い<値> {
    pub(super) fn 既定の値(&self) -> &値 {
        match self {
            Self::記録の範囲から遠ければ既定の値 { 既定の値 } => 既定の値,
            Self::一番近い面の値 { 面が無いときの値 } => 面が無いときの値,
        }
    }
}
