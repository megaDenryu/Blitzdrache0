//! シーン内容の実行時形式。版ごとの読み取りをここで分岐し、旧版は版固有の型で読んでから最新版へ変換する。
//! 書き出しは常に最新版で行い版を選ぶ引数を持たない。過去の版へ書き戻す用途が無く、選べるようにすると古い版を新たに増やせてしまうためである。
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
#[path = "scene/テクスチャ格納形式のタグ.rs"]
mod テクスチャ格納形式のタグ;
#[path = "scene/メッシュ要素のバイト長.rs"]
pub(crate) mod メッシュ要素のバイト長;
#[cfg(test)]
#[path = "scene/地表の層の重ね合わせtest準備.rs"]
mod 地表の層の重ね合わせtest準備;
#[path = "scene/描画形状のタグ.rs"]
mod 描画形状のタグ;
#[path = "scene/複数材質の本体.rs"]
mod 複数材質の本体;
#[path = "scene/要素の書き込み.rs"]
pub(super) mod 要素の書き込み;
#[path = "scene/要素の読み取り.rs"]
pub(super) mod 要素の読み取り;

use super::{try_実行時アセットを開く, アセットの実行時形式の読み書きError, アセット形式版, 実行時アセットKind};
use crate::asset::シーンデータdef::シーンデータ;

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
