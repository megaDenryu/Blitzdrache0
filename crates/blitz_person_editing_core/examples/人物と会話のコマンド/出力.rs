//! @explain @contract 4つのコマンドが共通で使う、結果の出力の道具。結果は標準出力へ書く。`--json` のときは JSON の値を1つだけ書く。人が読む文と JSON の2択の分岐は、`print結果` の1か所だけにある。

use std::process::ExitCode;

use serde_json::{Map, Value, json};

use crate::コマンドの指定::出力の形;
use crate::コマンド名::コマンド名;

pub(super) const 出力の接頭辞: &str = "[人物と会話のコマンド]";

pub(super) trait 出力できる結果 {
    fn to出力のjson(&self) -> Value;
    fn to人が読む行list(&self) -> Vec<String>;
    fn 終了コード(&self) -> ExitCode {
        ExitCode::SUCCESS
    }
}

pub(super) fn print結果(結果: &dyn 出力できる結果, 形: 出力の形) -> ExitCode {
    match 形 {
        出力の形::Json => println!("{:#}", 結果.to出力のjson()),
        出力の形::人が読む文 => {
            for 行 in 結果.to人が読む行list() {
                println!("{行}");
            }
        }
    }
    結果.終了コード()
}

/// @explain @contract この関数は、成功の結果の JSON が必ず持つ、コマンドの名前と成功の項目だけを入れた欄mapを作る。
pub(super) fn 成功結果の欄map(コマンド: コマンド名) -> Map<String, Value> {
    let mut 欄map = Map::new();
    欄map.insert("コマンド".to_string(), json!(コマンド.文字列()));
    欄map.insert("成功".to_string(), json!(true));
    欄map
}
