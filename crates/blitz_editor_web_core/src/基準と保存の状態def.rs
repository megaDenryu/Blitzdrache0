//! 書き換えと保存の返事と、編集ファイルの変更の通知と取得の返事が持つ、基準と保存済みかの組。ブラウザは基準で次の要求を送り、保存済みかで未保存の印を出す。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::基準;

/// 基準と保存の状態とは、開いている編集ファイルの今の基準と、今の内容が保存した内容と同じかの組のことである。コマンドの送信・取り消し・やり直し・保存の返事と、編集ファイルの変更の通知と、編集ファイルの取得の返事に使う。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 基準と保存の状態 {
    基準: 基準,
    保存済みか: bool,
}

impl M不変Data for 基準と保存の状態 {}
impl MValueObject for 基準と保存の状態 {}

impl 基準と保存の状態 {
    pub(crate) fn new(基準: 基準, 保存済みか: bool) -> Self {
        Self { 基準, 保存済みか }
    }

    /// 開いている編集ファイルの今の基準。
    pub fn 基準(&self) -> &基準 {
        &self.基準
    }

    /// 今の内容が保存した内容と同じか。
    pub fn 保存済みか(&self) -> bool {
        self.保存済みか
    }
}
