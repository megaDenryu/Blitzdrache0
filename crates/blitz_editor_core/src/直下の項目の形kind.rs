//! 直下の項目の形Kind: プロジェクトフォルダーの直下の項目が、ファイルかフォルダーかの区別。

use blitz_design::{MValueObject, M不変Data};

/// 直下の項目の形Kindとは、直下の項目が、ファイルかフォルダーかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 直下の項目の形Kind {
    /// 1つのファイル。
    ファイル,
    /// 中に物を置くフォルダー。
    フォルダー,
}

impl M不変Data for 直下の項目の形Kind {}
impl MValueObject for 直下の項目の形Kind {}
