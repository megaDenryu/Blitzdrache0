//! 照らし合わせで足す欄: 指摘の照らし合わせが、Gemini の書いた指摘へ足す2つの欄(`現物に無い`・`宣言の場所を確かめられない`)。Gemini が書く欄ではなく、雛形(`依頼文の雛形.txt`)に無い。
//!
//! どちらも偽なら書き出さず、読むときに無ければ偽とする。指摘の JSON の中では、Gemini が書く欄の後ろへ並ぶ。

use serde::{Deserialize, Serialize};

/// 指摘1件に足す、照らし合わせの結果の欄。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct 照らし合わせで足す欄 {
    #[serde(default, skip_serializing_if = "偽か")]
    現物に無い: bool,
    #[serde(default, skip_serializing_if = "偽か")]
    宣言の場所を確かめられない: bool,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde の skip_serializing_if が欄への参照を渡す")]
fn 偽か(値: &bool) -> bool {
    !*値
}

impl 照らし合わせで足す欄 {
    /// 表記が対象のファイルのどこにも無いと分かったか。
    pub(crate) fn 現物に無いか(&self) -> bool {
        self.現物に無い
    }

    /// 宣言の場所に名前の宣言を確かめられなかったか。
    pub(crate) fn 宣言の場所を確かめられないか(&self) -> bool {
        self.宣言の場所を確かめられない
    }

    /// `現物に無い` を真にした欄。
    #[must_use]
    pub(crate) fn with現物に無い(self) -> Self {
        Self { 現物に無い: true, ..self }
    }

    /// `宣言の場所を確かめられない` を真にした欄。
    #[must_use]
    pub(crate) fn with宣言の場所を確かめられない(self) -> Self {
        Self {
            宣言の場所を確かめられない: true, ..self
        }
    }
}
