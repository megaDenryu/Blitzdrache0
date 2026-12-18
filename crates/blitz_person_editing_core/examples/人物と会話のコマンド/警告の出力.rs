//! @explain @coupled 場面の警告の出力。`check-people`・`judge-scenes`・`scene-table` が同じ形で出す。

use blitz_person_editing_core::{場面の番号, 場面の警告};
use serde_json::{Map, Value, json};

fn 警告の種類(警告: &場面の警告<'_>) -> &'static str {
    match 警告 {
        場面の警告::当たる場面の無い時点がある { .. } => "当たる場面の無い時点がある",
        場面の警告::選ばれない場面 { .. } => "選ばれない場面",
        場面の警告::会話が空なのに2回目の会話がある { .. } => "会話が空なのに2回目の会話がある",
    }
}

/// @explain この関数は、警告1件を JSON にする。種類と表示の文はすべての警告に持たせ、人物の識別子と、警告の種類に応じた情報(場面の番号・代わりに選ばれる場面・時点)を欄として足す。
pub(super) fn 警告をjsonにする(警告: &場面の警告<'_>) -> Value {
    let mut 欄map = Map::new();
    欄map.insert("種類".to_string(), json!(警告の種類(警告)));
    欄map.insert("表示".to_string(), json!(警告.to_string()));
    match 警告 {
        場面の警告::当たる場面の無い時点がある { 識別子, 時点 } => {
            欄map.insert("人物の識別子".to_string(), json!(識別子.文字列()));
            let 時点のjson_list: Vec<Value> = 時点.iter要素().map(|時点| json!({ "章": 時点.章().文字列(), "時間帯": 時点.時間帯().文字列() })).collect();
            欄map.insert("時点".to_string(), Value::from(時点のjson_list));
        }
        場面の警告::選ばれない場面 {
            識別子, 場面番号, 代わりに選ばれる場面
        } => {
            欄map.insert("人物の識別子".to_string(), json!(識別子.文字列()));
            欄map.insert("場面番号".to_string(), json!(場面番号.to1始まりの場面番号()));
            欄map.insert("代わりに選ばれる場面".to_string(), json!(代わりに選ばれる場面.iter要素().map(場面の番号::to1始まりの場面番号).collect::<Vec<_>>()));
        }
        場面の警告::会話が空なのに2回目の会話がある { 識別子, 場面番号 } => {
            欄map.insert("人物の識別子".to_string(), json!(識別子.文字列()));
            欄map.insert("場面番号".to_string(), json!(場面番号.to1始まりの場面番号()));
        }
    }
    Value::Object(欄map)
}

pub(super) fn 警告listをjsonにする(警告list: &[場面の警告<'_>]) -> Value {
    Value::from(警告list.iter().map(警告をjsonにする).collect::<Vec<_>>())
}

/// @explain この関数は、警告のListを、件数の行と1件ずつの行にする。字下げは、行の先頭へ付ける空白である。
pub(super) fn 警告listを行listにする(警告list: &[場面の警告<'_>], 字下げ: &str) -> Vec<String> {
    let mut 行list = vec![format!("{字下げ}警告: {}件", 警告list.len())];
    行list.extend(警告list.iter().map(|警告| format!("{字下げ}  - {警告}")));
    行list
}
