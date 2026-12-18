//! @explain @contract @purpose チャンクの建物の一覧: 1つのチャンクに置いた建物の配置を、置いた順に並べた値。1つのチャンクの中で識別子は重複しない(世界の中の重複は `世界の建物` が確認する)。
//! 削除の取り消しは、消した配置を元の添字へ戻す。配置listの順は保存の形へ書く順であり、選択の当たり判定が同じ距離の建物を選ぶ順でもあるためである。

use blitz_design::{MValueObject, M不変Data};

use crate::{建物の確認Error, 建物の識別子, 建物の配置};

/// @explain チャンクの建物の一覧とは、1つのチャンクに置いた建物の配置の、識別子が重複しない集まりのことである。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct チャンクの建物List(Vec<建物の配置>);

impl M不変Data for チャンクの建物List {}
impl MValueObject for チャンクの建物List {}

impl チャンクの建物List {
    /// @explain 配置listの識別子が重複しないことを検査して作る。保存の形から読むときに使う。
    pub fn try_from配置list(配置list: Vec<建物の配置>) -> Result<Self, 建物の確認Error> {
        let 重複がある = 配置list.iter().enumerate().any(|(添字, 配置)| 配置list[..添字].iter().any(|前| 前.識別子() == 配置.識別子()));
        if 重複がある {
            return Err(建物の確認Error::同じ識別子の建物がすでにある);
        }
        Ok(Self(配置list))
    }

    /// @explain 置いた順の配置list。
    pub fn 配置list(&self) -> &[建物の配置] {
        &self.0
    }

    pub fn 識別子の配置(&self, 識別子: &建物の識別子) -> Option<&建物の配置> {
        self.0.iter().find(|配置| 配置.識別子() == 識別子)
    }

    // @explain @contract 配置を末尾へ足した一覧。前提: 同じ識別子の建物は無い(コマンドの検査が確認する)。
    pub(crate) fn 配置を足した一覧(self, 配置: 建物の配置) -> Self {
        let mut 配置list = self.0;
        配置list.push(配置);
        Self(配置list)
    }

    // @explain @contract 識別子の配置を、配置から求めた配置へ置き換えた一覧と、置き換える前の配置。前提: 識別子の建物がある。
    pub(crate) fn with配置(self, 識別子: &建物の識別子, 置き換え: impl FnOnce(建物の配置) -> 建物の配置) -> (Self, 建物の配置) {
        let 添字 = self.識別子の添字(識別子);
        let mut 配置list = self.0;
        let 前 = 配置list[添字].clone();
        配置list[添字] = 置き換え(前.clone());
        (Self(配置list), 前)
    }

    // @explain @contract 識別子の配置を取り除いた一覧と、取り除いた配置と、配置listの中の添字。前提: 識別子の建物がある。
    pub(crate) fn 配置を取り除いた一覧(self, 識別子: &建物の識別子) -> (Self, 建物の配置, usize) {
        let 添字 = self.識別子の添字(識別子);
        let mut 配置list = self.0;
        let 取り除いた = 配置list.remove(添字);
        (Self(配置list), 取り除いた, 添字)
    }

    // @explain 取り除いた配置を、取り除く前の配置listの添字へ戻した一覧。削除の取り消しに使う。
    pub(crate) fn 添字へ配置を戻した一覧(self, 添字: usize, 配置: 建物の配置) -> Self {
        let mut 配置list = self.0;
        配置list.insert(添字.min(配置list.len()), 配置);
        Self(配置list)
    }

    fn 識別子の添字(&self, 識別子: &建物の識別子) -> usize {
        match self.0.iter().position(|配置| 配置.識別子() == 識別子) {
            Some(添字) => 添字,
            None => panic!("名指した建物がチャンクにあることをコマンドの検査が通したという前提が破られた"),
        }
    }
}
