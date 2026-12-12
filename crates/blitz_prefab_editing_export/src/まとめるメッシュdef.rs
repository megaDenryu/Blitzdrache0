//! 一つの根と一つの材質へ、変換済みのプリミティブの頂点とインデックスを足す。

use blitz_engine::{メッシュデータ, メッシュプリミティブ, メッシュ頂点属性, 根の添字};
use blitz_model_editing_core::面の材質;

use crate::プレハブの書き出しError;
use blitz_model_editing_core::材質の識別子;
use blitz_model_runtime_mesh::{to材質の並び順の鍵, 材質スロットの割り振り};
use blitz_prefab_editing_core::アセットの識別子;
use std::collections::BTreeMap;

pub(super) type 材質の鍵 = Option<(アセットの識別子, 材質の識別子)>;

/// 根の材質ごとのメッシュとは、同じ根へ焼く各配置のプリミティブを材質ごとに集める値である。
#[derive(Default)]
pub(super) struct 根の材質ごとのメッシュ(BTreeMap<材質の鍵, まとめるメッシュ>);

impl 根の材質ごとのメッシュ {
    pub(super) fn try_配置を足す(&mut self, 根: 根の添字, アセット: アセットの識別子, 元: &メッシュデータ, 割り振り: &材質スロットの割り振り) -> Result<(), プレハブの書き出しError> {
        let mut 足した頂点の添字 = vec![None; 元.頂点一覧.len()];
        for (プリミティブ, (_, 材質)) in 元.プリミティブ列.iter().zip(割り振り.iterスロット()) {
            let 鍵 = to材質の並び順の鍵(材質).map(|番号| (アセット, 番号));
            self.0.entry(鍵).or_default().try_プリミティブを足す(元, プリミティブ, &mut 足した頂点の添字, 根, 材質)?;
        }
        Ok(())
    }

    pub(super) fn into材質とメッシュ(self) -> impl Iterator<Item = (材質の鍵, メッシュデータ)> {
        self.0.into_iter().map(|(鍵, 値)| (鍵, 値.intoメッシュ()))
    }
}


/// まとめたメッシュ一つの頂点とインデックスを組み立てる。
#[derive(Default)]
struct まとめるメッシュ {
    頂点の列: Vec<メッシュ頂点属性>,
    インデックスの列: Vec<u32>,
}

impl まとめるメッシュ {
    /// 変換済みのメッシュでプリミティブが使う頂点だけを足す。頂点数かインデックス数が32ビットに収まらなければ断る。
    /// 頂点の添字の控えは元のメッシュ一つに対して用意する。変換は面ごとに頂点を作り、材質の間で頂点を共有しない。
    fn try_プリミティブを足す(
        &mut self, 元: &メッシュデータ, プリミティブ: &メッシュプリミティブ, 足した頂点の添字: &mut [Option<u32>], 根: 根の添字, 材質: 面の材質
    ) -> Result<(), プレハブの書き出しError> {
        let 上限を超えた = || プレハブの書き出しError::まとめたメッシュの数が上限を超えた { 根, 材質 };
        self.インデックスの列.len().checked_add(プリミティブ.インデックス数).and_then(|数| u32::try_from(数).ok()).ok_or_else(上限を超えた)?;
        let 開始 = プリミティブ.インデックス開始;
        for &元の添字 in &元.インデックス一覧[開始..開始 + プリミティブ.インデックス数] {
            let 元の添字 = 元の添字.checked_add(プリミティブ.頂点基準).and_then(|添字| usize::try_from(添字).ok()).ok_or_else(上限を超えた)?;
            let 新しい添字 = match 足した頂点の添字[元の添字] {
                Some(添字) => 添字,
                None => {
                    // 添字だけでなく、足した後の頂点数も32ビットに収める。
                    let 添字 = self.頂点の列.len().checked_add(1).and_then(|数| u32::try_from(数).ok()).ok_or_else(上限を超えた)? - 1;
                    self.頂点の列.push(元.頂点一覧[元の添字]);
                    足した頂点の添字[元の添字] = Some(添字);
                    添字
                }
            };
            self.インデックスの列.push(新しい添字);
        }
        Ok(())
    }

    fn intoメッシュ(self) -> メッシュデータ {
        メッシュデータ::from単一プリミティブ(self.頂点の列, self.インデックスの列, None)
    }
}
