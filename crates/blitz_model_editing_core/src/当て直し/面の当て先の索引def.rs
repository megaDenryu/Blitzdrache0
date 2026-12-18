//! @explain 面の当て先の索引: 覚えた面を、今のメッシュの面へ当て直すための索引。同じ識別子の面を探し、無ければ含まれる細かい面を、それも無ければ覚えた面の置き換えを探す。

use std::cell::OnceCell;
use std::collections::{BTreeSet, HashMap};

use blitz_design::MEntity;

use super::{置き換えの回数の計算器, 置き換えを除いたハッシュ値ごとの番号Map, 面の由来の種類};
use crate::要素の識別子::識別子を鍵にするMap;
use crate::{位相つきのメッシュ, 面の番号, 面の識別子};

// @explain @purpose 面の当て先の索引とは、覚えた面を今のメッシュの面へ当て直すために、今のメッシュの面を識別子から探せるようにし、面を由来の種類ごとに集めた表と、置き換えを除いたハッシュ値ごとに集めた表を、必要になったときに作って持つ索引のことである。
// 同じ識別子の面が見つかる通常の場合は、今のメッシュの面の数に比例する手間で済み、2つの表は作らない。
pub(super) struct 面の当て先の索引<'a> {
    今のメッシュ: &'a 位相つきのメッシュ,
    番号map: 識別子を鍵にするMap<&'a 面の識別子, 面の番号>,                             // 今のメッシュの面の識別子ごとの番号
    由来の種類ごとの面map: OnceCell<HashMap<面の由来の種類, Vec<面の番号>>>,            // 同じ識別子で見つからなかったときに初めて作る
    ハッシュ値ごとの面map: OnceCell<置き換えを除いたハッシュ値ごとの番号Map<面の番号>>, // 含まれる細かい面も見つからなかったときに初めて作る
}

impl<'a> 面の当て先の索引<'a> {
    // @explain 今のメッシュの面を識別子から探せるようにして作る。
    pub(super) fn from今のメッシュ(今のメッシュ: &'a 位相つきのメッシュ) -> Self {
        Self {
            今のメッシュ,
            番号map: 今のメッシュ.面list().iter面の番号と面().map(|(番号, 面)| (面.識別子(), 番号)).collect(),
            由来の種類ごとの面map: OnceCell::new(),
            ハッシュ値ごとの面map: OnceCell::new(),
        }
    }

    // @explain 覚えた面の当て先。同じ識別子の面があればそれ。無ければ、覚えた面に含まれる細かい面の全部。それも無ければ、覚えた面の置き換えのうち置き換えの回数が最小のものの全部。どれも無ければ空。
    pub(super) fn find当て先(&self, 覚えた: &面の識別子) -> BTreeSet<面の番号> {
        if let Some(番号) = self.番号map.get(覚えた) {
            return BTreeSet::from([*番号]);
        }
        let 含まれる細かい面: BTreeSet<面の番号> = self.同じ由来の種類の面の番号list(覚えた).iter().copied().filter(|番号| 覚えた.含むか(self.今のメッシュ.面list().面(*番号).識別子())).collect();
        if !含まれる細かい面.is_empty() {
            return 含まれる細かい面;
        }
        self.find覚えた面の置き換えの番号set(覚えた)
    }

    // @explain 覚えた面と由来の種類が同じ、今のメッシュの面の番号。初めて使うときに、今のメッシュの面を由来の種類ごとに集める。
    fn 同じ由来の種類の面の番号list(&self, 覚えた: &面の識別子) -> &[面の番号] {
        let 由来の種類ごとの面map = self.由来の種類ごとの面map.get_or_init(|| calc由来の種類ごとの面map(self.今のメッシュ));
        由来の種類ごとの面map.get(&面の由来の種類::from識別子(覚えた)).map(Vec::as_slice).unwrap_or_default()
    }

    // @explain 今のメッシュの面のうち覚えた面の置き換えであるもので、置き換えの回数が最小のものの全部。置き換えを除いたハッシュ値が覚えた面と等しい面とだけ比べる。
    fn find覚えた面の置き換えの番号set(&self, 覚えた: &面の識別子) -> BTreeSet<面の番号> {
        let mut 計算器 = 置き換えの回数の計算器::default();
        let ハッシュ値 = 計算器.calc面のハッシュ値(覚えた);
        let 同じ値の番号list = self.ハッシュ値ごとの面map.get_or_init(|| calcハッシュ値ごとの面map(self.今のメッシュ)).find番号list(ハッシュ値);
        let 回数と番号list: Vec<(usize, 面の番号)> = 同じ値の番号list
            .iter()
            .filter_map(|番号| 計算器.calc面の置き換えの回数(self.今のメッシュ.面list().面(*番号).識別子(), 覚えた).map(|回数| (回数, *番号)))
            .collect();
        let 最小の回数 = 回数と番号list.iter().map(|(回数, _)| *回数).min();
        回数と番号list.iter().filter(|(回数, _)| Some(*回数) == 最小の回数).map(|(_, 番号)| *番号).collect()
    }
}

// @explain 今のメッシュの面を、由来の種類ごとに集める。
fn calc由来の種類ごとの面map(今のメッシュ: &位相つきのメッシュ) -> HashMap<面の由来の種類, Vec<面の番号>> {
    let mut 面map: HashMap<面の由来の種類, Vec<面の番号>> = HashMap::new();
    for (番号, 面) in 今のメッシュ.面list().iter面の番号と面() {
        面map.entry(面の由来の種類::from識別子(面.識別子())).or_default().push(番号);
    }
    面map
}

// @explain 今のメッシュの面を、置き換えを除いたハッシュ値ごとに集める。
fn calcハッシュ値ごとの面map(今のメッシュ: &位相つきのメッシュ) -> 置き換えを除いたハッシュ値ごとの番号Map<面の番号> {
    let mut 計算器 = 置き換えの回数の計算器::default();
    置き換えを除いたハッシュ値ごとの番号Map::from番号とハッシュ値の組list(今のメッシュ.面list().iter面の番号と面().map(|(番号, 面)| (番号, 計算器.calc面のハッシュ値(面.識別子()))))
}
