//! 名前付きの画像1枚の保存の形。容れ物の頭に書き、識別子・名前・幅・高さを持つ。区画は頭に書かず、頭と塊の列の区画の塊が格子の位置の順(行が外、列が内)に持つ。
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

    // 寸法を確かめ、寸法を一辺64画素の格子で切った区画の数を返す。頭と塊の列の区画の塊を、この数ずつ画像に切り分ける。
    pub(super) fn try_calc区画の数(&self) -> Result<usize, 画像の値の確認Error> {
        Ok(画像::iter格子の位置と区画の寸法(self.try_to寸法()?).count())
    }

    // 名前と寸法を確かめ、区画の塊を1つずつ、その位置の区画の寸法の PNG として読む。同じ識別子の塊は画像をまたいで1回だけ復号し、その位置の全部に同じ区画の `Arc` を置く。読んだ塊は符号化した区画として残し、開いた直後の保存で使い回す。
    // 前提: 区画の塊の列の長さは `try_calc区画の数` の数である。
    pub(super) fn try_into名前付きの画像と符号化した区画list(
        self,
        区画の塊list: &[識別子の付いた塊],
        復号した区画map: &mut BTreeMap<塊の識別子, 符号化した区画>,
    ) -> Result<(画像の識別子, 名前付きの画像, Vec<符号化した区画>), 画像の値の確認Error> {
        let 名前 = 画像の名前::try_from文字列(&self.名前)?;
        let 寸法 = self.try_to寸法()?;
        let mut 符号化した区画list = Vec::with_capacity(区画の塊list.len());
        for ((位置, 位置の寸法), 塊) in 画像::iter格子の位置と区画の寸法(寸法).zip(区画の塊list) {
            let 符号化 = match 復号した区画map.get(&塊.識別子()) {
                Some(復号した) => check復号した区画の寸法(復号した, 位置の寸法).map(|()| 復号した.clone()),
                None => 符号化した区画::try_from塊と位置の寸法(塊, 位置の寸法).inspect(|符号化| {
                    復号した区画map.insert(塊.識別子(), 符号化.clone());
                }),
            };
            符号化した区画list.push(符号化.map_err(|理由| 画像の値の確認Error::区画を読めない {
                画像: self.識別子,
                列: 位置.列(),
                行: 位置.行(),
                理由,
            })?);
        }
        let 区画list = 符号化した区画list.iter().map(|符号化| Arc::clone(符号化.区画())).collect();
        let 名前付きの画像 = 名前付きの画像::from名前と画像(名前, 画像::from寸法と区画list(寸法, 区画list));
        Ok((画像の識別子::from番号(self.識別子), 名前付きの画像, 符号化した区画list))
    }

    fn try_to寸法(&self) -> Result<画像の寸法, 画像の値の確認Error> {
        Ok(画像の寸法::default().try_with幅(self.幅)?.try_with高さ(self.高さ)?)
    }
}

// 前に復号した同じ識別子の塊の区画が、この位置の区画の寸法と同じことを確かめる。同じ識別子の塊は中身も同じなので、寸法の違う位置に置かれていれば読めない。
fn check復号した区画の寸法(復号した: &符号化した区画, 位置の寸法: 画像の寸法) -> Result<(), 符号化した区画のparseError> {
    let 読んだ寸法 = 復号した.区画().寸法();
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
