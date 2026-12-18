//! @explain @contract 自動保存のファイルを書けなかった・名前を替えられなかった・消せなかった・戻せなかったことの、開いているファイルの保存先と理由。
//!
//! 失敗しても編集は止めず、開いているファイルの管理と要求の受け手は失敗を結果に載せて返す。層6が、要求の処理での失敗はウインドウのある起動ならお知らせ欄へ、画面なしの起動なら標準エラーへ出し、復旧の失敗は標準エラーへ出す。ただし、保存の形のバージョンが一致せず復元できなかった失敗は、ウインドウのある起動ではお知らせ欄へ出す。

use std::fmt::Display;

use blitz_design::{MValueObject, M不変Data};

#[path = "自動保存error/後始末error.rs"]
mod 後始末error;
#[path = "自動保存error/自動保存の操作def.rs"]
mod 自動保存の操作def;

pub(crate) use 後始末error::後始末Error;

use crate::{ファイルの追加Error, プロジェクトフォルダーからの相対パス, 保存の形のバージョンの確認Error};
pub use 自動保存の操作def::自動保存の操作;

/// @explain 自動保存Errorとは、開いているファイル1つの自動保存のファイルを、書けなかったか名前を替えられなかったか消せなかったか戻せなかったことの、開いているファイルの保存先と理由の組のことである。戻せなかった理由が保存の形のバージョンの不一致なら、その理由も持つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 自動保存Error {
    保存先: プロジェクトフォルダーからの相対パス,
    操作: 自動保存の操作,
    説明: String,
    バージョン不一致の理由: Option<保存の形のバージョンの確認Error>,
}

impl M不変Data for 自動保存Error {}
impl MValueObject for 自動保存Error {}

impl 自動保存Error {
    pub(crate) fn from書き込み失敗(保存先: プロジェクトフォルダーからの相対パス, 理由: impl Display, 後始末: Option<後始末Error>) -> Self {
        Self::from操作と保存先と理由(保存先, 自動保存の操作::書き込み, 後始末Error::to失敗の文(理由, 後始末))
    }

    pub(crate) fn from名前の変更失敗(保存先: プロジェクトフォルダーからの相対パス, 理由: impl Display, 後始末: Option<後始末Error>) -> Self {
        Self::from操作と保存先と理由(保存先, 自動保存の操作::名前の変更, 後始末Error::to失敗の文(理由, 後始末))
    }

    pub(crate) fn from削除失敗(保存先: プロジェクトフォルダーからの相対パス, 理由: impl Display) -> Self {
        Self::from操作と保存先と理由(保存先, 自動保存の操作::削除, 理由.to_string())
    }

    // @explain 元の保存先を相対パスにできないときも、起動時の削除失敗の文には元の表記を添える。
    pub(crate) fn from元の保存先の表記と削除失敗(自動保存先: プロジェクトフォルダーからの相対パス, 元の表記: String, 理由: impl Display) -> Self {
        Self::from操作と保存先と理由(自動保存先, 自動保存の操作::元の表記だけを得た保存済み用のファイルの削除(元の表記), 理由.to_string())
    }

    pub(crate) fn from書き手のスレッドの起動失敗(保存先: プロジェクトフォルダーからの相対パス, 理由: impl Display) -> Self {
        Self::from操作と保存先と理由(保存先, 自動保存の操作::書き手のスレッドの起動, 理由.to_string())
    }

    pub(crate) fn from復元失敗(保存先: プロジェクトフォルダーからの相対パス, 理由: impl Display) -> Self {
        Self::from操作と保存先と理由(保存先, 自動保存の操作::復元, 理由.to_string())
    }

    /// @explain 自動保存のファイルの中身から開いているファイルを足せなかった理由から作る。理由が保存の形のバージョンの不一致なら、その理由を持つ。
    pub(crate) fn from復元時のファイルの追加error(保存先: プロジェクトフォルダーからの相対パス, 理由: &ファイルの追加Error) -> Self {
        Self {
            保存先,
            操作: 自動保存の操作::復元,
            説明: 理由.to_string(),
            バージョン不一致の理由: 理由.バージョン不一致の理由().copied(),
        }
    }

    fn from操作と保存先と理由(保存先: プロジェクトフォルダーからの相対パス, 操作: 自動保存の操作, 説明: String) -> Self {
        Self {
            保存先,
            操作,
            説明,
            バージョン不一致の理由: None,
        }
    }

    /// @explain 自動保存のファイルの元のファイルの、プロジェクトフォルダーからの相対パス。元のファイルの保存先を決められなかったときは、自動保存のファイルの相対パスである。
    pub fn 保存先(&self) -> &プロジェクトフォルダーからの相対パス {
        &self.保存先
    }

    pub fn 失敗した操作(&self) -> &自動保存の操作 {
        &self.操作
    }

    /// @explain 何ができなかったかを言う文。理由は含まない。
    pub fn 失敗した操作の文(&self) -> String {
        self.操作.to失敗した操作の文(&self.保存先)
    }

    pub fn 説明(&self) -> &str {
        &self.説明
    }

    /// @explain 戻せなかった理由が、保存の形のバージョンが読み書きするバージョンと違って読み込めなかったものなら、その理由を返す。そのほかの失敗のときは値を持たない。
    pub fn バージョン不一致の理由(&self) -> Option<&保存の形のバージョンの確認Error> {
        self.バージョン不一致の理由.as_ref()
    }
}

impl Display for 自動保存Error {
    fn fmt(&self, 書き先: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(書き先, "{}: {}", self.失敗した操作の文(), self.説明())
    }
}
