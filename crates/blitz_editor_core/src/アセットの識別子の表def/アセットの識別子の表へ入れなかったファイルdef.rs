//! @explain アセットの識別子の表へ入れなかったファイル1つの、相対パスと理由の組。

use blitz_design::{MValueObject, M不変Data};

use super::アセットの識別子の表へ入れなかったerror::アセットの識別子の表へ入れなかったError;
use crate::プロジェクトフォルダーからの相対パス;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct アセットの識別子の表へ入れなかったファイル {
    相対パス: プロジェクトフォルダーからの相対パス,
    理由: アセットの識別子の表へ入れなかったError,
}

impl M不変Data for アセットの識別子の表へ入れなかったファイル {}
impl MValueObject for アセットの識別子の表へ入れなかったファイル {}

impl アセットの識別子の表へ入れなかったファイル {
    pub(super) fn from相対パスと理由(相対パス: プロジェクトフォルダーからの相対パス, 理由: アセットの識別子の表へ入れなかったError) -> Self {
        Self { 相対パス, 理由 }
    }

    pub fn 相対パス(&self) -> &プロジェクトフォルダーからの相対パス {
        &self.相対パス
    }

    pub fn 理由(&self) -> &アセットの識別子の表へ入れなかったError {
        &self.理由
    }
}
