//! Geminiの判定結果: Gemini が結果のファイルへ書いた JSON 全体。依頼文の雛形(`依頼文の雛形.txt`)の JSON の最上位の形を写した型であり、指摘1件の形は `指摘def.rs` にある。
//!
//! 欄は雛形に並ぶ順に宣言し、書き戻す JSON の欄はこの順に並ぶ。`指摘` と `新しい観点の案` の欄は、並びだと分かる名前の欄へ `rename` で結ぶ。
//! 本文がそのまま読めなければ、最初の `{` から最後の `}` までを取り出して読み直す。Gemini は JSON の前後に説明の散文を書くことがあるためである。
//! 読めなかったとき、雛形の形に合わないときは、読めなかった理由を返す。読めない入力を指摘0件として扱わない。

use serde::{Deserialize, Serialize};
use serde_json::error::Category;

use super::ファイルの表記def::ファイルの表記;
use super::判定結果のparse_errordef::判定結果のparseError;
use super::指摘def::指摘;
use super::指摘の照らし合わせdef::指摘の照らし合わせ;
use super::結果の本文の読み方def::結果の本文の読み方;
use super::観点の候補def::観点の候補;

/// Gemini が書いた判定の結果。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Geminiの判定結果 {
    対象: String,
    #[serde(rename = "指摘")]
    指摘一覧: Vec<指摘>,
    #[serde(rename = "新しい観点の案", default)]
    新しい観点の案一覧: Vec<String>,
    不自然なものが無かったか: bool,
    #[serde(skip)]
    読み方: 結果の本文の読み方,
}

impl Geminiの判定結果 {
    /// 結果のファイルの本文を読む。
    pub(crate) fn try_parse結果の本文(本文: &str) -> Result<Self, 判定結果のparseError> {
        let 最初の誤り = match serde_json::from_str::<Self>(本文) {
            Ok(判定結果) => return Ok(判定結果),
            Err(誤り) if 誤り.classify() == Category::Data => return Err(判定結果のparseError::雛形の形に合わない { 理由: 誤り.to_string() }),
            Err(誤り) => 誤り,
        };
        let 取り出した本文 = match (本文.find('{'), 本文.rfind('}')) {
            (Some(始め), Some(終わり)) if 始め < 終わり => &本文[始め..=終わり],
            _ => return Err(判定結果のparseError::JSONとして読めない { 理由: 最初の誤り.to_string() }),
        };
        serde_json::from_str::<Self>(取り出した本文)
            .map(|判定結果| Self {
                読み方: 結果の本文の読み方::括弧の間を取り出して読めた,
                ..判定結果
            })
            .map_err(|誤り| match 誤り.classify() {
                Category::Data => 判定結果のparseError::雛形の形に合わない { 理由: 誤り.to_string() },
                _ => 判定結果のparseError::JSONとして読めない {
                    理由: format!("そのままでは {最初の誤り}、括弧の間を取り出しても {誤り}"),
                },
            })
    }

    /// 検査した対象のファイルの表記。ファイルに書かれたとおりであり、絶対パスか、ルートからの相対パスである。
    pub(crate) fn 対象(&self) -> &str {
        &self.対象
    }

    /// 本文をどう読めたか。
    pub(crate) fn 読み方(&self) -> 結果の本文の読み方 {
        self.読み方
    }

    /// 指摘を書かれた順に並べたもの。
    pub(crate) fn 指摘一覧(&self) -> &[指摘] {
        &self.指摘一覧
    }

    /// 候補置き場へ足す候補を、観点の外の指摘(現物に無いものを除く)、新しい観点の案の順に並べる。結果のファイルは、候補の行に書く結果のファイルの表記である。
    pub(crate) fn 観点の候補一覧(&self, 結果のファイル: &ファイルの表記) -> Vec<観点の候補> {
        let 指摘から = self.指摘一覧.iter().filter_map(|指摘| 観点の候補::from観点の外の指摘(指摘, 結果のファイル));
        let 案から = self.新しい観点の案一覧.iter().map(|案| 観点の候補::from新しい観点の案(案, 結果のファイル));
        指摘から.chain(案から).collect()
    }

    /// 全部の指摘を照らし合わせた判定結果。指摘を消さず、並びの順も変えない。
    #[must_use]
    pub(crate) fn with照らし合わせ(self, 照らし合わせ: &指摘の照らし合わせ) -> Self {
        let 指摘一覧 = self.指摘一覧.into_iter().map(|指摘| 照らし合わせ.照らし合わせる(指摘)).collect();
        Self { 指摘一覧, ..self }
    }

    /// 結果のファイルへ書き戻す本文。字下げをした JSON であり、欄は型の定義の順に並ぶ。
    pub(crate) fn try_to_jsonの本文(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self).map(|本文| format!("{本文}\n"))
    }
}
