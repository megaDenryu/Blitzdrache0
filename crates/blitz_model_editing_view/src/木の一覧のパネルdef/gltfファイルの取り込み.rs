//! 木の一覧のパネルの求めから、指定されたプレハブに取り込む glTF のコマンドを組む。

use blitz_editor_core::開いているファイルの管理;
use blitz_editor_view::{外部の参照の読み込みError, 利用者が書いた文, 画面の文, 読み込んだglTFファイル};
use blitz_gltf_import::{シーンの取り込みError, 外部の参照の中身Map, 外部の参照の解決Error, 読んだglTF};

use super::gltfファイルの取り込みerror::選んだglTFファイルの取り込みError;
use super::取り込みの知らせの画面の文::to画面の文;
use super::組んだgltfの取り込みdef::組んだglTFの取り込み;
use crate::映しているプレハブdef::映しているプレハブ;
use crate::木の一覧のパネルの層6への求めdef::木の一覧のパネルの層6への求め;

impl 木の一覧のパネルの層6への求め {
    /// 外部の参照を読み、求めが持つプレハブと位置へ取り込むコマンドを組む。
    pub fn try_取り込みを組む(
        &self, 開いているファイルの管理: &開いているファイルの管理, gltfファイル: &読み込んだglTFファイル
    ) -> Result<組んだglTFの取り込み, 選んだglTFファイルの取り込みError> {
        let Self::取り込むglTFファイルを選んで取り込む { プレハブ: 対象, 持ち込む先 } = *self else {
            return Err(選んだglTFファイルの取り込みError::取り込みの求めが無い);
        };
        let プレハブ = 映しているプレハブ::find(開いているファイルの管理, Some(対象)).ok_or(選んだglTFファイルの取り込みError::対象のプレハブが無い)?;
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
            let 中身 = gltfファイル.try_read外部の参照(参照.相対パスの表記()).map_err(|理由| 選んだglTFファイルの取り込みError::参照 { 表記: 表記.to_owned(), 理由 })?;
            中身map = 中身map.with参照の中身(表記, 中身);
        }
        let 結果 = gltf.try_コマンドを組む(&中身map, プレハブ.プレハブ(), 持ち込む先, gltfファイル.名前())?;
        let 取り込んだファイルの名前 = 利用者が書いた文::from利用者が書いた文字列(gltfファイル.名前().to_owned());
        let 完了のお知らせの文 = 結果
            .知らせlist()
            .iter()
            .fold(画面の文!("「", 取り込んだファイルの名前, "」を取り込みました。"), |文, 知らせ| 文.続けた文(&to画面の文(知らせ)));
        Ok(組んだglTFの取り込み {
            コマンド: 結果.コマンド().clone(),
            完了のお知らせの文,
            取り込んだ木の根: 結果.根(),
        })
    }
}
