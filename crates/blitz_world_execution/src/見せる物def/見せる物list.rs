//! @explain @contract ゲームが答えた順を保ち、名前が重ならない見せる物の一覧。

use std::collections::BTreeSet;

use super::{見せる物, 見せる物Listの生成Error, 見せる物の名前};
use crate::見せる欄def::{見せる欄, 見せる欄の書き換えの可否Kind};
use crate::見せる欄への書き込みcommand::{見せる欄への書き込みCommand, 見せる欄への書き込みError};

/// @contract 名前が重ならない見せる物の一覧。ゲームが1回に答える。空でもよい。
#[derive(Debug, Clone, PartialEq)]
pub struct 見せる物List {
    物list: Vec<見せる物>,
}

impl blitz_design::M不変Data for 見せる物List {}
impl blitz_design::M観測結果 for 見せる物List {}

impl 見せる物List {
    pub fn empty() -> Self {
        Self { 物list: Vec::new() }
    }

    /// @contract 物の名前の重複を断り、入力の順序を保つ一覧を作る。
    pub fn try_from物list(物list: Vec<見せる物>) -> Result<Self, 見せる物Listの生成Error> {
        let mut 名前set = BTreeSet::new();
        for 物 in &物list {
            if !名前set.insert(物.名前()) {
                return Err(見せる物Listの生成Error::物の名前の重複 { 物の名前: 物.名前().clone() });
            }
        }
        Ok(Self { 物list })
    }

    /// @explain ゲームが答えた順に見せる物を貸す。
    pub fn 物list(&self) -> &[見せる物] {
        &self.物list
    }

    pub fn find物(&self, 物の名前: &見せる物の名前) -> Option<&見せる物> {
        self.物list.iter().find(|物| 物.名前() == 物の名前)
    }

    /// @explain ゲームが最初に答えた見せる物を貸す。一覧が空なら `None` を返す。
    pub fn 先頭の物(&self) -> Option<&見せる物> {
        self.物list.first()
    }

    /// @explain @contract 命令が指す物・欄が一覧にあり、欄が書き換えられ、命令の値が欄の値と同じ種類であることを確認し、書き込み先の欄を貸す。
    /// 確認する順は、物・欄・書き換えの可否・値の種類である。値の範囲はゲームだけが知るため、ここでは確認しない。
    pub fn try_find書き込み先の欄(&self, 命令: &見せる欄への書き込みCommand) -> Result<&見せる欄, 見せる欄への書き込みError> {
        let 物 = self.find物(命令.指し先().物の名前()).ok_or_else(|| 命令.to物が無いerror())?;
        let 欄 = 物.find欄(命令.指し先().欄の名前()).ok_or_else(|| 命令.to欄が無いerror())?;
        match 欄.書き換えの可否() {
            見せる欄の書き換えの可否Kind::書き換えられる => {}
            見せる欄の書き換えの可否Kind::読むだけ => return Err(命令.to書き換えられない欄error()),
        }
        if !欄.値().同じ種類か(命令.値()) {
            return Err(命令.to値の種類が欄と合わないerror());
        }
        Ok(欄)
    }
}
