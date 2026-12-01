//! モデルの骨格の木の書き換え: 骨を足す・消す・動かす・親を変えるコマンドが確認を通った後に、骨の木を書き換えた新しいモデルの骨格を作る計算。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): モデルの骨格の値と不変条件は `モデルの骨格def.rs` が持ち、このファイルは、今のモデルの骨格と書き換えの中身(足す骨・消す骨・新しい配置・新しい親)から新しいモデルの骨格を返す計算だけを持つ。モデルの骨格は作った後に変わらない値なので、どのメソッドもモデルの骨格の状態を進めない。モデルの骨格の私有のフィールドを読まず、不変条件を確認して作るメソッドを通す。
//! 骨の並び順は、深さ優先の先行順で、兄弟は足した順である。骨の識別子は足した順に発行し使い回さないので、兄弟を識別子の順に並べると足した順になり、並び順は親の関係だけから一意に決まる。

use std::collections::BTreeMap;

use blitz_design::MEntity;

use super::{モデルの骨格, 骨, 骨の識別子, 骨の配置};

impl モデルの骨格 {
    // 骨を足した骨格。足した骨は親の最後の子になる。前提: 骨の識別子が次に発行する骨の識別子であり、親が骨格にあり、骨の数と次の識別子が上限に達しない(骨を足すコマンドの確認処理で保証する)。
    #[must_use]
    pub(crate) fn with骨を足した(&self, 足す骨: 骨) -> Self {
        let 次に発行する骨の識別子 = 足す骨.識別子().calc次の識別子();
        let mut 骨list = self.骨list().to_vec();
        骨list.push(足す骨);
        Self::from不変条件を保つ骨list(calc深さ優先の先行順に並べた骨list(骨list), 次に発行する骨の識別子)
    }

    // 骨を消した骨格。消した骨の子は、消した骨の親へつなぎ直す(消した骨が根なら、子は根になる)。次に発行する骨の識別子は戻さない。前提: 消す骨は骨格にある骨である。
    #[must_use]
    pub(crate) fn with骨を消した(&self, 消す骨: &骨) -> Self {
        let 消す識別子 = *消す骨.識別子();
        let 骨list = self
            .骨list()
            .iter()
            .filter(|骨| *骨.識別子() != 消す識別子)
            .map(|骨| if 骨.親() == Some(消す識別子) { 骨.with親を置き換えた(消す骨.親()) } else { 骨.clone() })
            .collect();
        Self::from不変条件を保つ骨list(calc深さ優先の先行順に並べた骨list(骨list), self.次に発行する骨の識別子())
    }

    // 骨1本の配置を置き換えた骨格。子の骨は動かさず、並び順も変えない。前提: 骨は骨格にある。
    #[must_use]
    pub(crate) fn with骨の配置を置き換えた(&self, 動かす骨: 骨の識別子, 配置: 骨の配置) -> Self {
        let 骨list = self.骨list().iter().map(|骨| if *骨.識別子() == 動かす骨 { 骨.with配置を置き換えた(配置) } else { 骨.clone() }).collect();
        Self::from不変条件を保つ骨list(骨list, self.次に発行する骨の識別子())
    }

    // 骨の親を変えて、深さ優先の先行順に並べ直した骨格。骨の子孫は骨と一緒に移る。前提: 骨と新しい親が骨格にあり、新しい親が骨自身か子孫でない(骨の親を変えるコマンドの確認処理で保証する)。
    #[must_use]
    pub(crate) fn with骨の親を変えた(&self, 親を変える骨: 骨の識別子, 親: Option<骨の識別子>) -> Self {
        let 骨list = self.骨list().iter().map(|骨| if *骨.識別子() == 親を変える骨 { 骨.with親を置き換えた(親) } else { 骨.clone() }).collect();
        Self::from不変条件を保つ骨list(calc深さ優先の先行順に並べた骨list(骨list), self.次に発行する骨の識別子())
    }

    // 確認を通った書き換えの結果の骨の列から骨格を作る。前提: 骨の列は骨格の不変条件を保つ。破れていればプログラムの誤りとして panic する。
    fn from不変条件を保つ骨list(骨list: Vec<骨>, 次に発行する骨の識別子: 骨の識別子) -> Self {
        match Self::try_from骨listと次に発行する骨の識別子(骨list, 次に発行する骨の識別子) {
            Ok(骨格) => 骨格,
            Err(理由) => panic!("確認を通った骨格の書き換えは骨格の不変条件を保つはずである(破れたのはバグである): {理由}"),
        }
    }
}

// 骨の列を、深さ優先の先行順(親が先、兄弟は骨の識別子の順)に並べ直す。前提: 親はどれも列の中にあり、親をたどると根に着く(輪にならない)。
fn calc深さ優先の先行順に並べた骨list(骨list: Vec<骨>) -> Vec<骨> {
    let mut 残りの骨map: BTreeMap<骨の識別子, 骨> = 骨list.into_iter().map(|骨| (*骨.識別子(), 骨)).collect();
    let mut 親ごとの子map: BTreeMap<Option<骨の識別子>, Vec<骨の識別子>> = BTreeMap::new();
    for 骨 in 残りの骨map.values() {
        親ごとの子map.entry(骨.親()).or_default().push(*骨.識別子());
    }
    let mut 並べた骨list = Vec::with_capacity(残りの骨map.len());
    let mut これから置く骨list: Vec<骨の識別子> = 親ごとの子map.get(&None).map_or_else(Vec::new, |根の骨list| 根の骨list.iter().rev().copied().collect());
    while let Some(置く骨) = これから置く骨list.pop() {
        if let Some(子list) = 親ごとの子map.get(&Some(置く骨)) {
            これから置く骨list.extend(子list.iter().rev().copied());
        }
        if let Some(骨) = 残りの骨map.remove(&置く骨) {
            並べた骨list.push(骨);
        }
    }
    assert!(残りの骨map.is_empty(), "親をたどると根に着かない骨が残った。確認を通った骨格の書き換えは木を保つはずである(破れたのはバグである)");
    並べた骨list
}
