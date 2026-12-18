//! @explain @purpose モジュールが子のモジュールを置くディレクトリ。段を1つ進む・上位へ戻る・本体のファイルの文字列へ変える、の
//! 3つの操作をこの型が持つ。
//!
//! 裸のパスで運ばないのは、経路の解決がこの3つの操作だけで書けることを型で示すためである。文字列は `斜線で揃えたパス` で
//! 揃えて持ち、走査が実行環境ごとの区切りで得たパスと突き合わせられるようにする。

use std::path::Path;

use crate::conform::走査した原文の一覧::斜線で揃えたパス;

/// @explain @purpose モジュールの本体になれるファイルの語幹。拡張子を除いた語幹で持つのは、ファイル名らしい文字列の重複の検査に
/// この規則の内側の文字列を数えさせないためである。`lib`と`main`はクレートの根の本体の語幹である。
const モジュールの本体の語幹一覧: [&str; 3] = ["mod", "lib", "main"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct モジュールのディレクトリ(String);

impl モジュールのディレクトリ {
    pub fn fromパス(ディレクトリ: &Path) -> Self {
        Self(斜線で揃えたパス::fromパス(ディレクトリ).to_string())
    }

    pub fn 子のモジュールへ進む(&self, 名前: &str) -> Self {
        if self.0.is_empty() {
            return Self(名前.to_string());
        }
        Self(format!("{}/{名前}", self.0))
    }

    /// @contract 上位のモジュールのディレクトリを指定の段数だけ辿る。クレートの根より上へは辿れないため、辿り切れなければ返さない。
    pub fn 上位のモジュールへ戻る(&self, 段数: usize) -> Option<Self> {
        let mut 位置 = self.clone();
        for _ in 0..段数 {
            let (上位, _) = 位置.0.rsplit_once('/')?;
            位置 = Self(上位.to_string());
        }
        Some(位置)
    }

    /// @explain このディレクトリのモジュールの本体になりうるファイルの文字列。`x`のモジュールは`x.rs`か`x/mod.rs`に書かれ、
    /// クレートの根なら`lib.rs`か`main.rs`である。走査で見つけた定義ファイルと突き合わせるためだけに使う。
    pub fn 本体になりうるファイルの文字列一覧(&self) -> Vec<String> {
        let mut 一覧 = vec![format!("{}.rs", self.0)];
        一覧.extend(モジュールの本体の語幹一覧.iter().map(|語幹| format!("{}/{語幹}.rs", self.0)));
        一覧
    }
}

pub(super) fn モジュールの本体の語幹か(語幹: &str) -> bool {
    モジュールの本体の語幹一覧.contains(&語幹)
}
