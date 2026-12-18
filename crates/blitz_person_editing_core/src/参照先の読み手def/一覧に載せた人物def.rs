//! @explain 一覧に載せた人物: 人物の一覧の1件。人物の識別子と名前と、ファイルのプロジェクトフォルダーからの相対パス。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::プロジェクトフォルダーからの相対パス;

use crate::{人物の名前, 人物の識別子};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 一覧に載せた人物 {
    識別子: 人物の識別子,
    名前: 人物の名前,
    ファイル: プロジェクトフォルダーからの相対パス,
}

impl M不変Data for 一覧に載せた人物 {}
impl MValueObject for 一覧に載せた人物 {}

impl 一覧に載せた人物 {
    pub(super) fn new(識別子: 人物の識別子, 名前: 人物の名前, ファイル: プロジェクトフォルダーからの相対パス) -> Self {
        Self { 識別子, 名前, ファイル }
    }

    pub fn 識別子(&self) -> &人物の識別子 {
        &self.識別子
    }

    pub fn 名前(&self) -> &人物の名前 {
        &self.名前
    }

    pub fn ファイル(&self) -> &プロジェクトフォルダーからの相対パス {
        &self.ファイル
    }
}
