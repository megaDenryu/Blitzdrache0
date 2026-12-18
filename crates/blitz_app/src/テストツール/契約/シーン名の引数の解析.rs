//! @explain シーン名の起動引数を、起動の引数の解析の境界から確認する。空の文字列が安定idになれず失敗することを見る。

use crate::cli::try_parse引数;

#[test]
fn 空の文字列は安定idになれず失敗する() {
    let 引数一覧 = ["--scene".to_string(), String::new()];
    assert!(try_parse引数(&引数一覧).is_err());
}
