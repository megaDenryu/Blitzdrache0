//! プロジェクト置き場の下にあると確かめた保存先。開いている編集ファイルへ渡す保存先と、返事と一覧に書く置き場からの相対パスは、いつも組で使うため1つの値にする。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::保存先;

use crate::置き場からの相対パス;

/// 置き場の下の保存先とは、置き場からの相対パスと、それを置き場へ繋ぎ、正規化した後の実体が置き場の下にあると確かめた保存先の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 置き場の下の保存先 {
    相対パス: 置き場からの相対パス,
    保存先: 保存先,
}

impl M不変Data for 置き場の下の保存先 {}
impl MValueObject for 置き場の下の保存先 {}

impl 置き場の下の保存先 {
    pub(crate) fn new(相対パス: 置き場からの相対パス, 保存先: 保存先) -> Self {
        Self { 相対パス, 保存先 }
    }

    /// 置き場からの相対パス。
    pub fn 相対パス(&self) -> &置き場からの相対パス {
        &self.相対パス
    }

    /// 開いている編集ファイルが読み書きする保存先。
    pub fn 保存先(&self) -> &保存先 {
        &self.保存先
    }
}
