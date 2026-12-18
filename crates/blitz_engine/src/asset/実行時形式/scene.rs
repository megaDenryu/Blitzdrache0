//! @explain @contract @purpose @see シーン内容の実行時形式。形式バージョンごとの読み取りをここで分岐し、古い形式バージョンはバージョン固有の型で読んでから最新バージョンへ変換する。
//! 書き出しは常に最新バージョンで行い、バージョンを選ぶ引数を持たない。過去のバージョンへ書き戻す用途が無く、選べるようにすると古いバージョンを新たに増やせてしまうためである。
//! 参照: `_doc/設計/アセット実行時形式.md`

#[path = "scene/bytes.rs"]
pub(crate) mod bytes;
#[path = "scene/v1.rs"]
mod v1;
#[path = "scene/v2.rs"]
mod v2;
#[path = "scene/v3.rs"]
mod v3;
#[path = "scene/v4.rs"]
mod v4;
#[path = "scene/v5.rs"]
mod v5;
#[path = "scene/v6.rs"]
mod v6;
#[path = "scene/v7.rs"]
mod v7;
#[path = "scene/v8.rs"]
mod v8;
#[path = "scene/シーン内容の読み書きerror.rs"]
mod シーン内容の読み書きerror;
#[path = "scene/テクスチャ格納形式のタグ.rs"]
mod テクスチャ格納形式のタグ;
#[path = "scene/メッシュ要素のバイト長.rs"]
pub(crate) mod メッシュ要素のバイト長;
#[path = "scene/区間の式のタグ.rs"]
mod 区間の式のタグ;
#[path = "scene/描画形状のタグ.rs"]
pub(crate) mod 描画形状のタグ;
#[path = "scene/複数材質の本体.rs"]
pub(crate) mod 複数材質の本体;
#[path = "scene/要素の書き込み.rs"]
pub(crate) mod 要素の書き込み;
#[path = "scene/要素の読み取り.rs"]
pub(super) mod 要素の読み取り;

pub use シーン内容の読み書きerror::{
    アニメーションの読み書きError, シーン内容の読み書きError, スキンの読み書きError, メッシュの読み書きError, 描画対象の読み書きError, 材質の読み書きError
};

use super::{try_実行時アセットを開く, アセットの実行時形式の読み書きError, アセット形式のバージョン, 実行時アセットKind};
use crate::asset::シーンデータdef::シーンデータ;
use crate::asset::実行時形式::共通ヘッダーの読み書きError;

pub(in crate::asset) fn checkマテリアル係数(値: f32) -> Result<(), 材質の読み書きError> {
    if !(0.0..=1.0).contains(&値) {
        return Err(材質の読み書きError::マテリアル係数範囲外);
    }
    Ok(())
}

pub fn try_シーンを実行時形式へ格納する(シーン: &シーンデータ) -> Result<Vec<u8>, アセットの実行時形式の読み書きError> {
    v8::try_シーン内容を格納する(シーン)
}

pub fn try_実行時形式からシーンを読む(バイト列: &[u8]) -> Result<シーンデータ, アセットの実行時形式の読み書きError> {
    let アセット = try_実行時アセットを開く(バイト列)?;
    match アセット.種別 {
        実行時アセットKind::シーン => {}
        種別 @ (実行時アセットKind::カタログ
        | 実行時アセットKind::チャンク目録
        | 実行時アセットKind::高さ場
        | 実行時アセットKind::地表層テクスチャ集
        | 実行時アセットKind::人物の名簿
        | 実行時アセットKind::台本
        | 実行時アセットKind::音の波形
        | 実行時アセットKind::プレハブ
        | 実行時アセットKind::骨格) => {
            return Err(共通ヘッダーの読み書きError::アセット種別不一致 {
                期待: 実行時アセットKind::シーン.番号(),
                実際: 種別.番号(),
            }
            .into());
        }
    }
    match アセット.形式版 {
        アセット形式のバージョン::V1 => Ok(v1::try_シーン内容を読む(アセット.内容)?.into最新()),
        アセット形式のバージョン::V2 => Ok(v2::try_シーン内容を読む(アセット.内容)?.into最新()),
        アセット形式のバージョン::V3 => Ok(v3::try_シーン内容を読む(アセット.内容)?.into最新()),
        アセット形式のバージョン::V4 => Ok(v4::try_シーン内容を読む(アセット.内容)?),
        アセット形式のバージョン::V5 => Ok(v5::try_シーン内容を読む(アセット.内容)?),
        アセット形式のバージョン::V6 => Ok(v6::try_シーン内容を読む(アセット.内容)?),
        アセット形式のバージョン::V7 => Ok(v7::try_シーン内容を読む(アセット.内容)?),
        アセット形式のバージョン::V8 => Ok(v8::try_シーン内容を読む(アセット.内容)?),
    }
}
