//! 画像の寸法の生成Error: 渡した幅か高さが、画像の寸法として使えない理由。

use blitz_design::{MValueObject, M不変Data};

/// 画像の寸法の生成Errorとは、渡した幅か高さが1以上の上限以下に収まらず、画像の寸法として使えない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 画像の寸法の生成Error {
    /// 幅が1以上の上限以下でない。
    #[error("画像の幅{幅}画素は使えない(1以上{上限}以下である)")]
    幅が範囲の外 {
        /// 渡した幅。
        幅: u32,
        /// 幅の上限。
        上限: u16,
    },
    /// 高さが1以上の上限以下でない。
    #[error("画像の高さ{高さ}画素は使えない(1以上{上限}以下である)")]
    高さが範囲の外 {
        /// 渡した高さ。
        高さ: u32,
        /// 高さの上限。
        上限: u16,
    },
}

impl M不変Data for 画像の寸法の生成Error {}
impl MValueObject for 画像の寸法の生成Error {}
