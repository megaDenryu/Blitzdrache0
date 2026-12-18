//! @explain @contract モジュールの宣言: `mod 名前;` の1行が、どのファイルを、`#[cfg(test)]` つきで取り込むかを原文から読む値。
//! 読むのは、このリポジトリが使う `#[path = "…"]` つきの `mod 名前;` と、パスの指定を持たない `mod 名前;` の2つである。インラインの `mod 名前 { … }` は取り込みとして数えない。

use std::path::{Component, Path, PathBuf};

const テストの側の属性: &str = "#[cfg(test)]";

/// @explain モジュールの宣言とは、`mod 名前;` の1行が、どのファイルを、`#[cfg(test)]` つきで取り込むかのことである。
pub(super) struct モジュールの宣言 {
    pub(super) 宣言した側: PathBuf,
    pub(super) 取り込む先: PathBuf,
    pub(super) テストの側か: bool,
}

impl モジュールの宣言 {
    /// @contract @explain 原文の `mod 名前;` を全部読む。属性は、直後の宣言1つだけに掛かる。
    pub(super) fn 原文から読む(宣言した側: &Path, 原文: &str) -> Vec<Self> {
        let mut 一覧 = Vec::new();
        let mut テストの側か = false;
        let mut パスの指定: Option<String> = None;
        for 行 in 原文.lines().map(str::trim) {
            let 行 = match 行.strip_prefix(テストの側の属性) {
                Some(残り) => {
                    テストの側か = true;
                    残り.trim()
                }
                None => 行,
            };
            if 行.is_empty() {
                continue;
            }
            if let Some(指定) = パスの属性の値(行) {
                パスの指定 = Some(指定.to_string());
                continue;
            }
            if 行.starts_with("#[") {
                continue;
            }
            if let Some(名前) = モジュールの名前(行) {
                一覧.push(Self {
                    宣言した側: 宣言した側.to_path_buf(),
                    取り込む先: 取り込む先(宣言した側, 名前, パスの指定.as_deref()),
                    テストの側か,
                });
            }
            テストの側か = false;
            パスの指定 = None;
        }
        一覧
    }
}

fn パスの属性の値(行: &str) -> Option<&str> {
    let 値の側 = 行.strip_prefix("#[path")?.trim_start().strip_prefix('=')?.trim_start().strip_prefix('"')?;
    値の側.split_once('"').map(|(値, _)| 値)
}

/// @explain `mod 名前;` の名前。可視性の修飾(`pub`・`pub(crate)`・`pub(super)`)は読み飛ばす。
fn モジュールの名前(行: &str) -> Option<&str> {
    let 可視性の後 = match 行.strip_prefix("pub") {
        Some(後) => match 後.strip_prefix('(') {
            Some(括弧の中) => 括弧の中.split_once(')')?.1,
            None => 後,
        },
        None => 行,
    };
    可視性の後.trim_start().strip_prefix("mod ")?.trim().strip_suffix(';')
}

/// @external @explain 宣言が取り込むファイルの表記。パスの指定は宣言したファイルのディレクトリからの相対であり、指定が無ければ、`lib.rs`・`main.rs`・`mod.rs` は同じディレクトリの `名前.rs` を、それ以外は自分の名前のディレクトリの下の `名前.rs` を取り込む。
fn 取り込む先(宣言した側: &Path, 名前: &str, パスの指定: Option<&str>) -> PathBuf {
    let 親ディレクトリ = 宣言した側.parent().unwrap_or(Path::new(""));
    match (パスの指定, 宣言した側.file_name().and_then(|ファイル名| ファイル名.to_str())) {
        (Some(指定), _) => 字句で正規化する(&親ディレクトリ.join(指定)),
        (None, Some("lib.rs" | "main.rs" | "mod.rs")) => 親ディレクトリ.join(名前).with_extension("rs"),
        (None, _) => 親ディレクトリ.join(宣言した側.file_stem().unwrap_or_default()).join(名前).with_extension("rs"),
    }
}

/// @explain `..` と `.` を字句の上で畳む。ファイルシステムは見ない。
fn 字句で正規化する(パス: &Path) -> PathBuf {
    let mut 結果 = PathBuf::new();
    for 部品 in パス.components() {
        match 部品 {
            Component::ParentDir => {
                結果.pop();
            }
            Component::CurDir => {}
            他 => 結果.push(他),
        }
    }
    結果
}
