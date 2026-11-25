//! 名前付きの画像Mapの保存の形。画像を識別子の順に並べた列と、次に発行する画像の識別子を持つ。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断4。

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use super::名前付きの画像素データdef::名前付きの画像素データ;
use super::{画像の値の確認Error, 符号化した区画Map};
use crate::{名前付きの画像Map, 画像の識別子};

#[derive(Serialize, Deserialize)]
pub(super) struct 名前付きの画像map素データ<区画の文字列> {
    画像list: Vec<名前付きの画像素データ<区画の文字列>>,
    次に発行する識別子: u32,
}

impl<'a> 名前付きの画像map素データ<&'a str> {
    // 前提: 符号化した区画Mapは、この名前付きの画像Mapへ合わせて作り直した直後のものである。
    pub(super) fn from名前付きの画像mapと符号化した区画map(画像map: &名前付きの画像Map, 符号化した区画map: &'a 符号化した区画Map) -> Self {
        let 画像list = 画像map
            .iter画像()
            .map(|(識別子, 名前付きの画像)| match 符号化した区画map.find区画list(識別子) {
                Some(区画list) => 名前付きの画像素データ::from名前付きの画像と符号化した区画list(識別子, 名前付きの画像, 区画list),
                None => panic!("符号化した区画Mapは今の名前付きの画像Mapへ合わせて作り直したので、画像{}の区画を持つはずである(破れたのはバグである)", 識別子.番号()),
            })
            .collect();
        Self {
            画像list,
            次に発行する識別子: 画像map.次に発行する識別子().番号(),
        }
    }
}

impl 名前付きの画像map素データ<String> {
    // 画像の数が上限以下で、識別子が重ならず、どれも次に発行する識別子より小さいことを確かめて、名前付きの画像Mapと、読んだ文字列で満たした符号化した区画Mapを作る。
    pub(super) fn try_into名前付きの画像mapと符号化した区画map(self) -> Result<(名前付きの画像Map, 符号化した区画Map), 画像の値の確認Error> {
        if self.画像list.len() > 名前付きの画像Map::画像の数の上限 {
            return Err(画像の値の確認Error::画像の数が上限を超える {
                数: self.画像list.len(),
                上限: 名前付きの画像Map::画像の数の上限,
            });
        }
        let 次に発行する識別子 = 画像の識別子::from番号(self.次に発行する識別子);
        let mut 画像map = BTreeMap::new();
        let mut 区画listのmap = BTreeMap::new();
        for 画像 in self.画像list {
            let (識別子, 名前付きの画像, 符号化した区画list) = 画像.try_into名前付きの画像と符号化した区画list()?;
            if 識別子 >= 次に発行する識別子 {
                return Err(画像の値の確認Error::識別子が次に発行する識別子以上 {
                    画像: 識別子.番号(),
                    次に発行する識別子: 次に発行する識別子.番号(),
                });
            }
            if 画像map.insert(識別子, Arc::new(名前付きの画像)).is_some() {
                return Err(画像の値の確認Error::識別子が重なる { 画像: 識別子.番号() });
            }
            区画listのmap.insert(識別子, 符号化した区画list);
        }
        Ok((名前付きの画像Map::from画像mapと次に発行する識別子(画像map, 次に発行する識別子), 符号化した区画Map::from画像ごとのmap(区画listのmap)))
    }
}
