//! @explain @purpose @see @contract 投影した骨: 骨1本の、根と先の画面の上の位置と、根と先の丸の折れ線。
//! 骨の線も丸も当たりも、この値の画素の位置から作る。描く線と当たりが食い違わないためである(`editor-building` 第2条の3)。根か先のどちらかが映らない骨は、この値にならない。

use blitz_design::{MValueObject, M不変Data};
use blitz_display::アプリのウインドウdef::物理画素の実数;
use blitz_editor_view::{シーンビューの中の画素の位置, 世界の点を映せる投影, 倍精度の位置, 画素の折れ線};
use blitz_math::{ワールド, 位置};
use blitz_model_editing_core::骨の識別子;

use crate::ワールドの見せる骨の根と先def::ワールドの見せる骨の根と先;
use crate::骨の部分def::骨の部分;

/// @explain 丸を折れ線にするときの分割数。
const 丸の分割数: u16 = 16;

#[derive(Debug, Clone, PartialEq)]
pub(super) struct 投影した骨 {
    骨: 骨の識別子,
    根: シーンビューの中の画素の位置,
    先: シーンビューの中の画素の位置,
    根の丸: 画素の折れ線,
    先の丸: 画素の折れ線,
}

impl M不変Data for 投影した骨 {}
impl MValueObject for 投影した骨 {}

impl 投影した骨 {
    /// @explain 見せる骨を投影して作る。丸の半径は物理画素の実数で受ける。根か先が映らないか、丸が画素にならなければ None を返す。
    pub(super) fn from見せる骨と投影(見せる骨: &ワールドの見せる骨の根と先, 投影: &impl 世界の点を映せる投影, 丸の半径: 物理画素の実数) -> Option<Self> {
        let 根 = calc画素(見せる骨.根(), 投影)?;
        let 先 = calc画素(見せる骨.先(), 投影)?;
        Some(Self {
            骨: 見せる骨.骨(),
            根,
            先,
            根の丸: calc丸の折れ線(根, 丸の半径)?,
            先の丸: calc丸の折れ線(先, 丸の半径)?,
        })
    }

    pub(super) fn 骨(&self) -> 骨の識別子 {
        self.骨
    }

    pub(super) fn 根(&self) -> シーンビューの中の画素の位置 {
        self.根
    }

    pub(super) fn 先(&self) -> シーンビューの中の画素の位置 {
        self.先
    }

    pub(super) fn 端list(&self) -> [(骨の部分, シーンビューの中の画素の位置); 2] {
        [(骨の部分::根, self.根), (骨の部分::先, self.先)]
    }

    pub(super) fn 根の丸(&self) -> &画素の折れ線 {
        &self.根の丸
    }

    pub(super) fn 先の丸(&self) -> &画素の折れ線 {
        &self.先の丸
    }
}

// @coupled @explain ワールドの位置が映る画素の位置。骨の根と先は、ワールドの見せる骨の根と先を求めるときに、モデルの配置でワールドへ置いてある。
fn calc画素(点: 位置<ワールド>, 投影: &impl 世界の点を映せる投影) -> Option<シーンビューの中の画素の位置> {
    投影.calc世界の点の投影結果(倍精度の位置::from単精度の位置(点)).map(|映り| 映り.位置())
}

// @explain 中心のまわりの半径の丸を、閉じた折れ線にする。位置が画素にならなければ None を返す。
fn calc丸の折れ線(中心: シーンビューの中の画素の位置, 半径: 物理画素の実数) -> Option<画素の折れ線> {
    let 点list = (0..=丸の分割数)
        .map(|番号| {
            let 角度 = f32::from(番号) / f32::from(丸の分割数) * std::f32::consts::TAU;
            中心.ずらした位置(物理画素の実数::new(半径.物理画素の数() * 角度.cos())?, 物理画素の実数::new(半径.物理画素の数() * 角度.sin())?)
        })
        .collect::<Option<Vec<_>>>()?;
    画素の折れ線::from点list(点list)
}
