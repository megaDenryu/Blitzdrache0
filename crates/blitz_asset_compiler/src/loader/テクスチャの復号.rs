//! @explain gltf::Textureから画像バイト列を読み取りRGBA8へデコードする共通処理。
//! ベースカラー・metallicRoughness・法線マップの3種のテクスチャ抽出がこの
//! 1関数を共有する（判断23）。

use std::path::PathBuf;

use blitz_engine::テクスチャデータ;

use super::画像の復号::try_画像のバイト列をrgba8へ復号する;
use crate::error::ソースのglTFのreadError;

use super::document::読み込んだGltf;
use super::file::try_外部ファイルを読む;

/// @contract 戻り値の2番目は、外部画像ファイルを読んだ場合のそのパス(参照ファイル一覧用)。
pub(super) fn try_デコードする(gltf: &読み込んだGltf, テクスチャ: &gltf::Texture<'_>) -> Result<(テクスチャデータ, Option<PathBuf>), ソースのglTFのreadError> {
    let 画像 = テクスチャ.source();
    let (バイト列, 参照パス) = try_画像バイト列を取り出す(gltf, &画像)?;

    let 復号済み = try_画像のバイト列をrgba8へ復号する(&バイト列).map_err(|原因| ソースのglTFのreadError::画像デコード失敗 {
        テクスチャ番号: テクスチャ.index(), 原因
    })?;
    Ok((復号済み, 参照パス))
}

fn try_画像バイト列を取り出す(gltf: &読み込んだGltf, 画像: &gltf::image::Image<'_>) -> Result<(Vec<u8>, Option<PathBuf>), ソースのglTFのreadError> {
    match 画像.source() {
        gltf::image::Source::Uri { uri, .. } => {
            if uri.starts_with("data:") {
                return Err(ソースのglTFのreadError::未対応画像形式);
            }
            let (バイト列, パス) = try_外部ファイルを読む(&gltf.基準ディレクトリ, uri)?;
            Ok((バイト列, Some(パス)))
        }
        gltf::image::Source::View { view, .. } => {
            let バッファ = gltf.バッファ一覧.get(view.buffer().index()).ok_or(ソースのglTFのreadError::未対応画像形式)?;
            let 開始 = view.offset();
            let 終了 = 開始 + view.length();
            let バイト列 = バッファ.get(開始..終了).map(<[u8]>::to_vec).ok_or(ソースのglTFのreadError::未対応画像形式)?;
            Ok((バイト列, None))
        }
    }
}
