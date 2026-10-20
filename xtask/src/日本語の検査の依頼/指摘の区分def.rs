//! 指摘の区分: 指摘の `区分` の欄が言う、不自然さが規約の観点に当たるか外かの区分。依頼文の雛形(`依頼文の雛形.txt`)の `"観点に当たる" または "観点の外"` の2つの選択肢を、そのままの綴りで持つ。

use serde::{Deserialize, Serialize};

/// 指摘が、規約の観点に当たるか、観点の外か。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum 指摘の区分 {
    観点に当たる,
    観点の外,
}
