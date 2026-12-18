//! @explain 直下の項目の形Kind: プロジェクトフォルダーの直下の項目が、ファイルかフォルダーかの区別。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 直下の項目の形Kind {
    ファイル,
    フォルダー,
}

impl M不変Data for 直下の項目の形Kind {}
impl MValueObject for 直下の項目の形Kind {}
