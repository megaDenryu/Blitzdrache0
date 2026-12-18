//! @explain 実行用プレハブが指す骨格のファイルの表記と、プレハブをコンパイルしたときの関節の列を、1つの値として持つ。

use std::collections::HashSet;

use super::{アセットの識別子の表記, プレハブの生成Error};
use crate::asset::骨の番号;

/// @explain @contract 骨格への参照とは、実行用プレハブが指す骨格のファイルの `アセットの識別子の表記` と、コンパイルしたときの関節の列(`モデルの骨格::iter関節` の順の骨の番号の列)の組のことである。
/// スキンの形の頂点の重みの関節の添字は、この関節の列の中の位置である。関節の列は1つ以上で、骨の番号は重ならない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 骨格への参照 {
    表記: アセットの識別子の表記,
    関節の列: Vec<骨の番号>,
}

impl 骨格への参照 {
    pub fn try_new(表記: アセットの識別子の表記, 関節の列: Vec<骨の番号>) -> Result<Self, プレハブの生成Error> {
        if 関節の列.is_empty() {
            return Err(プレハブの生成Error::骨格への参照の関節の列が空);
        }
        let mut 出現済みの骨set = HashSet::new();
        for &骨 in &関節の列 {
            if !出現済みの骨set.insert(骨) {
                return Err(プレハブの生成Error::骨格への参照の骨の番号が重なる(骨));
            }
        }
        Ok(Self { 表記, 関節の列 })
    }

    pub fn 表記(&self) -> &アセットの識別子の表記 {
        &self.表記
    }

    pub fn 関節の列(&self) -> &[骨の番号] {
        &self.関節の列
    }
}
