//! 空でないキーList。1つ以上のキーを並べた列であり、区間探しが受け取る。空の列を渡す呼び方を型の上で作れないようにする。
//! 並び順の規則(時刻が昇順で、重複しないこと)は、呼び手が守る不変条件であり、この型は検査しない。

use blitz_design::{MValueObject, M不変Data};

/// 空でないキーListとは、キーを1つ以上並べた列のことである。不変条件は、キーを1つ以上持つことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 空でないキーList<キー> {
    キーlist: Vec<キー>,
}

impl<キー: Clone> M不変Data for 空でないキーList<キー> {}
impl<キー: Clone + PartialEq> MValueObject for 空でないキーList<キー> {}

impl<キー> 空でないキーList<キー> {
    /// キーの列から作る。空なら断る。
    pub fn try_fromキーlist(キーlist: Vec<キー>) -> Result<Self, 空でないキーListの生成Error> {
        if キーlist.is_empty() {
            return Err(空でないキーListの生成Error::空である);
        }
        Ok(Self { キーlist })
    }

    /// 並べた順のキー。1つ以上ある。
    pub fn キーlist(&self) -> &[キー] {
        &self.キーlist
    }

    // 先頭のキーと、残りのキー。区間探しが、空の場合の分岐を持たずに先頭を読むために使う。
    pub(super) fn 先頭と残り(&self) -> (&キー, &[キー]) {
        match self.キーlist.split_first() {
            Some(先頭と残り) => 先頭と残り,
            None => unreachable!("空でないキーListは、生成関数が空の列を断るので、キーを1つ以上持つ"),
        }
    }
}

/// 空でないキーListの生成Errorとは、渡した列が空でないキーListとして使えない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 空でないキーListの生成Error {
    /// 渡した列にキーが1つも無い。
    #[error("キーの列が空である")]
    空である,
}

impl M不変Data for 空でないキーListの生成Error {}
impl MValueObject for 空でないキーListの生成Error {}
