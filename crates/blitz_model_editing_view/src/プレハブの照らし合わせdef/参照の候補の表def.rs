//! 参照の候補の表: 目録の参照の欄が求める型ごとに、プレハブの木でその型を持つゲームオブジェクトを、候補として並べた表。照らし合わせの結果と同じ1回の走査で作り、結果と一緒に共有する。
//! 選び箱の候補は、描画のたびに木を走査して作ると、費用がプレハブの大きさに比例して毎フレームかかる。照らし合わせの控えは、ファイルの更新番号と目録が変わるまで結果を共有するので、この表も同じ寿命で1回だけ作られ、描画は読むだけになる。
//! 表に載せるのは、目録のどれかの型が参照の欄で求める型だけである。候補は木の先行順に並べる。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断8と判断11。

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use blitz_design::M共有される不変Data;
use blitz_game_catalog::{ゲームの物の型の不変の識別子, 目録};
use blitz_prefab_editing_core::{ゲームオブジェクト, ゲームオブジェクトの木, ゲームオブジェクトの識別子};

use super::参照の候補def::参照の候補;
use super::参照の欄が求める型::参照の欄が求める型;

/// 参照の候補の表とは、参照の欄が求める型ごとの、その型を持つゲームオブジェクトの候補のListのことである。
#[derive(Debug, PartialEq)]
pub(super) struct 参照の候補の表 {
    型ごとの候補map: BTreeMap<ゲームの物の型の不変の識別子, Arc<[参照の候補]>>,
}

impl M共有される不変Data for 参照の候補の表 {}

impl 参照の候補の表 {
    /// 目録と木から作る。`先行順の識別子list` は、木の全部のゲームオブジェクトを先行順に並べたものである。目録の型のどれも参照の欄を持たなければ、木を読まない。
    pub(super) fn from目録と木(目録: &目録, 木: &ゲームオブジェクトの木, 先行順の識別子list: &[ゲームオブジェクトの識別子]) -> Self {
        let 求められる型set: BTreeSet<&ゲームの物の型の不変の識別子> = 目録.ゲームの物の型の記述list().iter().flat_map(|記述| 記述.欄list()).filter_map(参照の欄が求める型).collect();
        let mut 型ごとの候補listmap: BTreeMap<&ゲームの物の型の不変の識別子, Vec<参照の候補>> = BTreeMap::new();
        if !求められる型set.is_empty() {
            for &識別子 in 先行順の識別子list {
                let Some(型) = 木.findゲームオブジェクト(識別子).and_then(ゲームオブジェクト::find_transform付き).and_then(|transform付き| transform付き.ゲームの物の型の結び().型()) else {
                    continue;
                };
                if 求められる型set.contains(型)
                    && let Some(候補) = 参照の候補::from木とゲームオブジェクト(木, 識別子)
                {
                    型ごとの候補listmap.entry(型).or_default().push(候補);
                }
            }
        }
        Self {
            型ごとの候補map: 型ごとの候補listmap.into_iter().map(|(型, 候補list)| (型.clone(), 見分けられるようにした候補list(候補list))).collect(),
        }
    }

    /// 型を持つゲームオブジェクトの候補。目録のどの型も、その型を求める参照の欄を持たなければ、空である。
    pub(super) fn 候補list(&self, 型: &ゲームの物の型の不変の識別子) -> Arc<[参照の候補]> {
        self.型ごとの候補map.get(型).cloned().unwrap_or_default()
    }
}

// 文字が同じ候補が複数あるとき、その候補だけに番号を添えて、選び箱で見分けられるようにする。
fn 見分けられるようにした候補list(候補list: Vec<参照の候補>) -> Arc<[参照の候補]> {
    let mut 文字ごとの数map: BTreeMap<String, usize> = BTreeMap::new();
    for 候補 in &候補list {
        *文字ごとの数map.entry(候補.表示().to_owned()).or_default() += 1;
    }
    候補list.into_iter().map(|候補| if 文字ごとの数map.get(候補.表示()).is_some_and(|数| *数 > 1) { 候補.with番号を添えた値() } else { 候補 }).collect()
}
