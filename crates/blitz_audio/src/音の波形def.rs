//! @explain @see 音の波形: 標本化周波数とチャンネルの数と、交互に並べた16ビットの整数の標本の列。声の素材の中身である(判断1・判断3)。
//! WAV のバイト列から作る入口もここに置く。読み方そのものは `WAVの中身` が持つ。

use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};

use crate::wavの中身def::WAVの中身;
use crate::共有される標本列def::共有される標本列;
use crate::{WAVを読めないError, チャンネルの数, 標本化周波数, 音の波形の生成Error};

/// @explain @contract 音の波形とは、標本化周波数とチャンネルの数と、チャンネルを交互に並べた16ビットの整数の標本の列を持つ値のことである。標本は1つ以上あり、その数はチャンネルの数の倍数である。複製しても標本の列は共有する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 音の波形 {
    標本化周波数: 標本化周波数,
    チャンネルの数: チャンネルの数,
    標本列: Arc<共有される標本列>,
}

impl M不変Data for 音の波形 {}
impl MValueObject for 音の波形 {}

impl 音の波形 {
    /// @explain @contract 標本化周波数とチャンネルの数と標本の列から作る。標本が無いか、標本の数がチャンネルの数の倍数でなければ断る。
    pub fn try_new(標本化周波数: 標本化周波数, チャンネルの数: チャンネルの数, 標本列: Vec<i16>) -> Result<Self, 音の波形の生成Error> {
        if 標本列.is_empty() {
            return Err(音の波形の生成Error::標本が無い);
        }
        if !標本列.len().is_multiple_of(usize::from(チャンネルの数.数())) {
            return Err(音の波形の生成Error::標本の数がチャンネルの数の倍数でない {
                標本の数: 標本列.len(),
                チャンネルの数: チャンネルの数.数(),
            });
        }
        Ok(Self {
            標本化周波数,
            チャンネルの数,
            標本列: Arc::new(共有される標本列::new(標本列)),
        })
    }

    /// @explain @contract WAV のバイト列から音の波形を読む。受け取る形でなければ、どこがどう違うかを表すエラーを返す。
    pub fn try_from_wavのバイト列(バイト列: &[u8]) -> Result<Self, WAVを読めないError> {
        WAVの中身::try_parseバイト列(バイト列)?.try_into音の波形()
    }

    pub fn 標本化周波数(&self) -> 標本化周波数 {
        self.標本化周波数
    }

    pub fn チャンネルの数(&self) -> チャンネルの数 {
        self.チャンネルの数
    }

    /// @explain チャンネルを交互に並べた標本の列。
    pub fn 標本列(&self) -> &[i16] {
        self.標本列.標本列()
    }
}
