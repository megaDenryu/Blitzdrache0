//! gltf::Textureから画像バイト列を読み取りRGBA8へデコードする共通処理。
//! ベースカラー・metallicRoughness・法線マップの3種のテクスチャ抽出がこの
//! 1関数を共有する（判断23）。

use std::path::PathBuf;

use blitz_engine::テクスチャデータ;

use super::画像の復号::try_画像のバイト列をrgba8へ復号する;
use crate::error::ソースのglTFの読み取りError;

use super::document::開いた文書;
use super::file::try_外部ファイルを読む;

/// 戻り値の2番目は、外部画像ファイルを読んだ場合のそのパス(参照ファイル一覧用)。
pub(super) fn try_デコードする(文書: &開いた文書, テクスチャ: &gltf::Texture<'_>) -> Result<(テクスチャデータ, Option<PathBuf>), ソースのglTFの読み取りError> {
    let 画像 = テクスチャ.source();
    let (バイト列, 参照パス) = try_画像バイト列を取り出す(文書, &画像)?;

    let 復号済み = try_画像のバイト列をrgba8へ復号する(&バイト列).map_err(|誤り| ソースのglTFの読み取りError::画像デコード失敗(誤り.to_string()))?;
    Ok((復号済み, 参照パス))
}

fn try_画像バイト列を取り出す(文書: &開いた文書, 画像: &gltf::image::Image<'_>) -> Result<(Vec<u8>, Option<PathBuf>), ソースのglTFの読み取りError> {
    match 画像.source() {
        gltf::image::Source::Uri { uri, .. } => {
            if uri.starts_with("data:") {
                return Err(ソースのglTFの読み取りError::未対応画像形式);
            }
            let (バイト列, パス) = try_外部ファイルを読む(&文書.基準ディレクトリ, uri)?;
            Ok((バイト列, Some(パス)))
        }
        gltf::image::Source::View { view, .. } => {
            let バッファ = 文書.バッファ一覧.get(view.buffer().index()).ok_or(ソースのglTFの読み取りError::未対応画像形式)?;
            let 開始 = view.offset();
            let 終了 = 開始 + view.length();
            let バイト列 = バッファ.get(開始..終了).map(<[u8]>::to_vec).ok_or(ソースのglTFの読み取りError::未対応画像形式)?;
            Ok((バイト列, None))
        }
    }
}
