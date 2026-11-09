//! プロジェクトの名前を持つ目印と、プロジェクトフォルダーの直下への読み書き。

#[path = "プロジェクトの目印def/プロジェクトの名前def.rs"]
mod プロジェクトの名前def;
#[path = "プロジェクトの目印def/プロジェクトの目印のパスの宣言.rs"]
mod プロジェクトの目印のパスの宣言;
#[path = "プロジェクトの目印def/目印の保存の形def.rs"]
mod 目印の保存の形def;
#[path = "プロジェクトの目印def/目印の読み書きの誤りdef.rs"]
mod 目印の読み書きの誤りdef;
#[path = "プロジェクトの目印def/目印を新しく書く.rs"]
mod 目印を新しく書く;

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::絶対ディレクトリパス;
pub(crate) use プロジェクトの名前def::{プロジェクトの名前, プロジェクトの名前の生成Error};
use プロジェクトの目印のパスの宣言::プロジェクトの目印のパス;
use 目印の保存の形def::目印の保存の形;
pub(crate) use 目印の読み書きの誤りdef::{目印のreadError, 目印のwriteError};

/// プロジェクトの目印とは、プロジェクトフォルダーに保存するプロジェクトの名前のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct プロジェクトの目印 {
    名前: プロジェクトの名前,
}

impl M不変Data for プロジェクトの目印 {}
impl MValueObject for プロジェクトの目印 {}

/// 目印を作った結果とは、新しく作ったか、既存の目印を残したかの区別のことである。
pub(crate) enum 目印を作った結果 {
    作った,
    既にある,
}

impl プロジェクトの目印 {
    pub(crate) fn 名前(&self) -> &プロジェクトの名前 {
        &self.名前
    }

    /// 目印が無い・内容が壊れている・版が読めない、を分けて返す。
    pub(crate) fn try_read(フォルダー: &絶対ディレクトリパス) -> Result<Self, 目印のreadError> {
        let パス = プロジェクトの目印のパス::ルートから組み立てる(フォルダー.clone());
        let 内容 = パス.目印().try_読む().map_err(|理由| match 理由.kind() {
            std::io::ErrorKind::NotFound => 目印のreadError::目印が無い,
            _ => 目印のreadError::ファイルを読めない(理由),
        })?;
        目印の保存の形::try_from内容(&内容)?.try_into目印()
    }

    /// フォルダーの名前で目印を作る。既存の目印は上書きしない。
    pub(crate) fn try_作る(フォルダー: &絶対ディレクトリパス) -> Result<目印を作った結果, 目印のwriteError> {
        let 目印 = Self {
            名前: プロジェクトの名前::try_from文字列(フォルダー.名前の表記())?,
        };
        let パス = プロジェクトの目印のパス::ルートから組み立てる(フォルダー.clone());
        let 内容 = 目印の保存の形::from目印(&目印).try_to内容()?;
        目印を新しく書く::try_書く(&パス, &内容)
    }
}
