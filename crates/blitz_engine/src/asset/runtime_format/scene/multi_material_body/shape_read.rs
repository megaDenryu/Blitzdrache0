//! 版4と版5が共有する形状の並びを読む工程。受け取るのは読取位置、返すのは描画形状である。
//! 判別値1バイトの後に、通常メッシュ1つ・地形の段のメッシュ列・インスタンス群のいずれかが続く。
//! 形状の中にテクスチャは現れないため、この工程は版によって変わらない。
//! 参照: `_doc/設計/アセット実行時形式.md`「シーン内容の版3」

use super::super::super::アセットの実行時形式の読み書きError;
use super::super::bytes::読取位置;
use super::super::read_element;
use super::super::shape_tag::{インスタンス群の判別値, 地形LODメッシュ群の判別値, 通常メッシュの判別値};
use crate::asset::draw_shape::描画形状;
use crate::asset::instance::{インスタンス群, インスタンス群の生成Error, 原型};
use crate::asset::mesh_data::メッシュデータ;
use crate::asset::terrain_lod_meshes::地形LODメッシュ群;

pub(super) fn try_形状を読む(入力: &mut 読取位置<'_>) -> Result<描画形状, アセットの実行時形式の読み書きError> {
    match 入力.try_u8()? {
        通常メッシュの判別値 => Ok(描画形状::通常メッシュ(read_element::メッシュを読む(入力)?)),
        地形LODメッシュ群の判別値 => {
            let (最詳細段, より粗い段一覧) = try_メッシュ列を読む(入力, アセットの実行時形式の読み書きError::地形LOD段なし)?;
            Ok(描画形状::地形LODメッシュ群(地形LODメッシュ群::try_new(最詳細段, より粗い段一覧)?))
        }
        インスタンス群の判別値 => Ok(描画形状::インスタンス群(try_インスタンス群を読む(入力)?)),
        不正 => Err(アセットの実行時形式の読み書きError::未知の描画形状(不正)),
    }
}

fn try_メッシュ列を読む(入力: &mut 読取位置<'_>, 空段の失敗: アセットの実行時形式の読み書きError) -> Result<(メッシュデータ, Vec<メッシュデータ>), アセットの実行時形式の読み書きError> {
    read_element::メッシュ列を読む(入力, read_element::版4以降のメッシュ最小長, 空段の失敗, read_element::メッシュを読む)
}

fn try_インスタンス群を読む(入力: &mut 読取位置<'_>) -> Result<インスタンス群, アセットの実行時形式の読み書きError> {
    let 空段の失敗 = アセットの実行時形式の読み書きError::インスタンス群不正(インスタンス群の生成Error::原型段なし);
    let (最詳細段, より粗い段一覧) = try_メッシュ列を読む(入力, 空段の失敗)?;
    let mut 段一覧 = Vec::with_capacity(1 + より粗い段一覧.len());
    段一覧.push(最詳細段);
    段一覧.extend(より粗い段一覧);
    let 原型 = 原型::try_new(段一覧)?;
    let 配置一覧 = read_element::try_配置列を読む(入力)?;
    let 境界 = read_element::try_境界を読む(入力)?;
    Ok(インスタンス群::try_new(原型, 配置一覧, 境界)?)
}
