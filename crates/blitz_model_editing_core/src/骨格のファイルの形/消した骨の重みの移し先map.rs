//! @explain @contract @see 消した骨の重みの移し先Map: 骨格のファイルが持つ、消した骨から、その骨の重みを移す先への表。
//! 骨格の読み方の中でだけ `Arc` で共有して持たれるので、値として複製して渡す `M不変Data` でなく、`M共有される不変Data` を名乗る(設計オントロジー 2.5.3 の共通の法則3)。行を足すときは、表を複製して新しい値を作る。
//! 参照: `_doc/設計/アニメーションの実装の設計.md` の判断8。

use std::collections::BTreeMap;

use blitz_design::M共有される不変Data;

use super::{消した骨の重みの移し先, 消した骨の重みの移し先の行};
use crate::骨の識別子;

/// @proof @contract @coupled 消した骨の重みの移し先Mapとは、骨格のファイルが持つ、消した骨の識別子から、その骨を消したときに重みを移す先(消した時点の親の骨か、根の骨なら移し先が無い)への表のことである。
/// 行は消さない(骨の識別子を使い回さないので、表は消した骨の数だけ増える)。キーがモデルの骨格に無いことと、辿ると今ある骨に着くか移し先が無いかで終わることは、モデルの骨格と組にした骨格の読み方が守る。既定(`Default`)は、行の無い表である。
#[derive(Debug, PartialEq, Default)]
pub struct 消した骨の重みの移し先Map {
    移し先map: BTreeMap<骨の識別子, 消した骨の重みの移し先>,
}

impl M共有される不変Data for 消した骨の重みの移し先Map {}

impl 消した骨の重みの移し先Map {
    // @explain @coupled 行の列から作る。同じ消した骨の行が2つあれば、後の行を採る。読み込み時に使い、キーと移し先がモデルの骨格に合うかは骨格の読み方を作るときに確認する。
    pub(crate) fn from行list(行list: impl IntoIterator<Item = 消した骨の重みの移し先の行>) -> Self {
        Self {
            移し先map: 行list.into_iter().map(|行| (行.消した骨(), 行.移し先())).collect(),
        }
    }

    /// @explain 消した骨の識別子の順に、行を取り出す。
    pub fn iter行(&self) -> impl Iterator<Item = 消した骨の重みの移し先の行> + '_ {
        self.移し先map.iter().map(|(消した骨, 移し先)| 消した骨の重みの移し先の行::from消した骨と移し先(*消した骨, *移し先))
    }

    pub fn find移し先(&self, 消した骨: 骨の識別子) -> Option<消した骨の重みの移し先> {
        self.移し先map.get(&消した骨).copied()
    }

    pub fn 行の数(&self) -> usize {
        self.移し先map.len()
    }

    // @contract 消した骨の移し先の行を1つ足した表。前提: 消した骨はこの表に無い(消した骨は今ある骨であり、表のキーは今ある骨と重ならない)。
    #[must_use]
    pub(crate) fn with行を足した(&self, 行: 消した骨の重みの移し先の行) -> Self {
        let mut 移し先map = self.移し先map.clone();
        if 移し先map.insert(行.消した骨(), 行.移し先()).is_some() {
            panic!("消した骨{}は今ある骨なので、表にまだ無いはずである(前提が破れたのはバグである)", 行.消した骨().番号());
        }
        Self { 移し先map }
    }
}
