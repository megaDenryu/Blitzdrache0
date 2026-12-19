//! @explain @purpose 1つのファイルが`use`で持ち込んだ名前から、その経路を検索する索引。
//!
//! implブロックが`impl 設定 {`と短い名前だけを書いたとき、その`設定`がどこの`設定`かを言える材料は
//! そのファイルの`use`宣言だけである。同じ名前を持ち込む宣言が2件あれば両方を返し、絞り込みは
//! 引き当てる側が定義の候補と突き合わせて行う。

use std::collections::BTreeMap;

use super::取り込みの木::取り込みの項を経路へ展開する;
use super::取り込みの行::取り込みの宣言一覧;
use super::型の経路::自己型の経路;

pub struct 取り込みの索引 {
    型名ごとの経路一覧: BTreeMap<String, Vec<自己型の経路>>,
}

impl 取り込みの索引 {
    pub fn fromファイルの内容(内容: &str) -> Self {
        let mut 型名ごとの経路一覧: BTreeMap<String, Vec<自己型の経路>> = BTreeMap::new();
        for 文字列 in 取り込みの宣言一覧(内容).iter().flat_map(|宣言| 取り込みの項を経路へ展開する("", 宣言)) {
            let 経路 = 自己型の経路::from文字列(&文字列);
            型名ごとの経路一覧.entry(経路.型名().to_string()).or_default().push(経路);
        }
        Self { 型名ごとの経路一覧 }
    }

    pub fn 型名から経路一覧を引く(&self, 型名: &str) -> &[自己型の経路] {
        self.型名ごとの経路一覧.get(型名).map_or(&[][..], Vec::as_slice)
    }
}
