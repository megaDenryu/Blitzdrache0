//! @explain @see 材質Mapの保存の形。材質を識別子の順に並べた列と、次に発行する材質の識別子を持つ。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断4。

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::材質の値の確認Error;
use super::材質素データdef::材質素データ;
use crate::{材質Map, 材質の識別子};

#[derive(Serialize, Deserialize)]
pub(super) struct 材質Map素データ {
    材質list: Vec<材質素データ>,
    次に発行する識別子: u32,
}

impl 材質Map素データ {
    pub(super) fn from材質map(材質map: &材質Map) -> Self {
        Self {
            材質list: 材質map.iter材質().map(|(識別子, 材質)| 材質素データ::from材質(識別子, 材質)).collect(),
            次に発行する識別子: 材質map.次に発行する識別子().番号(),
        }
    }

    // @explain @contract 識別子が重ならず、どれも次に発行する識別子より小さいことを確認して、材質Mapを作る。
    pub(super) fn try_into材質map(self) -> Result<材質Map, 材質の値の確認Error> {
        let 次に発行する識別子 = 材質の識別子::from番号(self.次に発行する識別子);
        let mut 材質map = BTreeMap::new();
        for 材質 in self.材質list {
            let (識別子, 材質) = 材質.try_into材質()?;
            if 識別子 >= 次に発行する識別子 {
                return Err(材質の値の確認Error::識別子が次に発行する識別子以上 {
                    材質: 識別子.番号(),
                    次に発行する識別子: 次に発行する識別子.番号(),
                });
            }
            if 材質map.insert(識別子, 材質).is_some() {
                return Err(材質の値の確認Error::識別子が重なる { 材質: 識別子.番号() });
            }
        }
        Ok(材質Map::from材質mapと次に発行する識別子(材質map, 次に発行する識別子))
    }
}
