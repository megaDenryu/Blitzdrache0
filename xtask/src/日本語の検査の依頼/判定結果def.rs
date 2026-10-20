//! Geminiの判定結果: Gemini が結果のファイルへ書いた JSON 全体。読む工程(本文の解析)と、照らし合わせを全部の指摘へ当てる工程と、書き戻す工程を持つ。
//!
//! 本文がそのまま JSON として読めなければ、最初の `{` から最後の `}` までを取り出して読み直す。Gemini は JSON の前後に説明の散文を書くことがあるためである。
//! 読み直しても読めないとき、最上位がオブジェクトでないとき、`指摘` の並びが無いとき、指摘にオブジェクトでない要素があるときは、読めなかった理由を返す。読めない入力を指摘0件として扱わない。

use serde_json::{Map, Value};

use super::ファイルの表記def::ファイルの表記;
use super::判定結果のparse_errordef::判定結果のparseError;
use super::指摘def::指摘;
use super::指摘の照らし合わせdef::指摘の照らし合わせ;
use super::観点の候補def::観点の候補;

const 指摘の鍵: &str = "指摘";
const 新しい観点の案の鍵: &str = "新しい観点の案";

/// 結果の本文をどう読めたか。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 結果の本文の読み方 {
    そのまま読めた,
    括弧の間を取り出して読めた,
}

/// Gemini が書いた判定の結果。`指摘` の並びだけを指摘の値へ分け、残りの欄は書かれたまま持つ。
pub(crate) struct Geminiの判定結果 {
    指摘を除いた欄一覧: Map<String, Value>,
    指摘一覧: Vec<指摘>,
    読み方: 結果の本文の読み方,
}

impl Geminiの判定結果 {
    /// 結果のファイルの本文を読む。
    pub(crate) fn try_parse結果の本文(本文: &str) -> Result<Self, 判定結果のparseError> {
        let 最初の誤り = match serde_json::from_str::<Value>(本文) {
            Ok(値) => return Self::try_from値(値, 結果の本文の読み方::そのまま読めた),
            Err(誤り) => 誤り,
        };
        let 読めないときのエラー = |理由: String| 判定結果のparseError::JSONとして読めない { 理由 };
        let 取り出した本文 = match (本文.find('{'), 本文.rfind('}')) {
            (Some(始め), Some(終わり)) if 始め < 終わり => &本文[始め..=終わり],
            _ => return Err(読めないときのエラー(最初の誤り.to_string())),
        };
        let 値 = serde_json::from_str::<Value>(取り出した本文).map_err(|誤り| 読めないときのエラー(format!("そのままでは {最初の誤り}、括弧の間を取り出しても {誤り}")))?;
        Self::try_from値(値, 結果の本文の読み方::括弧の間を取り出して読めた)
    }

    fn try_from値(値: Value, 読み方: 結果の本文の読み方) -> Result<Self, 判定結果のparseError> {
        let Value::Object(mut 指摘を除いた欄一覧) = 値 else {
            return Err(判定結果のparseError::最上位がオブジェクトでない);
        };
        let Some(Value::Array(指摘の値一覧)) = 指摘を除いた欄一覧.remove(指摘の鍵) else {
            return Err(判定結果のparseError::指摘の並びが無い);
        };
        let 指摘一覧 = 指摘の値一覧
            .into_iter()
            .enumerate()
            .map(|(添字, 値)| 指摘::from値(値).ok_or(判定結果のparseError::指摘がオブジェクトでない { 何件目か: 添字 + 1 }))
            .collect::<Result<Vec<指摘>, 判定結果のparseError>>()?;
        Ok(Self {
            指摘を除いた欄一覧, 指摘一覧, 読み方
        })
    }

    /// 本文をどう読めたか。
    pub(crate) fn 読み方(&self) -> 結果の本文の読み方 {
        self.読み方
    }

    /// 指摘を書かれた順に並べたもの。
    pub(crate) fn 指摘一覧(&self) -> &[指摘] {
        &self.指摘一覧
    }

    /// `新しい観点の案` の並び。文字列でない要素は JSON の表記のまま並べる。欄が無ければ空。
    pub(crate) fn 新しい観点の案一覧(&self) -> Vec<String> {
        match self.指摘を除いた欄一覧.get(新しい観点の案の鍵) {
            Some(Value::Array(案一覧)) => 案一覧.iter().map(|案| 案.as_str().map_or_else(|| 案.to_string(), ToString::to_string)).collect(),
            _ => Vec::new(),
        }
    }

    /// 候補置き場へ足す候補を、観点の外の指摘(現物に無いものを除く)、新しい観点の案の順に並べる。結果のファイルは、候補の行に書く結果のファイルの表記である。
    pub(crate) fn 観点の候補一覧(&self, 結果のファイル: &ファイルの表記) -> Vec<観点の候補> {
        let 指摘から = self.指摘一覧.iter().filter_map(|指摘| 観点の候補::from観点の外の指摘(指摘, 結果のファイル));
        let 案から = self.新しい観点の案一覧().into_iter().map(|案| 観点の候補::from新しい観点の案(&案, 結果のファイル)).collect::<Vec<観点の候補>>();
        指摘から.chain(案から).collect()
    }

    /// 全部の指摘を照らし合わせた判定結果。指摘を消さず、並びの順も変えない。
    #[must_use]
    pub(crate) fn with照らし合わせ(self, 照らし合わせ: &指摘の照らし合わせ) -> Self {
        let Self {
            指摘を除いた欄一覧, 指摘一覧, 読み方
        } = self;
        let 指摘一覧 = 指摘一覧.into_iter().map(|指摘| 照らし合わせ.照らし合わせる(指摘)).collect();
        Self {
            指摘を除いた欄一覧, 指摘一覧, 読み方
        }
    }

    /// 結果のファイルへ書き戻す本文。字下げをした JSON であり、欄は serde_json が鍵の字の順に並べる。
    pub(crate) fn to_jsonの本文(&self) -> String {
        let mut 欄一覧 = self.指摘を除いた欄一覧.clone();
        欄一覧.insert(指摘の鍵.to_string(), Value::Array(self.指摘一覧.iter().map(指摘::to値).collect()));
        let 値 = Value::Object(欄一覧);
        format!("{}\n", serde_json::to_string_pretty(&値).unwrap_or_else(|_| 値.to_string()))
    }
}
