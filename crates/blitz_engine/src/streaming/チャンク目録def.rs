//! @explain @see チャンク目録: チャンク座標からチャンク目録の項目(地形と任意の中身のアセットID)を参照する対応表であり、同時に世界に存在するチャンクの集合を表す。
//! アセットIDからパスを参照する`カタログ`とは別概念であり、目録が座標を解決した後にカタログがパスを解決する2段の関係にある。
//! 参照: `_doc/設計/チャンクストリーミング.md`「チャンク目録」

use std::collections::BTreeMap;

use super::{チャンク一辺def::チャンク一辺, チャンク目録の登録error::チャンク目録の登録Error, チャンク目録の項目def::チャンク目録の項目};
use crate::{アセットID, チャンク座標};

#[derive(Debug)]
pub struct チャンク目録 {
    チャンク一辺: チャンク一辺,
    登録map: BTreeMap<チャンク座標, チャンク目録の項目>,
}

impl チャンク目録 {
    pub fn from一辺(チャンク一辺: チャンク一辺) -> Self {
        Self {
            チャンク一辺, 登録map: BTreeMap::new()
        }
    }

    pub fn 一辺(&self) -> チャンク一辺 {
        self.チャンク一辺
    }

    /// @purpose 1つの座標へ2つの項目を割り当てると、どちらを読むかが登録順に依存するため座標重複を拒否する。
    pub fn try_登録する(&mut self, チャンク: チャンク座標, 項目: チャンク目録の項目) -> Result<(), チャンク目録の登録Error> {
        if self.登録map.contains_key(&チャンク) {
            return Err(チャンク目録の登録Error::座標重複(チャンク));
        }
        self.登録map.insert(チャンク, 項目);
        Ok(())
    }

    /// @purpose 中身だけの項目は作れない約束を守るため、地形の項目がある座標にだけ中身のアセットIDを入れ、地形の項目が無い座標は目録を変えずに断る。
    pub fn try_中身を入れる(&mut self, チャンク: チャンク座標, 中身: アセットID) -> Result<(), チャンク目録の登録Error> {
        let 項目 = self.登録map.remove(&チャンク).ok_or(チャンク目録の登録Error::地形の無い座標への中身(チャンク))?;
        self.登録map.insert(チャンク, 項目.with中身(中身));
        Ok(())
    }

    /// @explain @contract 目録に無い座標は世界の端であって異常ではないため`None`を返す。必要集合は世界の外側の座標も含む。
    pub fn 項目を参照する(&self, チャンク: チャンク座標) -> Option<&チャンク目録の項目> {
        self.登録map.get(&チャンク)
    }

    pub fn 存在するか(&self, チャンク: チャンク座標) -> bool {
        self.登録map.contains_key(&チャンク)
    }

    pub fn 件数(&self) -> usize {
        self.登録map.len()
    }

    /// @explain 永続化と検査のために全登録を、チャンク座標の順序の小さい順に列挙する。
    pub fn iter全登録(&self) -> impl Iterator<Item = (チャンク座標, &チャンク目録の項目)> {
        self.登録map.iter().map(|(チャンク, 項目)| (*チャンク, 項目))
    }
}
