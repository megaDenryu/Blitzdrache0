//! 命名チェック員との関係: 指摘1件が、命名チェック員の報告とどう関わるかを書く2つの欄(`命名チェック員の指摘か`・`命名チェック員に同意しない理由`)。Gemini が書く欄であり、このコマンドは読んで書き戻すだけで中身を使わない。
//!
//! 指摘の JSON の中では、`対案` の後ろに並ぶ。`命名チェック員の指摘か` は無ければ偽として読み、`命名チェック員に同意しない理由` は無ければ無しとして読んで書き戻さない。

use serde::{Deserialize, Serialize};

/// 指摘1件の、命名チェック員の報告との関わり。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct 命名チェック員との関係 {
    #[serde(default)]
    命名チェック員の指摘か: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    命名チェック員に同意しない理由: Option<String>,
}
