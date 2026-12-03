//! 木の書き換え: 確認を通った木Commandの適用と、その取り消しに使う値。木の表の項目の差し替えの列と、形Mapの形の出し入れの列を持つ。
//! 確認がコマンドの効き目を全部計算してこの値にし、適用はどのコマンドでも同じく、差し替えと出し入れを当てて逆の値を返す。取り消しは逆の値を同じ関数で当てる。
//! 次に発行する識別子は、入れた識別子の次との大きいほうへ進め、取り消しでは戻さない(設計正本の判断2)。
//! 参照: `_doc/設計/パーツとゲームの物の木の実装/作戦と境目の契約.md` の契約2。

use std::collections::BTreeMap;
use std::sync::Arc;

use blitz_design::M不変Data;
use blitz_model_editing_core::形の識別子;

use crate::形map::形の出し入れ;
use crate::木の形::{ノードの差し替え, 木のノード};
use crate::{ゲームオブジェクトの木, ゲームオブジェクトの識別子, 共有される形, 形Map, 形の名前};

/// 木の書き換えとは、確認を通った木Commandの適用と取り消しに使う、木の表の項目の差し替えと、形Mapの形の出し入れの組のことである。作れるのは確認だけであり、中身は見せない。
#[derive(Debug, Clone)]
pub struct 木の書き換え {
    ノードの差し替えlist: Vec<ノードの差し替え>,
    形の出し入れlist: Vec<形の出し入れ>,
}

impl M不変Data for 木の書き換え {}

impl 木の書き換え {
    // 木と形Mapへ差し替えと出し入れを当て、当てた後の木と形Mapと、逆の書き換えを返す。
    pub(crate) fn apply木と形map(self, 木: ゲームオブジェクトの木, 形map: 形Map) -> (ゲームオブジェクトの木, 形Map, Self) {
        let (木, 逆の差し替えlist) = 木.with差し替えた(self.ノードの差し替えlist);
        let (形map, 逆の出し入れlist) = 形map.with出し入れした(self.形の出し入れlist);
        let 逆 = Self {
            ノードの差し替えlist: 逆の差し替えlist,
            形の出し入れlist: 逆の出し入れlist,
        };
        (木, 形map, 逆)
    }
}

// 木の書き換えの組み立てとは、確認が木の書き換えを1件ずつ組み立てるあいだだけ持つ値のことである。同じ識別子への差し替えを2回入れたら、後の差し替えが前の差し替えを置き換える。
#[derive(Default)]
pub(crate) struct 木の書き換えの組み立て {
    ノードの差し替えmap: BTreeMap<ゲームオブジェクトの識別子, Option<木のノード>>,
    形の出し入れlist: Vec<形の出し入れ>,
}

impl 木の書き換えの組み立て {
    // ノードを入れるか置き換える。
    pub(crate) fn setノード(&mut self, 識別子: ゲームオブジェクトの識別子, ノード: 木のノード) {
        self.set差し替え(識別子, Some(ノード));
    }

    // ノードを消す。
    pub(crate) fn setノードを消す(&mut self, 識別子: ゲームオブジェクトの識別子) {
        self.set差し替え(識別子, None);
    }

    // 形Mapに無い識別子へ、名前と形を入れる。更新番号は当てるときに形Mapが発行する。
    pub(crate) fn set形を入れる(&mut self, 形: 形の識別子, 名前: 形の名前, 共有する形: Arc<共有される形>) {
        self.形の出し入れlist.push(形の出し入れ::入れる { 形, 名前, 共有する形 });
    }

    // 形Mapにある形を消す。
    pub(crate) fn set形を消す(&mut self, 形: 形の識別子) {
        self.形の出し入れlist.push(形の出し入れ::消す { 形 });
    }

    pub(crate) fn into書き換え(self) -> 木の書き換え {
        木の書き換え {
            ノードの差し替えlist: self.ノードの差し替えmap.into_iter().map(|(識別子, ノード)| ノードの差し替え { 識別子, ノード }).collect(),
            形の出し入れlist: self.形の出し入れlist,
        }
    }

    fn set差し替え(&mut self, 識別子: ゲームオブジェクトの識別子, ノード: Option<木のノード>) {
        self.ノードの差し替えmap.insert(識別子, ノード);
    }
}
