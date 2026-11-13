//! Web画面の表示: 層6が Web の画面のパネルへ渡す、ゲートウェイの動きと、利用者が希望している設定の組。文は層6が組み、層4は並べて出すだけである。
//! 希望の設定は、今効いている待ち受けと分けて持つ。希望が「同じネットワーク」でも、オフラインで「このPCだけ」へ代えて起動していることがあるためである。

use blitz_design::{MValueObject, M不変Data};

use super::web配信の設定def::Web配信の設定;

/// Web配信が動いている様子とは、ブラウザが開く配信の URL の文と、今効いている待ち受けの文と、希望と違う待ち受けで起動したときのその理由の文の並びの組のことである。理由は、待ち受け範囲を代えたことと、ポート番号を代えたことが同時に起きうるため、並びで持つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Web配信が動いている様子 {
    配信のurlの文: String,
    待ち受けの文: String,
    代えた理由の文list: Vec<String>, // 希望のまま起動したときは空
}

impl M不変Data for Web配信が動いている様子 {}
impl MValueObject for Web配信が動いている様子 {}

impl Web配信が動いている様子 {
    /// 配信の URL の文と、今効いている待ち受けの文と、代えて起動した理由の文の並び(希望のまま起動したなら空)から作る。
    pub fn from配信のurlの文と待ち受けの文と代えた理由の文list(配信のurlの文: String, 待ち受けの文: String, 代えた理由の文list: Vec<String>) -> Self {
        Self {
            配信のurlの文,
            待ち受けの文,
            代えた理由の文list,
        }
    }

    /// 配信の URL の文。QR コードもこの文から作る。
    pub fn 配信のurlの文(&self) -> &str {
        &self.配信のurlの文
    }

    /// 今効いている待ち受け範囲とポートの文。
    pub fn 待ち受けの文(&self) -> &str {
        &self.待ち受けの文
    }

    /// 希望と違う待ち受けで起動した理由の文の並び。希望のまま起動したなら空。
    pub fn 代えた理由の文list(&self) -> &[String] {
        &self.代えた理由の文list
    }
}

/// Web配信の動きとは、ゲートウェイが動いているか、動いていない(理由の文を持つ)かのことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Web配信の動き {
    /// 動いている。
    動いている(Web配信が動いている様子),
    /// 動いていない。理由の文を持つ。
    動いていない(String),
}

impl M不変Data for Web配信の動き {}
impl MValueObject for Web配信の動き {}

/// Web画面の表示とは、ゲートウェイの動きと、利用者が希望している設定(設定を持たない起動では無い)の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Web画面の表示 {
    動き: Web配信の動き,
    希望の設定: Option<Web配信の設定>, // 設定を変えられない起動では無い
}

impl M不変Data for Web画面の表示 {}
impl MValueObject for Web画面の表示 {}

impl Web画面の表示 {
    /// ゲートウェイの動きと、希望の設定から作る。
    pub fn new(動き: Web配信の動き, 希望の設定: Option<Web配信の設定>) -> Self {
        Self { 動き, 希望の設定 }
    }

    /// ゲートウェイの動き。
    pub fn 動き(&self) -> &Web配信の動き {
        &self.動き
    }

    /// 利用者が希望している設定。設定を変えられない起動では無い。
    pub fn 希望の設定(&self) -> Option<&Web配信の設定> {
        self.希望の設定.as_ref()
    }
}
