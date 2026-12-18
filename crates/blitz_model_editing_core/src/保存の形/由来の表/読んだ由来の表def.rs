//! @explain 読んだ由来の表: 由来の表の行を前から順に確認して、要素の識別子を作り、番号で参照できるようにする。

use super::{元の要素素データdef::元の要素素データ, 由来の行素データdef::由来の行素データ, 読んだ識別子def::読んだ識別子, 辺の両端素データdef::辺の両端素データ};
use crate::{モデルの値の確認Error, 元の要素, 要素の識別子::由来の深さの上限, 辺の両端, 面の由来, 面の識別子, 頂点の由来, 頂点の識別子};

/// @proof @contract 読んだ由来の表とは、由来の表の行を前から順に確認して作った、要素の識別子のリストのことである。
/// 行が前の行だけを指すこと、指した行の種類が合うこと、由来の深さが上限以下であることを、行を足すたびに確認する。
pub(crate) struct 読んだ由来の表 {
    識別子list: Vec<読んだ識別子>,
}

impl 読んだ由来の表 {
    /// @contract @explain 由来の表の行のリストを確認して、読んだ由来の表を作る。前の行以外を指す・指す行の種類が違う・深さが上限を超える・行の値が使えないとき、最初に見つけた理由を返して断る。
    pub(crate) fn try_from行list(行list: Vec<由来の行素データ>) -> Result<Self, モデルの値の確認Error> {
        let mut 表 = Self {
            識別子list: Vec::with_capacity(行list.len())
        };
        for 行 in 行list {
            表.try_行を足す(行)?;
        }
        Ok(表)
    }

    /// @contract @explain 指定した番号の行が持つ頂点の識別子を返す。番号が範囲外か、頂点の行でなければエラーを返す。
    pub(crate) fn try_頂点の識別子(&self, 番号: u32) -> Result<頂点の識別子, モデルの値の確認Error> {
        match self.try_識別子(番号)? {
            読んだ識別子::頂点(識別子) => Ok(識別子.clone()),
            読んだ識別子::面(_) => Err(モデルの値の確認Error::由来の表の行の種類が違う { 番号 }),
        }
    }

    /// @contract @explain 指定した番号の行が持つ面の識別子を返す。番号が範囲外か、面の行でなければエラーを返す。
    pub(crate) fn try_面の識別子(&self, 番号: u32) -> Result<面の識別子, モデルの値の確認Error> {
        match self.try_識別子(番号)? {
            読んだ識別子::面(識別子) => Ok(識別子.clone()),
            読んだ識別子::頂点(_) => Err(モデルの値の確認Error::由来の表の行の種類が違う { 番号 }),
        }
    }

    /// @contract @explain 両端の番号が指す行の頂点から、辺の両端を作る。両端が同じ頂点ならエラーを返す。
    pub(crate) fn try_to辺の両端(&self, 素データ: &辺の両端素データ) -> Result<辺の両端, モデルの値の確認Error> {
        Ok(辺の両端::try_from両端の頂点(self.try_頂点の識別子(素データ.小さい方の端())?, self.try_頂点の識別子(素データ.大きい方の端())?)?)
    }

    fn try_識別子(&self, 番号: u32) -> Result<&読んだ識別子, モデルの値の確認Error> {
        usize::try_from(番号).ok().and_then(|添字| self.識別子list.get(添字)).ok_or_else(|| モデルの値の確認Error::由来の表の番号が範囲外 {
            番号,
            参照できる行の数: u32::try_from(self.識別子list.len()).unwrap_or(u32::MAX),
        })
    }

    fn try_行を足す(&mut self, 行: 由来の行素データ) -> Result<(), モデルの値の確認Error> {
        let 識別子 = match 行 {
            由来の行素データ::頂点 { 生成操作, 元の要素list, 役 } => {
                let 元の要素list = self.try_to元の要素list(元の要素list)?;
                let 由来 = 頂点の由来::from生成操作と元の要素と役(生成操作.try_into要素の生成操作()?, 元の要素list, 役.try_into頂点の役()?);
                読んだ識別子::頂点(頂点の識別子::from由来(由来))
            }
            由来の行素データ::面 { 生成操作, 元の要素list, 役 } => {
                let 元の要素list = self.try_to元の要素list(元の要素list)?;
                let 由来 = 面の由来::from生成操作と元の要素と役(生成操作.try_into要素の生成操作()?, 元の要素list, 役.try_into面の役()?);
                読んだ識別子::面(面の識別子::from由来(由来))
            }
        };
        let 深さ = 識別子.由来の深さ();
        if 深さ > 由来の深さの上限 {
            return Err(モデルの値の確認Error::由来が深すぎる { 深さ, 上限: 由来の深さの上限 });
        }
        self.識別子list.push(識別子);
        Ok(())
    }

    // @explain 元の要素のリストを、読んだ行から識別子へ変換する。
    fn try_to元の要素list(&self, 素データlist: Vec<元の要素素データ>) -> Result<Vec<元の要素>, モデルの値の確認Error> {
        素データlist.into_iter().map(|素データ| self.try_to元の要素(素データ)).collect()
    }

    // @explain 元の要素1つを識別子へ変換する。
    fn try_to元の要素(&self, 素データ: 元の要素素データ) -> Result<元の要素, モデルの値の確認Error> {
        match 素データ {
            元の要素素データ::頂点(番号) => Ok(元の要素::頂点(self.try_頂点の識別子(番号)?)),
            元の要素素データ::面(番号) => Ok(元の要素::面(self.try_面の識別子(番号)?)),
            元の要素素データ::辺(両端) => Ok(元の要素::辺(self.try_to辺の両端(&両端)?)),
        }
    }
}
