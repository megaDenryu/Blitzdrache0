//! @explain @contract @see チャンネル: アニメーションクリップの中の、動かす対象1つのキーフレームの列。時刻の順に並び、時刻が全部違い、キーフレームを1つ以上持つ。
//! キーフレームを持たないチャンネルは作れない。最後のキーフレームを消すとチャンネルごと消える。キーフレームを持たないチャンネルを残すと、「チャンネルを持たない骨は回さない」とチャンネルの有無が食い違うためである。
//! 参照: `_doc/設計/アニメーションの実装の設計.md` の判断4、`_doc/設計/アニメーションクリップのコアの実装の設計.md` の判断B8。

use std::collections::BTreeSet;

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{クォータニオン, 骨の局所};

use super::{アニメーションクリップの中の時刻, キーフレーム, キーフレームの移動Error, キーフレームの補間Kind, チャンネルの生成Error};

/// @explain @contract チャンネルとは、アニメーションクリップの中の、動かす対象1つ(今は1本の骨の回転)のキーフレームの列のことである。不変条件は、時刻の順に並び、時刻が全部違い、キーフレームを1つ以上持つことである。
#[derive(Debug, Clone, PartialEq)]
pub struct チャンネル {
    キーフレームlist: Vec<キーフレーム>,
}

impl M不変Data for チャンネル {}
impl MValueObject for チャンネル {}

impl チャンネル {
    /// @explain @contract キーフレームの列から作る。時刻の順に並べ直し、列が空か、同じ時刻のキーフレームが2つ以上あれば断る。
    pub fn try_fromキーフレームlist(mut キーフレームlist: Vec<キーフレーム>) -> Result<Self, チャンネルの生成Error> {
        キーフレームlist.sort_by_key(キーフレーム::時刻);
        if キーフレームlist.is_empty() {
            return Err(チャンネルの生成Error::キーフレームが無い);
        }
        if let Some(時刻) = find重なる時刻(&キーフレームlist) {
            return Err(チャンネルの生成Error::時刻が重なる { 時刻 });
        }
        Ok(Self { キーフレームlist })
    }

    /// @explain 時刻の順のキーフレームの列。どのチャンネルも1つ以上持つ。
    pub fn キーフレームlist(&self) -> &[キーフレーム] {
        &self.キーフレームlist
    }

    pub fn find時刻のキーフレーム(&self, 時刻: アニメーションクリップの中の時刻) -> Option<&キーフレーム> {
        self.キーフレームlist.binary_search_by_key(&時刻, キーフレーム::時刻).ok().map(|添字| &self.キーフレームlist[添字])
    }

    // @explain キーフレームを1つだけ持つチャンネル。キーフレームを置いた先にチャンネルが無いときに作る。
    pub(crate) fn fromキーフレーム(キーフレーム: キーフレーム) -> Self {
        Self {
            キーフレームlist: vec![キーフレーム]
        }
    }

    // @explain 時刻に回転を置いたチャンネル。同じ時刻のキーフレームがあれば回転だけを置き換えて補間Kindを残し、無ければ既定の補間Kindのキーフレームを足す。
    #[must_use]
    pub(crate) fn with回転を置いた(mut self, 時刻: アニメーションクリップの中の時刻, 回転: クォータニオン<骨の局所, 骨の局所>) -> Self {
        match self.キーフレームlist.binary_search_by_key(&時刻, キーフレーム::時刻) {
            Ok(添字) => self.キーフレームlist[添字] = self.キーフレームlist[添字].with回転(回転),
            Err(添字) => self.キーフレームlist.insert(添字, キーフレーム::from時刻と回転と補間kind(時刻, 回転, キーフレームの補間Kind::default())),
        }
        self
    }

    // @explain @contract 名指した時刻のキーフレームを消したチャンネル。キーフレームが残らなければ `None` を返す。名指した時刻にキーフレームが無ければ、そのままのチャンネルを返す。
    pub(crate) fn withキーフレームを消した(mut self, 時刻set: &BTreeSet<アニメーションクリップの中の時刻>) -> Option<Self> {
        self.キーフレームlist.retain(|キーフレーム| !時刻set.contains(&キーフレーム.時刻()));
        (!self.キーフレームlist.is_empty()).then_some(self)
    }

    // @explain 名指した時刻のキーフレームの補間Kindを置き換えたチャンネル。
    #[must_use]
    pub(crate) fn with補間kindを変えた(mut self, 時刻set: &BTreeSet<アニメーションクリップの中の時刻>, 補間kind: キーフレームの補間Kind) -> Self {
        for キーフレーム in self.キーフレームlist.iter_mut().filter(|キーフレーム| 時刻set.contains(&キーフレーム.時刻())) {
            *キーフレーム = キーフレーム.with補間kind(補間kind);
        }
        self
    }

    // @explain @contract 名指した時刻のキーフレームを、同じ時間差だけ動かしたチャンネル。動かした先が、ほかのキーフレームの時刻と重なれば断る(上書きしてキーフレームを黙って失わないため)。
    // 動かしてもキーフレームの数は変わらないので、列は空にならない。
    pub(crate) fn try_withキーフレームを動かした(
        mut self, 時刻set: &BTreeSet<アニメーションクリップの中の時刻>, 時間差: アニメーションクリップの中の時刻
    ) -> Result<Self, キーフレームの移動Error> {
        for キーフレーム in self.キーフレームlist.iter_mut().filter(|キーフレーム| 時刻set.contains(&キーフレーム.時刻())) {
            *キーフレーム = キーフレーム.with時刻(キーフレーム.時刻().calc時間差を足した時刻(時間差));
        }
        self.キーフレームlist.sort_by_key(キーフレーム::時刻);
        match find重なる時刻(&self.キーフレームlist) {
            Some(時刻) => Err(キーフレームの移動Error::動かした先が重なる { 時刻 }),
            None => Ok(self),
        }
    }
}

// @explain 時刻の順に並べた列の中で、同じ時刻を持つ最初の隣り合う組の時刻を探す。
fn find重なる時刻(キーフレームlist: &[キーフレーム]) -> Option<アニメーションクリップの中の時刻> {
    キーフレームlist.windows(2).find(|組| 組[0].時刻() == 組[1].時刻()).map(|組| 組[0].時刻())
}
