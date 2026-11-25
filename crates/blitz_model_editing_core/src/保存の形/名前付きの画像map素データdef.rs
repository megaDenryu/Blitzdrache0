//! 名前付きの画像Mapの保存の形。容れ物の頭に書き、画像を識別子の順に並べた列と、次に発行する画像の識別子を持つ。区画は頭と塊の列の区画の塊が持つ。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断4。

use std::collections::BTreeMap;
use std::sync::Arc;

use blitz_editor_core::識別子の付いた塊;
use serde::{Deserialize, Serialize};

use super::画像の値の確認Error;
use super::名前付きの画像素データdef::名前付きの画像素データ;
use super::符号化した区画def::符号化した区画;
use crate::{名前付きの画像Map, 画像の識別子};

#[derive(Serialize, Deserialize)]
pub(super) struct 名前付きの画像map素データ {
    画像list: Vec<名前付きの画像素データ>,
    次に発行する識別子: u32,
}

impl 名前付きの画像map素データ {
    pub(super) fn from名前付きの画像map(画像map: &名前付きの画像Map) -> Self {
        Self {
            画像list: 画像map.iter画像().map(|(識別子, 名前付きの画像)| 名前付きの画像素データ::from名前付きの画像(識別子, 名前付きの画像)).collect(),
            次に発行する識別子: 画像map.次に発行する識別子().番号(),
        }
    }

    // 画像の数が上限以下で、どの画像の寸法も使えることを確かめ、全部の画像の区画の数の和を返す。頭と塊の列の塊の数が頭に合うかを、区画を読む前に確かめるために使う。
    pub(super) fn try_calc区画の数(&self) -> Result<usize, 画像の値の確認Error> {
        if self.画像list.len() > 名前付きの画像Map::画像の数の上限 {
            return Err(画像の値の確認Error::画像の数が上限を超える {
                数: self.画像list.len(),
                上限: 名前付きの画像Map::画像の数の上限,
            });
        }
        self.画像list.iter().map(名前付きの画像素データ::try_calc区画の数).sum()
    }

    // 識別子が重ならず、どれも次に発行する識別子より小さいことを確かめて、名前付きの画像Mapと、画像ごとの読んだ塊の符号化した区画の列を作る。区画の塊を、画像の識別子の順に各画像の区画の数ずつ切り分けて読む。
    // 前提: 区画の塊の列の長さは `try_calc区画の数` の数である。
    pub(super) fn try_into名前付きの画像mapと符号化した区画list(
        self,
        区画の塊list: &[識別子の付いた塊],
    ) -> Result<(名前付きの画像Map, BTreeMap<画像の識別子, Vec<符号化した区画>>), 画像の値の確認Error> {
        let 次に発行する識別子 = 画像の識別子::from番号(self.次に発行する識別子);
        let mut 画像map = BTreeMap::new();
        let mut 画像ごとのmap = BTreeMap::new();
        let mut 復号した区画map = BTreeMap::new();
        let mut 残りの塊list = 区画の塊list;
        for 画像 in self.画像list {
            let Some((この画像の塊list, 残り)) = 残りの塊list.split_at_checked(画像.try_calc区画の数()?) else {
                panic!("区画の塊の数は、頭から求めた区画の数の和と等しいことを確かめてから切り分けるはずである(破れたのはバグである)");
            };
            残りの塊list = 残り;
            let (識別子, 名前付きの画像, 符号化した区画list) = 画像.try_into名前付きの画像と符号化した区画list(この画像の塊list, &mut 復号した区画map)?;
            if 識別子 >= 次に発行する識別子 {
                return Err(画像の値の確認Error::識別子が次に発行する識別子以上 {
                    画像: 識別子.番号(),
                    次に発行する識別子: 次に発行する識別子.番号(),
                });
            }
            if 画像map.insert(識別子, Arc::new(名前付きの画像)).is_some() {
                return Err(画像の値の確認Error::識別子が重なる { 画像: 識別子.番号() });
            }
            画像ごとのmap.insert(識別子, 符号化した区画list);
        }
        Ok((名前付きの画像Map::from画像mapと次に発行する識別子(画像map, 次に発行する識別子), 画像ごとのmap))
    }
}
