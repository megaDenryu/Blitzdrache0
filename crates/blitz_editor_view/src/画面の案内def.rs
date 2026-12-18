//! @explain @contract 画面の案内: 利用者への理由と次の手。詳しい内容は、案内を選んだ実装でなく、画面の理由の作り方が元の誤りから取る。

use blitz_design::{MValueObject, M不変Data};

use crate::画面の文;

/// @explain @contract 画面の案内とは、何が起きたかに続ける理由の文と、利用者が次に打てる手の組のことである。
/// ログの文を受ける関数も、ログの文を返す Display も持たない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 画面の案内 {
    理由の文: 画面の文,
    次にすること: Option<画面の文>,
}

impl M不変Data for 画面の案内 {}
impl MValueObject for 画面の案内 {}

impl 画面の案内 {
    /// @explain 次の手がないときの案内。
    pub fn new(理由の文: 画面の文) -> Self {
        Self { 理由の文, 次にすること: None }
    }

    pub fn from定数(理由: &'static str, 次にすること: &'static str) -> Self {
        Self::new(画面の文::from定数(理由)).with次にすること(画面の文::from定数(次にすること))
    }

    /// @explain @contract ファイルの内容が壊れていて読めないときの案内。理由の文にはファイルの何が正しくないかを書き、次にすることは、壊れていないかを確かめてバックアップを使う手に揃える。
    pub fn from壊れたファイルの理由(理由: &'static str) -> Self {
        Self::from定数(理由, "ファイルが壊れていないか確認してください。バックアップがあれば、そのファイルを使ってください。")
    }

    /// @contract 不変条件の破れなど、利用者が原因を取り除けないときだけ使う。
    pub fn 想定外の失敗() -> Self {
        Self::from定数("エディターの中で想定していないことが起きました。", "操作をやり直してください。詳しい内容はログに書きました。")
    }

    #[must_use]
    pub fn with次にすること(self, 次にすること: 画面の文) -> Self {
        Self {
            次にすること: Some(次にすること), ..self
        }
    }

    /// @explain @contract 内側の誤りの案内に、この操作での理由を添える。次の手は内側のものをそのまま使う。
    #[must_use]
    pub fn 前に添えた案内(self, 前の文: 画面の文) -> Self {
        Self {
            理由の文: 前の文.続けた文(&self.理由の文),
            ..self
        }
    }

    pub fn 理由の文(&self) -> &画面の文 {
        &self.理由の文
    }

    pub fn 次にすること(&self) -> Option<&画面の文> {
        self.次にすること.as_ref()
    }

    /// @explain 前後に見出しがある行に、理由と次の手を続けて出す。
    pub fn 案内の1行(&self) -> 画面の文 {
        match &self.次にすること {
            Some(次にすること) => self.理由の文.続けた文(次にすること),
            None => self.理由の文.clone(),
        }
    }
}
