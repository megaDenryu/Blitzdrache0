//! @explain 仕上がったメッシュ: glTF のメッシュ1つの、継ぎ目をまとめた後の頂点・三角形・面の角の UV・面ごとの材質。材質はまだ glTF の番号のままで、鏡写しの形はここから作る。

use blitz_design::{MValueObject, M不変Data};

/// @explain @contract 仕上がったメッシュとは、メッシュのプリミティブをまとめた後の、頂点の位置・三角形・面の角ごとの UV(glTF のまま。v は反転前)・面ごとの glTF の材質の番号のことである。三角形は1つ以上あり、頂点はどれも三角形から使われる。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 仕上がったメッシュ {
    位置list: Vec<[f32; 3]>,
    面list: Vec<[usize; 3]>,
    角のuvlist: Vec<[Option<[f32; 2]>; 3]>,
    面の材質list: Vec<Option<usize>>,
}

impl M不変Data for 仕上がったメッシュ {}
impl MValueObject for 仕上がったメッシュ {}

impl 仕上がったメッシュ {
    /// @contract 頂点・三角形・面の角ごとの UV・面ごとの材質から作る。3つの面の列は同じ長さである。
    pub(crate) fn from材料(位置list: Vec<[f32; 3]>, 面list: Vec<[usize; 3]>, 角のuvlist: Vec<[Option<[f32; 2]>; 3]>, 面の材質list: Vec<Option<usize>>) -> Self {
        Self {
            位置list, 面list, 角のuvlist, 面の材質list
        }
    }

    /// @explain @contract x を −x に写し、どの面の角の並び順も逆にした、鏡写しのメッシュ。面を外から見て反時計回りの向きが保たれる。
    pub(crate) fn to鏡写し(&self) -> Self {
        Self {
            位置list: self.位置list.iter().map(|[x, y, z]| [-x, *y, *z]).collect(),
            面list: self.面list.iter().map(|[a, b, c]| [*c, *b, *a]).collect(),
            角のuvlist: self.角のuvlist.iter().map(|[a, b, c]| [*c, *b, *a]).collect(),
            面の材質list: self.面の材質list.clone(),
        }
    }

    pub(crate) fn 位置list(&self) -> &[[f32; 3]] {
        &self.位置list
    }

    pub(crate) fn 面list(&self) -> &[[usize; 3]] {
        &self.面list
    }

    /// @explain 面の角ごとの UV。面の列と同じ順番で、各面の中の角の順番に並べて持つ。
    pub(crate) fn 角のuvlist(&self) -> &[[Option<[f32; 2]>; 3]] {
        &self.角のuvlist
    }

    /// @explain 面ごとの glTF の材質の番号。
    pub(crate) fn 面の材質list(&self) -> &[Option<usize>] {
        &self.面の材質list
    }
}
