//! @external @contract @explain glTFファイルの入っているディレクトリからの相対URI読み込み。バッファ・画像の
//! 外部ファイル参照の両方から使う共通処理。
//!
//! `uri` はglTFの中身が決める表記であり、パスの木では宣言できない。斜線で区切った相対ファイルパスとして成分ごとに確認し、
//! glTFファイルの入っているディレクトリへ繋いでから読む。ルートの外へ出る表記(`..`)と絶対パスは読まずに拒む。

use std::path::PathBuf;

use blitz_file::{相対ファイルパス, 絶対ディレクトリパス};

use crate::error::{ソースのglTFのreadError, ソースのファイルのreadError};

/// @contract @explain glTFファイルの入っているディレクトリからの相対ファイルパスとしてバイト列を読む。戻り値は読んだバイト列と、
/// 実際に読んだファイルの生のパス(参照ファイル一覧・ホットリロード監視用。シーンの参照ファイル一覧が生のパスで持つ)。
///
/// 前提: `uri`は`data:`スキームでないことを呼び出し側が確認済み
/// (data URIは未対応として個別の型付きエラーで扱う)。
pub(super) fn try_外部ファイルを読む(gltfのディレクトリ: &絶対ディレクトリパス, uri: &str) -> Result<(Vec<u8>, PathBuf), ソースのglTFのreadError> {
    let 相対 = 相対ファイルパス::try_from斜線で区切った表記(uri).map_err(|原因| ソースのファイルのreadError::Uriが相対ファイルパスでない {
        gltfのディレクトリ: gltfのディレクトリ.clone(),
        uri: uri.to_string(),
        原因,
    })?;
    let ファイル = gltfのディレクトリ.相対ファイルパスを繋ぐ(&相対);
    let バイト列 = ファイル.try_readバイト列().map_err(|原因| ソースのファイルのreadError::読めない { ファイル: ファイル.clone(), 原因 })?;
    Ok((バイト列, ファイル.外部の道具へ渡すパス().to_path_buf()))
}
