//! 経過観察の記録の原文を読む工程が、読めない行を記録のファイルと行番号を指す違反にし、読めた行はそのまま使い、読めなかった行の記録は無いものとして扱うことの仕様。
//! 参照: `_doc/設計/行数と型の分量の経過観察の実装の設計.md` の 2.2

use std::path::Path;

use crate::conform::経過観察の記録::読んだ記録;
use crate::conform::走査した原文の一覧::斜線で揃えたパス;
use crate::型の分量::型の所在;

use super::経過観察の記録test準備::{記録のファイル, 記録の原文};

fn 行数の記録の数(記録: &読んだ記録, パス: &str) -> Option<usize> {
    記録.行数.findパスの記録(&斜線で揃えたパス::new(Path::new(パス))).map(|記録| 記録.記録した行数())
}

fn 型の分量の記録があるか(記録: &読んだ記録, 定義ファイル: &str, 型名: &str) -> bool {
    記録.型の分量.find所在の記録(&型の所在::from走査したファイル(Path::new(定義ファイル), 型名)).is_some()
}

#[test]
fn 読めない行は記録のファイルと行番号を指す違反にし読めた行はそのまま使い読めない行の記録は無いものとして扱う() {
    let 原文 = [
        "# 経過観察の記録",
        "",
        "表の外の文 | 縦棒があっても読まない",
        "",
        "## 行数",
        "",
        "| ファイル | 区分 | 記録した行数 | 理由 |",
        "|---|---|---|---|",
        "| crates/x/src/a.rs | 段で判定する | 120 | 理由A |",
        "| crates/x/src/b.rs | 段で判定する | 120 |",
        "| crates/x/src/c.rs | 段で判定する | 多い | 理由C |",
        "| crates/x/src/d.rs | 不明 | 120 | 理由D |",
        "",
        "## 型の分量",
        "",
        "| 定義ファイル | 型 | implを書いたファイルの数 | 宣言の種類 | 宣言の数 | メソッドの総数 | 理由 |",
        "|---|---|---|---|---|---|---|",
        "| crates/x/src/e.rs | 型E | 6 | 構造体 | 12 | 20 | 理由E |",
        "| crates/x/src/f.rs | 型F | 6 | 種類不明 | 12 | 20 | 理由F |",
        "",
    ]
    .join("\n");
    let 記録 = 読んだ記録::from原文(Path::new(記録のファイル), &原文);
    let 違反の行番号: Vec<Option<usize>> = 記録.違反一覧.iter().map(|違反| 違反.行番号).collect();
    assert_eq!(違反の行番号, vec![Some(10), Some(11), Some(12), Some(19)]);
    assert!(記録.違反一覧.iter().all(|違反| 違反.パス == Path::new(記録のファイル)));
    assert_eq!(行数の記録の数(&記録, "crates/x/src/a.rs"), Some(120));
    for 読めない行のファイル in ["crates/x/src/b.rs", "crates/x/src/c.rs", "crates/x/src/d.rs"] {
        assert_eq!(行数の記録の数(&記録, 読めない行のファイル), None, "{読めない行のファイル}");
    }
    assert!(型の分量の記録があるか(&記録, "crates/x/src/e.rs", "型E"));
    assert!(!型の分量の記録があるか(&記録, "crates/x/src/f.rs", "型F"));
}

#[test]
fn 同じファイルの2つ目の記録は違反にし先の記録を使う() {
    let 原文 = 記録の原文(
        &["| crates/x/src/a.rs | 段で判定する | 120 | 先の記録 |", "| crates/x/src/a.rs | 段で判定する | 999 | 後の記録 |"],
        &["| crates/x/src/e.rs | 型E | 6 | 構造体 | 12 | 20 | 先の記録 |", "| crates/x/src/e.rs | 型E | 7 | 列挙 | 30 | 99 | 後の記録 |"],
    );
    let 記録 = 読んだ記録::from原文(Path::new(記録のファイル), &原文);
    let 違反の行番号: Vec<Option<usize>> = 記録.違反一覧.iter().map(|違反| 違反.行番号).collect();
    assert_eq!(違反の行番号, vec![Some(8), Some(15)]);
    assert_eq!(行数の記録の数(&記録, "crates/x/src/a.rs"), Some(120));
}

#[test]
fn 表の見出しが無いときは記録を1件も読めないことをファイル全体への違反にする() {
    let 記録 = 読んだ記録::from原文(Path::new(記録のファイル), "# 経過観察の記録\n\n## 行数\n\n| ファイル | 区分 | 記録した行数 | 理由 |\n|---|---|---|---|\n| crates/x/src/a.rs | 段で判定する | 120 | 理由A |\n");
    assert_eq!(記録.違反一覧.len(), 1);
    assert_eq!(記録.違反一覧[0].行番号, None);
    assert!(記録.違反一覧[0].説明.contains("## 型の分量"), "{}", 記録.違反一覧[0].説明);
    assert_eq!(行数の記録の数(&記録, "crates/x/src/a.rs"), Some(120));
}
