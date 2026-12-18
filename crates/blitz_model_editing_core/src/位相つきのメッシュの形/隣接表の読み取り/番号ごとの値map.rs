//! @explain @purpose 番号ごとの値Map: メッシュの要素の番号ごとに、値の列を1本の列へ詰めて持つ表。隣接表が、辺ごとの面と頂点ごとの面を持つために使う。

use std::marker::PhantomData;

use blitz_design::M不変Data;

use crate::位相つきのメッシュの形::メッシュの要素の番号;

/// @explain @rejected 番号ごとの値Mapとは、メッシュの要素の番号ごとの値の列を、番号の順に1本の列へ詰め、番号ごとの開始の位置で区切って持つ表のことである。
/// 番号ごとに列を確保すると、要素の数だけ確保と解放が起きるので、全部で列2本だけを確保する。同じ番号の値は、受け取った順のまま並ぶ。作った後は変えない(不変の値である隣接表の部品である)。
#[derive(Debug, Clone)]
pub(super) struct 番号ごとの値Map<番号, 値> {
    開始list: Vec<usize>, // 番号の添字の順に、その番号の値の列が始まる位置。末尾に全値の数を置くため、長さは番号の数より1つ長い
    値list: Vec<値>,
    番号の型: PhantomData<fn(番号)>,
}

impl<番号: Clone, 値: Clone> M不変Data for 番号ごとの値Map<番号, 値> {}

impl<番号: メッシュの要素の番号, 値: Copy> 番号ごとの値Map<番号, 値> {
    // @explain @contract 番号と値の組を受け取った順に、番号ごとに分けて並べる。前提: 番号の添字は番号の数より小さい。
    pub(super) fn from番号と値list(番号の数: usize, 組list: &[(番号, 値)]) -> Self {
        let mut 開始list = vec![0_usize; 番号の数 + 1];
        for (番号, _) in 組list {
            開始list[番号.添字() + 1] += 1;
        }
        for 添字 in 0..番号の数 {
            開始list[添字 + 1] += 開始list[添字];
        }
        let mut 次に置く位置list = 開始list.clone();
        let mut 置いた値list: Vec<Option<値>> = vec![None; 組list.len()];
        for (番号, 値) in 組list {
            let 位置 = &mut 次に置く位置list[番号.添字()];
            置いた値list[*位置] = Some(*値);
            *位置 += 1;
        }
        Self {
            開始list,
            値list: 置いた値list.into_iter().flatten().collect(),
            番号の型: PhantomData,
        }
    }

    // @explain @contract 番号の値の列。受け取った順である。前提: 番号は、作ったときの番号の数より小さい。
    pub(super) fn 値list(&self, 番号: 番号) -> &[値] {
        &self.値list[self.開始list[番号.添字()]..self.開始list[番号.添字() + 1]]
    }
}
