//! 会話の行と場面の条件の出力。`judge-scenes` と `list-dialogue` が同じ形で出す。

use blitz_person_editing_core::{会話, 場面の条件, 人物の識別子};
use serde_json::{json, Value};

/// この関数は、会話の行を、行の番号(1から)・話者・文・台詞の識別子の並びの JSON にする。
pub(super) fn 会話をjsonにする(対象: &会話, 人物: &人物の識別子) -> Value {
    let 行list: Vec<Value> = 対象
        .行list()
        .iter()
        .enumerate()
        .map(|(位置, 行)| json!({ "行番号": 位置 + 1, "話者": 行.話者().文字列(), "文": 行.文().文字列(), "台詞の識別子": 行.to台詞の識別子(人物).to_string() }))
        .collect();
    Value::from(行list)
}

/// この関数は、会話の行を、見出しの下へ1行ずつ標準出力へ書く。
pub(super) fn print会話(見出し: &str, 対象: &会話, 人物: &人物の識別子) {
    println!("    {見出し}({}行)", 対象.行list().len());
    for (位置, 行) in 対象.行list().iter().enumerate() {
        println!("      {}. {}「{}」 [{}]", 位置 + 1, 行.話者().文字列(), 行.文().文字列(), 行.to台詞の識別子(人物));
    }
}

/// この関数は、名前で書いた場面の条件を JSON にする。
pub(super) fn 条件をjsonにする(条件: &場面の条件) -> Value {
    let 時間帯の名前list: Vec<&str> = 条件.時間帯list().iter().map(|名前| 名前.文字列()).collect();
    json!({
        "章": { "始まり": 条件.章().始まりの章().map(|名前| 名前.文字列()), "終わり": 条件.章().終わりの章().map(|名前| 名前.文字列()) },
        "時間帯": 時間帯の名前list,
    })
}

/// この関数は、名前で書いた場面の条件を、人が読む1行の文にする。
pub(super) fn 条件を文にする(条件: &場面の条件) -> String {
    let 章 = match (条件.章().始まりの章(), 条件.章().終わりの章()) {
        (None, None) => "どの章でも".to_string(),
        (Some(始まり), None) => format!("{}から", 始まり.文字列()),
        (None, Some(終わり)) => format!("{}まで", 終わり.文字列()),
        (Some(始まり), Some(終わり)) => format!("{}から{}まで", 始まり.文字列(), 終わり.文字列()),
    };
    let 時間帯 = if 条件.時間帯list().is_empty() {
        "どの時間帯でも".to_string()
    } else {
        条件.時間帯list().iter().map(|名前| 名前.文字列()).collect::<Vec<_>>().join("・")
    };
    format!("章: {章} / 時間帯: {時間帯}")
}
