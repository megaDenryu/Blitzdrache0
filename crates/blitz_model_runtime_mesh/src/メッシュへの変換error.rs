//! 形からエンジンのメッシュへの変換に失敗した理由。

use std::error::Error;
use std::fmt;

use blitz_design::{MValueObject, M不変Data};
use blitz_engine::メッシュ頂点属性の生成Error;

/// メッシュへの変換Errorとは、形からエンジンのメッシュを作れなかった理由のことである。
#[derive(Debug, Clone, PartialEq)]
pub enum メッシュへの変換Error {
    /// 面が使う材質の数が、32ビットの符号なし整数で表せる上限を超えた。
    材質スロットの数が上限を超えた,
    /// 頂点かインデックスの数が、32ビットの符号なし整数で表せる上限を超えた。
    頂点かインデックスの数が上限を超えた,
    /// 計算したメッシュの面の角の位置から頂点を作れなかった。
    面の頂点を作れない {
        /// メッシュの面の列の中で0から数えた添字。
        面の添字: usize,
        /// 頂点を作れなかった理由。
        理由: メッシュ頂点属性の生成Error,
    },
}

impl M不変Data for メッシュへの変換Error {}
impl MValueObject for メッシュへの変換Error {}

impl fmt::Display for メッシュへの変換Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::材質スロットの数が上限を超えた => write!(f, "面が使う材質の数が、描画の材質スロットで扱える上限{}を超えた", u32::MAX),
            Self::頂点かインデックスの数が上限を超えた => write!(f, "計算したメッシュの頂点かインデックスの数が、描画で扱える上限{}を超えた", u32::MAX),
            Self::面の頂点を作れない { 面の添字, 理由 } => write!(f, "計算したメッシュの面(添字{面の添字})の頂点を作れない: {理由}"),
        }
    }
}

impl Error for メッシュへの変換Error {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::面の頂点を作れない { 理由, .. } => Some(理由),
            Self::材質スロットの数が上限を超えた | Self::頂点かインデックスの数が上限を超えた => None,
        }
    }
}
