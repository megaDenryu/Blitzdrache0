//! @explain @contract @purpose 拡張子: ファイル名の最後の点より後ろを、点を除いて表す値。空でなく、区切り文字・点・制御文字・使えない記号(`<>"|?*`)を含まず、空白で終わらない。
//!
//! 拡張子は道具やファイルの種類ごとに決まった定数であり、実行時に動的に作成する手段を持たない。作れる字を名前の型(ディレクトリ名・ファイル名)と同じ字の制限へそろえるのは、拡張子を結合した後の完成ファイル名を改めて検査しないため、拡張子の側でファイル名として使えない文字を弾く必要があるからである。

use std::fmt;

use super::名前の字の検査;

/// @explain 点を除いた拡張子。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct 拡張子(&'static str);

impl 拡張子 {
    /// @explain @contract 定数の拡張子から作る。拡張子が規則を破ると、定数を評価する場面(`const`・`static`・定数式)ではコンパイルが止まり、`let` で呼んだ場合は実行時に `panic!` で止まる。どちらもソースに書いた字面の誤りである。
    ///
    /// 注意: 規則に違反したときに `panic!` へ落ちるのは、引数がソースの字面(`&'static str`)に限られ、違反の発生はプログラムのバグだからである。
    pub const fn new(表記: &'static str) -> Self {
        match 名前の字の検査::check拡張子(表記) {
            Ok(()) => Self(表記),
            Err(理由) => panic!("{}", 理由.説明()),
        }
    }

    pub(crate) const fn 文字列(self) -> &'static str {
        self.0
    }
}

impl fmt::Display for 拡張子 {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        フォーマッタ.write_str(self.0)
    }
}
