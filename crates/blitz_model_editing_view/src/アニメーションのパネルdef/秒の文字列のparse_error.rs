//! 秒の文字列のparseError: 打った秒の文字列を、整数のフリックの数へ読めない理由。

use blitz_design::{MValueObject, M不変Data};

/// 秒の文字列のparseErrorとは、打った秒の文字列(10進の数)を、時間差へ読めない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub(super) enum 秒の文字列のparseError {
    /// 10進の数として読めない。
    #[error("秒を10進の数で入力してください(例: 1.5)")]
    数でない,
    /// 小数点以下の桁が、読める上限より多い。
    #[error("小数点以下は9桁までです")]
    小数の桁が多すぎる,
    /// 時間差として持てる大きさを超えている。
    #[error("秒が大きすぎます")]
    大きすぎる,
}

impl M不変Data for 秒の文字列のparseError {}
impl MValueObject for 秒の文字列のparseError {}
