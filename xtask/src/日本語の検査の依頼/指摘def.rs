//! 指摘: Gemini が結果の `指摘` の並びに書いた1件。JSON のオブジェクトをそのまま持ち、照らし合わせが読む欄を読み出すメソッドと、照らし合わせが直す欄だけを置き換えるメソッドを持つ。
//!
//! オブジェクトを型付きの欄へ写さずにそのまま持つのは、Gemini の判定と対案を変えずに書き戻すためである。Gemini が雛形に無い欄を足しても、その欄は消えない。
//! 照らし合わせが書き換えてよいのは、`場所` の行と、足す2つの欄(`現物に無い`・`宣言の場所を確かめられない`)だけである。

use serde_json::{Map, Value};

use super::場所の表記def::場所の表記;

const 場所の鍵: &str = "場所";
const 現物に無いの鍵: &str = "現物に無い";
const 宣言の場所を確かめられないの鍵: &str = "宣言の場所を確かめられない";
const 観点に当たるの語: &str = "観点に当たる";
const 観点の外の語: &str = "観点の外";

/// 指摘の `区分` の欄が言う区分。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 指摘の区分 {
    観点に当たる,
    観点の外,
    読めない,
}

/// Gemini が書いた指摘1件。
pub(crate) struct 指摘(Map<String, Value>);

impl 指摘 {
    /// JSON の値がオブジェクトなら指摘にする。オブジェクトでなければ無し。
    pub(crate) fn from値(値: Value) -> Option<Self> {
        match 値 {
            Value::Object(欄一覧) => Some(Self(欄一覧)),
            _ => None,
        }
    }

    fn 文字列の欄(&self, 鍵: &str) -> Option<&str> {
        self.0.get(鍵).and_then(Value::as_str)
    }

    /// ファイルに書かれているとおりの表記。
    pub(crate) fn 表記(&self) -> Option<&str> {
        self.文字列の欄("表記")
    }

    /// 宣言を探すときの名前。表記が `型::メソッド()` のように書かれていれば、最後の部分から括弧を除いた名前にする。
    pub(crate) fn 宣言される名前(&self) -> Option<&str> {
        let 表記 = self.表記()?.trim();
        let 最後の部分 = 表記.rsplit("::").next().unwrap_or(表記);
        Some(最後の部分.trim_end_matches("()"))
    }

    /// 指摘した場所。
    pub(crate) fn 場所(&self) -> Option<場所の表記> {
        self.文字列の欄(場所の鍵).map(場所の表記::parse表記)
    }

    /// 識別子が宣言されている場所。空なら無し。
    pub(crate) fn 宣言の場所(&self) -> Option<場所の表記> {
        self.文字列の欄("宣言の場所").map(str::trim).filter(|表記| !表記.is_empty()).map(場所の表記::parse表記)
    }

    /// 規約の観点に当たるか、観点の外か。どちらの語でもなければ読めない。
    pub(crate) fn 区分(&self) -> 指摘の区分 {
        match self.文字列の欄("区分") {
            Some(観点に当たるの語) => 指摘の区分::観点に当たる,
            Some(観点の外の語) => 指摘の区分::観点の外,
            _ => 指摘の区分::読めない,
        }
    }

    /// 日本語の読み手にどう読めてしまうか。
    pub(crate) fn なぜ不自然か(&self) -> Option<&str> {
        self.文字列の欄("なぜ不自然か")
    }

    /// 直した後の表記の案。文字列でない要素は JSON の表記のまま並べる。
    pub(crate) fn 対案一覧(&self) -> Vec<String> {
        match self.0.get("対案") {
            Some(Value::Array(案一覧)) => 案一覧.iter().map(|案| 案.as_str().map_or_else(|| 案.to_string(), ToString::to_string)).collect(),
            Some(Value::String(案)) => vec![案.clone()],
            Some(案) => vec![案.to_string()],
            None => Vec::new(),
        }
    }

    /// 照らし合わせで、表記が対象のファイルのどこにも無いと分かったか。
    pub(crate) fn 現物に無いか(&self) -> bool {
        self.0.get(現物に無いの鍵) == Some(&Value::Bool(true))
    }

    /// 照らし合わせで、宣言の場所に名前の宣言を確かめられなかったか。
    pub(crate) fn 宣言の場所を確かめられないか(&self) -> bool {
        self.0.get(宣言の場所を確かめられないの鍵) == Some(&Value::Bool(true))
    }

    /// `場所` の欄を置き換えた指摘。
    #[must_use]
    pub(crate) fn with場所(mut self, 場所: &場所の表記) -> Self {
        self.0.insert(場所の鍵.to_string(), Value::String(場所.to_string()));
        self
    }

    /// `現物に無い` の欄を足した指摘。
    #[must_use]
    pub(crate) fn with現物に無い(mut self) -> Self {
        self.0.insert(現物に無いの鍵.to_string(), Value::Bool(true));
        self
    }

    /// `宣言の場所を確かめられない` の欄を足した指摘。
    #[must_use]
    pub(crate) fn with宣言の場所を確かめられない(mut self) -> Self {
        self.0.insert(宣言の場所を確かめられないの鍵.to_string(), Value::Bool(true));
        self
    }

    /// 書き戻すときの JSON の値。
    pub(crate) fn to値(&self) -> Value {
        Value::Object(self.0.clone())
    }
}
