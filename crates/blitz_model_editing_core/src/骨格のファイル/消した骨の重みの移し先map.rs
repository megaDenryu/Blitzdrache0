//! 消した骨の重みの移し先Map: 骨格のファイルが持つ、消した骨から、その骨の重みを移す先の骨への表。
//! 参照: `_doc/設計/アニメーションの実装の設計.md` の判断8。

use std::collections::BTreeMap;

use blitz_design::{MValueObject, M不変Data};

use crate::骨の識別子;

/// 消した骨の重みの移し先Mapとは、骨格のファイルが持つ、消した骨の識別子から、その骨を消したときに重みを移す先の骨(消した時点の親の骨。根の骨なら無い)への表のことである。
/// 行は消さない(骨の識別子を使い回さないので、表は消した骨の数だけ増える)。キーがモデルの骨格に無いことと、辿ると今ある骨に着くか移し先が無いかで終わることは、モデルの骨格と組にした骨格の読み方が守る。既定(`Default`)は、行の無い表である。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct 消した骨の重みの移し先Map {
    移し先map: BTreeMap<骨の識別子, Option<骨の識別子>>,
}

impl M不変Data for 消した骨の重みの移し先Map {}
impl MValueObject for 消した骨の重みの移し先Map {}

impl 消した骨の重みの移し先Map {
    // 行の列から作る。同じ消した骨の行が2つあれば、後の行を採る。読み込みが使い、キーと移し先がモデルの骨格に合うかは骨格の読み方を作るときに確かめる。
    pub(crate) fn from行list(行list: impl IntoIterator<Item = (骨の識別子, Option<骨の識別子>)>) -> Self {
        Self { 移し先map: 行list.into_iter().collect() }
    }

    /// 消した骨の識別子の順に、消した骨と、重みを移す先の骨(移し先が無ければ `None`)の組を取り出す。
    pub fn iter行(&self) -> impl Iterator<Item = (骨の識別子, Option<骨の識別子>)> + '_ {
        self.移し先map.iter().map(|(消した骨, 移し先)| (*消した骨, *移し先))
    }

    /// 消した骨の重みを移す先。表にある骨なら、移し先(移し先が無ければ `None`)を `Some` に入れて返し、表に無い骨なら `None` を返す。
    pub fn find移し先(&self, 消した骨: 骨の識別子) -> Option<Option<骨の識別子>> {
        self.移し先map.get(&消した骨).copied()
    }

    /// 消した骨の行の数。
    pub fn 行の数(&self) -> usize {
        self.移し先map.len()
    }

    // 骨を消した行を1つ足した表。前提: 消した骨はこの表に無い(消した骨は今ある骨であり、表のキーは今ある骨と重ならない)。
    #[must_use]
    pub(crate) fn with行を足した(&self, 消した骨: 骨の識別子, 移し先: Option<骨の識別子>) -> Self {
        let mut 移し先map = self.移し先map.clone();
        if 移し先map.insert(消した骨, 移し先).is_some() {
            panic!("消した骨{}は今ある骨なので、表にまだ無いはずである(破れたのはバグである)", 消した骨.番号());
        }
        Self { 移し先map }
    }
}
