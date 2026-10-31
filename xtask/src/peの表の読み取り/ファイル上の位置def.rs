//! ファイル上の位置: PE のファイルの先頭から数えた、バイトの位置。
//!
//! 読み込んだ後のメモリ上の位置を表す相対仮想アドレスとは、別の型にする。取り違えて読むと、別の場所の表を読んで、合格にすべきでない実行ファイルを合格にするためである。
//! 相対仮想アドレスからこの型への変換は、区画の表だけが行う。

use std::fmt;
use std::ops::{Add, AddAssign};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ファイル上の位置(u64);

impl ファイル上の位置 {
    /// ファイルの先頭。
    pub(super) const 先頭: Self = Self(0);

    /// ファイルの先頭から数えた距離(バイト)で表した位置。
    pub(super) const fn from先頭からの距離(距離: u64) -> Self {
        Self(距離)
    }

    /// ファイルの先頭から数えた距離(バイト)。範囲の確かめと、バイト列の添字への変換だけが使う。
    pub(super) const fn 先頭からの距離(self) -> u64 {
        self.0
    }
}

impl Add<u64> for ファイル上の位置 {
    type Output = Self;

    fn add(self, 距離: u64) -> Self {
        Self(self.0 + 距離)
    }
}

impl AddAssign<u64> for ファイル上の位置 {
    fn add_assign(&mut self, 距離: u64) {
        self.0 += 距離;
    }
}

impl fmt::Display for ファイル上の位置 {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き手, "{}", self.0)
    }
}
