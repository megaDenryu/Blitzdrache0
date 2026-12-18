//! @explain 差し込み口の候補: 一覧を開いた時点の、候補のプレハブ1つと、コマンドの確認で断られた理由。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{アセットの識別子, プロジェクトフォルダーからの相対パス};
use blitz_editor_view::画面の理由;

/// @explain 差し込み口の候補とは、候補のアセットの識別子と相対パスと、コマンドの確認で断られた理由の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct 差し込み口の候補 {
    識別子: アセットの識別子,
    相対パス: プロジェクトフォルダーからの相対パス,
    選べない理由: Option<画面の理由>,
}

impl M不変Data for 差し込み口の候補 {}
impl MValueObject for 差し込み口の候補 {}

impl 差し込み口の候補 {
    pub(super) fn from識別子と相対パスと選べない理由(識別子: アセットの識別子, 相対パス: プロジェクトフォルダーからの相対パス, 選べない理由: Option<画面の理由>) -> Self {
        Self { 識別子, 相対パス, 選べない理由 }
    }

    pub(super) fn 識別子(&self) -> アセットの識別子 {
        self.識別子
    }

    pub(super) fn 相対パス(&self) -> &プロジェクトフォルダーからの相対パス {
        &self.相対パス
    }

    pub(super) fn 選べない理由(&self) -> Option<&画面の理由> {
        self.選べない理由.as_ref()
    }
}
