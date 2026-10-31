//! PEの表: PE のファイル1つから読んだ、公開表の要約と取り込みの表。この読み取りの入口である。
//!
//! 公開表は無いことがある(実行ファイルは公開表を持たないのがふつうである)ため、`Option` で持つ。取り込みの表は、無ければ空の並びである。

use blitz_file::絶対ファイルパス;

use super::peのイメージdef::PEのイメージ;
use super::peの表のparseerrordef::PEの表のparseError;
use super::公開表の要約def::公開表の要約;
use super::取り込みの表def::PEの取り込みの表;

#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "peの表def/peの表足場tests.rs"]
mod peの表足場tests;
#[cfg(test)]
#[path = "peの表def/peの表足場test準備.rs"]
mod peの表足場test準備;

#[derive(Debug)]
pub struct PEの表 {
    公開表: Option<公開表の要約>,
    取り込みの表: PEの取り込みの表,
}

impl PEの表 {
    /// ファイルのバイト列を解析する。PEでない・対応しない形・範囲の外を指す表・途中で切れた表は、エラーを返す。
    pub fn try_parseバイト列(バイト列: &[u8]) -> Result<Self, PEの表のparseError> {
        let イメージ = PEのイメージ::try_parseバイト列(バイト列)?;
        Ok(Self {
            公開表: 公開表の要約::try_fromイメージ(&イメージ)?,
            取り込みの表: PEの取り込みの表::try_fromイメージ(&イメージ)?,
        })
    }

    /// ファイルを読んで解析する。
    pub fn try_readファイル(ファイル: &絶対ファイルパス) -> Result<Self, PEの表のparseError> {
        let バイト列 = ファイル.try_読む().map_err(|エラー| PEの表のparseError::ファイルを読めなかった { パス: ファイル.clone(), エラー })?;
        Self::try_parseバイト列(&バイト列)
    }

    /// 公開表の要約。公開表が無ければ None である。
    pub const fn 公開表(&self) -> Option<公開表の要約> {
        self.公開表
    }

    pub const fn 取り込みの表(&self) -> &PEの取り込みの表 {
        &self.取り込みの表
    }
}
