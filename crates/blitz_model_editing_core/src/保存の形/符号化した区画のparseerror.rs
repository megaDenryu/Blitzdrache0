//! 保存の形に書いた区画の塊を、画像の区画として読めない理由。

use blitz_design::{MValueObject, M不変Data};

/// 符号化した区画のparseErrorとは、保存の形に書いた区画1つの塊(区画の画素を PNG に符号化したバイト列)を、その位置の画像の区画として読めない理由のことである。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 符号化した区画のparseError {
    /// 塊のバイト列が PNG として読めない。
    #[error("区画のバイト列を PNG として読めない: {説明}")]
    PNGとして読めない {
        /// 読めなかった理由の文。
        説明: String,
    },
    /// PNG の画素が、8ビットの RGBA でない。
    #[error("区画の PNG の画素が8ビットの RGBA でない")]
    画素の形が8ビットのRGBAでない,
    /// PNG の幅と高さが、その位置の区画が持つべき幅と高さと違う。
    #[error("区画の PNG の寸法{読んだ幅}×{読んだ高さ}画素が、その位置の区画の寸法{位置の幅}×{位置の高さ}画素と違う")]
    寸法が位置に合わない {
        /// PNG から読んだ幅。
        読んだ幅: u32,
        /// PNG から読んだ高さ。
        読んだ高さ: u32,
        /// その位置の区画が持つべき幅。
        位置の幅: u16,
        /// その位置の区画が持つべき高さ。
        位置の高さ: u16,
    },
}

impl M不変Data for 符号化した区画のparseError {}
impl MValueObject for 符号化した区画のparseError {}

impl 符号化した区画のparseError {
    // 外部のクレート `image` の復号の失敗を、PNG として読めない理由にする。
    pub(super) fn from画像の復号の失敗(理由: image::ImageError) -> Self {
        Self::PNGとして読めない { 説明: 理由.to_string() }
    }
}
