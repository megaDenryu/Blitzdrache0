//! 宣言の番号の発行元。保存と取り消しのどちらでも、次に発行する番号はすべての宣言より大きい。
use crate::{公開パラメータの宣言, 公開パラメータの識別子};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct 公開パラメータの宣言の集まり {
    宣言map: BTreeMap<公開パラメータの識別子, 公開パラメータの宣言>,
    次の識別子: 公開パラメータの識別子,
}
impl 公開パラメータの宣言の集まり {
    pub(crate) fn try_from保存した宣言(宣言list: Vec<公開パラメータの宣言>, 次の識別子: 公開パラメータの識別子) -> Result<Self, 公開パラメータの識別子> {
        let mut 宣言map = BTreeMap::new();
        for 宣言 in 宣言list {
            let 識別子 = 宣言.識別子;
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

    // 確認済みの書き換えを当てる。逆向きの書き換えが戻すのは宣言だけである。
    pub(crate) fn apply書き換え(&mut self, 識別子: 公開パラメータの識別子, 宣言: Option<公開パラメータの宣言>) -> Option<公開パラメータの宣言> {
        match 宣言 {
            Some(宣言) => {
                self.次の識別子 = self.次の識別子.max(公開パラメータの識別子::from番号(識別子.番号() + 1));
                self.宣言map.insert(識別子, 宣言)
            }
            None => self.宣言map.remove(&識別子),
        }
    }
}
impl blitz_design::M不変Data for 公開パラメータの宣言の集まり {}
impl blitz_design::MValueObject for 公開パラメータの宣言の集まり {}
