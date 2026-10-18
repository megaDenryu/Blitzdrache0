//! 引数の型の読み取りのテスト。台帳の中身でなく規則だけを見る。

use super::parameter::丸ごと受け取る型の名前;

#[test]
fn 参照で丸ごと受け取る型だけを読み取る() {
    assert_eq!(丸ごと受け取る型の名前("台帳: &台帳"), Some("台帳".to_string()));
    assert_eq!(丸ごと受け取る型の名前("台帳: &mut 台帳"), Some("台帳".to_string()));
    assert_eq!(丸ごと受け取る型の名前("台帳: &'a 台帳"), Some("台帳".to_string()));
    assert_eq!(丸ごと受け取る型の名前("台帳: &crate::台帳"), Some("台帳".to_string()));
}
