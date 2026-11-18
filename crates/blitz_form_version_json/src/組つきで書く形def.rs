//! 組つきで書く形: 組の欄と本体を同じ最上位に並べて書くための、書く側だけの形。

use serde::Serialize;

use crate::組の欄def::組の欄;

/// 組つきで書く形とは、組の欄と本体を同じ最上位の JSON に並べて書くための、書く側だけの形のことである。
#[derive(Serialize)]
pub(crate) struct 組つきで書く形<'a, 形> {
    #[serde(flatten)]
    pub(crate) 組: 組の欄,
    #[serde(flatten)]
    pub(crate) 本体: &'a 形,
}
