use std::path::Path;

use super::検査する;

fn 違反の説明list(内容: &str) -> Vec<String> {
    検査する(Path::new("_doc/設計/x.md"), 内容).into_iter().map(|違反| 違反.説明).collect()
}

#[test]
fn 空白で切れて助詞で始まる断片は参照と読まない() {
    assert!(違反の説明list("## 方針\nWindows の後始末の節に書く。\n").is_empty());
}

#[test]
fn 長すぎる候補は参照と読まない() {
    assert!(違反の説明list("## 方針\nテストの方針と費用とキャッシュとコード健康診断の流れの節に書く。\n").is_empty());
}

#[test]
fn 中黒で区切られた短い末尾は参照と読まない() {
    assert!(違反の説明list("## 方針\nコード・レビュー・検査の節に書く。\n").is_empty());
}

#[test]
fn ほかのドキュメントを名指した助詞形は参照と読まない() {
    assert!(違反の説明list("## 方針\n`規約.md` のコード健康診断の節に従う。\n").is_empty());
}

#[test]
fn 実在しない節への助詞形の参照は読まれた箇所つきで違反になる() {
    let 説明list = 違反の説明list("## 方針\nこの手順は実装順の節に書く。\n");
    assert_eq!(説明list.len(), 1);
    assert!(説明list[0].contains("【実装順の節】"), "{}", 説明list[0]);
}

#[test]
fn 実在する節への助詞形の参照は通る() {
    assert!(違反の説明list("## 実装順\nこの手順は実装順の節に書く。\n").is_empty());
}

#[test]
fn 実在しない節への引用形の参照は読まれた箇所つきで違反になる() {
    let 説明list = 違反の説明list("## 方針\n所在は下の「既知の逸脱」で管理する。\n");
    assert_eq!(説明list.len(), 1);
    assert!(説明list[0].contains("【「既知の逸脱」】"), "{}", 説明list[0]);
}

#[test]
fn 飾りの記号に挟まれた助詞形の参照は記号まで含めて読まれる() {
    let 説明list = 違反の説明list("## 方針\n**実装順**の節に書く。\n");
    assert_eq!(説明list.len(), 1);
    assert!(説明list[0].contains("【**実装順**の節】"), "{}", 説明list[0]);
}
