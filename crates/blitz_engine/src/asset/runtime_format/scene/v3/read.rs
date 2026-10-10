//! 版3内容を境界検査し、版3のシーンへ復元する。

use std::collections::HashSet;

use blitz_math::{ローカル, ワールド, 変換};

use super::super::super::アセットの実行時形式の読み書きError;
use super::super::bytes::読取位置;
use super::super::read_element;
use super::super::shape_tag::{インスタンス群の判別値, 地形LODメッシュ群の判別値, 通常メッシュの判別値};
use super::{シーン版3, 描画対象版3};
use crate::asset::draw_shape::描画形状;
use crate::asset::instance::{インスタンス群, 原型};
use crate::asset::mesh_data::メッシュデータ;
use crate::asset::render_object_id::描画対象ID;
use crate::asset::terrain_lod_meshes::地形LODメッシュ群;
use crate::チャンク座標;

/// 版3の描画対象1件の最小バイト数。形状の判別値1バイトと、最も小さい形状である通常メッシュ1つ分を足す。
const 描画対象最小長: usize = read_element::形状以外の描画対象長 + 1 + read_element::メッシュ最小長;

pub(in crate::asset::runtime_format::scene) fn try_シーン内容を読む(内容: &[u8]) -> Result<シーン版3, アセットの実行時形式の読み書きError> {
    let mut 入力 = 読取位置::new(内容);
    let 対象数 = 入力.try_件数(描画対象最小長)?;
    if 対象数 == 0 {
        return Err(アセットの実行時形式の読み書きError::描画対象なし);
    }
    let 先頭の描画対象 = try_描画対象を読む(&mut 入力)?;
    let mut 識別子一覧 = HashSet::with_capacity(対象数);
    識別子一覧.insert(先頭の描画対象.識別子.番号を返す());
    let mut 残りの描画対象一覧 = Vec::with_capacity(対象数 - 1);
    for _ in 1..対象数 {
        let 対象 = try_描画対象を読む(&mut 入力)?;
        let 番号 = 対象.識別子.番号を返す();
        if !識別子一覧.insert(番号) {
            return Err(アセットの実行時形式の読み書きError::描画対象ID重複(番号));
        }
        残りの描画対象一覧.push(対象);
    }
    let スキン = read_element::スキンを読む(&mut 入力)?;
    read_element::check頂点属性(std::iter::once(&先頭の描画対象).chain(&残りの描画対象一覧).map(|対象| 対象.形状.スキン頂点属性一覧()), スキン.as_ref())?;
    let アニメーション一覧 = read_element::アニメーション一覧を読む(&mut 入力, スキン.as_ref())?;
    入力.check完了()?;
    Ok(シーン版3 {
        先頭の描画対象,
        残りの描画対象一覧,
        スキン,
        アニメーション一覧,
    })
}

fn try_描画対象を読む(入力: &mut 読取位置<'_>) -> Result<描画対象版3, アセットの実行時形式の読み書きError> {
    Ok(描画対象版3 {
        識別子: 描画対象ID::new(入力.try_u64()?),
        所有チャンク: チャンク座標::番号から復元する(入力.try_u64()?),
        ローカルからワールド: 変換::<ローカル, ワールド>::from列優先配列(read_element::try_行列を読む(入力)?),
        形状: try_形状を読む(入力)?,
        マテリアル: read_element::マテリアルを読む(入力)?,
    })
}

fn try_形状を読む(入力: &mut 読取位置<'_>) -> Result<描画形状, アセットの実行時形式の読み書きError> {
    match 入力.try_u8()? {
        通常メッシュの判別値 => Ok(描画形状::通常メッシュ(read_element::旧版のメッシュを読む(入力)?)),
        地形LODメッシュ群の判別値 => {
            let (最詳細段, より粗い段一覧) = try_メッシュ列を読む(入力, アセットの実行時形式の読み書きError::地形LOD段なし)?;
            Ok(描画形状::地形LODメッシュ群(地形LODメッシュ群::try_new(最詳細段, より粗い段一覧)?))
        }
        インスタンス群の判別値 => Ok(描画形状::インスタンス群(try_インスタンス群を読む(入力)?)),
        不正 => Err(アセットの実行時形式の読み書きError::未知の描画形状(不正)),
    }
}

fn try_メッシュ列を読む(入力: &mut 読取位置<'_>, 空段の失敗: アセットの実行時形式の読み書きError) -> Result<(メッシュデータ, Vec<メッシュデータ>), アセットの実行時形式の読み書きError> {
    read_element::メッシュ列を読む(入力, read_element::メッシュ最小長, 空段の失敗, read_element::旧版のメッシュを読む)
}

fn try_インスタンス群を読む(入力: &mut 読取位置<'_>) -> Result<インスタンス群, アセットの実行時形式の読み書きError> {
    let 空段の失敗 = アセットの実行時形式の読み書きError::インスタンス群不正(crate::asset::instance::インスタンス群の生成Error::原型段なし);
    let (最詳細段, より粗い段一覧) = try_メッシュ列を読む(入力, 空段の失敗)?;
    let mut 段一覧 = Vec::with_capacity(1 + より粗い段一覧.len());
    段一覧.push(最詳細段);
    段一覧.extend(より粗い段一覧);
    let 原型 = 原型::try_new(段一覧)?;
    let 配置一覧 = read_element::try_配置列を読む(入力)?;
    let 境界 = read_element::try_境界を読む(入力)?;
    Ok(インスタンス群::try_new(原型, 配置一覧, 境界)?)
}
