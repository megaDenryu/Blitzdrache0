//! @purpose @explain @see 容れ物の形式のファイルの先頭8バイトに書く、種類ごとに決まった値。読む前に別の種類のファイルを見分ける。
//! 利用者へ見せる表記は、8バイトがどれも ASCII の見える文字ならその文字列(`BLITZPFB` など)であり、そうでなければ文字として読めないことを言う。別の種類のファイルを開いたときのお知らせ欄の文が、バイト値の列にならないためである。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md`「判断4」。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

/// @purpose @explain 容れ物の固定の識別値とは、容れ物の形式のファイルの先頭8バイトに書く、種類ごとに決まった値のことである。別の種類のファイルを、読む前に見分ける。プレハブは `BLITZPFB` である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 容れ物の固定の識別値([u8; 8]);

impl M不変Data for 容れ物の固定の識別値 {}
impl MValueObject for 容れ物の固定の識別値 {}

impl 容れ物の固定の識別値 {
    /// @explain 8バイトから作る。種類ごとの定数として書くか、ファイルの先頭から読んだ8バイトで作る。
    pub const fn from8バイト(バイト列: [u8; 8]) -> Self {
        Self(バイト列)
    }

    /// @explain ファイルへ書く8バイト。
    pub const fn バイト列(&self) -> [u8; 8] {
        self.0
    }
}

impl fmt::Display for 容れ物の固定の識別値 {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.0.iter().all(u8::is_ascii_graphic) {
            return write!(フォーマッタ, "(文字として読めない値)");
        }
        self.0.iter().try_for_each(|バイト| write!(フォーマッタ, "{}", char::from(*バイト)))
    }
}
