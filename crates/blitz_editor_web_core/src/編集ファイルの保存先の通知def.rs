//! @explain 名前を付けて保存で替わった保存先を運ぶ通知。種類が中身の書き換えを答えたときは、版も進む。
use crate::{プロジェクトフォルダーからの相対パスの表記, 基準と保存の状態};
use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 編集ファイルの保存先の通知 {
    基準と保存の状態: 基準と保存の状態,
    保存先: プロジェクトフォルダーからの相対パスの表記,
}
impl M不変Data for 編集ファイルの保存先の通知 {}
impl MValueObject for 編集ファイルの保存先の通知 {}
impl 編集ファイルの保存先の通知 {
    pub fn new(基準と保存の状態: 基準と保存の状態, 保存先: プロジェクトフォルダーからの相対パスの表記) -> Self {
        Self { 基準と保存の状態, 保存先 }
    }
}
