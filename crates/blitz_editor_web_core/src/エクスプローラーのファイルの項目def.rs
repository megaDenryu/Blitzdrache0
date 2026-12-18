//! @explain エクスプローラーのファイルの項目。位置と、種類と、自動保存の有無の組。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::プロジェクトの中身のファイル;
use serde::{Deserialize, Serialize};

use crate::{ファイルの項目の種類, プロジェクトフォルダーからの相対パスの表記, 自動保存の有無の表記};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct エクスプローラーのファイルの項目 {
    位置: プロジェクトフォルダーからの相対パスの表記, // 自動保存の有無が「元のファイルが無い」のときは、元のファイルがあるはずだった位置
    種類: ファイルの項目の種類,
    自動保存: 自動保存の有無の表記,
}

impl M不変Data for エクスプローラーのファイルの項目 {}
impl MValueObject for エクスプローラーのファイルの項目 {}

impl エクスプローラーのファイルの項目 {
    pub(crate) fn fromプロジェクトの中身のファイルと種類(ファイル: &プロジェクトの中身のファイル, 種類: ファイルの項目の種類) -> Self {
        Self {
            位置: プロジェクトフォルダーからの相対パスの表記::fromファイルの位置(ファイル.位置()),
            種類,
            自動保存: 自動保存の有無の表記::from自動保存の有無(ファイル.自動保存()),
        }
    }

    pub fn 位置(&self) -> &プロジェクトフォルダーからの相対パスの表記 {
        &self.位置
    }

    pub fn 種類(&self) -> &ファイルの項目の種類 {
        &self.種類
    }

    pub fn 自動保存(&self) -> 自動保存の有無の表記 {
        self.自動保存
    }
}
