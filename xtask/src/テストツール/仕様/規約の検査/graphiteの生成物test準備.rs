//! @explain Graphite の生成物を見分ける仕様のテストが共有する、生成元と生成物の見本と、検査対象の原文の一覧を組む補助。

use std::path::PathBuf;

use crate::conform::graphiteのコード::Graphiteの生成物の振り分け;
use crate::conform::走査した原文の一覧::走査した原文List;

pub(super) const 生成元のパス: &str = "crates/blitz_esca/src/仮の経路網.rs";
pub(super) const 生成物のパス: &str = "crates/blitz_esca/src/generated/経路網.rs";

pub(super) const 宣言の原文: &str = "#[allow(non_snake_case, dead_code, private_interfaces)]\npub mod 経路網 {\n    include!(\"generated/経路網.rs\");\n}\n\n#[rustfmt::skip]\ngraphite::dynamic_graph_schema! {\n    generated = \"generated/経路網.rs\";\n    schema 経路網 {\n        node 仮の地点;\n    }\n}\n";

pub(super) fn 見出し付きの原文(生成元の行: &str) -> String {
    format!("// このファイルは Graphite が生成したため手編集しないこと。\n{生成元の行}\n// 再生成: 案内\n\n#[allow(unused_imports)]\nuse super::*;\n/// 1行目\n///\n/// 3行目\npub struct 仮の地点Id(pub String);\n")
}

pub(super) fn 一覧を組む(原文一覧: &[(&str, String)]) -> Graphiteの生成物の振り分け {
    let 組んだ一覧: Vec<(PathBuf, String)> = 原文一覧.iter().map(|(パス, 原文)| (PathBuf::from(パス), 原文.clone())).collect();
    Graphiteの生成物の振り分け::from原文一覧(&走査した原文List::new(組んだ一覧))
}
