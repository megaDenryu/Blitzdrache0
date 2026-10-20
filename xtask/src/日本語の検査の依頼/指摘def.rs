//! 指摘: Gemini が結果の `指摘` の並びに書いた1件。依頼文の雛形(`依頼文の雛形.txt`)の JSON の指摘1件の形を写した型であり、この型が結果の JSON の形の正本である。
//!
//! 欄の名前と並びは雛形の鍵と同じであり、書き戻す JSON の欄はこの順に並ぶ。雛形に無い欄を Gemini が足しても、読むときに捨てる。
//! Gemini が省くことのある欄は、`宣言の場所`・`観点`・`命名チェック員に同意しない理由` なら無しとして読んで書き戻さず、`対案` なら空として読む(命名チェック員の報告に関わる2つの欄は `命名チェック員との関係def.rs`)。
//! 照らし合わせが書き換えてよいのは、`場所` の行と、足す2つの欄(`照らし合わせで足す欄def.rs`)だけである。

use serde::{Deserialize, Serialize};

use super::命名チェック員との関係def::命名チェック員との関係;
use super::場所の表記def::場所の表記;
use super::指摘の区分def::指摘の区分;
use super::指摘の種類def::指摘の種類;
use super::照らし合わせで足す欄def::照らし合わせで足す欄;

/// Gemini が書いた指摘1件。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct 指摘 {
    種類: 指摘の種類,
    場所: String,
    表記: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    宣言の場所: Option<String>,
    区分: 指摘の区分,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    観点: Option<String>,
    なぜ不自然か: String,
    #[serde(default)]
    対案: Vec<String>,
    #[serde(flatten)]
    命名チェック員との関係: 命名チェック員との関係,
    #[serde(flatten)]
    足す欄: 照らし合わせで足す欄,
}

impl 指摘 {
    /// 表記が、識別子かコメントか。
    pub(crate) fn 種類(&self) -> 指摘の種類 {
        self.種類
    }

    /// ファイルに書かれているとおりの表記。
    pub(crate) fn 表記(&self) -> &str {
        &self.表記
    }

    /// 宣言を探すときの名前。表記が `型::メソッド()` のように書かれていれば、最後の部分から括弧を除いた名前にする。
    pub(crate) fn 宣言される名前(&self) -> &str {
        let 表記 = self.表記.trim();
        let 最後の部分 = 表記.rsplit("::").next().unwrap_or(表記);
        最後の部分.trim_end_matches("()")
    }

    /// 指摘した場所。
    pub(crate) fn 場所(&self) -> 場所の表記 {
        場所の表記::parse表記(&self.場所)
    }

    /// 識別子が宣言されている場所。欄が無いか空なら無し。
    pub(crate) fn 宣言の場所(&self) -> Option<場所の表記> {
        self.宣言の場所.as_deref().map(str::trim).filter(|表記| !表記.is_empty()).map(場所の表記::parse表記)
    }

    /// 規約の観点に当たるか、観点の外か。
    pub(crate) fn 区分(&self) -> 指摘の区分 {
        self.区分
    }

    /// 日本語の読み手にどう読めてしまうか。
    pub(crate) fn なぜ不自然か(&self) -> &str {
        &self.なぜ不自然か
    }

    /// 直した後の表記の案。
    pub(crate) fn 対案一覧(&self) -> &[String] {
        &self.対案
    }

    /// 照らし合わせで、表記が対象のファイルのどこにも無いと分かったか。
    pub(crate) fn 現物に無いか(&self) -> bool {
        self.足す欄.現物に無いか()
    }

    /// 照らし合わせで、宣言の場所に名前の宣言を確かめられなかったか。
    pub(crate) fn 宣言の場所を確かめられないか(&self) -> bool {
        self.足す欄.宣言の場所を確かめられないか()
    }

    /// `場所` の欄を置き換えた指摘。
    #[must_use]
    pub(crate) fn with場所(self, 場所: &場所の表記) -> Self {
        Self { 場所: 場所.to_string(), ..self }
    }

    /// 前の照らし合わせが足した2つの欄を空にした指摘。照らし合わせ直すときに、前の結果を引き継がないために使う。
    #[must_use]
    pub(crate) fn with足す欄を空に(self) -> Self {
        Self {
            足す欄: 照らし合わせで足す欄::default(),
            ..self
        }
    }

    /// `現物に無い` の欄を真にした指摘。
    #[must_use]
    pub(crate) fn with現物に無い(mut self) -> Self {
        self.足す欄 = self.足す欄.with現物に無い();
        self
    }

    /// `宣言の場所を確かめられない` の欄を真にした指摘。
    #[must_use]
    pub(crate) fn with宣言の場所を確かめられない(mut self) -> Self {
        self.足す欄 = self.足す欄.with宣言の場所を確かめられない();
        self
    }
}
