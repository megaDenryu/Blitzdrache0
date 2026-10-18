//! シーン名の起動引数を、起動の引数の解析の境界から確かめる。空の文字列が安定idになれず失敗することを見る。

use crate::cli::try_引数を解析する;

#[test]
fn 空の文字列は安定idになれず失敗する() {
    let 引数一覧 = ["--scene".to_string(), String::new()];
    assert!(try_引数を解析する(&引数一覧).is_err());
}
