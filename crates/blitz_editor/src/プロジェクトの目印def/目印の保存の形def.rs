//! 目印の版1のJSONと、目印の型との変換。

use super::{プロジェクトの名前, プロジェクトの目印, 目印のreadError};
use crate::エディターの利用者ごとの設定def::版確認用の保存の形;
use blitz_editor_core::{保存の形の版の番号, 読める保存の形の版の範囲};

const 読める版: 読める保存の形の版の範囲 = 読める保存の形の版の範囲::new(保存の形の版の番号::new(1), 保存の形の版の番号::new(1));

/// 目印の保存の形とは、版とプロジェクトの名前を持つJSONの形のことである。
#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct 目印の保存の形 {
    #[serde(rename = "版")]
    版: u32,
    #[serde(rename = "名前")]
    名前: String,
}

impl 目印の保存の形 {
    pub(super) fn try_from内容(内容: &[u8]) -> Result<Self, 目印のreadError> {
        let 版だけ = 版確認用の保存の形::try_from内容(内容)?;
        読める版.check読める版(版だけ.版())?;
        Ok(serde_json::from_slice(内容)?)
    }

    pub(super) fn try_into目印(self) -> Result<プロジェクトの目印, 目印のreadError> {
        Ok(プロジェクトの目印 {
            名前: プロジェクトの名前::try_from文字列(self.名前)?,
        })
    }

    pub(super) fn from目印(目印: &プロジェクトの目印) -> Self {
        Self {
            版: 読める版.最新の版().番号(),
            名前: 目印.名前().文字列().to_owned(),
        }
    }

    pub(super) fn try_to内容(&self) -> serde_json::Result<Vec<u8>> {
        serde_json::to_vec_pretty(self)
    }
}
