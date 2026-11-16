use super::目印のreadError;
use crate::エディターの利用者ごとの設定def::バージョン確認用の保存の形;
use blitz_editor_core::{プロジェクトの名前, プロジェクトの見分け, プロジェクトの識別子, 保存の形のバージョン, 読み書きする保存の形のバージョン};

const 読み書きするバージョン: 読み書きする保存の形のバージョン = 読み書きする保存の形のバージョン::new(保存の形のバージョン::new(0, 0));

/// 目印の保存の形とは、バージョンの組とプロジェクトの名前と、32桁の16進の小文字で書いたプロジェクトの識別子を持つ、JSONの形のことである。
#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct 目印の保存の形 {
    リリースバージョン: u32,
    開発バージョン: u32,
    #[serde(rename = "名前")]
    名前: String,
    #[serde(rename = "識別子")]
    識別子: String,
}

impl 目印の保存の形 {
    pub(super) fn try_from内容(内容: &[u8]) -> Result<Self, 目印のreadError> {
        let バージョンだけ = バージョン確認用の保存の形::try_from内容(内容)?;
        読み書きするバージョン.check読めるか(バージョンだけ.バージョン())?;
        Ok(serde_json::from_slice(内容)?)
    }

    /// 名前と識別子から、保存の形を作る。
    pub(super) fn from名前と識別子(名前: String, 識別子: プロジェクトの識別子) -> Self {
        Self {
            リリースバージョン: 読み書きするバージョン.バージョン().リリースバージョン(),
            開発バージョン: 読み書きするバージョン.バージョン().開発バージョン(),
            名前,
            識別子: 識別子.to表記(),
        }
    }

    pub(super) fn from見分け(見分け: &プロジェクトの見分け) -> Self {
        Self::from名前と識別子(見分け.名前().文字列().to_owned(), *見分け.識別子())
    }

    /// 名前はそのまま、識別子だけを替えた形。
    pub(super) fn with識別子(self, 識別子: プロジェクトの識別子) -> Self {
        Self { 識別子: 識別子.to表記(), ..self }
    }

    /// 識別子の表記と名前を確かめて、プロジェクトの見分けへ変える。
    pub(super) fn try_to見分け(&self) -> Result<プロジェクトの見分け, 目印のreadError> {
        let 識別子 = プロジェクトの識別子::try_from表記(&self.識別子)?;
        let 名前 = プロジェクトの名前::try_from文字列(self.名前.clone())?;
        Ok(プロジェクトの見分け::from識別子と名前(識別子, 名前))
    }

    pub(super) fn try_to内容(&self) -> serde_json::Result<Vec<u8>> {
        serde_json::to_vec_pretty(self)
    }
}
