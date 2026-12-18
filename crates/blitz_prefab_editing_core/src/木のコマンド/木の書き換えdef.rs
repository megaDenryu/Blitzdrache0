//! @explain @contract @see 木の書き換え: 確認を通った木Commandの適用と、その取り消しに使う値。木の表の項目の差し替えの列と、形Mapの形の出し入れの列を持つ。
//! 確認がコマンドの効き目を全部計算してこの値にし、適用はどのコマンドでも同じく、差し替えと出し入れを当てて逆の値を返す。取り消しは逆の値を同じ関数で当てる。
//! 形Mapの掃除(判断4の5: 指されなくなった形を消し、新しく指される形を入れる)は、組み立てを閉じる `into書き換え` の1か所で、差し替えるノードが前に指していた形と後に指す形の差から求める。確認は、ノードを差し替えることと、新しく入れてよい形を渡すことだけをする。
//! 次に発行する識別子は、入れた識別子の次との大きいほうへ進め、取り消しでは戻さない(設計正本の判断2)。
//! 参照: `_doc/設計/パーツとゲームの物の木の実装/作戦と境目の契約.md` の契約2。

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use blitz_design::M不変Data;
use blitz_model_editing_core::形の識別子;

use crate::形map::形の出し入れ;
use crate::木の形::{ノードの差し替え, 木のノード};
use crate::{ゲームオブジェクトの木, ゲームオブジェクトの識別子, 共有される形, 形Map, 形の名前};

// @proof @contract 木の書き換えとは、確認を通った木Commandの適用と取り消しに使う、木の表の項目の差し替えと、形Mapの形の出し入れの組のことである。作れるのは確認だけである。
#[derive(Debug, Clone)]
pub(crate) struct 木の書き換え {
    ノードの差し替えlist: Vec<ノードの差し替え>,
    形の出し入れlist: Vec<形の出し入れ>,
}

impl M不変Data for 木の書き換え {}

impl 木の書き換え {
    // @explain 木と形Mapへ差し替えと出し入れを当て、当てた後の木と形Mapと、逆の書き換えを返す。
    pub(crate) fn apply木と形map(self, 木: ゲームオブジェクトの木, 形map: 形Map) -> (ゲームオブジェクトの木, 形Map, Self) {
        let (木, 逆の差し替えlist) = 木.apply差し替え(self.ノードの差し替えlist);
        let (形map, 逆の出し入れlist) = 形map.apply出し入れ(self.形の出し入れlist);
        let 逆 = Self {
            ノードの差し替えlist: 逆の差し替えlist,
            形の出し入れlist: 逆の出し入れlist,
        };
        (木, 形map, 逆)
    }
}

// @proof @contract 木の書き換えの組み立てとは、確認が木の書き換えを1件ずつ組み立てるあいだだけ持つ値のことである。同じ識別子への差し替えを2回入れたら、後の差し替えが前の差し替えを置き換える。
#[derive(Default)]
pub(crate) struct 木の書き換えの組み立て {
    ノードの差し替えmap: BTreeMap<ゲームオブジェクトの識別子, Option<木のノード>>,
    新しい形map: BTreeMap<形の識別子, (形の名前, Arc<共有される形>)>, // 差し替えたノードが指せば形Mapへ入れる形
}

impl 木の書き換えの組み立て {
    // @explain ノードを入れるか置き換える。
    pub(crate) fn setノード(&mut self, 識別子: ゲームオブジェクトの識別子, ノード: 木のノード) {
        self.ノードの差し替えmap.insert(識別子, Some(ノード));
    }

    // @explain ノードを消す。
    pub(crate) fn setノードを消す(&mut self, 識別子: ゲームオブジェクトの識別子) {
        self.ノードの差し替えmap.insert(識別子, None);
    }

    // @explain @contract 形Mapに無い識別子へ入れてよい、名前と形。差し替えたノードがこの形を指すときだけ入れる。更新番号は当てるときに形Mapが発行する。
    pub(crate) fn set新しい形(&mut self, 形: 形の識別子, 名前: 形の名前, 共有する形: Arc<共有される形>) {
        self.新しい形map.insert(形, (名前, 共有する形));
    }

    // @explain 組み立てを閉じ、形Mapの掃除を足した木の書き換えにする。差し替えたノードが後に指す形のうち形Mapに無いものを入れ、前に指していて後に指さなくなった形のうち、差し替えないノードからも指されないものを消す。
    pub(crate) fn into書き換え(mut self, 木: &ゲームオブジェクトの木, 形map: &形Map) -> 木の書き換え {
        let mut 前に指していた形 = BTreeSet::new();
        let mut 後に指す形 = BTreeSet::new();
        for (識別子, ノード) in &self.ノードの差し替えmap {
            if let Some(前のノード) = 木.findノード(*識別子) {
                前に指していた形.extend(前のノード.ゲームオブジェクト().iter指す形());
            }
            if let Some(ノード) = ノード {
                後に指す形.extend(ノード.ゲームオブジェクト().iter指す形());
            }
        }
        let mut 形の出し入れlist = Vec::new();
        for 形 in 後に指す形.iter().copied().filter(|形| 形map.find(*形).is_none()) {
            let Some((名前, 共有する形)) = self.新しい形map.remove(&形) else {
                panic!("確認は、形Mapにも新しい形にも無い形{}をノードに指させない(破れたのはバグである)", 形.番号());
            };
            形の出し入れlist.push(形の出し入れ::入れる { 形, 名前, 共有する形 });
        }
        let 消す候補: Vec<形の識別子> = 前に指していた形.difference(&後に指す形).copied().collect();
        if !消す候補.is_empty() {
            let 差し替えないノードが指す形: BTreeSet<形の識別子> = 木
                .iterノード()
                .filter(|(識別子, _)| !self.ノードの差し替えmap.contains_key(識別子))
                .flat_map(|(_, ノード)| ノード.ゲームオブジェクト().iter指す形())
                .collect();
            形の出し入れlist.extend(消す候補.into_iter().filter(|形| !差し替えないノードが指す形.contains(形)).map(|形| 形の出し入れ::消す { 形 }));
        }
        木の書き換え {
            ノードの差し替えlist: self.ノードの差し替えmap.into_iter().map(|(識別子, ノード)| ノードの差し替え { 識別子, ノード }).collect(),
            形の出し入れlist,
        }
    }
}
