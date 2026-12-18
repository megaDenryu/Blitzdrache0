//! @explain 定義の式のテストが共有する準備。宣言を直に組み、表で答える定義の探索の窓口を渡して、どの宣言からどの関係と欠けが導かれるかを読む。
//!
//! 実物のRustのソースから宣言を読む工程は、抽出器の側のテスト(`xtask/src/設計関係のモデル/設計関係の抽出/` のテスト)が固定する。

use std::path::PathBuf;

use crate::{フィールドの型の表記の宣言, プリミティブな宣言, 型の名前の定義の探索, 型の表記, 定義の式, 導出の欠落の理由};
use crate::{宣言の出どころ, 設計概念の識別用情報, 設計解釈マーカーの宣言の一覧};

pub(crate) const モジュールパス: &str = "blitz_esca::traveler";

/// @explain 名前の一覧に載った型だけを `blitz_esca::traveler` に在ると答える定義の探索の窓口。
pub(crate) struct 表で答える定義の探索(pub(crate) &'static [&'static str]);

impl 型の名前の定義の探索 for 表で答える定義の探索 {
    fn find型の定義のモジュールパス(&self, 型名: &str, _参照元: &宣言の出どころ) -> Option<String> {
        self.0.contains(&型名).then(|| モジュールパス.to_string())
    }
}

impl 表で答える定義の探索 {
    pub(crate) fn 評価して表記と欠けを返す(&self, プリミティブな宣言: &プリミティブな宣言) -> (Vec<String>, Vec<導出の欠落の理由>) {
        let 結果 = 定義の式::設計の関係とプリミティブな関係の定義().評価する(プリミティブな宣言, &設計解釈マーカーの宣言の一覧::無い(), self);
        let 表記一覧 = 結果.設計関係一覧().iter().map(|関係| 関係.表記()).chain(結果.プリミティブな関係一覧().iter().map(|関係| 関係.表記())).collect();
        (表記一覧, 結果.欠け一覧().iter().map(|欠け| 欠け.理由().clone()).collect())
    }
}

pub(crate) fn 出どころ(行番号: usize) -> 宣言の出どころ {
    宣言の出どころ::new(PathBuf::from("crates/blitz_esca/src/導出のテストの宣言.rs"), 行番号)
}

pub(crate) fn 型(名前: &str) -> 設計概念の識別用情報 {
    設計概念の識別用情報::from型のモジュールパスと名前(モジュールパス, 名前)
}

pub(crate) fn フィールド(持ち主: &str, 書かれた文字列: &str, 型引数名一覧: &[&str], 行番号: usize) -> フィールドの型の表記の宣言 {
    let 型引数名一覧 = 型引数名一覧.iter().map(|名前| (*名前).to_string()).collect();
    フィールドの型の表記の宣言::new(型(持ち主), 型の表記::new(書かれた文字列, 型引数名一覧), 出どころ(行番号))
}
