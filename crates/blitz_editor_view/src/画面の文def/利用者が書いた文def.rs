//! @explain 利用者が書いた文: 利用者が付けた名前と、利用者のゲームのコードが出した失敗の文を、画面の文へ入れるために包む型。

use blitz_design::{MValueObject, M不変Data};

/// @explain @contract 利用者が書いた文とは、利用者が付けた名前(ゲームオブジェクトやコンポーネントの欄などの名前)か、利用者のゲームのコードが出した失敗の文を、そのまま画面に出してよい文として包んだものである。誤りの文・パス・識別子には使わない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 利用者が書いた文(String);

impl M不変Data for 利用者が書いた文 {}
impl MValueObject for 利用者が書いた文 {}

impl 利用者が書いた文 {
    /// @contract 利用者が書いた文字列から作る。呼び出す所が、利用者が書いた文であることを確かめて渡す。
    pub fn from利用者が書いた文字列(文: String) -> Self {
        Self(文)
    }

    pub(super) fn as文字列(&self) -> &str {
        &self.0
    }
}
