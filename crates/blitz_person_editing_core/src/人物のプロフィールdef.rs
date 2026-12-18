//! @explain 人物のプロフィール: 人物定義の区切りの1つ。設定と口調と動機と劇薬の種を持つ。

use blitz_design::{MValueObject, M不変Data};

use crate::{動機, 改行を含まない文字列, 空でない文字列};

/// @explain @contract 人物のプロフィールとは、人物の設定と口調と動機と劇薬の種を、どれも省いてよい欄として持つ、人物定義の区切りのことである。何も持たないプロフィールと、プロフィールの区切りを書かないことは同じである。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct 人物のプロフィール {
    設定: Option<空でない文字列>,
    口調: Option<空でない文字列>,
    動機: Option<動機>,
    劇薬の種: Option<改行を含まない文字列>,
}

impl M不変Data for 人物のプロフィール {}
impl MValueObject for 人物のプロフィール {}

impl 人物のプロフィール {
    #[must_use]
    pub fn with設定(self, 設定: 空でない文字列) -> Self {
        Self { 設定: Some(設定), ..self }
    }

    #[must_use]
    pub fn with口調(self, 口調: 空でない文字列) -> Self {
        Self { 口調: Some(口調), ..self }
    }

    #[must_use]
    pub fn with動機(self, 動機: 動機) -> Self {
        Self { 動機: Some(動機), ..self }
    }

    #[must_use]
    pub fn with劇薬の種(self, 劇薬の種: 改行を含まない文字列) -> Self {
        Self { 劇薬の種: Some(劇薬の種), ..self }
    }

    /// @explain 設定の欄を置き換えたプロフィール。無しを渡すと設定を書かないプロフィールになる。
    #[must_use]
    pub fn with設定の欄(self, 設定: Option<空でない文字列>) -> Self {
        Self { 設定, ..self }
    }

    /// @explain 口調の欄を置き換えたプロフィール。無しを渡すと口調を書かないプロフィールになる。
    #[must_use]
    pub fn with口調の欄(self, 口調: Option<空でない文字列>) -> Self {
        Self { 口調, ..self }
    }

    /// @explain 動機の欄を置き換えたプロフィール。無しを渡すと動機を書かないプロフィールになる。
    #[must_use]
    pub fn with動機の欄(self, 動機: Option<動機>) -> Self {
        Self { 動機, ..self }
    }

    /// @explain 劇薬の種の欄を置き換えたプロフィール。無しを渡すと劇薬の種を書かないプロフィールになる。
    #[must_use]
    pub fn with劇薬の種の欄(self, 劇薬の種: Option<改行を含まない文字列>) -> Self {
        Self { 劇薬の種, ..self }
    }

    pub fn 設定(&self) -> Option<&空でない文字列> {
        self.設定.as_ref()
    }

    pub fn 口調(&self) -> Option<&空でない文字列> {
        self.口調.as_ref()
    }

    pub fn 動機(&self) -> Option<&動機> {
        self.動機.as_ref()
    }

    pub fn 劇薬の種(&self) -> Option<&改行を含まない文字列> {
        self.劇薬の種.as_ref()
    }
}
