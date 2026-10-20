//! 指摘の種類: 指摘の `種類` の欄が言う、不自然さを見つけた表記の種類。依頼文の雛形(`依頼文の雛形.txt`)の `"識別子" または "コメント"` の2つの選択肢を、そのままの綴りで持つ。

use serde::{Deserialize, Serialize};

/// 指摘した表記が、識別子かコメントか。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum 指摘の種類 {
    識別子,
    コメント,
}
