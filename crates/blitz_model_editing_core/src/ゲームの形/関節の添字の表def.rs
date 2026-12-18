//! @explain 関節の添字の表: ゲームの形のスキンを作るときに、骨の識別子から関節の添字(関節listの中の位置)を調べる表。

use blitz_design::{MValueObject, M不変Data};

use crate::{モデルの骨格, 骨の識別子};

/// @explain 関節の添字の表とは、関節listの骨ごとの、骨の識別子と関節の添字(u16)の組を、骨の識別子の順に並べた列のことである。ゲームの形のスキンを作るあいだだけ使う。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 関節の添字の表 {
    組list: Vec<(骨の識別子, u16)>, // 骨の識別子の順。二分探索で調べる
}

impl M不変Data for 関節の添字の表 {}
impl MValueObject for 関節の添字の表 {}

impl 関節の添字の表 {
    // @explain @contract 関節list(モデルの骨格の骨の列の順)から作る。関節の添字は関節listの中の位置であり、骨の数の上限があるので u16 に収まる。
    pub(super) fn from関節list(関節list: &[骨の識別子]) -> Self {
        let mut 組list: Vec<(骨の識別子, u16)> = 関節list
            .iter()
            .enumerate()
            .map(|(添字, 骨)| match u16::try_from(添字) {
                Ok(添字) => (*骨, 添字),
                Err(_) => panic!("骨格の骨の数は上限 {} 以下なので、関節の添字は u16 に収まるはずである(破れたのはバグである): {添字}", モデルの骨格::骨の数の上限),
            })
            .collect();
        組list.sort_unstable_by_key(|(骨, _)| *骨);
        Self { 組list }
    }

    // @explain 骨の関節の添字。関節listに無い骨なら None である。
    pub(super) fn 関節の添字(&self, 骨: 骨の識別子) -> Option<u16> {
        let 位置 = self.組list.binary_search_by_key(&骨, |(識別子, _)| *識別子).ok()?;
        self.組list.get(位置).map(|(_, 添字)| *添字)
    }
}
