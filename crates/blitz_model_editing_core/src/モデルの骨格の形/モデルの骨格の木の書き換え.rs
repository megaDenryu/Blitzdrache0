//! @explain @see @purpose モデルの骨格の木の書き換え: 骨を足す・消す・動かす・親を変えるコマンドが確認を通った後に、骨の木を書き換えた新しいモデルの骨格を作る計算。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): モデルの骨格の値と不変条件は `モデルの骨格def.rs` が持ち、このファイルは、今のモデルの骨格と書き換えの中身(足す骨・消す骨・新しい配置・新しい親)から新しいモデルの骨格を返す計算だけを持つ。モデルの骨格は作った後に変わらない値なので、どのメソッドもモデルの骨格の状態を進めない。モデルの骨格の私有のフィールドを読まず、不変条件を確認して作るメソッドを通す。
//! 骨の並び順は、深さ優先の先行順で、兄弟は足した順である。骨の識別子は乱数なので、兄弟の順を識別子から導けない。そのため、足した骨と親を変えた骨は、新しい親の部分木の最後(新しい親の最後の子)へ置き、ほかの骨の順を変えない。ある骨の部分木は、先行順の列の中で続けて並ぶ。

use std::collections::HashSet;

use blitz_design::MEntity;

use super::{モデルの骨格, 骨, 骨の識別子, 骨の配置};

impl モデルの骨格 {
    // @explain @contract 骨を足した骨格。足した骨は親の最後の子になる(根の骨なら列の最後)。前提: 骨の識別子が骨格に無く、親が骨格にあり、骨の数が上限に達しない(骨を足すコマンドの確認処理で保証する)。
    #[must_use]
    pub(crate) fn with骨を足した(&self, 足す骨: 骨) -> Self {
        let mut 骨list = self.骨list().to_vec();
        let 入れる位置 = find親の最後の子の次の位置(&骨list, 足す骨.親());
        骨list.insert(入れる位置, 足す骨);
        Self::from不変条件を保つ骨list(骨list)
    }

    // @explain @contract 骨を消した骨格。消した骨の子は、消した骨の親へつなぎ直し、消した骨のあった位置に並べたままにする(消した骨が根なら、子は根になる)。前提: 消す骨は骨格にある骨である。
    #[must_use]
    pub(crate) fn with骨を消した(&self, 消す骨: &骨) -> Self {
        let 消す識別子 = *消す骨.識別子();
        let 骨list = self
            .骨list()
            .iter()
            .filter(|骨| *骨.識別子() != 消す識別子)
            .map(|骨| if 骨.親() == Some(消す識別子) { 骨.with親を置き換えた(消す骨.親()) } else { 骨.clone() })
            .collect();
        Self::from不変条件を保つ骨list(骨list)
    }

    // @explain @contract 骨1本の配置を置き換えた骨格。子の骨は動かさず、並び順も変えない。前提: 骨は骨格にある。
    #[must_use]
    pub(crate) fn with骨の配置を置き換えた(&self, 動かす骨: 骨の識別子, 配置: 骨の配置) -> Self {
        let 骨list = self.骨list().iter().map(|骨| if *骨.識別子() == 動かす骨 { 骨.with配置を置き換えた(配置) } else { 骨.clone() }).collect();
        Self::from不変条件を保つ骨list(骨list)
    }

    // @explain @contract 骨の親を変えた骨格。骨の部分木を今の位置から外し、新しい親の最後の子として置く。親が今と同じなら、並び順を変えない。前提: 骨と新しい親が骨格にあり、新しい親が骨自身か子孫でない(骨の親を変えるコマンドの確認処理で保証する)。
    #[must_use]
    pub(crate) fn with骨の親を変えた(&self, 親を変える骨: 骨の識別子, 親: Option<骨の識別子>) -> Self {
        let mut 骨list = self.骨list().to_vec();
        let Some(位置) = 骨list.iter().position(|骨| *骨.識別子() == 親を変える骨) else {
            panic!("親を変える骨{}は骨格にあるはずである(破れたのはバグである)", 親を変える骨.番号());
        };
        if 骨list[位置].親() == 親 {
            return self.clone();
        }
        let 終わり = find部分木の終わり(&骨list, 位置);
        let mut 部分木list: Vec<骨> = 骨list.drain(位置..終わり).collect();
        部分木list[0] = 部分木list[0].with親を置き換えた(親);
        let 入れる位置 = find親の最後の子の次の位置(&骨list, 親);
        let 後ろの骨list = 骨list.split_off(入れる位置);
        骨list.extend(部分木list);
        骨list.extend(後ろの骨list);
        Self::from不変条件を保つ骨list(骨list)
    }

    // @contract 確認を通った書き換えの結果の骨の列から骨格を作る。前提: 骨の列は骨格の不変条件を保つ。破れていればプログラムの誤りとして panic する。
    fn from不変条件を保つ骨list(骨list: Vec<骨>) -> Self {
        match Self::try_from骨list(骨list) {
            Ok(骨格) => 骨格,
            Err(理由) => panic!("確認を通った骨格の書き換えは骨格の不変条件を保つはずである(破れたのはバグである): {理由}"),
        }
    }
}

// @explain @contract 骨を親の最後の子として入れる位置。親の部分木の終わりであり、根の骨(親が無い)なら列の終わりである。前提: 親は列の中にある。
fn find親の最後の子の次の位置(骨list: &[骨], 親: Option<骨の識別子>) -> usize {
    let Some(親) = 親 else {
        return 骨list.len();
    };
    match 骨list.iter().position(|骨| *骨.識別子() == 親) {
        Some(親の位置) => find部分木の終わり(骨list, 親の位置),
        None => panic!("親{}は骨格にあるはずである(破れたのはバグである)", 親.番号()),
    }
}

// @explain 根の位置の骨の部分木が終わる位置(部分木の最後の骨の次)。先行順の列では、部分木の骨は根の位置から続けて並び、親が部分木の中にある骨が続くあいだが部分木である。
fn find部分木の終わり(骨list: &[骨], 根の位置: usize) -> usize {
    let mut 部分木の骨set = HashSet::from([*骨list[根の位置].識別子()]);
    let mut 終わり = 根の位置 + 1;
    while let Some(骨) = 骨list.get(終わり) {
        if !骨.親().is_some_and(|親| 部分木の骨set.contains(&親)) {
            break;
        }
        部分木の骨set.insert(*骨.識別子());
        終わり += 1;
    }
    終わり
}
