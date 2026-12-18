//! @explain @contract @see 散布の個体list: 世界のファイルの1つのチャンクについて、散布の設定とチャンクの一辺から導いた、植生の個体の水平の位置list。保存せず、位置に効くものが変わるたびに導き直す。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「散布の約束」。

use blitz_design::{MValueObject, M不変Data};

use crate::散布の位置の計算::散布の位置の計算Error;
use crate::{チャンクの北西の角から測った水平の位置, チャンクの格子点の範囲, 世界のファイル};

/// @explain @contract 散布の個体Listとは、1つのチャンクの散布の個体の、チャンクの北西の角から測った水平の位置listのことである。個数は1500個以下であり、どの位置もチャンクの内側にある。
#[derive(Debug, Clone, PartialEq)]
pub struct 散布の個体List(Vec<チャンクの北西の角から測った水平の位置>);

impl M不変Data for 散布の個体List {}
impl MValueObject for 散布の個体List {}

impl 散布の個体List {
    /// @explain @contract 範囲のチャンクの散布の設定から、個体の位置を導く。前提: 範囲はファイルと同じ区画割りの範囲である。
    pub fn try_from範囲のチャンク(ファイル: &世界のファイル, 範囲: &チャンクの格子点の範囲) -> Result<Self, 散布の位置の計算Error> {
        let 位置list = ファイル.散布の設定().チャンクの散布の設定(範囲).try_calc個体の位置(範囲.区画割り().チャンクの一辺(), &[])?;
        Ok(Self(位置list))
    }

    pub fn empty() -> Self {
        Self(Vec::new())
    }

    pub fn 位置list(&self) -> &[チャンクの北西の角から測った水平の位置] {
        &self.0
    }

    /// @purpose 個体の数。編集対象の設定の「N 本」に出す。
    pub fn 個体の数(&self) -> usize {
        self.0.len()
    }
}
