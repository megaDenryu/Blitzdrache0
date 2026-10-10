//! 版4から版6の内容を境界検査し、シーンへ復元する工程。受け取るのは内容のバイト列と版ごとの要素の読み方、返すのはシーンである。
//! 版4の並びで読んだテクスチャは格納形式RGBA8の1段として写るため、版4を読んだ結果もそのまま最新版のシーンになる。
//! 版5と版6の違いは材質1件が表せる種別だけであり、版5で焼かれたシーンは種別1しか持たないため、読んだ結果がそのまま最新版のシーンになる。

use std::collections::HashSet;

use blitz_math::{ローカル, ワールド, 変換};

use super::super::super::アセットの実行時形式の読み書きError;
use super::super::bytes::読取位置;
use super::super::read_element;
use super::super::read_element::版ごとの要素の読み方;
use super::shape_read::try_形状を読む;
use super::slot_check;
use crate::asset::render_object_data::描画対象データ;
use crate::asset::render_object_id::描画対象ID;
use crate::asset::scene_data::シーンデータ;
use crate::チャンク座標;

/// 版4以降の描画対象1件の最小バイト数。形状の判別値1バイトと、最も小さい形状である通常メッシュ1つ分を足す。
const 描画対象最小長: usize = read_element::版4以降の形状以外の描画対象長 + 1 + read_element::版4以降のメッシュ最小長;

pub(in crate::asset::runtime_format::scene) fn try_マルチマテリアル本体を読む(内容: &[u8], 読み方: 版ごとの要素の読み方) -> Result<シーンデータ, アセットの実行時形式の読み書きError> {
    let mut 入力 = 読取位置::new(内容);
    let 対象数 = 入力.try_件数(描画対象最小長)?;
    if 対象数 == 0 {
        return Err(アセットの実行時形式の読み書きError::描画対象なし);
    }
    let 先頭 = try_描画対象を読む(&mut 入力, 読み方)?;
    let mut 識別子一覧 = HashSet::with_capacity(対象数);
    識別子一覧.insert(先頭.識別子().番号を返す());
    let mut 残り = Vec::with_capacity(対象数 - 1);
    for _ in 1..対象数 {
        let 対象 = try_描画対象を読む(&mut 入力, 読み方)?;
        let 番号 = 対象.識別子().番号を返す();
        if !識別子一覧.insert(番号) {
            return Err(アセットの実行時形式の読み書きError::描画対象ID重複(番号));
        }
        残り.push(対象);
    }
    let スキン = read_element::スキンを読む(&mut 入力)?;
    read_element::check頂点属性(std::iter::once(&先頭).chain(&残り).map(|対象| 対象.形状().スキン頂点属性一覧()), スキン.as_ref())?;
    let アニメーション一覧 = read_element::アニメーション一覧を読む(&mut 入力, スキン.as_ref())?;
    let 静的物理形状 = (読み方.静的物理形状の節を読む処理())(&mut 入力)?;
    入力.check完了()?;
    Ok(シーンデータ::new(先頭, 残り, Vec::new(), スキン, アニメーション一覧).静的物理形状を添える(静的物理形状))
}

fn try_描画対象を読む(入力: &mut 読取位置<'_>, 読み方: 版ごとの要素の読み方) -> Result<描画対象データ, アセットの実行時形式の読み書きError> {
    let 識別子 = 描画対象ID::new(入力.try_u64()?);
    let 所有チャンク = チャンク座標::番号から復元する(入力.try_u64()?);
    let ローカルからワールド = 変換::<ローカル, ワールド>::from列優先配列(read_element::try_行列を読む(入力)?);
    let 形状 = try_形状を読む(入力)?;
    let 材質集合 = read_element::材質集合を読む(入力, 読み方)?;
    slot_check::check形状が参照する材質スロット(&形状, &材質集合)?;
    Ok(描画対象データ::new(識別子, 所有チャンク, ローカルからワールド, 形状, 材質集合))
}
