//! @explain @contract 布素材のうち曲げ拘束の部分。曲げ拘束のラグランジュ乗数は目標拘束の乗数の後ろに続き、色の区間は距離拘束の色の後ろに積む。

#[path = "布素材の曲げ拘束def/曲げ拘束の確認.rs"]
mod 曲げ拘束の確認;

use super::coloring::布の彩色の区間;
use super::error::布素材の生成Error;
use super::布素材の曲げ拘束の材料def::布素材の曲げ拘束の材料;
use 曲げ拘束の確認::曲げ拘束の数;

pub use 曲げ拘束の確認::布の曲げの彩色の色数上限;

/// @explain 彩色で並べ替えた順の曲げ拘束(4点の添字・静止角・曲げのコンプライアンス、1本24バイト)と、その色の区間の一覧。
#[derive(Debug, Clone)]
pub(crate) struct 布素材の曲げ拘束 {
    引数バイト列: Vec<u8>,
    色の区間list: Vec<布の彩色の区間>,
    本数: 曲げ拘束の数,
}

impl 布素材の曲げ拘束 {
    /// @explain 長さ・端点の範囲・端点が互いに別の粒子・同じ色で端点を共有しない・定義域を確認する。
    pub(super) fn try_new(材料: 布素材の曲げ拘束の材料, 粒子数: u32) -> Result<Self, 布素材の生成Error> {
        let (引数バイト列, 色の区間list) = 材料.into引数バイト列と色の区間list();
        let 本数 = 曲げ拘束の確認::check曲げ拘束の内容(&引数バイト列, 粒子数, &色の区間list)?;
        Ok(Self { 引数バイト列, 色の区間list, 本数 })
    }

    /// @explain ラグランジュ乗数の初期バイト列が持つ、曲げ拘束の乗数の件数。
    pub(super) fn 乗数の件数(&self) -> usize {
        self.本数.配列の長さ()
    }

    pub(crate) fn 引数バイト列(&self) -> &[u8] {
        &self.引数バイト列
    }

    pub(crate) fn 色の区間list(&self) -> &[布の彩色の区間] {
        &self.色の区間list
    }

    pub(crate) fn 本数(&self) -> u32 {
        self.本数.値()
    }
}
