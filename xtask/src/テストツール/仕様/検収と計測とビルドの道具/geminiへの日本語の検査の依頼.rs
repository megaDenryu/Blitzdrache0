//! `cargo xtask gemini-japanese-check` のうち、Gemini を呼ばずにテストできる2つの工程(依頼文の雛形を埋めること・指摘を現物と照らし合わせること)の仕様。候補置き場へ候補を足す工程は `geminiへの日本語の検査の依頼の候補の追記.rs` にある。
//! 参照: `.claude/agents/観点外のキモイ日本語チェック員.md` の「依頼文」「返ってきた結果の確かめ方」

#![allow(clippy::unwrap_used)]

use serde_json::{Value, json};

use crate::リポジトリのパス::リポジトリのルート;
use crate::日本語の検査の依頼::ファイルの原文def::ファイルの原文;
use crate::日本語の検査の依頼::ファイルの表記def::ファイルの表記;
use crate::日本語の検査の依頼::依頼文def::依頼文;
use crate::日本語の検査の依頼::判定結果def::Geminiの判定結果;
use crate::日本語の検査の依頼::対象のファイルの表記def::対象のファイルの表記;
use crate::日本語の検査の依頼::指摘の照らし合わせdef::指摘の照らし合わせ;
use crate::日本語の検査の依頼::検査で読み書きするファイルdef::検査で読み書きするファイル;

const 対象の表記: &str = "crates/例/src/対象.rs";
const 別のファイルの表記: &str = "crates/例/src/別.rs";
const 対象の原文: &str = "fn 跨ぎ表を作る() {}\n// 区間の跨ぎを数える\nstruct 太陽天頂区間の跨ぎ;\n\nfn 呼ぶ() { 跨ぎ表を作る(); }\n";

fn 絶対パス(表記: &str) -> blitz_file::絶対ファイルパス {
    ファイルの表記::new(表記.to_string()).try_to絶対ファイルパス(&リポジトリのルート()).unwrap()
}

#[test]
fn 依頼文は雛形の埋める箇所だけを対象と報告と結果のパスで埋め報告が無ければ無しと書く() {
    let 見本一覧 = [("報告がある", Some("報告.md"), "報告.md"), ("報告が無い", None, "無し")];
    for (見本の名前, 報告, 報告の欄に書く語) in 見本一覧 {
        let 報告のパス = 報告.map(絶対パス);
        let 報告の欄 = 報告のパス.as_ref().map_or_else(|| 報告の欄に書く語.to_string(), ToString::to_string);
        let ファイル = 検査で読み書きするファイル::from対象と結果と報告(絶対パス(対象の表記), 絶対パス("結果.json"), 報告のパス);
        let 本文 = 依頼文::fromファイル(&ファイル).本文().to_string();
        let 対象 = 絶対パス(対象の表記).to_string();
        assert!(本文.starts_with("目的: あなたは、Claude が書いたコードの日本語の識別子とコメントから"), "[{見本の名前}] 雛形の文の頭が変わった");
        assert!(本文.contains(&format!("対象は {対象} の1ファイルだけである。")), "[{見本の名前}] 対象のパスが依頼の文に入っていない");
        assert!(本文.contains(&format!("\"対象\": \"{対象}\"")), "[{見本の名前}] 対象のパスが JSON の形に入っていない");
        assert!(本文.contains(&format!("- 命名チェック員の報告: {報告の欄}\n")), "[{見本の名前}] 報告の欄が埋まっていない");
        assert!(本文.contains(&format!("あなたは、結果を {} へ", 絶対パス("結果.json"))), "[{見本の名前}] 結果のパスが入っていない");
        assert!(本文.contains("\"場所\": \"<ファイルの相対パス>:<行>\""), "[{見本の名前}] Gemini が埋める JSON の形の箇所まで埋めた");
    }
}

fn 照らし合わせた指摘一覧(指摘一覧: Value) -> Vec<Value> {
    let 本文 = json!({ "対象": 対象の表記, "指摘": 指摘一覧, "新しい観点の案": [], "不自然なものが無かったか": false }).to_string();
    let ルート = リポジトリのルート();
    let 照らし合わせ = 指摘の照らし合わせ::new(対象のファイルの表記::from絶対ファイルパス(&ルート, &絶対パス(対象の表記)), ファイルの原文::new(対象の原文.to_string()))
        .with別のファイルの原文(ファイルの表記::new(別のファイルの表記.to_string()), ファイルの原文::new("pub struct 別の型;\n".to_string()));
    let 書き戻した本文 = Geminiの判定結果::try_parse結果の本文(&本文).unwrap().with照らし合わせ(&照らし合わせ).try_to_jsonの本文().unwrap();
    let 書き戻した値: Value = serde_json::from_str(&書き戻した本文).unwrap();
    書き戻した値["指摘"].as_array().unwrap().clone()
}

#[test]
fn 指摘の照らし合わせは場所の行を現物の行へ直し現物に無い表記と確かめられない宣言の場所に欄を足し判定と対案を変えない() {
    // (見本の名前, 場所, 表記, 宣言の場所, 直した後の場所, 現物に無いか, 宣言の場所を確かめられないか)
    let 見本一覧 = [
        ("行が合っている", "crates/例/src/対象.rs:1", "跨ぎ表を作る", "同じ", "crates/例/src/対象.rs:1", false, false),
        ("行がずれている", "crates/例/src/対象.rs:4", "区間の跨ぎを数える", "", "crates/例/src/対象.rs:2", false, false),
        ("同じ表記が2行にあれば言われた行に近いほう", "crates/例/src/対象.rs:4", "跨ぎ表を作る", "", "crates/例/src/対象.rs:5", false, false),
        ("どこにも無い", "crates/例/src/対象.rs:1", "存在しない名前", "", "crates/例/src/対象.rs:1", true, false),
        ("宣言の場所に名前が無い", "crates/例/src/対象.rs:3", "太陽天頂区間の跨ぎ", "crates/例/src/別.rs:1", "crates/例/src/対象.rs:3", false, true),
        ("宣言の場所の前後2行に名前がある", "crates/例/src/対象.rs:5", "呼ぶ", "crates/例/src/対象.rs:3", "crates/例/src/対象.rs:5", false, false),
        (
            "原文の無いファイルの宣言は確かめられない",
            "crates/例/src/対象.rs:1",
            "跨ぎ表を作る",
            "crates/例/src/無い.rs:1",
            "crates/例/src/対象.rs:1",
            false,
            true,
        ),
    ];
    let 指摘一覧: Vec<Value> = 見本一覧
        .iter()
        .map(|(_, 場所, 表記, 宣言の場所, ..)| json!({ "種類": "識別子", "場所": 場所, "表記": 表記, "宣言の場所": 宣言の場所, "区分": "観点の外", "なぜ不自然か": "理由", "対案": ["案"] }))
        .collect();
    let 照らし合わせた一覧 = 照らし合わせた指摘一覧(Value::Array(指摘一覧));
    assert_eq!(照らし合わせた一覧.len(), 見本一覧.len(), "指摘を消した");
    for ((見本の名前, _, 表記, _, 直した後の場所, 現物に無いか, 確かめられないか), 指摘) in 見本一覧.iter().zip(&照らし合わせた一覧) {
        assert_eq!(指摘["場所"], json!(直した後の場所), "[{見本の名前}] 場所");
        assert_eq!(指摘.get("現物に無い").cloned(), (*現物に無いか).then_some(json!(true)), "[{見本の名前}] 現物に無い(偽のときは書き出さない)");
        assert_eq!(
            指摘.get("宣言の場所を確かめられない").cloned(),
            (*確かめられないか).then_some(json!(true)),
            "[{見本の名前}] 宣言の場所を確かめられない(偽のときは書き出さない)"
        );
        assert_eq!(
            (&指摘["表記"], &指摘["区分"], &指摘["対案"], &指摘["なぜ不自然か"]),
            (&json!(表記), &json!("観点の外"), &json!(["案"]), &json!("理由")),
            "[{見本の名前}] 判定・対案が変わった"
        );
    }
}
