//! @explain 版1内容を境界検査し、版1のシーンへ復元する。

use crate::asset::実行時形式::{シーン内容の読み書きError, 描画対象の読み書きError};
use std::collections::HashSet;

use blitz_math::{ローカル, ワールド, 変換};

use super::super::bytes::読取位置;
use super::super::要素の読み取り;
use super::{シーン版1, 描画対象版1};
use crate::asset::描画対象の識別子::描画対象ID;
use crate::チャンク座標;

/// @explain 版1の描画対象1件の最小バイト数。形状の判別値を持たないため、形状以外の長さとメッシュ1つ分の合計になる。
const 描画対象最小長: usize = 要素の読み取り::形状以外の描画対象長 + 要素の読み取り::メッシュ最小長;

pub(in crate::asset::実行時形式::scene) fn try_シーン内容を読む(内容: &[u8]) -> Result<シーン版1, シーン内容の読み書きError> {
    let mut 入力 = 読取位置::new(内容);
    let 対象数 = 入力.try_件数(描画対象最小長)?;
    if 対象数 == 0 {
        return Err(描画対象の読み書きError::描画対象なし.into());
    }
    let 先頭の描画対象 = try_描画対象を読む(&mut 入力)?;
    let mut 識別子一覧 = HashSet::with_capacity(対象数);
    識別子一覧.insert(先頭の描画対象.識別子.番号を返す());
    let mut 残りの描画対象一覧 = Vec::with_capacity(対象数 - 1);
    for _ in 1..対象数 {
        let 対象 = try_描画対象を読む(&mut 入力)?;
        let 番号 = 対象.識別子.番号を返す();
        if !識別子一覧.insert(番号) {
            return Err(描画対象の読み書きError::描画対象ID重複(番号).into());
        }
        残りの描画対象一覧.push(対象);
    }
    let スキン = 要素の読み取り::try_スキンを読む(&mut 入力)?;
    要素の読み取り::check頂点属性(std::iter::once(&先頭の描画対象).chain(&残りの描画対象一覧).map(|対象| 対象.メッシュ.スキン頂点属性一覧.as_ref()), スキン.as_ref())?;
    let アニメーション一覧 = 要素の読み取り::try_旧版のアニメーションlistを読む(&mut 入力, スキン.as_ref())?;
    入力.check完了()?;
    Ok(シーン版1 {
        先頭の描画対象,
        残りの描画対象一覧,
        スキン,
        アニメーション一覧,
    })
}

fn try_描画対象を読む(入力: &mut 読取位置<'_>) -> Result<描画対象版1, シーン内容の読み書きError> {
    Ok(描画対象版1 {
        識別子: 描画対象ID::new(入力.try_u64()?),
        所有チャンク: チャンク座標::番号から復元する(入力.try_u64()?),
        ローカルからワールド: 変換::<ローカル, ワールド>::from列優先配列(要素の読み取り::try_行列を読む(入力)?),
        メッシュ: 要素の読み取り::try_旧版のメッシュを読む(入力)?,
        マテリアル: 要素の読み取り::try_マテリアルを読む(入力)?,
    })
}
