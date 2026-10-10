//! シーン内容の実行時形式。版ごとの読み取りをここで分岐し、旧版は版固有の型で読んでから最新版へ変換する。
//! 書き出しは常に最新版で行い版を選ぶ引数を持たない。過去の版へ書き戻す用途が無く、選べるようにすると古い版を新たに増やせてしまうためである。
//! 参照: `_doc/設計/アセット実行時形式.md`

pub(crate) mod bytes;
pub(crate) mod mesh_layout;
mod multi_material_body;
pub(super) mod read_element;
mod shape_tag;
#[cfg(test)]
mod surface_layer_fixture;
mod texture_format_tag;
mod v1;
mod v2;
mod v3;
mod v4;
mod v5;
mod v6;
mod v7;
pub(super) mod write_element;

use super::{try_実行時アセットを開く, アセットの実行時形式の読み書きError, アセット形式版, 実行時アセットKind};
use crate::asset::scene_data::シーンデータ;

pub fn try_シーンを実行時形式へ格納する(シーン: &シーンデータ) -> Result<Vec<u8>, アセットの実行時形式の読み書きError> {
    v7::try_シーン内容を格納する(シーン)
}

pub fn try_実行時形式からシーンを読む(バイト列: &[u8]) -> Result<シーンデータ, アセットの実行時形式の読み書きError> {
    let アセット = try_実行時アセットを開く(バイト列)?;
    match アセット.種別 {
        実行時アセットKind::シーン => {}
        種別 @ (実行時アセットKind::カタログ | 実行時アセットKind::チャンク目録 | 実行時アセットKind::高さ場 | 実行時アセットKind::地表層テクスチャ集) => {
            return Err(アセットの実行時形式の読み書きError::アセット種別不一致 {
                期待: 実行時アセットKind::シーン.番号(),
                実際: 種別.番号(),
            });
        }
    }
    match アセット.形式版 {
        アセット形式版::V1 => Ok(v1::try_シーン内容を読む(アセット.内容)?.into最新()),
        アセット形式版::V2 => Ok(v2::try_シーン内容を読む(アセット.内容)?.into最新()),
        アセット形式版::V3 => Ok(v3::try_シーン内容を読む(アセット.内容)?.into最新()),
        アセット形式版::V4 => v4::try_シーン内容を読む(アセット.内容),
        アセット形式版::V5 => v5::try_シーン内容を読む(アセット.内容),
        アセット形式版::V6 => v6::try_シーン内容を読む(アセット.内容),
        アセット形式版::V7 => v7::try_シーン内容を読む(アセット.内容),
    }
}
