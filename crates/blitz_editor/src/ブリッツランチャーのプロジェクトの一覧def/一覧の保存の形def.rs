//! 一覧のJSONと、型で持つ登録行との変換。

use super::登録したプロジェクトlistdef::登録したプロジェクトList;
use super::{一覧のreadError, 一覧のwriteError, 最後に開いた時刻, 登録したプロジェクト};
use crate::エディターの利用者ごとの設定def::バージョン確認用の保存の形;
use blitz_editor_core::{保存の形のバージョン, 絶対ディレクトリパス, 読み書きする保存の形のバージョン};
use std::path::Path;

const 読み書きするバージョン: 読み書きする保存の形のバージョン = 読み書きする保存の形のバージョン::new(保存の形のバージョン::new(0, 0));

/// 一覧の保存の形とは、バージョンの組と登録行をJSONへ写す形のことである。
#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct 一覧の保存の形 {
    リリースバージョン: u32,
    開発バージョン: u32,
    #[serde(rename = "プロジェクト")]
    プロジェクト: Vec<行の保存の形>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct 行の保存の形 {
    #[serde(rename = "フォルダー")]
    フォルダー: String,
    #[serde(rename = "最後に開いた時刻")]
    最後に開いた時刻: u64,
}

impl 一覧の保存の形 {
    pub(super) fn try_from内容(内容: &[u8]) -> Result<Self, 一覧のreadError> {
        let バージョンだけ = バージョン確認用の保存の形::try_from内容(内容)?;
        読み書きするバージョン.check読めるか(バージョンだけ.バージョン())?;
        Ok(serde_json::from_slice(内容)?)
    }

    pub(super) fn try_into行(self) -> Result<登録したプロジェクトList, 一覧のreadError> {
        let mut 行 = 登録したプロジェクトList::default();
        for 保存した行 in self.プロジェクト {
            if !Path::new(&保存した行.フォルダー).is_absolute() {
                return Err(一覧のreadError::絶対パスでない(保存した行.フォルダー));
            }
            let フォルダー = 絶対ディレクトリパス::try_fromダイアログで選ばれたもの(保存した行.フォルダー)?;
            let 時刻 = 最後に開いた時刻::from保存した経過秒(保存した行.最後に開いた時刻);
            行.追加する(登録したプロジェクト::new(フォルダー, 時刻));
        }
        Ok(行)
    }

    pub(super) fn try_from行(行: &登録したプロジェクトList) -> Result<Self, 一覧のwriteError> {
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
        Ok(Self {
            リリースバージョン: 読み書きするバージョン.バージョン().リリースバージョン(),
            開発バージョン: 読み書きするバージョン.バージョン().開発バージョン(),
            プロジェクト,
        })
    }

    pub(super) fn try_to内容(&self) -> serde_json::Result<Vec<u8>> {
        serde_json::to_vec_pretty(self)
    }
}
