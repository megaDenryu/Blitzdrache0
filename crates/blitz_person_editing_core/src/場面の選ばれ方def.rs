//! 場面の選ばれ方: 人物の場面が、進行の時点の全部の判定の中で、選ばれたか、別の場面に隠されたかの集計。集計の途中で書き換わる値であり、設計解釈マーカーを持たない。

use std::collections::{BTreeMap, BTreeSet};

use crate::{時点ごとの判定, 空でないList};

/// 場面の選ばれ方とは、人物の時点ごとの判定の全部を見て、場面ごとに、判定が選んだ時点があるか、合ったのに別の場面が選ばれた時点でどの場面が選ばれたかを数えた結果のことである。場面は番号(1から数える)で指す。
pub(crate) struct 場面の選ばれ方 {
    隠す場面map: BTreeMap<usize, BTreeSet<usize>>,
    選ばれた場面set: BTreeSet<usize>,
}

impl 場面の選ばれ方 {
    // 時点ごとの判定の全部から集計する。判定は、同じ人物の同じ進行の定義のものである。
    pub(crate) fn from判定list(判定list: &[時点ごとの判定<'_>]) -> Self {
        let mut 選ばれ方 = Self {
            隠す場面map: BTreeMap::new(),
            選ばれた場面set: BTreeSet::new(),
        };
        for 判定 in 判定list {
            選ばれ方.数え入れる(判定);
        }
        選ばれ方
    }

    // 1つの時点の判定を数える。判定が選んだ場面を選ばれた場面に入れ、その時点で合ったほかの場面には、選ばれた場面の番号を隠す場面として足す。
    fn 数え入れる(&mut self, 判定: &時点ごとの判定<'_>) {
        if let Some(選ばれた場面) = 判定.判定().当たった場面() {
            let 選ばれた番号 = 選ばれた場面.場面番号();
            self.選ばれた場面set.insert(選ばれた番号);
            for 合う場面 in 判定.合う場面list().iter().filter(|場面| 場面.場面番号() != 選ばれた番号) {
                self.隠す場面map.entry(合う場面.場面番号()).or_default().insert(選ばれた番号);
            }
        }
    }

    // 場面が、合う時点の全部で別の場面に選ばれなかったとき、その場面を隠した場面の番号を昇順で返す。どの時点でも合わない場面と、1つでも選ばれた場面は None を返す。
    pub(crate) fn find隠す場面(&self, 場面番号: usize) -> Option<空でないList<usize>> {
        let 隠す場面set = self.隠す場面map.get(&場面番号).filter(|_| !self.選ばれた場面set.contains(&場面番号))?;
        空でないList::from要素のiter(隠す場面set.iter().copied())
    }
}
