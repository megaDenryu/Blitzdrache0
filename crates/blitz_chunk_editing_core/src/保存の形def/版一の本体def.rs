//! 保存の形の版1の本体と、版1から最新の版への変換。版1は、ネイティブ版エディターの最初の縦切りが書いた、チャンク1つの高さ場のファイルである。
//! 版1の本体は、東西の番号・南北の番号(i32)、1辺の格子点の数(u16)、1辺の長さ(f32)、高さの並び(f32)を、どれもリトルエンディアンで並べる。
//! 最新へ変換すると、区画割りが (チャンクの1辺 = 版1の1辺の長さ, 1軸あたり1チャンク, 格子解像度 = 版1の1辺の格子点の数 - 1) の世界になり、高さの並びはそのまま世界の高さの格子になる。
//! 版1のチャンクの座標は捨て、チャンク (0, 0) とする。版1の地表材質は無いため、全格子点を草だけとする。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「区画」の規則9。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

use super::世界のファイルのreadError;
use crate::{チャンクあたりの格子解像度, 一軸あたりのチャンク数, 世界のファイル, 世界の区画割り, 世界の高さの格子, 高さ場, 高さ場の格子の寸法};

const 番号1つのバイト数: usize = size_of::<i32>();
const 単精度1つのバイト数: usize = size_of::<f32>();

// 版1の本体とは、版1のファイルが持つチャンク1つの高さ場のことである。チャンクの座標は読むが持たない。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 版1の本体 {
    高さ場: 高さ場,
}

impl M不変Data for 版1の本体 {}
impl MValueObject for 版1の本体 {}

impl 版1の本体 {
    // 版1の本体のバイト列を読む。並びが版1の形に合わなければ、読めない理由を返す。
    pub(super) fn try_読む(本体: &[u8]) -> Result<Self, 世界のファイルのreadError> {
        let 足りない = 世界のファイルのreadError::見出しが足りない;
        let (_東西, 残り) = 本体.split_first_chunk::<番号1つのバイト数>().ok_or(足りない)?;
        let (_南北, 残り) = 残り.split_first_chunk::<番号1つのバイト数>().ok_or(足りない)?;
        let (点の数, 残り) = 残り.split_first_chunk::<{ size_of::<u16>() }>().ok_or(足りない)?;
        let (一辺の長さ, 残り) = 残り.split_first_chunk::<単精度1つのバイト数>().ok_or(足りない)?;
        let 寸法 = 高さ場の格子の寸法::try_new(u16::from_le_bytes(*点の数), メートル::try_new(f32::from_le_bytes(*一辺の長さ))?).map_err(世界のファイルのreadError::寸法が不正)?;
        let (高さのバイト列, 余り) = 残り.as_chunks::<単精度1つのバイト数>();
        if !余り.is_empty() {
            return Err(世界のファイルのreadError::高さの並びが4バイトで割り切れない);
        }
        let 高さの並び = 高さのバイト列.iter().map(|四バイト| メートル::try_new(f32::from_le_bytes(*四バイト))).collect::<Result<Vec<_>, _>>()?;
        let 高さ場 = 高さ場::try_from高さの並び(寸法, 高さの並び).map_err(世界のファイルのreadError::高さの並びが不正)?;
        Ok(Self { 高さ場 })
    }

    // 版1の本体を、1軸あたり1チャンクの最新の世界のファイルへ変換する。1辺の升目の数が2の冪でない版1のファイルは、世界の区画割りにできないため読めない。
    pub(super) fn try_into最新(self) -> Result<世界のファイル, 世界のファイルのreadError> {
        let 寸法 = self.高さ場.寸法();
        let 区画割り = 一軸あたりのチャンク数::try_new(1)
            .and_then(|数| Ok((数, チャンクあたりの格子解像度::try_new(寸法.一辺の格子点の数() - 1)?)))
            .and_then(|(数, 解像度)| 世界の区画割り::try_new(寸法.一辺の長さ(), 数, 解像度))
            .map_err(世界のファイルのreadError::区画割りが不正)?;
        let 格子 = 世界の高さの格子::try_from高さの並び(区画割り, self.高さ場.高さの並び().to_vec()).map_err(世界のファイルのreadError::高さの並びが不正)?;
        Ok(世界のファイル::from高さの格子(格子))
    }
}
