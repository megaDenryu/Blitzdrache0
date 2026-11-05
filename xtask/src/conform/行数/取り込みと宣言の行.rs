//! 行数検査が数えない、取り込みと宣言だけの行を、コードだけの行の並びから見つける工程。
//! 受け取るのは言語と、`コードだけの行一覧` の行の並び、返すのは行ごとの「数えないか」の真偽である。
//!
//! 取り込みと、子のモジュールを並べるだけの宣言は、型の責務の多さと関係が無い。
//! 文字列とコメントの中の語を取り込みと読まないため、判定には原文でなくコードだけの行を使う。
//! 波括弧で折り返した取り込みは、文の終わりの行まで全部を数えない。

use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum 言語 {
    Rust,
    TypeScript,
    Slang,
    その他,
}

impl 言語 {
    pub(super) fn パスから読む(パス: &Path) -> 言語 {
        match パス.extension().and_then(|拡張子| 拡張子.to_str()) {
            Some("rs") => 言語::Rust,
            Some("ts") => 言語::TypeScript,
            Some("slang") => 言語::Slang,
            _ => 言語::その他,
        }
    }
}

pub(super) fn 数えない行の一覧(言語: 言語, コード行一覧: &[String]) -> Vec<bool> {
    let mut 数えないか一覧 = vec![false; コード行一覧.len()];
    let mut 添字 = 0;
    while 添字 < コード行一覧.len() {
        let 終わり = match 言語 {
            言語::Rust => rustの数えない範囲(コード行一覧, 添字),
            言語::TypeScript => typescriptの数えない範囲(コード行一覧, 添字),
            言語::Slang => 単語で始まるか(コード行一覧[添字].trim(), "import").then_some(添字),
            言語::その他 => None,
        };
        let 次 = 終わり.map_or(添字 + 1, |終わり| 終わり + 1);
        数えないか一覧[添字..次].fill(終わり.is_some());
        添字 = 次;
    }
    数えないか一覧
}

/// 数えない文が `開始` の行から始まるなら、その文が終わる行を返す。
fn rustの数えない範囲(コード行一覧: &[String], 開始: usize) -> Option<usize> {
    let 行 = 可視性を除く(コード行一覧[開始].trim());
    if 単語で始まるか(行, "use") {
        return Some(最初の行(コード行一覧, 開始, |行| 行.contains(';')).unwrap_or(開始));
    }
    if 子のモジュールの宣言か(行) {
        return Some(開始);
    }
    if コード行一覧[開始].trim().starts_with("#[path") {
        let 次の行 = コード行一覧[開始 + 1..].iter().position(|行| !行.trim().is_empty())? + 開始 + 1;
        return 子のモジュールの宣言か(可視性を除く(コード行一覧[次の行].trim())).then_some(次の行);
    }
    None
}

fn typescriptの数えない範囲(コード行一覧: &[String], 開始: usize) -> Option<usize> {
    let 行 = コード行一覧[開始].trim();
    let 再公開か = 単語で始まるか(行, "export") && {
        let 後 = 行["export".len()..].trim_start();
        let 後 = 後.strip_prefix("type ").unwrap_or(後).trim_start();
        後.starts_with('{') || 後.starts_with('*')
    };
    if !typescriptの取り込みか(行) && !再公開か {
        return None;
    }
    let (mut 開く数, mut 閉じる数) = (0usize, 0usize);
    let 終わり = 最初の行(コード行一覧, 開始, |行| {
        開く数 += 行.matches('{').count();
        閉じる数 += 行.matches('}').count();
        閉じる数 >= 開く数
    })
    .unwrap_or(開始);
    let 文 = コード行一覧[開始..=終わり].join(" ");
    let fromを持つか = 文.split(|文字: char| !文字.is_alphanumeric() && 文字 != '_').any(|語| 語 == "from");
    (!再公開か || fromを持つか).then_some(終わり)
}

/// 実行時の `import(…)` や `import.meta` を取り込みの文と読まない。
fn typescriptの取り込みか(行: &str) -> bool {
    単語で始まるか(行, "import") && !行["import".len()..].starts_with(['(', '.'])
}

fn 最初の行(コード行一覧: &[String], 開始: usize, mut 条件: impl FnMut(&str) -> bool) -> Option<usize> {
    (開始..コード行一覧.len()).find(|&添字| 条件(&コード行一覧[添字]))
}

/// 行が `語` で始まり、その直後が語の続きでないか。
fn 単語で始まるか(行: &str, 語: &str) -> bool {
    行.strip_prefix(語).is_some_and(|後| 後.chars().next().is_none_or(|文字| !(文字.is_alphanumeric() || 文字 == '_')))
}

/// `pub`・`pub(crate)` などの可視性を行の頭から除く。
fn 可視性を除く(行: &str) -> &str {
    let Some(後) = 行.strip_prefix("pub").filter(|後| 後.starts_with(|文字: char| 文字.is_whitespace() || 文字 == '(')) else {
        return 行;
    };
    let 後 = 後.trim_start();
    match 後.strip_prefix('(').and_then(|括弧の中| 括弧の中.split_once(')')) {
        Some((_, 残り)) => 残り.trim_start(),
        None => 後,
    }
}

/// 本体を持たない `mod 名前;` か。
fn 子のモジュールの宣言か(行: &str) -> bool {
    単語で始まるか(行, "mod") && 行.trim_end().ends_with(';') && !行.contains('{')
}
