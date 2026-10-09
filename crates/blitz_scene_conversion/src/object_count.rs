//! 描画対象数: 計測用に生成する描画対象の件数。

use blitz_design::{MValueObject, M不変Data};
use thiserror::Error;

/// 描画対象数が受け取れない値だったこと。
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum 描画対象数の生成Error {
    /// 0件を渡した。
    #[error("1以上でなければならない")]
    零件は受けない,
}

impl M不変Data for 描画対象数の生成Error {}
impl MValueObject for 描画対象数の生成Error {}

/// 計測のために複製する描画対象の件数。1以上である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 描画対象数(u32);

impl M不変Data for 描画対象数 {}
impl MValueObject for 描画対象数 {}

impl 描画対象数 {
    /// 件数を検証して描画対象数を作る。0は拒む。
    pub fn 生成する(値: u32) -> Result<Self, 描画対象数の生成Error> {
        if 値 == 0 { Err(描画対象数の生成Error::零件は受けない) } else { Ok(Self(値)) }
    }

    /// 走査の件数として使うために`usize`へ写す。
    pub fn 件数として取り出す(self) -> usize {
        usize::try_from(self.0).unwrap_or_else(|_| panic!("描画対象数がusizeに収まらない: {}", self.0))
    }
}
