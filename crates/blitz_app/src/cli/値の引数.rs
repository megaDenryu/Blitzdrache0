//! @explain 値を伴うCLI引数が共通で使う、引数の一覧から次の1語を取り出す工程。引数ごとの値の読み方は、その引数が属する領域のファイルが持つ。

use std::slice::Iter;

/// @explain 値の欠落は引数ごとに違う型付きエラーになるため、エラーの作り方を引数で受け取る。返すエラーの型は、渡されたエラーの作り方を持つ領域の列挙である。
pub(in crate::cli) fn try_次の値を読む<'引数, E>(引数: &mut Iter<'引数, String>, 引数名: &str, 欠落エラー: fn(String) -> E) -> Result<&'引数 String, E> {
    引数.next().ok_or_else(|| 欠落エラー(format!("{引数名}に値が指定されていない")))
}
