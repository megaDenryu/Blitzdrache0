//! @explain @see 名前付きの画像1枚の保存の形。容れ物の先頭データに書き、識別子・名前・幅・高さを持つ。区画は先頭データに書かず、先頭データと塊の列の区画の塊が格子の位置の順(行が外、列が内)に持つ。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断4。

use std::collections::BTreeMap;
use std::sync::Arc;

use blitz_editor_core::{塊の識別子, 識別子の付いた塊};
use serde::{Deserialize, Serialize};

use super::符号化した区画def::符号化した区画;
use super::{画像の値の確認Error, 符号化した区画のparseError};
use crate::{名前付きの画像, 画像, 画像の名前, 画像の寸法, 画像の識別子};

#[derive(Serialize, Deserialize)]
pub(super) struct 名前付きの画像素データ {
    識別子: u32,
    名前: String,
    幅: u32,
    高さ: u32,
}

impl 名前付きの画像素データ {
    pub(super) fn from名前付きの画像(識別子: 画像の識別子, 名前付きの画像: &名前付きの画像) -> Self {
        let 寸法 = 名前付きの画像.画像().寸法();
        Self {
            識別子: 識別子.番号(),
            名前: 名前付きの画像.名前().文字列().to_owned(),
            幅: u32::from(寸法.幅()),
            高さ: u32::from(寸法.高さ()),
        }
    }

    // @explain @purpose 名前と寸法を確認し、残りの区画の塊の先頭から、寸法を一辺64画素の格子で切った区画の数だけを取り出し、1つずつその位置の区画の寸法の PNG として読む。取り出す塊が足りなければエラーを返す。
    // 同じ識別子の塊は画像をまたいで1回だけ復号し、その塊を参照するすべての位置に同じ区画の `Arc` を置く。読んだ塊は符号化した区画として残し、開いた直後の保存で使い回す。
    pub(super) fn try_into名前付きの画像と符号化した区画list<'塊>(
        self,
        iter残りの塊: &mut impl Iterator<Item = &'塊 識別子の付いた塊>,
        復号した区画map: &mut BTreeMap<塊の識別子, 符号化した区画>,
    ) -> Result<(画像の識別子, 名前付きの画像, Vec<符号化した区画>), 画像の値の確認Error> {
        let 名前 = 画像の名前::try_from文字列(&self.名前).map_err(画像の値の確認Error::名前が使えない)?;
        let 寸法 = self.try_to寸法()?;
        let mut 符号化した区画list = Vec::new();
        for (位置, 位置の寸法) in 画像::iter格子の位置と区画の寸法(寸法) {
            let 塊 = iter残りの塊.next().ok_or(画像の値の確認Error::区画の塊が足りない { 画像: self.識別子 })?;
            let 区画を読んだ結果 = match 復号した区画map.get(&塊.識別子()) {
                Some(復号済みの区画) => check復号した区画の寸法(復号済みの区画, 位置の寸法).map(|()| 復号済みの区画.clone()),
                None => 符号化した区画::try_from塊と位置の寸法(塊, 位置の寸法).inspect(|符号化した区画| {
                    復号した区画map.insert(塊.識別子(), 符号化した区画.clone());
                }),
            };
            符号化した区画list.push(区画を読んだ結果.map_err(|理由| 画像の値の確認Error::区画を読めない {
                画像: self.識別子,
                列: 位置.列(),
                行: 位置.行(),
                理由,
            })?);
        }
        let 区画list = 符号化した区画list.iter().map(|符号化した区画| Arc::clone(符号化した区画.区画())).collect();
        let 名前付きの画像 = 名前付きの画像::from名前と画像(名前, 画像::from寸法と区画list(寸法, 区画list));
        Ok((画像の識別子::from番号(self.識別子), 名前付きの画像, 符号化した区画list))
    }

    fn try_to寸法(&self) -> Result<画像の寸法, 画像の値の確認Error> {
        Ok(画像の寸法::default().try_with幅(self.幅)?.try_with高さ(self.高さ)?)
    }
}

// @contract 前に復号した同じ識別子の塊の区画が、この位置の区画が持つべき寸法と一致することを確認する。同じ識別子の塊は中身も同じなので、寸法の違う位置に置かれていれば不正なデータとしてエラーを返す。
fn check復号した区画の寸法(復号済みの区画: &符号化した区画, 位置の寸法: 画像の寸法) -> Result<(), 符号化した区画のparseError> {
    let 読んだ寸法 = 復号済みの区画.区画().寸法();
    if 読んだ寸法 == 位置の寸法 {
        return Ok(());
    }
    Err(符号化した区画のparseError::寸法が位置に合わない {
        読んだ幅: u32::from(読んだ寸法.幅()),
        読んだ高さ: u32::from(読んだ寸法.高さ()),
        位置の幅: 位置の寸法.幅(),
        位置の高さ: 位置の寸法.高さ(),
    })
}
