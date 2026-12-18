//! @purpose @contract 布素材のうち距離拘束の部分。本数の読み取りと、色の区間と拘束の内容の検証を分けて持つのは、布素材の生成がその間に
//! 目標拘束と曲げ拘束とラグランジュ乗数の長さを確認し、エラーを返す順をその順に保つためである。

#[path = "布素材の距離拘束def/拘束の確認.rs"]
mod 拘束の確認;

use super::coloring::{self, 布の彩色の区間, 拘束の数};
use super::error::布素材の生成Error;
use super::布素材の距離拘束の材料def::布素材の距離拘束の材料;

/// @explain 彩色で並べ替えた順の距離拘束(点a・点bの添字・静止長・コンプライアンス、1本16バイト)と、その色の区間の一覧。
#[derive(Debug, Clone)]
pub(crate) struct 布素材の距離拘束 {
    引数バイト列: Vec<u8>,
    色の区間list: Vec<布の彩色の区間>,
    本数: 拘束の数,
}

impl 布素材の距離拘束 {
    /// @contract 引数バイト列の長さから本数を読む。0本と端数は拒む。
    pub(super) fn try_本数を読む(材料: &布素材の距離拘束の材料) -> Result<拘束の数, 布素材の生成Error> {
        Ok(coloring::try_拘束の数を読む(材料.引数バイト列())?)
    }

    /// @contract 前提: `本数`は同じ材料から`try_本数を読む`で読んだ値である。色の区間、拘束の内容をこの順に確認する。
    pub(super) fn try_new(材料: 布素材の距離拘束の材料, 本数: 拘束の数, 粒子数: u32) -> Result<Self, 布素材の生成Error> {
        let (引数バイト列, 色の区間list) = 材料.into引数バイト列と色の区間list();
        coloring::check色の区間(&色の区間list, 本数)?;
        拘束の確認::check拘束の内容(&引数バイト列, 粒子数, &色の区間list)?;
        Ok(Self { 引数バイト列, 色の区間list, 本数 })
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
