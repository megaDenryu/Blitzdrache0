//! 読み込んだ glTF ファイルと、その取り込み先から、外部の参照を読んで取り込みのコマンドを組む。

use blitz_editor_core::{開いているファイルの管理, 開いている編集ファイルの識別子};
use blitz_editor_view::{外部の参照の読み込みError, 読み込んだglTFファイル};
use blitz_gltf_import::{シーンの取り込みError, 外部の参照の中身Map, 外部の参照の解決Error, 読んだglTF};
use blitz_prefab_editing_core::{ゲームオブジェクトの識別子, プレハブCommand, 持ち込む先};

use super::gltfファイルの取り込みerror::選んだglTFファイルの取り込みError;
use crate::映しているプレハブdef::映しているプレハブ;

/// 指したプレハブに取り込むために、外部の参照を読み、適用するコマンド、完了のお知らせの文、取り込む根の識別子を返す。
pub fn try_選んだgltfファイルの取り込みを組む(
    開いているファイルの管理: &開いているファイルの管理,
    ファイル: 開いている編集ファイルの識別子,
    持ち込む先: 持ち込む先,
    gltfファイル: &読み込んだglTFファイル,
) -> Result<(プレハブCommand, String, ゲームオブジェクトの識別子), 選んだglTFファイルの取り込みError> {
    let プレハブ = 映しているプレハブ::find(開いているファイルの管理, Some(ファイル)).ok_or(選んだglTFファイルの取り込みError::宛先のプレハブが無い)?;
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
    let 結果 = gltf.try_コマンドを組む(&中身map, プレハブ.プレハブ(), 持ち込む先, gltfファイル.名前())?;
    let mut 完了のお知らせの文 = format!("「{}」を取り込みました。", gltfファイル.名前());
    for 知らせ in 結果.知らせlist() {
        完了のお知らせの文.push_str(&知らせ.to_string());
        完了のお知らせの文.push('。');
    }
    Ok((結果.コマンド().clone(), 完了のお知らせの文, 結果.根()))
}
