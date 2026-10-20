//! 日本語の検査の結果の照らし合わせの仕様が使う、指摘の並びを原文と照らし合わせて書き戻した値の組み立て。

#![allow(clippy::unwrap_used)]

use serde_json::{Value, json};

use crate::リポジトリのパス::リポジトリのルート;
use crate::日本語の検査の依頼::ファイルの原文def::ファイルの原文;
use crate::日本語の検査の依頼::ファイルの表記def::ファイルの表記;
use crate::日本語の検査の依頼::判定結果def::Geminiの判定結果;
use crate::日本語の検査の依頼::対象のファイルの表記def::対象のファイルの表記;
use crate::日本語の検査の依頼::指摘の照らし合わせdef::指摘の照らし合わせ;

pub(super) const 対象の表記: &str = "crates/例/src/対象.rs";
pub(super) const 別のファイルの表記: &str = "crates/例/src/別.rs";

pub(super) fn 絶対パス(表記: &str) -> blitz_file::絶対ファイルパス {
    ファイルの表記::new(表記.to_string()).try_to絶対ファイルパス(&リポジトリのルート()).unwrap()
}

/// 指摘の並びを、対象のファイルの原文と照らし合わせて書き戻したときの、指摘の並び。
pub(super) fn 照らし合わせた指摘一覧(対象の原文: &str, 指摘一覧: Value) -> Vec<Value> {
    let 本文 = json!({ "対象": 対象の表記, "指摘": 指摘一覧, "新しい観点の案": [], "不自然なものが無かったか": false }).to_string();
    let ルート = リポジトリのルート();
    let 照らし合わせ = 指摘の照らし合わせ::new(対象のファイルの表記::from絶対ファイルパス(&ルート, &絶対パス(対象の表記)), ファイルの原文::new(対象の原文.to_string()))
        .with別のファイルの原文(ファイルの表記::new(別のファイルの表記.to_string()), ファイルの原文::new("pub struct 別の型;\n".to_string()));
    let 書き戻した本文 = Geminiの判定結果::try_parse結果の本文(&本文).unwrap().with照らし合わせ(&照らし合わせ).try_to_jsonの本文().unwrap();
    let 書き戻した値: Value = serde_json::from_str(&書き戻した本文).unwrap();
    書き戻した値["指摘"].as_array().unwrap().clone()
}
