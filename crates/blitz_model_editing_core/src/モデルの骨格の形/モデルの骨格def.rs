//! @explain モデルの骨格: 骨の列(深さ優先の先行順で、兄弟は足した順)。値を確認して作る。

use std::collections::{HashMap, HashSet};

use blitz_design::{MEntity, MValueObject, M不変Data};
use blitz_math::{クォータニオン, ローカル, 骨の局所};

use super::試しの姿勢の計算::calcバインドの変換の逆;
use super::{モデルの骨格の生成Error, 関節のバインド時のローカル, 関節のバインド時のローカルと逆バインド行列, 関節の添字, 骨, 骨の識別子};

/// @explain @contract @coupled モデルの骨格とは、バインド姿勢の骨の列のことである。骨格のファイルが持ち、どの層の計算にも入らない。
/// 骨の列は深さ優先の先行順(親が先で、ある骨の子孫が続けて並ぶ)であり、兄弟は足した順に並ぶ。この順がゲームの形の関節listになる。骨の数は上限(65,536)以下であり、ゲームの形の関節の添字(`u16`)に必ず収まる。
/// 既定(`Default`)は、骨の無いモデルの骨格である。作る手段は、値を確認して作る `try_from骨list` と既定だけである。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct モデルの骨格 {
    骨list: Vec<骨>,
}

impl M不変Data for モデルの骨格 {}
impl MValueObject for モデルの骨格 {}

impl モデルの骨格 {
    /// @contract 骨の数の上限。ゲームの形の関節の添字(`u16`)に収まる数である。
    pub const 骨の数の上限: usize = 65_536;

    // @explain @contract 骨の列を確認して、モデルの骨格を作る。不変条件を破っていれば、最初に見つけた理由を返す。兄弟の順は、列の順をそのまま足した順として受け取る。
    pub(crate) fn try_from骨list(骨list: Vec<骨>) -> Result<Self, モデルの骨格の生成Error> {
        if 骨list.len() > Self::骨の数の上限 {
            return Err(モデルの骨格の生成Error::骨の数が上限を超える {
                骨の数: 骨list.len(),
                上限: Self::骨の数の上限,
            });
        }
        check骨の識別子と親(&骨list)?;
        check深さ優先の先行順(&骨list)?;
        Ok(Self { 骨list })
    }

    /// @contract 骨の列。深さ優先の先行順で、兄弟は足した順である。
    pub fn 骨list(&self) -> &[骨] {
        &self.骨list
    }

    /// @explain @coupled 関節の列(骨の列の順の骨の識別子)を順に取り出す。関節の添字は、この列の中の位置である。ゲームの形のスキンの関節list・プレハブの書き出しの骨格への参照の関節の列・骨格のファイルのベイクの関節の順は、どれもこの列である。
    pub fn iter関節(&self) -> impl ExactSizeIterator<Item = 骨の識別子> + '_ {
        self.iter関節の順の骨().map(|骨| *骨.識別子())
    }

    /// @coupled @explain 関節の列の順に、関節ごとのバインド時のローカル(親の空間での位置と回転)と逆バインド行列(自分のバインドの変換の逆)を計算する。式は試しの姿勢の計算と同じであり、子の関節のバインド時のローカルは「親のバインドの変換の逆 × 自分のバインドの変換」である。
    pub fn calc関節ごとのバインド時のローカルと逆バインド行列list(&self) -> Vec<関節のバインド時のローカルと逆バインド行列> {
        let mut 関節list: Vec<関節のバインド時のローカルと逆バインド行列> = Vec::with_capacity(self.骨list.len());
        let mut 関節の添字map: HashMap<骨の識別子, (関節の添字, クォータニオン<骨の局所, ローカル>)> = HashMap::with_capacity(self.骨list.len());
        for (位置, 骨) in self.iter関節の順の骨().enumerate() {
            let 配置 = 骨.配置();
            let バインドの回転 = 配置.calcバインドの回転();
            let バインド時のローカル = match 骨.親() {
                None => 関節のバインド時のローカル::根 {
                    位置: 配置.根(), 回転: バインドの回転
                },
                Some(親) => {
                    let Some((親の関節の添字, 親のバインドの回転)) = 関節の添字map.get(&親).copied() else {
                        unreachable!("骨の列は親が先の深さ優先の先行順なので、親の関節は子より先に計算してある");
                    };
                    let 親の関節: &関節のバインド時のローカルと逆バインド行列 = &関節list[親の関節の添字.位置()];
                    関節のバインド時のローカル::子 {
                        親の関節の添字,
                        位置: 親の関節.逆バインド行列().適用する(配置.根()),
                        回転: バインドの回転.合成する(&親のバインドの回転.逆回転()),
                    }
                }
            };
            関節の添字map.insert(*骨.識別子(), (関節の添字::from位置(位置), バインドの回転));
            関節list.push(関節のバインド時のローカルと逆バインド行列::from骨とバインド時のローカルと逆バインド行列(
                *骨.識別子(),
                バインド時のローカル,
                calcバインドの変換の逆(配置.根(), バインドの回転),
            ));
        }
        関節list
    }

    // @contract @explain 関節の順に並べた骨。関節の順(骨の列の順)を決めるのは、この1か所だけである。
    fn iter関節の順の骨(&self) -> std::slice::Iter<'_, 骨> {
        self.骨list.iter()
    }

    pub fn find骨(&self, 骨: 骨の識別子) -> Option<&骨> {
        self.骨list.iter().find(|候補| *候補.識別子() == 骨)
    }

    /// @explain @purpose 指定した骨の親にできる骨を、骨の列の順に取り出す。自分と自分の子孫は、親にすると木が輪になるので除く。指定した骨がモデルの骨格に無ければ、何も取り出さない。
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

// @explain @contract 骨の識別子が互いに異なることと、親がモデルの骨格にあることを確認する。
fn check骨の識別子と親(骨list: &[骨]) -> Result<(), モデルの骨格の生成Error> {
    let mut 既出の識別子set = HashSet::with_capacity(骨list.len());
    for 骨 in 骨list {
        if !既出の識別子set.insert(*骨.識別子()) {
            return Err(モデルの骨格の生成Error::骨の識別子が重なる { 骨: *骨.識別子() });
        }
    }
    match 骨list.iter().find_map(|骨| 骨.親().filter(|親| !既出の識別子set.contains(親)).map(|親| (*骨.識別子(), 親))) {
        Some((骨, 親)) => Err(モデルの骨格の生成Error::親がモデルの骨格に無い { 骨, 親 }),
        None => Ok(()),
    }
}

// @explain @contract 骨の並び順が深さ優先の先行順であることを確認する。根から今の骨までの祖先の列を持ち、次の骨の親がその列の中にあれば、親より深い祖先を外して続ける。親が列に無ければ、親の部分木はもう閉じているので、先行順でない。
// 兄弟の順は確認しない。兄弟の順は足した順であり、骨の識別子の大小とは関係が無いためである。
// 前提: 識別子が重ならず、親がモデルの骨格にある(`check骨の識別子と親` が先に確認する)。
fn check深さ優先の先行順(骨list: &[骨]) -> Result<(), モデルの骨格の生成Error> {
    let mut 祖先list: Vec<骨の識別子> = Vec::new();
    for 骨 in 骨list {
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
