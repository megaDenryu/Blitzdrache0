//! @explain @purpose @contract 道具が自分の編集ファイルに付ける拡張子。拡張子の正本は道具のコアの保存の形の定義が1か所に持ち、層3と画面はこの型で受け渡す。
//!
//! 層3が中身(どの拡張子か)を知らずに型だけを持つのは、保存先に拡張子を補う規則と、保存先を選ぶ画面の絞り込みが、どの道具でも同じだからである。
//! 拡張子の字の規則(空でない・区切り文字・点・制御文字・使えない記号を含まない・空白で終わらない)は、パスの基盤の `拡張子` が定数式の中でコンパイル時に確認する。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};
use blitz_file::拡張子;

/// @contract ファイルの拡張子とは、道具が自分の編集ファイルの名前の末尾に付ける、点を除いた拡張子のことである。空でなく、点を含まない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ファイルの拡張子 {
    拡張子: 拡張子,
    表記: &'static str, // 点を除いた表記。`拡張子` と同じ字であり、確保せずに比べるために持つ
}

impl M不変Data for ファイルの拡張子 {}
impl MValueObject for ファイルの拡張子 {}

impl ファイルの拡張子 {
    /// @contract @explain 道具のコアの定数の、点を除いた拡張子を包む。空か点を含む拡張子は道具のコアの定数の間違いであり、定数式ではコンパイルが止まる。
    pub const fn new(点を除いた拡張子: &'static str) -> Self {
        Self {
            拡張子: 拡張子::new(点を除いた拡張子),
            表記: 点を除いた拡張子,
        }
    }

    /// @explain @purpose 点を除いた拡張子の表記。保存先の選択の画面の絞り込みに使う。
    pub fn 点を除いた表記(&self) -> String {
        self.拡張子.to_string()
    }

    /// @explain @contract 点を除いた表記と、大文字と小文字を区別せずに同じか。ファイルの名前の最後の拡張子で、素材の拡張子の表を検索するために使う。大文字と小文字を区別しない比較は、ここだけが持つ。
    pub(crate) fn 大文字と小文字を区別せず表記と同じか(&self, 表記: &str) -> bool {
        self.表記.eq_ignore_ascii_case(表記)
    }

    /// @explain @purpose パスの基盤の拡張子。保存先の名前の比べ合わせと補いに使う。
    pub fn パスの基盤の拡張子(&self) -> 拡張子 {
        self.拡張子
    }
}

impl fmt::Display for ファイルの拡張子 {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(フォーマッタ, "{}", self.拡張子)
    }
}
