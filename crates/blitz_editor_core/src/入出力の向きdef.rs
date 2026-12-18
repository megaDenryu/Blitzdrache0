//! @explain 保存先の入出力Errorが、書き込みと読み込みのどちらで起きたか。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 入出力の向き {
    書き込み,
    読み込み,
}

impl M不変Data for 入出力の向き {}
impl MValueObject for 入出力の向き {}

impl std::fmt::Display for 入出力の向き {
    fn fmt(&self, 書き先: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            入出力の向き::書き込み => 書き先.write_str("へ書き込めない"),
            入出力の向き::読み込み => 書き先.write_str("を読めない"),
        }
    }
}
