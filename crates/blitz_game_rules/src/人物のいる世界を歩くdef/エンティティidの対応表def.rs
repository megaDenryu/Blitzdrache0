//! @explain @contract @see エンティティIDの対応表: 人物の識別子ごとに、ゲームが振ったエンティティIDと、次に振る番号を持つ。
//! 表にある識別子には表の番号を返し、無い識別子には次の番号を振って表へ足す。消えた人物の行は消さず、次の番号は減らさないので、1つの番号は表の寿命の中で1つの識別子だけを指し、同じ識別子が戻れば同じ番号になる。
//! 表が空の起動では、名簿の並び順(識別子の昇順)で 1, 2, 3, … になる。プレイヤーのエンティティIDは0であり、人物は1から振るので重ならない。
//! 表はゲームの値の寿命の中だけで持ち、保存しない。世界実行にもホストにも見せない。
//! 参照: `_doc/設計/人物定義.md`「判断17」、`_doc/設計/人物をゲームに出す実装の設計.md`「判断G3」。

use std::collections::BTreeMap;

use blitz_design::M不変Data;
use blitz_person::{人物の識別子, 置いた人物の名簿};
use blitz_world_execution::ゲームが使う名前::エンティティID;

use super::番号を振った人物def::番号を振った人物;
use super::番号を振った名簿def::番号を振った名簿;

/// @explain 最初の人物に振る番号。0はプレイヤーのエンティティIDである。
const 最初の人物の番号: u32 = 1;

#[derive(Debug, Clone, PartialEq)]
pub(super) struct エンティティIDの対応表 {
    識別子ごとの番号map: BTreeMap<人物の識別子, エンティティID>, // 消えた人物の行も残す
    次に振る番号: u32,                                           // 減らさない
}

impl M不変Data for エンティティIDの対応表 {}

impl Default for エンティティIDの対応表 {
    fn default() -> Self {
        Self::new()
    }
}

impl エンティティIDの対応表 {
    /// @explain 1人も振っていない表。次に振る番号は1である。
    pub(super) fn new() -> Self {
        Self {
            識別子ごとの番号map: BTreeMap::new(),
            次に振る番号: 最初の人物の番号,
        }
    }

    /// @explain @contract 名簿の人物へ番号を振った結果を返す。この表は変えない。結果の新しい表には、名簿に無い識別子の行も残る。
    #[must_use]
    pub(super) fn 名簿の人物へ番号を振る<'名簿>(&self, 名簿: &'名簿 置いた人物の名簿) -> 番号を振った名簿<'名簿> {
        let mut 表 = self.clone();
        let mut 人物list = Vec::new();
        for (人物, 水平位置) in 名簿.iter人物と大域の水平位置() {
            let (次の表, 番号) = 表.with識別子の番号(人物.識別子());
            表 = 次の表;
            人物list.push(番号を振った人物::new(人物, 番号, 水平位置));
        }
        番号を振った名簿::new(表, 人物list)
    }

    // @explain @contract @purpose 識別子が表にあればその番号と同じ表を返し、無ければ次の番号を振って足した表と、その番号を返す。番号を使い切ったら、振り直しを許さないので止める。
    fn with識別子の番号(mut self, 識別子: &人物の識別子) -> (Self, エンティティID) {
        if let Some(番号) = self.識別子ごとの番号map.get(識別子).copied() {
            return (self, 番号);
        }
        let Some(次の番号) = self.次に振る番号.checked_add(1) else {
            panic!("エンティティIDの対応表が振る番号を使い切った。消えた人物の番号を別の人物へ振り直せない");
        };
        let 番号 = エンティティID::new(self.次に振る番号);
        self.識別子ごとの番号map.insert(識別子.clone(), 番号);
        self.次に振る番号 = 次の番号;
        (self, 番号)
    }
}
