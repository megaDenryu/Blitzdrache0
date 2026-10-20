//! `cargo xtask gemini-japanese-check` が Gemini の結果として読む JSON の型(`Geminiの判定結果`・`指摘`)と、依頼文の雛形(`依頼文の雛形.txt`)の見本の JSON が、同じ形を言っていることの契約。
//! 雛形は Gemini に見せる見本であり、型は読む側の正本である。片方だけを変えると、Gemini が書く JSON をコードが読めなくなるか、コードが読むものを Gemini に伝えなくなる。
//! 参照: `.claude/agents/観点外のキモイ日本語チェック員.md` の「依頼文」

#![allow(clippy::unwrap_used)]

use serde_json::Value;

use crate::日本語の検査の依頼::判定結果def::Geminiの判定結果;

const 雛形: &str = include_str!("../../日本語の検査の依頼/依頼文の雛形.txt");

/// 見本の中で「または」で並べた選択肢の書き方と、並びの「...」の書き方を、実際の値に置き換える。置き換えの語が雛形から消えていれば、そのまま残って読めなくなり、テストが落ちる。
const 置き換え一覧: [(&str, &str); 4] = [
    ("\"識別子\" または \"コメント\"", "\"識別子\""),
    ("\"観点に当たる\" または \"観点の外\"", "\"観点の外\""),
    ("true または false", "true"),
    (", ...]", "]"),
];

/// 雛形の中の、行頭の `{` から行頭の `}` までの見本の JSON を、実際の値に置き換えて取り出す。
fn 雛形の見本の本文() -> String {
    let 改行をそろえた雛形 = 雛形.replace("\r\n", "\n");
    let 始め = 改行をそろえた雛形.find("\n{\n").unwrap_or_else(|| panic!("雛形に、行頭の {{ で始まる JSON の見本が無い")) + 1;
    let 終わり = 改行をそろえた雛形.rfind("\n}").unwrap_or_else(|| panic!("雛形に、行頭の }} で終わる JSON の見本が無い")) + 2;
    置き換え一覧.iter().fold(改行をそろえた雛形[始め..終わり].to_string(), |本文, (元, 先)| 本文.replace(元, 先))
}

#[test]
fn 雛形の見本のjsonは判定結果の型として読め書き戻しても欄が変わらない() {
    let 本文 = 雛形の見本の本文();
    let 判定結果 = Geminiの判定結果::try_parse結果の本文(&本文).unwrap_or_else(|理由| panic!("雛形の見本の JSON を判定結果の型として読めない: {理由}\n{本文}"));
    assert_eq!(判定結果.指摘一覧().len(), 1, "雛形の見本の指摘は1件である");
    let 見本の値: Value = serde_json::from_str(&本文).unwrap();
    let 書き戻した値: Value = serde_json::from_str(&判定結果.try_to_jsonの本文().unwrap()).unwrap();
    assert_eq!(書き戻した値, 見本の値, "型が持たない欄が雛形にあるか、型が書き戻す欄が雛形に無い");
}
