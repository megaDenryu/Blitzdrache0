//! 保存の形の版の番号。エディターが保存するファイル(世界のファイル・タイムライン・物語帳・仕様データ・利用者ごとの設定など)は、どれも自分の保存の形の版を持つ。
//! この型は、ファイルから読んだ版と、形式が宣言する読める版の両方を表す。読んだ版は 0 や読める範囲の外の値でもありうるため、new では値の検査をせず、そのまま受け取る。
//! 読めるかの判定は `読める保存の形の版の範囲` が持つ。
//! 参照: `_doc/設計/ファイル形式の版の設計.md`。

use blitz_design::{MValueObject, M不変Data};

/// 保存の形の版の番号とは、保存の形が変わるたびに1つ増やす、1から始まる整数のことである。ファイルから読んだ値は 0 でもありうる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 保存の形の版の番号(u32);

impl M不変Data for 保存の形の版の番号 {}
impl MValueObject for 保存の形の版の番号 {}

impl 保存の形の版の番号 {
    /// 番号から作る。形式の宣言では定数として、読み込みではファイルから読んだ値で作る。
    pub const fn new(番号: u32) -> Self {
        Self(番号)
    }

    /// 版の番号。ファイルへ書くときと、形式ごとの版の型へ振り分けるときに読む。
    pub const fn 番号(&self) -> u32 {
        self.0
    }
}

impl From<u16> for 保存の形の版の番号 {
    fn from(番号: u16) -> Self {
        Self(u32::from(番号))
    }
}

impl std::fmt::Display for 保存の形の版の番号 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
