//! @explain @see チャンク目録: チャンク座標からアセットIDを参照する対応表であり、同時に世界に存在するチャンクの集合を表す。
//! アセットIDからパスを参照する`カタログ`とは別概念であり、目録が座標を解決した後にカタログがパスを解決する2段の関係にある。
//! 参照: `_doc/設計/チャンクストリーミング.md`「チャンク目録」

use std::collections::BTreeMap;

use super::{チャンク一辺def::チャンク一辺, チャンク目録の登録error::チャンク目録の登録Error};
use crate::{アセットID, チャンク座標};

#[derive(Debug)]
pub struct チャンク目録 {
    チャンク一辺: チャンク一辺,
    登録list: BTreeMap<チャンク座標, アセットID>,
}

impl チャンク目録 {
    pub fn from一辺(チャンク一辺: チャンク一辺) -> Self {
        Self {
            チャンク一辺, 登録list: BTreeMap::new()
        }
    }

    pub fn 一辺(&self) -> チャンク一辺 {
        self.チャンク一辺
    }

    /// @purpose 1つの座標へ2つのアセットを割り当てると、どちらを読むかが登録順に依存するため座標重複を拒否する。
    pub fn try_登録する(&mut self, チャンク: チャンク座標, アセット: アセットID) -> Result<(), チャンク目録の登録Error> {
        if self.登録list.contains_key(&チャンク) {
            return Err(チャンク目録の登録Error::座標重複(チャンク));
        }
        self.登録list.insert(チャンク, アセット);
        Ok(())
    }

    /// @explain @contract 目録に無い座標は世界の端であって異常ではないため`None`を返す。必要集合は世界の外側の座標も含む。
    pub fn アセットを参照する(&self, チャンク: チャンク座標) -> Option<&アセットID> {
        self.登録list.get(&チャンク)
    }

    pub fn 存在するか(&self, チャンク: チャンク座標) -> bool {
        self.登録list.contains_key(&チャンク)
    }

    pub fn 件数(&self) -> usize {
        self.登録list.len()
    }

    /// @explain 永続化と検査のために全登録を、チャンク座標の順序の小さい順に列挙する。
    pub fn iter全登録(&self) -> impl Iterator<Item = (チャンク座標, &アセットID)> {
        self.登録list.iter().map(|(チャンク, アセット)| (*チャンク, アセット))
    }
}
