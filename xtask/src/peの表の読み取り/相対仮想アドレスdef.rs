//! @explain @purpose @contract @external 相対仮想アドレス: PE を読み込んだ後のメモリ上の位置を、読み込み先の先頭からの距離で表した値。
//!
//! ファイル上の位置とは、別の型にする。表を指す項目はどれも相対仮想アドレスで書かれており、区画の表を通さずファイル上の位置として読むと、別の場所を読むためである。
//! 零は、指す表が無いことを表す。

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 相対仮想アドレス(u32);

impl 相対仮想アドレス {
    /// @explain ファイルから読んだ32ビットの値を、相対仮想アドレスとして読む。
    pub(super) const fn from32ビットの値(値: u32) -> Self {
        Self(値)
    }

    /// @explain 表が無いことを表す零か。
    pub(super) const fn 零か(self) -> bool {
        self.0 == 0
    }

    /// @contract 読み込み先の先頭から数えた距離(バイト)。区画の中の距離の計算だけが使う。
    pub(super) fn 先頭からの距離(self) -> u64 {
        u64::from(self.0)
    }
}

impl fmt::LowerHex for 相対仮想アドレス {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::LowerHex::fmt(&self.0, 書き手)
    }
}
