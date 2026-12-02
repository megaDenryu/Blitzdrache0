//! モデルの骨格: 骨の列(深さ優先の先行順)と、次に発行する骨の識別子。値を確認して作る。

use std::collections::{HashMap, HashSet};

use blitz_design::{MEntity, MValueObject, M不変Data};

use super::{モデルの骨格の生成Error, 骨, 骨の識別子};

/// モデルの骨格とは、バインド姿勢の骨の列と、次に発行する骨の識別子の組のことである。モデルのファイルが層の積み重ねと並べて持ち、どの層の計算にも入らない。
/// 骨の列は深さ優先の先行順(親が先、兄弟は骨の識別子の順。足した順と同じ)であり、この順がゲームの形の関節listになる。骨の数は上限(65,536)以下であり、ゲームの形の関節の添字(`u16`)に必ず収まる。
/// 既定(`Default`)は、骨の無いモデルの骨格である。作る手段は、値を確認して作る `try_from骨listと次に発行する骨の識別子` と既定だけである。
#[derive(Debug, Clone, PartialEq)]
pub struct モデルの骨格 {
    骨list: Vec<骨>,
    次に発行する骨の識別子: 骨の識別子,
}

impl M不変Data for モデルの骨格 {}
impl MValueObject for モデルの骨格 {}

impl Default for モデルの骨格 {
    fn default() -> Self {
        Self {
            骨list: Vec::new(),
            次に発行する骨の識別子: 骨の識別子::from番号(0),
        }
    }
}

impl モデルの骨格 {
    /// 骨の数の上限。ゲームの形の関節の添字(`u16`)に収まる数である。
    pub const 骨の数の上限: usize = 65_536;

    // 骨の列と次に発行する骨の識別子を確認して、モデルの骨格を作る。不変条件を破っていれば、最初に見つけた理由を返す。
    pub(crate) fn try_from骨listと次に発行する骨の識別子(骨list: Vec<骨>, 次に発行する骨の識別子: 骨の識別子) -> Result<Self, モデルの骨格の生成Error> {
        if 次に発行する骨の識別子.番号() == u32::MAX {
            return Err(モデルの骨格の生成Error::次に発行する骨の識別子が範囲の外 {
                次に発行する骨: 次に発行する骨の識別子
            });
        }
        if 骨list.len() > Self::骨の数の上限 {
            return Err(モデルの骨格の生成Error::骨の数が上限を超える {
                骨の数: 骨list.len(),
                上限: Self::骨の数の上限,
            });
        }
        check骨の識別子(&骨list, 次に発行する骨の識別子)?;
        check深さ優先の先行順と兄弟の順(&骨list)?;
        Ok(Self { 骨list, 次に発行する骨の識別子 })
    }

    /// 骨の列。深さ優先の先行順(親が先、兄弟は骨の識別子の順。足した順と同じ)である。
    pub fn 骨list(&self) -> &[骨] {
        &self.骨list
    }

    /// 指定した識別子の骨を探す。モデルの骨格に無ければ `None` を返す。
    pub fn find骨(&self, 骨: 骨の識別子) -> Option<&骨> {
        self.骨list.iter().find(|候補| *候補.識別子() == 骨)
    }

    /// 次に発行する骨の識別子。骨を消しても戻らず、使い回さない。
    pub fn 次に発行する骨の識別子(&self) -> 骨の識別子 {
        self.次に発行する骨の識別子
    }

    /// 指定した骨の親にできる骨を、骨の列の順に取り出す。自分と自分の子孫は、親にすると木が輪になるので除く。指定した骨がモデルの骨格に無ければ、何も取り出さない。
    pub fn iter親にできる骨(&self, 骨: 骨の識別子) -> impl Iterator<Item = 骨の識別子> + '_ {
        let mut 除く骨set = HashSet::from([骨]);
        for 候補 in &self.骨list {
            if 候補.親().is_some_and(|親| 除く骨set.contains(&親)) {
                除く骨set.insert(*候補.識別子());
            }
        }
        let 骨がモデルの骨格にあるか = self.find骨(骨).is_some();
        self.骨list.iter().map(|候補| *候補.識別子()).filter(move |識別子| 骨がモデルの骨格にあるか && !除く骨set.contains(識別子))
    }
}

// 骨の識別子が、互いに異なり、次に発行する骨の識別子より小さいことと、親がモデルの骨格にあることを確認する。
fn check骨の識別子(骨list: &[骨], 次に発行する骨の識別子: 骨の識別子) -> Result<(), モデルの骨格の生成Error> {
    let mut 既出の識別子set = HashSet::with_capacity(骨list.len());
    for 骨 in 骨list {
        let 識別子 = *骨.識別子();
        if 識別子 >= 次に発行する骨の識別子 {
            return Err(モデルの骨格の生成Error::骨の識別子が次に発行する識別子以上 {
                骨: 識別子,
                次に発行する骨: 次に発行する骨の識別子,
            });
        }
        if !既出の識別子set.insert(識別子) {
            return Err(モデルの骨格の生成Error::骨の識別子が重なる { 骨: 識別子 });
        }
    }
    match 骨list.iter().find_map(|骨| 骨.親().filter(|親| !既出の識別子set.contains(親)).map(|親| (*骨.識別子(), 親))) {
        Some((骨, 親)) => Err(モデルの骨格の生成Error::親がモデルの骨格に無い { 骨, 親 }),
        None => Ok(()),
    }
}

// 骨の並び順が深さ優先の先行順で、兄弟が骨の識別子の増える順であることを確認する。兄弟の順を確認するのは、並び順がずれた骨格を開くと、関係の無い骨を足したときに並べ直されて、ゲームの形の関節の添字が変わるためである。
// 先行順の確認では、根から今の骨までの祖先の列を持ち、次の骨の親がその列の中にあれば、親より深い祖先を外して続ける。親が列に無ければ、親の部分木はもう閉じているので、先行順でない。
// 前提: 識別子が重ならず、親がモデルの骨格にある(`check骨の識別子` が先に確認する)。
fn check深さ優先の先行順と兄弟の順(骨list: &[骨]) -> Result<(), モデルの骨格の生成Error> {
    let mut 祖先list: Vec<骨の識別子> = Vec::new();
    let mut 親ごとの直前の兄弟map: HashMap<Option<骨の識別子>, 骨の識別子> = HashMap::new();
    for 骨 in 骨list {
        if 親ごとの直前の兄弟map.insert(骨.親(), *骨.識別子()).is_some_and(|直前の兄弟| 直前の兄弟 >= *骨.識別子()) {
            return Err(モデルの骨格の生成Error::兄弟が識別子の順でない { 骨: *骨.識別子() });
        }
        match 骨.親() {
            None => 祖先list.clear(),
            Some(親) => match 祖先list.iter().rposition(|祖先| *祖先 == 親) {
                Some(親の位置) => 祖先list.truncate(親の位置 + 1),
                None => return Err(モデルの骨格の生成Error::深さ優先の先行順でない { 骨: *骨.識別子() }),
            },
        }
        祖先list.push(*骨.識別子());
    }
    Ok(())
}
