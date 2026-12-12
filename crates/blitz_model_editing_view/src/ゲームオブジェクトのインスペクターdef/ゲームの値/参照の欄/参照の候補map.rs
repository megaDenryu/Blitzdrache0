//! 参照の候補Map: 目録の参照の欄が求める型ごとに、プレハブの木でその型を持つゲームオブジェクトを、候補として並べた表。選択欄の候補であり、ゲームオブジェクトのインスペクターの参照の欄だけが読む。
//! 選択欄の候補は、描画のたびに木を走査して作ると、計算コストがプレハブの大きさに比例して毎フレームかかる。そのため、`参照の候補の控え` が、ファイルの識別子と更新番号と目録が変わるまで、この表を共有して持つ。照らし合わせの結果(`プレハブの照らし合わせ`)は、この表を持たない。木の一覧のパネルや「すべて外す」の照らし合わせが、使わない候補の表まで作らないためである。
//! 表に載せるのは、目録のどれかの型が参照の欄で求める型だけである。候補は木の先行順に並べる。型を受け継いだインスタンスは、受け継いだ型を持つゲームオブジェクトとして候補に並べる(設計書の決め8)。目録に参照の欄が1つも無ければ、木を読まない。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断8と判断11。

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use blitz_design::M共有される不変Data;
use blitz_game_catalog::{ゲームの物の型の不変の識別子, 目録};
use blitz_prefab_editing_core::{ゲームオブジェクトの木, ゲームオブジェクトの識別子, プレハブ};

use super::参照の候補def::参照の候補;
use super::参照の候補list::参照の候補List;
use crate::プレハブの照らし合わせdef::{参照の欄が求める型, 型を受け継いだインスタンスMap};

/// 参照の候補Mapとは、参照の欄が求める型ごとの、その型を持つゲームオブジェクトの候補Listのことである。
#[derive(Debug, PartialEq)]
pub(in super::super::super) struct 参照の候補Map {
    型ごとの候補listmap: BTreeMap<ゲームの物の型の不変の識別子, Arc<参照の候補List>>,
}

impl M共有される不変Data for 参照の候補Map {}

impl 参照の候補Map {
    /// 型を受け継いだインスタンスを知らない呼び手のための、`from目録とプレハブと受け継いだ型` に空の表を渡す形。インスタンスは、型を持たないものとして候補に並べない。
    pub(in super::super::super) fn from目録とプレハブ(目録: &目録, プレハブ: &プレハブ) -> Self {
        Self::from目録とプレハブと受け継いだ型(目録, プレハブ, &型を受け継いだインスタンスMap::default())
    }

    /// 目録とプレハブと型を受け継いだインスタンスの表から作る。木を根から先行順に1回たどり、たどりながら根からの名前の列を積んで、候補の経路の文字を作る。目録の型のどれも参照の欄を持たなければ、木を読まない。
    pub(in super::super::super) fn from目録とプレハブと受け継いだ型(目録: &目録, プレハブ: &プレハブ, 型を受け継いだインスタンスmap: &型を受け継いだインスタンスMap) -> Self {
        let 求められる型set: BTreeSet<&ゲームの物の型の不変の識別子> = 目録.ゲームの物の型の記述list().iter().flat_map(|記述| 記述.欄list()).filter_map(参照の欄が求める型).collect();
        let 先行順の型ごとの候補listmap = calc先行順の型ごとの候補listmap(プレハブ.木(), &求められる型set, 型を受け継いだインスタンスmap);
        Self {
            型ごとの候補listmap: 先行順の型ごとの候補listmap.into_iter().map(|(型, 候補list)| (型.clone(), Arc::new(参照の候補List::from先行順の候補list(候補list)))).collect(),
        }
    }

    /// 型を持つゲームオブジェクトの候補List。目録のどの型も、その型を求める参照の欄を持たなければ、空である。
    pub(in super::super) fn find候補list(&self, 型: &ゲームの物の型の不変の識別子) -> Arc<参照の候補List> {
        self.型ごとの候補listmap.get(型).cloned().unwrap_or_default()
    }
}

// 求められる型を持つゲームオブジェクトを、根から先行順に集めた候補。親が先、兄弟は兄弟の順に1回ずつ訪ね、訪ねた時点の根からの名前の列を、候補の経路の文字にする。求められる型が1つも無ければ、木を読まない。
fn calc先行順の型ごとの候補listmap<'型>(
    木: &ゲームオブジェクトの木, 求められる型set: &BTreeSet<&'型 ゲームの物の型の不変の識別子>, 型を受け継いだインスタンスmap: &型を受け継いだインスタンスMap
) -> BTreeMap<&'型 ゲームの物の型の不変の識別子, Vec<参照の候補>> {
    let mut 先行順の型ごとの候補listmap: BTreeMap<&ゲームの物の型の不変の識別子, Vec<参照の候補>> = BTreeMap::new();
    if 求められる型set.is_empty() {
        return 先行順の型ごとの候補listmap;
    }
    let mut 根からの名前list: Vec<&str> = Vec::new(); // 訪ねたゲームオブジェクトの根からの名前。深さの位置までを残して、次のゲームオブジェクトの名前を積む
    let mut 探索待ちlist: Vec<(ゲームオブジェクトの識別子, usize)> = vec![(ゲームオブジェクトの識別子::根, 0)];
    while let Some((識別子, 深さ)) = 探索待ちlist.pop() {
        let Some(ゲームオブジェクト) = 木.findゲームオブジェクト(識別子) else {
            continue;
        };
        根からの名前list.truncate(深さ);
        根からの名前list.push(ゲームオブジェクト.名前().文字列());
        if let Some(型) = 型を受け継いだインスタンスmap.find持つ型(識別子, ゲームオブジェクト).and_then(|持つ型| 求められる型set.get(持つ型)) {
            先行順の型ごとの候補listmap.entry(*型).or_default().push(参照の候補::from先と名前の経路(識別子, &根からの名前list));
        }
        探索待ちlist.extend(木.find子list(識別子).into_iter().flatten().rev().map(|子| (*子, 深さ + 1)));
    }
    先行順の型ごとの候補listmap
}
