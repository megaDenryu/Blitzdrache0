//! 人物定義の書く形: 最上位に、区切りを組つきで並べて書くための、書く側だけの形。省いた区切りは書かない。

use serde::Serialize;

use super::{プロフィール素データ, RPGの会話素データ, つながり素データ, 区切りの素データ, 組つきで書く区切り, 見出し素データ};

#[derive(Serialize)]
pub(super) struct 人物定義の書く形<'a> {
    #[serde(rename = "見出し")]
    見出し: 組つきで書く区切り<'a, 見出し素データ>,
    #[serde(rename = "プロフィール", skip_serializing_if = "Option::is_none")]
    プロフィール: Option<組つきで書く区切り<'a, プロフィール素データ>>,
    #[serde(rename = "つながり", skip_serializing_if = "Option::is_none")]
    つながり: Option<組つきで書く区切り<'a, つながり素データ>>,
    #[serde(rename = "RPG の会話", skip_serializing_if = "Option::is_none")]
    rpgの会話: Option<組つきで書く区切り<'a, RPGの会話素データ>>,
}

impl<'a> 人物定義の書く形<'a> {
    pub(super) fn new(
        見出し: &'a 見出し素データ,
        プロフィール: Option<&'a プロフィール素データ>,
        つながり: Option<&'a つながり素データ>,
        rpgの会話: Option<&'a RPGの会話素データ>,
    ) -> Self {
        Self {
            見出し: 見出し.to組つきの書く形(),
            プロフィール: プロフィール.map(|素データ| 素データ.to組つきの書く形()),
            つながり: つながり.map(|素データ| 素データ.to組つきの書く形()),
            rpgの会話: rpgの会話.map(|素データ| 素データ.to組つきの書く形()),
        }
    }
}
