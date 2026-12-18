//! @explain 進行の定義の読み込みの状態: 進行の定義のファイルが無いか、読めたか、読めなかったか。

use blitz_design::{MValueObject, M不変Data};
use blitz_progress_editing_core::進行の定義のreadError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 進行の定義の読み込みの状態 {
    /// @explain 進行の定義のファイルが無い。章も時間帯も無い進行の定義として読む。
    無い,
    /// @explain 進行の定義のファイルを読めた。
    読めた,
    /// @explain 進行の定義のファイルを読めなかった。章も時間帯も無い進行の定義として読む。
    読めない {
        理由: 進行の定義のreadError,
    },
}

impl M不変Data for 進行の定義の読み込みの状態 {}
impl MValueObject for 進行の定義の読み込みの状態 {}
