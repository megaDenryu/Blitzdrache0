//! @contract @coupled 剛体実行状態バッファ(16バイト)の書き手と読み手。語0が運動種別の符号(0=静的・1=運動学的・2=動的)、語1が起きているか(1=起きている・0=休止している)、語2・3は詰め物である。
//! 符号の対応はここが正本であり、GPUのコピー(Issue #43)は同じ値で書く。

use super::error::剛体レイアウトの読み取りError;
use super::剛体のバイト列の読み手def::剛体のバイト列の読み手;
use super::剛体実行状態1件のバイト数;
use crate::剛体の状態と作用::{剛体, 実行状態, 運動Kind};

/// @explain 運動種別の選択肢だけを表す符号。状態(速度・蓄積器)は運動状態バッファと台帳が持つため、ここでは選択肢の区別だけを運ぶ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 運動種別の符号 {
    静的,
    運動学的,
    動的,
}

impl 運動種別の符号 {
    fn 語(self) -> u32 {
        match self {
            Self::静的 => 0,
            Self::運動学的 => 1,
            Self::動的 => 2,
        }
    }

    fn try_from語(添字: usize, 符号: u32) -> Result<Self, 剛体レイアウトの読み取りError> {
        match 符号 {
            0 => Ok(Self::静的),
            1 => Ok(Self::運動学的),
            2 => Ok(Self::動的),
            _ => Err(剛体レイアウトの読み取りError::運動種別の符号が範囲外 { 添字, 符号 }),
        }
    }

    fn 運動種別から(運動種別: &運動Kind) -> Self {
        match 運動種別 {
            運動Kind::静的 => Self::静的,
            運動Kind::運動学的 { .. } => Self::運動学的,
            運動Kind::動的 { .. } => Self::動的,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 剛体の実行状態の読み取り結果 {
    pub 運動種別: 運動種別の符号,
    pub 実行状態: 実行状態,
}

pub fn to剛体の実行状態のバイト列(剛体list: &[剛体]) -> Vec<u8> {
    let mut バイト列 = Vec::with_capacity(剛体list.len() * 剛体実行状態1件のバイト数);
    for 剛体 in 剛体list {
        let 起きているか: u32 = match 剛体.実行状態() {
            実行状態::起きている { .. } => 1,
            実行状態::休止している => 0,
        };
        for 語 in [運動種別の符号::運動種別から(剛体.運動種別()).語(), 起きているか, 0, 0] {
            バイト列.extend_from_slice(&語.to_le_bytes());
        }
    }
    バイト列
}

/// @contract 長さと2つの符号の範囲を検査して読む。
pub fn try_剛体実行状態をバイト列から読む(バイト列: &[u8]) -> Result<Vec<剛体の実行状態の読み取り結果>, 剛体レイアウトの読み取りError> {
    let 読み手 = 剛体のバイト列の読み手::try_new(バイト列, 剛体実行状態1件のバイト数)?;
    (0..読み手.件数())
        .map(|添字| {
            let 運動種別 = 運動種別の符号::try_from語(添字, 読み手.語(添字, 0))?;
            let 実行状態 = match 読み手.語(添字, 1) {
                1 => 実行状態::休止したことがなく起きている(),
                0 => 実行状態::休止している,
                符号 => return Err(剛体レイアウトの読み取りError::実行状態の符号が範囲外 { 添字, 符号 }),
            };
            Ok(剛体の実行状態の読み取り結果 { 運動種別, 実行状態 })
        })
        .collect()
}
