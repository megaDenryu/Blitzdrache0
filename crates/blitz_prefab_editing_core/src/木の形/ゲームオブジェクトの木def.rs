//! @explain @contract @see ゲームオブジェクトの木: ゲームオブジェクトの識別子からノードへの表と、次に発行するゲームオブジェクトの識別子。木の読み出しと、確認を通った差し替えを当てる入口を持つ。
//! 不変条件(設計正本の判断4の1・2・4・6): 根(識別子0)が1つだけあり整理用である。根以外のどのノードも親を1つだけ持ち、親の子の列にちょうど1回入っている。親をたどると根へ着く。深さは1024以下、ノードの数は65,536以下である。どの識別子も次に発行する識別子より小さい。作るとき(読み込み)は `try_from先行順のノードlist` が確認し、コマンドは確認で守る。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断2・判断4。

use std::collections::BTreeMap;

use blitz_design::{MValueObject, M不変Data};

use super::木のノード;
use crate::{ゲームオブジェクト, ゲームオブジェクトの識別子};

/// @proof ゲームオブジェクトの木とは、プレハブが持つ根付き木であり、ゲームオブジェクトの識別子からノード(親・兄弟の順の子の列・中身)への表と、次に発行するゲームオブジェクトの識別子の組のことである。根は識別子0の整理用ゲームオブジェクトである。
#[derive(Debug, Clone, PartialEq)]
pub struct ゲームオブジェクトの木 {
    ノードmap: BTreeMap<ゲームオブジェクトの識別子, 木のノード>,
    次に発行する識別子: ゲームオブジェクトの識別子,
}

impl M不変Data for ゲームオブジェクトの木 {}
impl MValueObject for ゲームオブジェクトの木 {}

// @proof ノードの差し替えとは、木のコマンドが木の表の1項目を入れるか、置き換えるか、消すかの1件のことである。
#[derive(Debug, Clone)]
pub(crate) struct ノードの差し替え {
    pub(crate) 識別子: ゲームオブジェクトの識別子,
    pub(crate) ノード: Option<木のノード>, // Some なら入れるか置き換え、None なら消す
}

impl ゲームオブジェクトの木 {
    /// @contract @purpose 根からの深さ(エッジの数)の上限。木をたどる計算を再帰の深さで落とさないためである。
    pub const 深さの上限: usize = 1024;
    /// @contract @purpose ノードの数の上限。ゲームの形の添字に収めるためである。
    pub const ノードの数の上限: usize = 65_536;

    // @explain @contract ノードの表と次に発行する識別子から、検査せずに作る。呼ぶ側(新しいプレハブと、不変条件を確認した読み込み)が不変条件を守る。
    pub(crate) fn fromノードmapと次に発行する識別子(ノードmap: BTreeMap<ゲームオブジェクトの識別子, 木のノード>, 次に発行する識別子: ゲームオブジェクトの識別子) -> Self {
        Self { ノードmap, 次に発行する識別子 }
    }

    pub fn 次に発行する識別子(&self) -> ゲームオブジェクトの識別子 {
        self.次に発行する識別子
    }

    /// @explain ノードの数(根を含む)。
    pub fn ノードの数(&self) -> usize {
        self.ノードmap.len()
    }

    /// @explain 名指したゲームオブジェクトの中身。無ければ None を返す。
    pub fn findゲームオブジェクト(&self, 識別子: ゲームオブジェクトの識別子) -> Option<&ゲームオブジェクト> {
        self.ノードmap.get(&識別子).map(木のノード::ゲームオブジェクト)
    }

    /// @explain 名指したゲームオブジェクトの親。根か、無いゲームオブジェクトなら None を返す。
    pub fn find親(&self, 識別子: ゲームオブジェクトの識別子) -> Option<ゲームオブジェクトの識別子> {
        self.ノードmap.get(&識別子).and_then(木のノード::親)
    }

    /// @explain 名指したゲームオブジェクトの子を兄弟の順に並べた列。無いゲームオブジェクトなら None を返す。
    pub fn find子list(&self, 識別子: ゲームオブジェクトの識別子) -> Option<&[ゲームオブジェクトの識別子]> {
        self.ノードmap.get(&識別子).map(木のノード::子list)
    }

    /// @explain 根から深さ優先の先行順(親が先、兄弟は兄弟の順)に並べた全部のゲームオブジェクトの識別子。木の一覧の行の順である。
    pub fn calc先行順の識別子list(&self) -> Vec<ゲームオブジェクトの識別子> {
        self.calc部分木の識別子list(ゲームオブジェクトの識別子::根)
    }

    /// @explain 名指したゲームオブジェクトの根からの深さ(エッジの数)。無ければ None を返す。
    pub fn calc深さ(&self, 識別子: ゲームオブジェクトの識別子) -> Option<usize> {
        let mut 深さ = 0;
        let mut 今 = self.ノードmap.get(&識別子)?;
        while let Some(親) = 今.親() {
            深さ += 1;
            今 = self.ノードmap.get(&親)?;
        }
        Some(深さ)
    }

    pub(crate) fn findノード(&self, 識別子: ゲームオブジェクトの識別子) -> Option<&木のノード> {
        self.ノードmap.get(&識別子)
    }

    pub(crate) fn iterノード(&self) -> impl Iterator<Item = (ゲームオブジェクトの識別子, &木のノード)> {
        self.ノードmap.iter().map(|(識別子, ノード)| (*識別子, ノード))
    }

    // @explain 名指したゲームオブジェクトを根とする部分木の識別子を、先行順に並べた列。無いゲームオブジェクトなら空の列を返す。
    pub(crate) fn calc部分木の識別子list(&self, 部分木の根: ゲームオブジェクトの識別子) -> Vec<ゲームオブジェクトの識別子> {
        let mut 識別子list = Vec::new();
        let mut スタック = vec![部分木の根];
        while let Some(識別子) = スタック.pop() {
            let Some(ノード) = self.ノードmap.get(&識別子) else {
                continue;
            };
            識別子list.push(識別子);
            スタック.extend(ノード.子list().iter().rev());
        }
        識別子list
    }

    // @explain 名指したゲームオブジェクトを根とする部分木の高さ(部分木の根から一番深い子孫までのエッジの数)。
    pub(crate) fn calc部分木の高さ(&self, 部分木の根: ゲームオブジェクトの識別子) -> usize {
        let mut 高さ = 0;
        let mut スタック = vec![(部分木の根, 0)];
        while let Some((識別子, 深さ)) = スタック.pop() {
            高さ = 高さ.max(深さ);
            if let Some(ノード) = self.ノードmap.get(&識別子) {
                スタック.extend(ノード.子list().iter().map(|子| (*子, 深さ + 1)));
            }
        }
        高さ
    }

    /// @explain @contract @coupled 名指したゲームオブジェクトが、部分木の根を根とする部分木(部分木の根自身を含む)の中にあるか。親の付け替えが閉路を作るか(新しい親が、動かすゲームオブジェクトの部分木の中にあるか)の判定を、コマンドの確認と、画面の木の一覧(コマンドを作る前に断る)が、この1つで行う。親を根へたどって調べるので、深さに比例する時間で答える。木に無いゲームオブジェクトは、部分木の外である。
    pub fn 部分木に含むか(&self, 部分木の根: ゲームオブジェクトの識別子, 識別子: ゲームオブジェクトの識別子) -> bool {
        std::iter::successors(self.findゲームオブジェクト(識別子).map(|_| 識別子), |たどった識別子| self.find親(*たどった識別子)).any(|たどった識別子| たどった識別子 == 部分木の根)
    }

    // @explain @contract 確認を通ったノードの差し替えを当て、逆の差し替えを返す。入れた識別子が次に発行する識別子以上なら、次に発行する識別子をその次へ進める。取り消しで戻しても進めた識別子は戻さない。
    pub(crate) fn apply差し替え(mut self, 差し替えlist: Vec<ノードの差し替え>) -> (Self, Vec<ノードの差し替え>) {
        let mut 逆list = Vec::with_capacity(差し替えlist.len());
        for 差し替え in 差し替えlist.into_iter().rev() {
            let 前のノード = match 差し替え.ノード {
                Some(ノード) => {
                    if let Some(次) = 差し替え.識別子.calc番号を進めた識別子(1) {
                        self.次に発行する識別子 = self.次に発行する識別子.max(次);
                    }
                    self.ノードmap.insert(差し替え.識別子, ノード)
                }
                None => self.ノードmap.remove(&差し替え.識別子),
            };
            逆list.push(ノードの差し替え {
                識別子: 差し替え.識別子, ノード: 前のノード
            });
        }
        (self, 逆list)
    }
}
