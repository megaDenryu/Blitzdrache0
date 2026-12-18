//! @explain @see 名前付きの画像Mapの保存の形。容れ物の先頭データに書き、画像を識別子の順に並べた列と、次に発行する画像の識別子を持つ。区画は先頭データと塊の列の区画の塊が持つ。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断4。

use std::collections::BTreeMap;
use std::sync::Arc;

use blitz_editor_core::識別子の付いた塊;
use serde::{Deserialize, Serialize};

use super::名前付きの画像素データdef::名前付きの画像素データ;
use super::画像の値の確認Error;
use super::符号化した区画def::符号化した区画;
use crate::{名前付きの画像Map, 画像の識別子};

#[derive(Serialize, Deserialize)]
pub(super) struct 名前付きの画像Map素データ {
    画像list: Vec<名前付きの画像素データ>,
    次に発行する識別子: u32,
}

impl 名前付きの画像Map素データ {
    pub(super) fn from名前付きの画像map(画像map: &名前付きの画像Map) -> Self {
        Self {
            画像list: 画像map.iter画像().map(|(識別子, 名前付きの画像)| 名前付きの画像素データ::from名前付きの画像(識別子, 名前付きの画像)).collect(),
            次に発行する識別子: 画像map.次に発行する識別子().番号(),
        }
    }

    // @contract @explain 画像の数が上限以下で、識別子が重ならず、どれも次に発行する識別子より小さいことを確認して、名前付きの画像Mapと、画像ごとの符号化した区画の列を作る。区画の塊の列の先頭から、画像の識別子の順に、各画像に必要な区画の数だけ取り出して読む。
    // 区画の塊の数が先頭データの画像の寸法から求めた数と合うかは、この読み込み処理だけで確認する。途中で塊が足りなくなれば各画像の読み込み処理でエラーを返し、全部の画像を読んだ後に塊が余ればこの関数でエラーを返す。
    pub(super) fn try_into名前付きの画像mapと符号化した区画list(
        self, 区画の塊list: &[識別子の付いた塊]
    ) -> Result<(名前付きの画像Map, BTreeMap<画像の識別子, Vec<符号化した区画>>), 画像の値の確認Error> {
        if self.画像list.len() > 名前付きの画像Map::画像の数の上限 {
            return Err(画像の値の確認Error::画像の数が上限を超える {
                数: self.画像list.len(),
                上限: 名前付きの画像Map::画像の数の上限,
            });
        }
        let 次に発行する識別子 = 画像の識別子::from番号(self.次に発行する識別子);
        let mut 画像map = BTreeMap::new();
        let mut 画像ごとの符号化した区画map = BTreeMap::new();
        let mut 復号した区画map = BTreeMap::new();
        let mut iter残りの塊 = 区画の塊list.iter();
        for 画像 in self.画像list {
            let (識別子, 名前付きの画像, 符号化した区画list) = 画像.try_into名前付きの画像と符号化した区画list(&mut iter残りの塊, &mut 復号した区画map)?;
            if 識別子 >= 次に発行する識別子 {
                return Err(画像の値の確認Error::識別子が次に発行する識別子以上 {
                    画像: 識別子.番号(),
                    次に発行する識別子: 次に発行する識別子.番号(),
                });
            }
            if 画像map.insert(識別子, Arc::new(名前付きの画像)).is_some() {
                return Err(画像の値の確認Error::識別子が重なる { 画像: 識別子.番号() });
            }
            画像ごとの符号化した区画map.insert(識別子, 符号化した区画list);
        }
        let 余った塊list = iter残りの塊.as_slice();
        if !余った塊list.is_empty() {
            return Err(画像の値の確認Error::区画の塊が余る { 余った数: 余った塊list.len() });
        }
        Ok((名前付きの画像Map::from画像mapと次に発行する識別子(画像map, 次に発行する識別子), 画像ごとの符号化した区画map))
    }
}
