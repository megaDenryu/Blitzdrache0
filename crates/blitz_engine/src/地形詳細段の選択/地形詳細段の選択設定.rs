//! 距離から詳細段を決めるための設定。段を分ける距離の帯と、最も粗い段の2つを保持する。
//! 帯の検証と段番号の決定そのものは`詳細段の閾値`の核が持ち、この型は地形の語彙(大域メートル・地形詳細段)へ写す。

use blitz_math::大域メートル;
use blitz_render::地形詳細段;

use super::error::地形LOD選択の生成Error;
use crate::詳細段の閾値::{詳細段の閾値帯, 詳細段の閾値帯の生成Error};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 地形LOD選択設定 {
    帯: 詳細段の閾値帯,
    最粗段: 地形詳細段,
}

impl 地形LOD選択設定 {
    pub fn try_new(基準距離: 大域メートル, ヒステリシス幅: 大域メートル, 最粗段: 地形詳細段) -> Result<Self, 地形LOD選択の生成Error> {
        let 帯 = 詳細段の閾値帯::try_new(基準距離.値(), ヒステリシス幅.値()).map_err(calc地形lod選択の生成error)?;
        Ok(Self { 帯, 最粗段 })
    }

    pub(super) fn 帯(self) -> 詳細段の閾値帯 {
        self.帯
    }

    pub(super) fn 最粗段(self) -> 地形詳細段 {
        self.最粗段
    }
}

/// 核が拒む理由は地形と個体で共通だが、呼び出し元が受け取るのは地形の語彙のエラーである。
/// 同じ破れを2つの型で表さないため、境界であるここ1箇所で写す。
fn calc地形lod選択の生成error(誤り: 詳細段の閾値帯の生成Error) -> 地形LOD選択の生成Error {
    match 誤り {
        詳細段の閾値帯の生成Error::基準距離不正 => 地形LOD選択の生成Error::基準距離不正,
        詳細段の閾値帯の生成Error::ヒステリシス幅不正 => 地形LOD選択の生成Error::ヒステリシス幅不正,
        詳細段の閾値帯の生成Error::ヒステリシス幅過大 => 地形LOD選択の生成Error::ヒステリシス幅過大,
    }
}
