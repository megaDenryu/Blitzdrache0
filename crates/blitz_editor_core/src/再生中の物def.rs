//! @explain 再生中の物: 再生中のゲームが見せる、名前と欄の列を持つ物1つ。層4が所有する値であり、インスペクターが選ぶ部品の1項目と、その下に並べる欄になる。
//! 欄の見出しは見せる欄の名前から作り、書き換えの可否は見せる欄のとおりである。作るのは再生の層の実装であり、この型は持ち運ぶ。

use blitz_design::{MValueObject, M不変Data};

use crate::{インスペクターの欄, 再生中の欄の識別子, 再生中の物の名前};

#[derive(Debug, Clone, PartialEq)]
pub struct 再生中の物 {
    名前: 再生中の物の名前,
    欄list: Vec<インスペクターの欄<再生中の欄の識別子>>,
}

impl M不変Data for 再生中の物 {}
impl MValueObject for 再生中の物 {}

impl 再生中の物 {
    pub fn from名前と欄list(名前: 再生中の物の名前, 欄list: Vec<インスペクターの欄<再生中の欄の識別子>>) -> Self {
        Self { 名前, 欄list }
    }

    pub fn 名前(&self) -> &再生中の物の名前 {
        &self.名前
    }

    pub fn 欄list(&self) -> &[インスペクターの欄<再生中の欄の識別子>] {
        &self.欄list
    }
}
