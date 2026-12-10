//! 材質の捨てた欄Kind: エディターの材質に写せず、取り込みが捨てる glTF の材質の欄の種類。

use blitz_design::{MValueObject, M不変Data};

/// 材質の捨てた欄Kindとは、エディターの材質(名前・基本色・基本色の画像・粗さ・金属度だけを持つ)に写せず、取り込みが捨てる glTF の材質の欄の種類のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum 材質の捨てた欄Kind {
    /// 基本色の係数のアルファ(1でない)。
    基本色のアルファ,
    /// アルファの扱い(OPAQUE でない)。
    アルファの扱い,
    /// 金属度と粗さの画像。
    金属度と粗さの画像,
    /// 法線の画像。
    法線の画像,
    /// 遮蔽の画像。
    遮蔽の画像,
    /// 発光(係数が0でないか、画像がある)。
    発光,
    /// TEXCOORD_0 でない UV を使う基本色の画像。
    別のUVを使う基本色の画像,
}

impl M不変Data for 材質の捨てた欄Kind {}
impl MValueObject for 材質の捨てた欄Kind {}

impl 材質の捨てた欄Kind {
    /// 利用者に見せる欄の名前。
    pub fn 名前(&self) -> &'static str {
        match self {
            Self::基本色のアルファ => "基本色のアルファ",
            Self::アルファの扱い => "アルファの扱い",
            Self::金属度と粗さの画像 => "金属度と粗さの画像",
            Self::法線の画像 => "法線の画像",
            Self::遮蔽の画像 => "遮蔽の画像",
            Self::発光 => "発光",
            Self::別のUVを使う基本色の画像 => "TEXCOORD_0 でない UV を使う基本色の画像",
        }
    }
}
