//! @explain 会話の行の出力。1回目と2回目に出る会話を、行の番号(1から)・話者・文・台詞の識別子を持つ JSON 配列と、見出し付きのテキスト行の List にする。

use blitz_person::台本の台詞の行;
use serde_json::{Value, json};

/// @explain この関数は、会話の行を JSON にする。話しかけられなくて会話が出ないときは null にする。
pub(super) fn 会話をjsonにする(会話: Option<&[台本の台詞の行]>) -> Value {
    let Some(行list) = 会話 else {
        return Value::Null;
    };
    let 行のjsonlist: Vec<Value> = 行list
        .iter()
        .enumerate()
        .map(|(位置, 行)| json!({ "行番号": 位置 + 1, "話者": 行.話者(), "文": 行.文(), "台詞の識別子": 行.台詞の識別子().to_string() }))
        .collect();
    Value::from(行のjsonlist)
}

/// @explain この関数は、会話の行を、見出しの行と行ごとの1行にする。字下げは、見出しの行の頭へ付ける空白であり、行ごとの1行はさらに2字下げる。
pub(super) fn 会話の行list(見出し: &str, 行list: &[台本の台詞の行], 字下げ: &str) -> Vec<String> {
    let mut 出す行list = vec![format!("{字下げ}{見出し}({}行)", 行list.len())];
    出す行list.extend(行list.iter().enumerate().map(|(位置, 行)| format!("{字下げ}  {}. {}「{}」 [{}]", 位置 + 1, 行.話者(), 行.文(), 行.台詞の識別子())));
    出す行list
}
