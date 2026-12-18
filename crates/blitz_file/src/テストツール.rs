//! @explain blitz_fileの回帰テスト。

#[path = "テストツール/仕様.rs"]
mod 仕様;
#[path = "テストツール/契約.rs"]
mod 契約;
#[path = "テストツール/往復.rs"]
mod 往復;

#[path = "テストツール/パスの木test準備.rs"]
pub(crate) mod パスの木test準備;
