//! @explain 置き換えを除いたハッシュ値ごとの番号Map: 今のメッシュの頂点か面の番号を、識別子の置き換えを除いたハッシュ値ごとに集めた表。

use std::collections::HashMap;

use blitz_design::M不変Data;

use super::置き換えを除いたハッシュ値;

// @explain @contract @purpose 置き換えを除いたハッシュ値ごとの番号Mapとは、今のメッシュの頂点か面の番号を、識別子の置き換えを除いたハッシュ値ごとに集めた表のことである。作った後は変わらず、番号は作った元のメッシュの中だけで使う。
// 今の要素が覚えた要素の置き換えなら2つのハッシュ値は等しいので、覚えた要素と同じ値の番号だけを、置き換えの回数を数える相手にすれば足りる。
#[derive(Debug, Clone)]
pub(super) struct 置き換えを除いたハッシュ値ごとの番号Map<番号> {
    番号map: HashMap<置き換えを除いたハッシュ値, Vec<番号>>, // 値ごとの、今のメッシュの番号。番号の順に並ぶ
}

impl<番号: Clone> M不変Data for 置き換えを除いたハッシュ値ごとの番号Map<番号> {}

impl<番号> 置き換えを除いたハッシュ値ごとの番号Map<番号> {
    // @explain 番号と、その要素の置き換えを除いたハッシュ値の組を、番号の順に集めて作る。
    pub(super) fn from番号とハッシュ値の組list(組list: impl IntoIterator<Item = (番号, 置き換えを除いたハッシュ値)>) -> Self {
        let mut 番号map: HashMap<置き換えを除いたハッシュ値, Vec<番号>> = HashMap::new();
        for (番号, ハッシュ値) in 組list {
            番号map.entry(ハッシュ値).or_default().push(番号);
        }
        Self { 番号map }
    }

    // @explain ハッシュ値が等しい要素の番号。無ければ空。
    pub(super) fn find番号list(&self, ハッシュ値: 置き換えを除いたハッシュ値) -> &[番号] {
        self.番号map.get(&ハッシュ値).map(Vec::as_slice).unwrap_or_default()
    }
}
