//! 読み込んだ glTF ファイルと、その取り込み先から、外部の参照を読んで取り込みのコマンドを組む。

use blitz_editor_view::{外部の参照の読み込みError, 読み込んだglTFファイル};
use blitz_gltf_import::{シーンの取り込みError, 取り込みの結果, 外部の参照の中身Map, 外部の参照の解決Error, 読んだglTF};
use blitz_prefab_editing_core::{プレハブ, 持ち込む先};

use super::gltfファイルの取り込みerror::選んだglTFファイルの取り込みError;

/// glTF の外部の参照を読んでから、取り込み先へ部分木を足すコマンドを組む。
pub(super) fn try_取り込みの結果を組む(gltfファイル: &読み込んだglTFファイル, プレハブ: &プレハブ, 持ち込む先: 持ち込む先) -> Result<取り込みの結果, 選んだglTFファイルの取り込みError> {
    let gltf = 読んだglTF::try_parse(gltfファイル.バイト列())?;
    let 参照list = gltf.try_外部の参照list().map_err(|理由| match 理由 {
        シーンの取り込みError::参照(外部の参照の解決Error::外の場所を指す参照 { 参照の表記 }) => 選んだglTFファイルの取り込みError::参照 {
            表記: 参照の表記,
            理由: 外部の参照の読み込みError::フォルダーの外,
        },
        理由 => 理由.into(),
    })?;
    let mut 中身map = 外部の参照の中身Map::default();
    for 参照 in 参照list {
        let 表記 = 参照.参照の表記();
        let 中身 = gltfファイル.try_外部の参照を読む(参照.相対パスの表記()).map_err(|理由| 選んだglTFファイルの取り込みError::参照 {
            表記: 表記.to_owned(),
            理由,
        })?;
        中身map = 中身map.with参照の中身(表記, 中身);
    }
    Ok(gltf.try_コマンドを組む(&中身map, プレハブ, 持ち込む先, gltfファイル.名前())?)
}
