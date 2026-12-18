//! @explain 進行の定義: 章の名前の一覧と時間帯の名前の一覧。名前から番号を特定する規則を持つ。

use blitz_design::{MValueObject, M不変Data};

use crate::{
    名前のある時点, 名前の重なり, 時間帯の動きCommand, 時間帯の名前, 時間帯の番号, 章の動きCommand, 章の名前, 章の番号, 進行の動きCommands, 進行の定義の生成Error, 進行の時点, 進行の時点の特定Error
};

/// @explain @contract 進行の定義とは、章の名前を物語の順に並べた一覧と、時間帯の名前を1日の順に並べた一覧のことである。それぞれの一覧の中で名前は重ならない。章の一覧と時間帯の一覧の間で同じ名前があってよい。既定の値は、章も時間帯も無い定義である。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct 進行の定義 {
    章list: Vec<章の名前>,
    時間帯list: Vec<時間帯の名前>,
}

impl M不変Data for 進行の定義 {}
impl MValueObject for 進行の定義 {}

impl 進行の定義 {
    /// @explain @contract 章の一覧と時間帯の一覧から作る。それぞれの一覧の中で名前が重なっていれば、重なった名前を全部並べたエラーを返す。
    pub fn try_new(章list: Vec<章の名前>, 時間帯list: Vec<時間帯の名前>) -> Result<Self, 進行の定義の生成Error> {
        let mut 重なりlist = 名前の重なり::find章の重なり(&章list);
        重なりlist.extend(名前の重なり::find時間帯の重なり(&時間帯list));
        if !重なりlist.is_empty() {
            return Err(進行の定義の生成Error::new(重なりlist));
        }
        Ok(Self { 章list, 時間帯list })
    }

    /// @explain 章の名前の一覧。物語の順であり、位置が章の番号になる。
    pub fn 章list(&self) -> &[章の名前] {
        &self.章list
    }

    /// @explain 時間帯の名前の一覧。1日の順であり、位置が時間帯の番号になる。
    pub fn 時間帯list(&self) -> &[時間帯の名前] {
        &self.時間帯list
    }

    /// @explain @contract 章の名前に当たる章の番号。一覧に無ければ None を返す。
    pub fn find章の番号(&self, 名前: &章の名前) -> Option<章の番号> {
        self.章list.iter().position(|章| 章 == 名前).map(章の番号::from位置)
    }

    /// @explain @contract 時間帯の名前に当たる時間帯の番号。一覧に無ければ None を返す。
    pub fn find時間帯の番号(&self, 名前: &時間帯の名前) -> Option<時間帯の番号> {
        self.時間帯list.iter().position(|時間帯| 時間帯 == 名前).map(時間帯の番号::from位置)
    }

    /// @explain @contract すべての章と時間帯の組を、章の一覧の順に、その中で時間帯の一覧の順に、1回ずつ返す。章か時間帯が0件なら何も返さない。
    pub fn iter時点(&self) -> impl Iterator<Item = 名前のある時点<'_>> {
        self.章list
            .iter()
            .enumerate()
            .flat_map(move |(章の位置, 章)| self.時間帯list.iter().enumerate().map(move |(時間帯の位置, 時間帯)| 名前のある時点::from位置と名前(章の位置, 章, 時間帯の位置, 時間帯)))
    }

    /// @explain @contract 章の名前と時間帯の名前から、進行の時点を特定する。一覧に無い名前があれば、無かった名前を全部載せたエラーを返す。
    pub fn try_時点を特定する(&self, 章: &章の名前, 時間帯: &時間帯の名前) -> Result<進行の時点, 進行の時点の特定Error> {
        match (self.find章の番号(章), self.find時間帯の番号(時間帯)) {
            (Some(見つけた章), Some(見つけた時間帯)) => Ok(進行の時点::new(見つけた章, 見つけた時間帯)),
            (None, Some(_)) => Err(進行の時点の特定Error::章が無い { 章: 章.clone() }),
            (Some(_), None) => Err(進行の時点の特定Error::時間帯が無い { 時間帯: 時間帯.clone() }),
            (None, None) => Err(進行の時点の特定Error::章も時間帯も無い {
                章: 章.clone(), 時間帯: 時間帯.clone()
            }),
        }
    }

    /// @explain @contract 時点を、章の動きと時間帯の動きの命令で動かした結果を計算する。章は最後の次へ進めず最初の前へ戻せない(端で止まる)。時間帯は1日を回り、最後の次は最初に、最初の前は最後になる。時間帯を動かしても章は変わらない。
    /// 渡す時点はこの進行の定義の章と時間帯の中にあるものであり、結果もその中にある。章か時間帯が0件の定義には時点が無いので、渡せない。
    pub fn calc動かした時点(&self, 時点: 進行の時点, 動き: &進行の動きCommands) -> 進行の時点 {
        let 章の位置 = 時点.章().位置();
        let 時間帯の位置 = 時点.時間帯().位置();
        let 動かした章の位置 = match 動き.章の動き() {
            章の動きCommand::戻す => 章の位置.saturating_sub(1),
            章の動きCommand::進める => 章の位置.saturating_add(1).min(self.章list.len().saturating_sub(1)),
            章の動きCommand::動かさない => 章の位置,
        };
        let 動かした時間帯の位置 = match 動き.時間帯の動き() {
            時間帯の動きCommand::戻す => 時間帯の位置.checked_sub(1).unwrap_or(self.時間帯list.len().saturating_sub(1)),
            時間帯の動きCommand::進める if 時間帯の位置.saturating_add(1) < self.時間帯list.len() => 時間帯の位置.saturating_add(1),
            時間帯の動きCommand::進める => 0,
            時間帯の動きCommand::動かさない => 時間帯の位置,
        };
        進行の時点::new(章の番号::from位置(動かした章の位置), 時間帯の番号::from位置(動かした時間帯の位置))
    }
}
