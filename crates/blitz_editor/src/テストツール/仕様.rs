//! blitz_editor が守る仕様の文の回帰テスト。ファイルは守る対象ごとに分け、関数名が仕様の1文であり、直前の `参照:` が元の説明書の節である。

#[allow(clippy::unwrap_used, clippy::expect_used)]
#[path = "仕様/ギズモ.rs"]
mod ギズモ;
#[path = "仕様/ドラッグの途中の操作.rs"]
mod ドラッグの途中の操作;
#[path = "仕様/ファイルの保存.rs"]
mod ファイルの保存;
#[path = "仕様/ファイルの扱いtest準備.rs"]
mod ファイルの扱いtest準備;
#[path = "仕様/ファイルを開く.rs"]
mod ファイルを開く;
#[path = "仕様/名前を付けて保存.rs"]
mod 名前を付けて保存;
#[path = "仕様/外で書き換えられた保存の選び直し足場tests.rs"]
mod 外で書き換えられた保存の選び直し足場tests;
#[path = "仕様/宛先のファイル.rs"]
mod 宛先のファイル;
#[path = "仕様/宛先のファイルtest準備.rs"]
mod 宛先のファイルtest準備;
#[path = "仕様/未保存の確認.rs"]
mod 未保存の確認;
