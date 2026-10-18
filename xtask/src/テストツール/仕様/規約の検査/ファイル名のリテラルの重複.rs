//! ファイル名らしい文字列の重複の検査が、テストの項目の中のファイル名と、取り込みの括弧の外の文字列を数えないことを確かめる。
//! 参照: CLAUDE.md「機械的強制」(ファイル名らしい文字列リテラルが2つ以上のファイルに書かれていないこと)

use crate::conform::ファイル名のリテラルの重複::ファイル内の出現を集める;

fn 文字列一覧(原文: &str) -> Vec<String> {
    ファイル内の出現を集める(原文).into_iter().map(|(文字列, _, _, _)| 文字列).collect()
}

fn 取り込みの引数か(原文: &str, 文字列: &str) -> bool {
    ファイル内の出現を集める(原文).into_iter().any(|(見つけた文字列, _, 引数か, _)| 見つけた文字列 == 文字列 && 引数か)
}

#[test]
fn テストの項目の中のファイル名は数えずその後ろのファイル名は数える() {
    let 原文 = "const 名: &str = \"a.png\";\n#[cfg(test)]\nmod tests {\n    const 見本: &str = \"b.png\";\n}\nconst 後: &str = \"c.png\";";
    let 一覧 = 文字列一覧(原文);
    assert!(一覧.contains(&"a.png".to_string()));
    assert!(!一覧.contains(&"b.png".to_string()));
    assert!(一覧.contains(&"c.png".to_string()), "テストの項目の後ろが打ち切られている");
}

#[test]
fn 取り込みの括弧の中の文字列だけを許可の対象とみなし括弧の外の文字列は対象にしない() {
    let 原文 = "const A: &[u8] = include_bytes!(concat!(env!(\"OUT_DIR\"), \"/a.spv\"));\nconst B: &str = \"b.spv\";";
    assert!(取り込みの引数か(原文, "a.spv"));
    assert!(!取り込みの引数か(原文, "b.spv"));
}
