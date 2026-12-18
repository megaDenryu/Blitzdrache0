//! @explain 書き換える区画Map: ストロークの確定が画像へ入れる、区画の位置から新しい区画の `Arc` への表。

use std::collections::BTreeMap;
use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};

use super::{区画の位置, 書き換える区画Mapの生成Error, 画像の区画};

/// @explain @contract @purpose 書き換える区画Mapとは、画像の区画を書き換えるコマンドが持つ、区画の位置から新しい区画の `Arc` への空でない表のことである。位置の重複は型で起きない。
/// 前の区画を持たないので、やり直しの確認で断られない。位置が格子の中にあるかと寸法が位置に合うかは、コマンドを確認するときに画像と照合する。
#[derive(Debug, Clone, PartialEq)]
pub struct 書き換える区画Map(BTreeMap<区画の位置, Arc<画像の区画>>);

impl M不変Data for 書き換える区画Map {}
impl MValueObject for 書き換える区画Map {}

impl 書き換える区画Map {
    /// @contract 位置から新しい区画への表が空でないことを確認して作る。表が空なら断る。
    pub fn try_from区画map(区画map: BTreeMap<区画の位置, Arc<画像の区画>>) -> Result<Self, 書き換える区画Mapの生成Error> {
        if 区画map.is_empty() {
            return Err(書き換える区画Mapの生成Error::空である);
        }
        Ok(Self(区画map))
    }

    /// @explain 書き換える区画を、位置の順(行を優先し、同じ行の中では列の昇順)に取り出す。
    pub fn iter区画(&self) -> impl Iterator<Item = (区画の位置, &Arc<画像の区画>)> {
        self.0.iter().map(|(位置, 区画)| (*位置, 区画))
    }
}
