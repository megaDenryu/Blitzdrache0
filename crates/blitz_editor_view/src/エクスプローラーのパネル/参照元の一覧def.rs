//! @explain @coupled 参照元の一覧: エクスプローラーのパネルが木の代わりに出す、1つのファイルを参照しているファイルの一覧。層6がアセットの識別子の表から取り出して渡す。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::プロジェクトフォルダーからの相対パス;

/// @proof 参照元の一覧とは、調べた対象のファイルと、そのファイルのアセットの識別子を保存した内容の参照先に持つファイルの、プロジェクトフォルダーからの相対パスの順の列の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 参照元の一覧 {
    対象: プロジェクトフォルダーからの相対パス,
    参照元list: Vec<プロジェクトフォルダーからの相対パス>,
}

impl M不変Data for 参照元の一覧 {}
impl MValueObject for 参照元の一覧 {}

impl 参照元の一覧 {
    pub fn new(対象: プロジェクトフォルダーからの相対パス, 参照元list: Vec<プロジェクトフォルダーからの相対パス>) -> Self {
        Self { 対象, 参照元list }
    }

    pub fn 対象(&self) -> &プロジェクトフォルダーからの相対パス {
        &self.対象
    }

    /// @contract 参照元のファイル。プロジェクトフォルダーからの相対パスの順である。
    pub fn 参照元list(&self) -> &[プロジェクトフォルダーからの相対パス] {
        &self.参照元list
    }
}
