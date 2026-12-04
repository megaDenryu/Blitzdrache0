//! 参照の候補Map: 目録の参照の欄が求める型ごとに、プレハブの木でその型を持つゲームオブジェクトを、候補として並べた表。選び箱の候補であり、ゲームオブジェクトのインスペクターの参照の欄だけが読む。
//! 選び箱の候補は、描画のたびに木を走査して作ると、費用がプレハブの大きさに比例して毎フレームかかる。そのため、`参照の候補の控え` が、ファイルの識別子と更新番号と目録が変わるまで、この表を共有して持つ。照らし合わせの結果(`プレハブの照らし合わせ`)は、この表を持たない。木の一覧のパネルや「すべて外す」の照らし合わせが、使わない候補の表まで作らないためである。
//! 表に載せるのは、目録のどれかの型が参照の欄で求める型だけである。候補は木の先行順に並べる。目録に参照の欄が1つも無ければ、木を読まない。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断8と判断11。

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use blitz_design::M共有される不変Data;
use blitz_game_catalog::{ゲームの物の型の不変の識別子, 目録};
use blitz_prefab_editing_core::{ゲームオブジェクト, プレハブ};

use super::参照の候補def::参照の候補;
use super::参照の候補listdef::参照の候補List;
use crate::プレハブの照らし合わせdef::参照の欄が求める型;

/// 参照の候補Mapとは、参照の欄が求める型ごとの、その型を持つゲームオブジェクトの候補Listのことである。
#[derive(Debug, PartialEq)]
pub(in super::super) struct 参照の候補Map {
    型ごとの候補listmap: BTreeMap<ゲームの物の型の不変の識別子, Arc<参照の候補List>>,
}

impl M共有される不変Data for 参照の候補Map {}

impl 参照の候補Map {
    /// 目録とプレハブから作る。木を先行順に1回たどる。目録の型のどれも参照の欄を持たなければ、木を読まない。
    pub(in super::super) fn from目録とプレハブ(目録: &目録, プレハブ: &プレハブ) -> Self {
        let 木 = プレハブ.木();
        let 求められる型set: BTreeSet<&ゲームの物の型の不変の識別子> = 目録.ゲームの物の型の記述list().iter().flat_map(|記述| 記述.欄list()).filter_map(参照の欄が求める型).collect();
        let mut 先行順の型ごとの候補listmap: BTreeMap<&ゲームの物の型の不変の識別子, Vec<参照の候補>> = BTreeMap::new();
        if !求められる型set.is_empty() {
            for 識別子 in 木.calc先行順の識別子list() {
                let Some(型) = 木.findゲームオブジェクト(識別子).and_then(ゲームオブジェクト::find_transform付き).and_then(|transform付き| transform付き.ゲームの物の型の結び().型()) else {
                    continue;
                };
                if 求められる型set.contains(型)
                    && let Some(候補) = 参照の候補::from木とゲームオブジェクト(木, 識別子)
                {
                    先行順の型ごとの候補listmap.entry(型).or_default().push(候補);
                }
            }
        }
        Self {
            型ごとの候補listmap: 先行順の型ごとの候補listmap.into_iter().map(|(型, 候補list)| (型.clone(), Arc::new(参照の候補List::from先行順の候補list(候補list)))).collect(),
        }
    }

    /// 型を持つゲームオブジェクトの候補List。目録のどの型も、その型を求める参照の欄を持たなければ、空である。
    pub(super) fn find候補list(&self, 型: &ゲームの物の型の不変の識別子) -> Arc<参照の候補List> {
        self.型ごとの候補listmap.get(型).cloned().unwrap_or_default()
    }
}
