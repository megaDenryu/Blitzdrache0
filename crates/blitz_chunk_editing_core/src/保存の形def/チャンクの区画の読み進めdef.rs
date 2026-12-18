//! @explain @coupled チャンクの区画の読み進め: チャンク1つにつき1つ書く区画(種類3から7)の内容を、先頭のチャンク座標から順に読む値。
//! 内容の途中で足りなくなったときと、読み終えた後に余りがあるときの読めない理由を、区画の種類の番号を入れて1か所で作る。
//! 書く側は、先頭のチャンク座標と件数の並べ方をこのファイルの関数で揃える。

use blitz_math::{メートル, ラジアン, 大域メートル};

use super::世界のファイルのreadError;
use super::保存の内容の読み進めdef::保存の内容の読み進め;
use super::区画kind::区画Kind;
use crate::{チャンクの格子点の範囲, チャンク座標, 世界の区画割り};

// @proof チャンクの区画の読み進めとは、チャンクごとの区画1つの内容のまだ読んでいない残りと、その区画の種類と、内容の全体の長さの組のことである。
pub(super) struct チャンクの区画の読み進め<'内容> {
    読み進め: 保存の内容の読み進め<'内容>,
    種類: 区画Kind,
    内容の長さ: usize,
}

impl<'内容> チャンクの区画の読み進め<'内容> {
    pub(super) fn from内容と種類(内容: &'内容 [u8], 種類: 区画Kind) -> Self {
        Self {
            読み進め: 保存の内容の読み進め::fromバイト列(内容),
            種類,
            内容の長さ: 内容.len(),
        }
    }

    // @explain 先頭の N バイトを読む。足りなければ、区画の内容が足りない理由を返す。
    pub(super) fn try_固定長のバイト列を切り出す<const N: usize>(&mut self) -> Result<[u8; N], 世界のファイルのreadError> {
        self.読み進め.固定長のバイト列を切り出す::<N>().ok_or(世界のファイルのreadError::区画の内容が足りない {
            区画の種類の番号: self.種類.番号()
        })
    }

    // @explain 件数(u32)を読む。
    pub(super) fn try_parse件数の4バイト(&mut self) -> Result<u32, 世界のファイルのreadError> {
        Ok(u32::from_le_bytes(self.try_固定長のバイト列を切り出す()?))
    }

    // @explain 単精度の値を読む。
    pub(super) fn try_parse単精度の4バイト(&mut self) -> Result<f32, 世界のファイルのreadError> {
        Ok(f32::from_le_bytes(self.try_固定長のバイト列を切り出す()?))
    }

    // @explain 単精度の値を読み、メートルにする。有限でなければ、単位の量が不正な理由を返す。
    pub(super) fn try_parseメートルの4バイト(&mut self) -> Result<メートル, 世界のファイルのreadError> {
        Ok(メートル::try_new(self.try_parse単精度の4バイト()?)?)
    }

    // @explain 単精度の値を読み、ラジアンにする。有限でなければ、単位の量が不正な理由を返す。
    pub(super) fn try_parseラジアンの4バイト(&mut self) -> Result<ラジアン, 世界のファイルのreadError> {
        Ok(ラジアン::try_new(self.try_parse単精度の4バイト()?)?)
    }

    // @explain 倍精度の値を読み、大域メートルにする。有限でなければ、単位の量が不正な理由を返す。
    pub(super) fn try_parse大域メートルの8バイト(&mut self) -> Result<大域メートル, 世界のファイルのreadError> {
        Ok(大域メートル::try_new(f64::from_le_bytes(self.try_固定長のバイト列を切り出す()?))?)
    }

    // @explain u16 のバイト数と UTF-8 のバイト列を読む。バイト列が UTF-8 でなければ無い。
    pub(super) fn try_parse文字列のバイト列(&mut self) -> Result<Option<String>, 世界のファイルのreadError> {
        let 長さ = u16::from_le_bytes(self.try_固定長のバイト列を切り出す()?);
        let バイト列 = (0..長さ).map(|_| self.try_固定長のバイト列を切り出す::<1>().map(|[バイト]| バイト)).collect::<Result<Vec<u8>, _>>()?;
        Ok(String::from_utf8(バイト列).ok())
    }

    // @explain 先頭のチャンク座標を読み、区画割りの範囲にする。区画割りの外の座標は読めない理由を返す。
    pub(super) fn try_parseチャンク座標の8バイト(&mut self, 区画割り: 世界の区画割り) -> Result<チャンクの格子点の範囲, 世界のファイルのreadError> {
        let 東西の番号 = i32::from_le_bytes(self.try_固定長のバイト列を切り出す()?);
        let 南北の番号 = i32::from_le_bytes(self.try_固定長のバイト列を切り出す()?);
        let 座標 = チャンク座標::原点().with東西の番号(東西の番号).with南北の番号(南北の番号);
        区画割り.チャンクの格子点の範囲(座標).ok_or(世界のファイルのreadError::区画のチャンク座標が世界の外 {
            区画の種類の番号: self.種類.番号(),
            東西の番号,
            南北の番号,
        })
    }

    // @explain @contract 先頭のチャンク座標の後ろの、内容の残りを全部切り出す。長さは区画の外枠が決めるので、足りないことは無い。
    pub(super) fn 残りを切り出す(&mut self) -> &'内容 [u8] {
        self.読み進め.残りを切り出す()
    }

    // @explain 内容を全部読み終えたことを確認する。余りがあれば、読んだ長さを期待する長さとして、長さが合わない理由を返す。
    pub(super) fn check読み終えたこと(&self) -> Result<(), 世界のファイルのreadError> {
        if self.読み進め.読み終えたか() {
            return Ok(());
        }
        Err(世界のファイルのreadError::区画の内容の長さが合わない {
            区画の種類の番号: self.種類.番号(),
            内容の長さ: self.内容の長さ,
            期待する長さ: self.内容の長さ - self.読み進め.残りの長さ(),
        })
    }
}

// @explain チャンクごとの区画の内容の先頭。範囲のチャンクの東西の番号と南北の番号を並べる。
pub(super) fn チャンクの区画の内容を書き始める(範囲: &チャンクの格子点の範囲) -> Vec<u8> {
    let 座標 = 範囲.チャンク座標();
    let mut バイト列 = 座標.東西の番号().to_le_bytes().to_vec();
    バイト列.extend(座標.南北の番号().to_le_bytes());
    バイト列
}

// @explain 文字列を区画へ書くバイト列。u16 のバイト数の後に UTF-8 のバイト列を並べる。
pub(super) fn 文字列のバイト列(文字列: &str) -> Vec<u8> {
    let 長さ = u16::try_from(文字列.len()).unwrap_or_else(|_| panic!("区画に書く文字列のバイト数が u16 に収まるという不変条件が破られた: {文字列}"));
    let mut バイト列 = 長さ.to_le_bytes().to_vec();
    バイト列.extend(文字列.as_bytes());
    バイト列
}

// @explain 件数を区画へ書く4バイト。
pub(super) fn 件数の4バイト(件数: usize) -> [u8; 4] {
    u32::try_from(件数).unwrap_or_else(|_| panic!("区画に並べる件数{件数}が u32 に収まるという不変条件が破られた")).to_le_bytes()
}
