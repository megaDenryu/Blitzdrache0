//! 経過観察の記録の原文を読む工程が、読めない行と表を記録のファイルを指す違反にし、読めた行はそのまま使い、読めなかった行の記録は無いものとして扱うことの仕様。
//! 見出しの下の `|` で始まる行は途中の空行や文があっても全部が表の行であり、欄の名前の行が設計の列の名前と順に一致しない表と区切りの行が無い表は表そのものへの違反になる。理由の欄が空の行は違反になる。
//! 参照: `_doc/設計/行数と型の分量の経過観察の実装の設計.md` の 2.2

use std::path::Path;

use crate::conform::経過観察の記録::読んだ記録;
use crate::conform::走査した原文の一覧::斜線で揃えたパス;
use crate::型の分量::型の所在;

use super::経過観察の記録test準備::{行数の表の行をそのまま置いた原文, 記録のファイル, 記録の原文};

fn 行数の記録の数(記録: &読んだ記録, パス: &str) -> Option<usize> {
    記録.行数の記録list.findパスの記録(&斜線で揃えたパス::new(Path::new(パス))).map(|記録| 記録.記録した行数())
}

fn 型の分量の記録があるか(記録: &読んだ記録, 定義ファイル: &str, 型名: &str) -> bool {
    記録.型の分量の記録map.find所在の記録(&型の所在::from走査したファイル(Path::new(定義ファイル), 型名)).is_some()
}

fn 違反の行番号list(記録: &読んだ記録) -> Vec<Option<usize>> {
    記録.違反list.iter().map(|違反| 違反.行番号).collect()
}

#[test]
fn 読めない行は記録のファイルと行番号を指す違反にし読めた行はそのまま使い読めない行の記録は無いものとして扱う() {
    let 原文 = [
        "# 経過観察の記録",
        "",
        "## 行数",
        "",
        "表の前の文 | 行頭が縦棒でないので読まない",
        "| ファイル | 区分 | 記録した行数 | 理由 |",
        "|---|---|---|---|",
        "| crates/x/src/a.rs | 判定を当てる | 120 | 理由A |",
        "| crates/x/src/b.rs | 判定を当てる | 120 |",
        "| crates/x/src/c.rs | 判定を当てる | 多い | 理由C |",
        "| crates/x/src/d.rs | 不明 | 120 | 理由D |",
        "",
        "表の後ろの文 | 行頭が縦棒でないので読まない",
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
    let 記録 = 読んだ記録::parse原文(Path::new(記録のファイル), &原文);
    assert_eq!(違反の行番号list(&記録), vec![Some(9), Some(10), Some(11), Some(20)]);
    assert!(記録.違反list.iter().all(|違反| 違反.パス == Path::new(記録のファイル)));
    assert_eq!(行数の記録の数(&記録, "crates/x/src/a.rs"), Some(120));
    for 読めない行のファイル in ["crates/x/src/b.rs", "crates/x/src/c.rs", "crates/x/src/d.rs"] {
        assert_eq!(行数の記録の数(&記録, 読めない行のファイル), None, "{読めない行のファイル}");
    }
    assert!(型の分量の記録があるか(&記録, "crates/x/src/e.rs", "型E"));
    assert!(!型の分量の記録があるか(&記録, "crates/x/src/f.rs", "型F"));
}

#[test]
fn 表の途中の空行や文のあとの行も表の行として読む() {
    let 原文 = 記録の原文(
        &["| crates/x/src/a.rs | 判定を当てる | 120 | 理由A |", "", "途中の文", "", "| crates/x/src/b.rs | 判定を当てる | 130 | 理由B |"],
        &["| crates/x/src/e.rs | 型E | 6 | 構造体 | 12 | 20 | 理由E |", "", "| crates/x/src/f.rs | 型F | 6 | 構造体 | 12 | 20 | 理由F |"],
    );
    let 記録 = 読んだ記録::parse原文(Path::new(記録のファイル), &原文);
    assert!(記録.違反list.is_empty(), "{:?}", 違反の行番号list(&記録));
    assert_eq!(行数の記録の数(&記録, "crates/x/src/a.rs"), Some(120));
    assert_eq!(行数の記録の数(&記録, "crates/x/src/b.rs"), Some(130));
    assert!(型の分量の記録があるか(&記録, "crates/x/src/e.rs", "型E"));
    assert!(型の分量の記録があるか(&記録, "crates/x/src/f.rs", "型F"));
}

#[test]
fn 同じファイルの2つ目の記録は違反にし先の記録を使う() {
    let 原文 = 記録の原文(
        &["| crates/x/src/a.rs | 判定を当てる | 120 | 先の記録 |", "| crates/x/src/a.rs | 判定を当てる | 999 | 後の記録 |"],
        &["| crates/x/src/e.rs | 型E | 6 | 構造体 | 12 | 20 | 先の記録 |", "| crates/x/src/e.rs | 型E | 7 | 列挙 | 30 | 99 | 後の記録 |"],
    );
    let 記録 = 読んだ記録::parse原文(Path::new(記録のファイル), &原文);
    assert_eq!(違反の行番号list(&記録), vec![Some(8), Some(15)]);
    assert_eq!(行数の記録の数(&記録, "crates/x/src/a.rs"), Some(120));
}

#[test]
fn 表の見出しが無いときは記録を1件も読めないことをファイル全体への違反にする() {
    let 原文 = "# 経過観察の記録\n\n## 行数\n\n| ファイル | 区分 | 記録した行数 | 理由 |\n|---|---|---|---|\n| crates/x/src/a.rs | 判定を当てる | 120 | 理由A |\n";
    let 記録 = 読んだ記録::parse原文(Path::new(記録のファイル), 原文);
    assert_eq!(記録.違反list.len(), 1);
    assert_eq!(記録.違反list[0].行番号, None);
    assert!(記録.違反list[0].説明.contains("## 型の分量"), "{}", 記録.違反list[0].説明);
    assert_eq!(行数の記録の数(&記録, "crates/x/src/a.rs"), Some(120));
}

#[test]
fn 欄の名前の行が設計の列の名前と違う表と区切りの行が無い表と表の行が無い見出しは表そのものへの違反にしその表の記録を1件も読まない() {
    let 見本list = [
        (
            "欄の名前の行が設計の列の名前と順に一致しない",
            vec!["| ファイル | 記録した行数 | 区分 | 理由 |", "|---|---|---|---|", "| crates/x/src/a.rs | 120 | 判定を当てる | 理由A |"],
            Some(5),
            "欄の名前の行",
        ),
        (
            "欄の名前の行の次が区切りの行でない",
            vec!["| ファイル | 区分 | 記録した行数 | 理由 |", "| crates/x/src/a.rs | 判定を当てる | 120 | 理由A |"],
            Some(6),
            "区切りの行",
        ),
        ("見出しの下に表の行が無い", vec![], None, "表の行が無く"),
    ];
    for (名前, 行list, 期待する行番号, 期待する説明) in 見本list {
        let 原文 = 行数の表の行をそのまま置いた原文(&行list);
        let 記録 = 読んだ記録::parse原文(Path::new(記録のファイル), &原文);
        assert_eq!(違反の行番号list(&記録), vec![期待する行番号], "{名前}");
        assert!(記録.違反list[0].説明.contains(期待する説明), "{名前}: {}", 記録.違反list[0].説明);
        assert_eq!(行数の記録の数(&記録, "crates/x/src/a.rs"), None, "{名前}");
    }
}

#[test]
fn 理由の欄が空の行は違反にしその行の記録は無いものとして扱う() {
    let 原文 = 記録の原文(
        &["| crates/x/src/a.rs | 判定を当てる | 120 |  |", "| crates/x/src/b.rs | 判定を当てる | 120 | 理由B |"],
        &["| crates/x/src/e.rs | 型E | 6 | 構造体 | 12 | 20 |  |", "| crates/x/src/f.rs | 型F | 6 | 構造体 | 12 | 20 | 理由F |"],
    );
    let 記録 = 読んだ記録::parse原文(Path::new(記録のファイル), &原文);
    assert_eq!(違反の行番号list(&記録), vec![Some(7), Some(14)]);
    assert!(記録.違反list[0].説明.contains("理由の欄が空"), "{}", 記録.違反list[0].説明);
    assert_eq!(行数の記録の数(&記録, "crates/x/src/a.rs"), None);
    assert_eq!(行数の記録の数(&記録, "crates/x/src/b.rs"), Some(120));
    assert!(!型の分量の記録があるか(&記録, "crates/x/src/e.rs", "型E"));
    assert!(型の分量の記録があるか(&記録, "crates/x/src/f.rs", "型F"));
}
