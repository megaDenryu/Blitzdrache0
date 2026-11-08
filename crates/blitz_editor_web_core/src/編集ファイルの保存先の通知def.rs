//! 版を進めない保存先の変更を運ぶ通知。
use crate::{基準と保存の状態, プロジェクトフォルダーからの相対パスの表記};
use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

/// 編集ファイルの保存先の通知とは、名前を付けて保存した編集ファイルの基準と保存の状態と新しい保存先の組のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 編集ファイルの保存先の通知 {
    基準と保存の状態: 基準と保存の状態,
    保存先: プロジェクトフォルダーからの相対パスの表記,
}
impl M不変Data for 編集ファイルの保存先の通知 {}
impl MValueObject for 編集ファイルの保存先の通知 {}
impl 編集ファイルの保存先の通知 {
    /// 保存した状態と新しい保存先から作る。
    pub fn new(基準と保存の状態: 基準と保存の状態, 保存先: プロジェクトフォルダーからの相対パスの表記) -> Self {
        Self { 基準と保存の状態, 保存先 }
    }
}
