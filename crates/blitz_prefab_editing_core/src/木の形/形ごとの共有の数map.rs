//! @explain @purpose 形ごとの共有の数Map: 形の識別子から、その形を指すゲームオブジェクトの共有の数への表。木を1回走査して作る。
//! 木の一覧は行ごとに共有の数を出すので、行ごとに木を走査すると、行の数×ノードの数の時間がかかる。表を1回作って行ごとに参照する。

use std::collections::BTreeMap;

use blitz_design::M共有される不変Data;
use blitz_model_editing_core::形の識別子;

use super::共有の数;

/// @proof @contract 形ごとの共有の数Mapとは、形の識別子から、その形を指すゲームオブジェクトの共有の数への表のことである。ゲームオブジェクトから指されていない形は載らない。
#[derive(Debug, PartialEq, Default)]
pub struct 形ごとの共有の数Map(BTreeMap<形の識別子, 共有の数>);

impl M共有される不変Data for 形ごとの共有の数Map {}

impl 形ごとの共有の数Map {
    // @explain @contract 形ごとの数の表から作る。木を走査した読み出しだけが作る。
    pub(crate) fn from共有の数map(共有の数map: BTreeMap<形の識別子, 共有の数>) -> Self {
        Self(共有の数map)
    }

    /// @explain 名指した形の共有の数。ゲームオブジェクトから指されていない形なら None を返す。
    pub fn find(&self, 形: 形の識別子) -> Option<共有の数> {
        self.0.get(&形).copied()
    }

    /// @explain 識別子の順の、形と共有の数。
    pub fn iter(&self) -> impl Iterator<Item = (形の識別子, 共有の数)> + '_ {
        self.0.iter().map(|(形, 数)| (*形, *数))
    }
}
