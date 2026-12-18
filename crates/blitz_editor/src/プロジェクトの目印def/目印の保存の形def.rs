//! @explain @coupled 目印の保存の形: 目印のJSONと、プロジェクトの見分けとの変換。読み書きする保存の形のバージョンの定数もここに置く。
//! 保存の形のバージョンの欄は、共有のクレート `blitz_form_version_json` が読み書きする。この型はバージョンの欄を持たない。

use super::目印のreadError;
use blitz_editor_core::{プロジェクトの名前, プロジェクトの見分け, プロジェクトの識別子, リリースバージョンの番号, 読み書きする保存の形のバージョン, 開発バージョンの番号};
use blitz_form_version_json::JSONの書き方;

const 目印の読み書きするバージョン: 読み書きする保存の形のバージョン =
    読み書きする保存の形のバージョン::fromリリースバージョンと開発バージョン(リリースバージョンの番号::from番号(0), 開発バージョンの番号::from番号(2));

/// @explain 目印の保存の形とは、プロジェクトの名前と、32桁の16進の小文字で書いたプロジェクトの識別子を持つ、目印のJSONの形のことである。
#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct 目印の保存の形 {
    #[serde(rename = "名前")]
    名前: String,
    #[serde(rename = "識別子")]
    識別子: String,
}

impl 目印の保存の形 {
    /// @explain 内容の保存の形のバージョンを確認し、読み書きするバージョンと同じときだけ、目印の形として読む。
    pub(super) fn try_from_jsonバイト列(jsonバイト列: &[u8]) -> Result<Self, 目印のreadError> {
        blitz_form_version_json::try_parse_jsonバイト列(目印の読み書きするバージョン, jsonバイト列)
    }

    pub(super) fn from見分け(見分け: &プロジェクトの見分け) -> Self {
        Self {
            名前: 見分け.名前().文字列().to_owned(),
            識別子: 見分け.識別子().to表記(),
        }
    }

    /// @explain 名前はそのまま、識別子だけを替えた形。
    pub(super) fn with識別子(self, 識別子: プロジェクトの識別子) -> Self {
        Self { 識別子: 識別子.to表記(), ..self }
    }

    /// @explain 識別子の表記と名前を確認して、プロジェクトの見分けへ変える。
    pub(super) fn try_to見分け(&self) -> Result<プロジェクトの見分け, 目印のreadError> {
        let 識別子 = プロジェクトの識別子::try_from表記(&self.識別子)?;
        let 名前 = プロジェクトの名前::try_from文字列(self.名前.clone())?;
        Ok(プロジェクトの見分け::from識別子と名前(識別子, 名前))
    }

    pub(super) fn try_to_jsonバイト列(&self) -> serde_json::Result<Vec<u8>> {
        blitz_form_version_json::try_to_jsonバイト列(目印の読み書きするバージョン, self, JSONの書き方::整形)
    }
}
