//! @explain @purpose @contract @see 誤りの型から画面への境界。実装が選ぶのは利用者への案内だけである。
//! 外の誤りには、案内を書く画面のクレートが自分の印の型を「案内の持ち主」に指定する。
//! これで孤児の規則を守り、下のクレートを画面に依存させず、同じトレイトを使える。
//! Display だけを条件にした全称の実装を置かない。新しい誤りを渡したら、案内を書かなければ組めない。
//! 参照: `_doc/設計/画面の文を誤りとログの文から分ける実装の設計.md` の判断1・判断4。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

use crate::{画面の文, 画面の案内};

/// @explain 画面に出す理由とは、ログ用の Display とは別に、理由の文と次の手を答える性質のことである。
/// 自分のクレートの型と、このクレートで扱う誤りには既定の案内の持ち主 `()` を使う。
pub trait 画面に出す理由<案内の持ち主 = ()>: fmt::Display {
    /// @explain @contract 利用者に理由と次の手を説明する。ログの文は作らない。
    fn 画面への案内(&self) -> 画面の案内;
}

/// @explain 画面の理由とは、利用者への案内と、ログとコピーにだけ使う詳しい内容の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 画面の理由 {
    案内: 画面の案内,
    詳しい内容: Option<String>,
}

impl M不変Data for 画面の理由 {}
impl MValueObject for 画面の理由 {}

impl 画面の理由 {
    /// @contract 誤りから作る唯一の入口。内側の誤りに案内を任せた場合も、外側の Display が必ず残る。
    pub fn from画面に出す理由<案内の持ち主>(理由: &impl 画面に出す理由<案内の持ち主>) -> Self {
        Self {
            案内: 理由.画面への案内(),
            詳しい内容: Some(理由.to_string()),
        }
    }

    /// @explain 前提が足りないときなど、元になる誤りが無い理由。
    pub fn new(理由の文: 画面の文) -> Self {
        Self {
            案内: 画面の案内::new(理由の文),
            詳しい内容: None,
        }
    }

    #[must_use]
    pub fn with次にすること(self, 次にすること: 画面の文) -> Self {
        Self {
            案内: self.案内.with次にすること(次にすること),
            ..self
        }
    }

    /// @contract お知らせの文へ渡す。詳しい内容を画面の文にすることはできない。
    pub(crate) fn into案内と詳しい内容(self) -> (画面の案内, Option<String>) {
        (self.案内, self.詳しい内容)
    }
}

impl fmt::Display for 画面の理由 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        書き先.write_str(self.詳しい内容.as_deref().unwrap_or_else(|| self.案内.理由の文().as表示する文字()))
    }
}

impl 画面に出す理由 for 画面の理由 {
    fn 画面への案内(&self) -> 画面の案内 {
        self.案内.clone()
    }
}

impl 画面に出す理由 for 画面の文 {
    fn 画面への案内(&self) -> 画面の案内 {
        画面の案内::new(self.clone())
    }
}
