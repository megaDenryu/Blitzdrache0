//! @explain 進行の定義のファイルの状態: ファイルがあるか無いか。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

/// @explain 進行の定義のファイルの状態とは、プロジェクトフォルダーの進行の定義のファイルが、あるか無いかのことである。無いときは、章も時間帯も無い進行の定義として読む。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 進行の定義のファイルの状態 {
    /// @explain ファイルがある。中身を読む。
    ある,
    /// @explain ファイルが無い。章も時間帯も無い進行の定義として読む。
    無い,
}

impl M不変Data for 進行の定義のファイルの状態 {}
impl MValueObject for 進行の定義のファイルの状態 {}

impl fmt::Display for 進行の定義のファイルの状態 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ある => write!(書き先, "進行の定義のファイルがある"),
            Self::無い => write!(書き先, "進行の定義のファイルが無い(章も時間帯も無い進行の定義として読む)"),
        }
    }
}
