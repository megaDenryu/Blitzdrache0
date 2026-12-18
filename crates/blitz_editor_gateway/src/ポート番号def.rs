//! @explain @contract ポート番号。0(OS に選ばせる指定)は含まない。ランダムは別の方式で表す。

use std::fmt;

/// @explain ポート番号とは、待ち受けている TCP のポートの、1以上の番号のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ポート番号(u16);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ポート番号の生成Error {
    /// @explain @contract 0 は OS に選ばせる指定であり、ポート番号にしない。
    #[error("ポート番号に0は使えない(OS に選ばせるときはランダムの方式を使う)")]
    零,
}

impl ポート番号 {
    /// @explain @contract 1以上の番号からポート番号を作る。0 は拒む。
    pub fn try_new(番号: u16) -> Result<Self, ポート番号の生成Error> {
        if 番号 == 0 {
            return Err(ポート番号の生成Error::零);
        }
        Ok(Self(番号))
    }

    pub fn 番号(&self) -> u16 {
        self.0
    }
}

impl fmt::Display for ポート番号 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き先, "{}", self.0)
    }
}
