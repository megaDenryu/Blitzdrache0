//! @contract 宣言の番号の発行元。保存と取り消しのどちらでも、次に発行する番号はすべての宣言より大きい。
use crate::{公開パラメータの宣言, 公開パラメータの識別子};
use std::collections::BTreeMap;

// @proof 公開パラメータの宣言Mapとは、プレハブが持つ宣言を識別子で参照できる表と、次に発行する識別子の組のことである。
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct 公開パラメータの宣言Map {
    宣言map: BTreeMap<公開パラメータの識別子, 公開パラメータの宣言>,
    次の識別子: 公開パラメータの識別子,
}
impl 公開パラメータの宣言Map {
    pub(crate) fn try_from保存した宣言(宣言list: Vec<公開パラメータの宣言>, 次の識別子: 公開パラメータの識別子) -> Result<Self, 公開パラメータの識別子> {
        let mut 宣言map = BTreeMap::new();
        for 宣言 in 宣言list {
            let 識別子 = *宣言.識別子();
            if 識別子 >= 次の識別子 || 宣言map.insert(識別子, 宣言).is_some() {
                return Err(識別子);
            }
        }
        Ok(Self { 宣言map, 次の識別子 })
    }

    pub(crate) fn 宣言map(&self) -> &BTreeMap<公開パラメータの識別子, 公開パラメータの宣言> {
        &self.宣言map
    }
    pub(crate) fn 次の識別子(&self) -> 公開パラメータの識別子 {
        self.次の識別子
    }

    // @explain @contract 確認済みの書き換えを適用し、適用後の宣言Mapと、置き換えられた前の宣言を返す。逆向きの書き換えが戻すのは宣言だけである。
    #[must_use]
    pub(crate) fn apply書き換え(self, 識別子: 公開パラメータの識別子, 宣言: Option<公開パラメータの宣言>) -> (Self, Option<公開パラメータの宣言>) {
        let Self { mut 宣言map, 次の識別子 } = self;
        match 宣言 {
            Some(宣言) => {
                let 前 = 宣言map.insert(識別子, 宣言);
                let 次の識別子 = 次の識別子.max(公開パラメータの識別子::from番号(識別子.番号() + 1));
                (Self { 宣言map, 次の識別子 }, 前)
            }
            None => {
                let 前 = 宣言map.remove(&識別子);
                (Self { 宣言map, 次の識別子 }, 前)
            }
        }
    }
}
impl blitz_design::M不変Data for 公開パラメータの宣言Map {}
impl blitz_design::MValueObject for 公開パラメータの宣言Map {}
