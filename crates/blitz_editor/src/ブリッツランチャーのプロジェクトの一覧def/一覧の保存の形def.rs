//! 一覧のJSONと、型で持つ登録行との変換。

use super::登録したプロジェクトlistdef::登録したプロジェクトList;
use super::{一覧のreadError, 一覧のwriteError, 最後に開いた時刻, 登録したプロジェクト};
use blitz_editor_core::{リリースバージョンの番号, 絶対ディレクトリパス, 読み書きする保存の形のバージョン, 開発バージョンの番号};
use blitz_form_version_json::JSONの書き方;
use std::path::Path;

/// 一覧が読み書きする保存の形のバージョン。
const 読み書きするバージョン: 読み書きする保存の形のバージョン = 読み書きする保存の形のバージョン::fromリリースバージョンと開発バージョン(リリースバージョンの番号::from番号(0), 開発バージョンの番号::from番号(1));

/// 一覧の保存の形とは、登録行をJSONへ写す形のことである。
#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct 一覧の保存の形 {
    #[serde(rename = "プロジェクト")]
    プロジェクトlist: Vec<行の保存の形>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct 行の保存の形 {
    #[serde(rename = "フォルダー")]
    フォルダー: String,
    #[serde(rename = "最後に開いた時刻")]
    最後に開いた時刻: u64,
}

impl 一覧の保存の形 {
    pub(super) fn try_from_jsonバイト列(jsonバイト列: &[u8]) -> Result<Self, 一覧のreadError> {
        blitz_form_version_json::try_parse_jsonバイト列(読み書きするバージョン, jsonバイト列)
    }

    pub(super) fn try_into行list(self) -> Result<登録したプロジェクトList, 一覧のreadError> {
        let mut 行 = 登録したプロジェクトList::default();
        for 保存した行 in self.プロジェクトlist {
            if !Path::new(&保存した行.フォルダー).is_absolute() {
                return Err(一覧のreadError::絶対パスでない(保存した行.フォルダー));
            }
            let フォルダー = 絶対ディレクトリパス::try_fromダイアログで選ばれたもの(保存した行.フォルダー)?;
            let 時刻 = 最後に開いた時刻::from保存した経過秒(保存した行.最後に開いた時刻);
            行.追加する(登録したプロジェクト::new(フォルダー, 時刻));
        }
        Ok(行)
    }

    pub(super) fn try_from行list(行: &登録したプロジェクトList) -> Result<Self, 一覧のwriteError> {
        let プロジェクト = 行
            .新しい順の行()
            .into_iter()
            .map(|行| {
                let フォルダー = 行.フォルダー().外部の道具へ渡すパス().to_str().ok_or_else(|| 一覧のwriteError::パスを文字列にできない(行.フォルダー().to_string()))?;
                Ok(行の保存の形 {
                    フォルダー: フォルダー.to_owned(),
                    最後に開いた時刻: 行.最後に開いた時刻().保存する経過秒(),
                })
            })
            .collect::<Result<_, 一覧のwriteError>>()?;
        Ok(Self { プロジェクトlist: プロジェクト })
    }

    pub(super) fn try_to_jsonバイト列(&self) -> serde_json::Result<Vec<u8>> {
        blitz_form_version_json::try_to_jsonバイト列(読み書きするバージョン, self, JSONの書き方::整形)
    }
}
