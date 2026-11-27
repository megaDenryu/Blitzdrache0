//! 装飾の図形。

use blitz_art_nouveau_ornament::幾何::{ずれ, 角};
use blitz_art_nouveau_ornament::描く操作の列::{変換の行列, 描く操作};
use blitz_design::{MValueObject, M不変Data};
use egui::emath::{Numeric, Rot2};
use egui::{Mesh, Pos2, Shape, Vec2};

use super::{作りかけのメッシュ, 塗る領域, 画素の倍率};

/// 装飾の図形とは、描く操作の列から作った、曲線の分割・塗りの三角形分け・色の傾き・縁のなめらかさ・切り抜きを済ませた egui のメッシュのことである。描く操作の順に三角形を重ねた1つのメッシュであり、作った後で頂点を回して平行移動した図形を、曲線を分け直さずに作れる。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct 装飾の図形 {
    メッシュ: Mesh,
}

impl M不変Data for 装飾の図形 {}
impl MValueObject for 装飾の図形 {}

impl 装飾の図形 {
    /// 描く操作を列の順に読んで作る。外の行列は描く操作の座標を egui の点の座標へ写す行列(区画の位置など)であり、画素の倍率は曲線を分ける細かさと縁のぼかしの幅を決める。
    pub fn from描く操作List(操作List: &[描く操作], 外の行列: &変換の行列, 画素の倍率: &画素の倍率) -> Self {
        let mut 作りかけ = 作りかけのメッシュ::default();
        for 操作 in 操作List {
            let 領域 = match 操作 {
                描く操作::塗る(塗る操作) => 塗る領域::from塗る操作(塗る操作, 外の行列, 画素の倍率),
                描く操作::線を引く(線を引く操作) => 塗る領域::from線を引く操作(線を引く操作, 外の行列, 画素の倍率),
            };
            if let Some(領域) = 領域 {
                作りかけ.塗る領域を足す(&領域, 画素の倍率);
            }
        }
        Self { メッシュ: 作りかけ.into_mesh() }
    }

    /// 重ねる順(奥から手前)に並べた図形を、1つの図形にまとめる。後の図形が先の図形の上に重なる。
    pub fn from重ねる順の図形List(図形List: impl IntoIterator<Item = 装飾の図形>) -> Self {
        let mut メッシュ = Mesh::default();
        for 図形 in 図形List {
            メッシュ.append(図形.メッシュ);
        }
        Self { メッシュ }
    }

    /// 頂点を原点の周りに回してから平行移動した図形。器官を局所の座標(付け根が原点、伸びる向きが x の正の向き)で作った図形を、付け根の点と伸びる向きへ置くのに使う(判断4・判断5)。
    #[must_use]
    pub fn with回して平行移動(&self, 回転: 角, 平行移動: ずれ) -> Self {
        let mut メッシュ = self.メッシュ.clone();
        メッシュ.rotate(Rot2::from_angle(f32::from_f64(回転.ラジアン())), Pos2::ZERO);
        メッシュ.translate(to_eguiのずれ(平行移動));
        Self { メッシュ }
    }

    /// 頂点を平行移動した図形。区画の位置だけが動いたときに、取っておいた図形を作り直さずに動かすのに使う。
    #[must_use]
    pub fn with平行移動(&self, 平行移動: ずれ) -> Self {
        let mut メッシュ = self.メッシュ.clone();
        メッシュ.translate(to_eguiのずれ(平行移動));
        Self { メッシュ }
    }

    /// 三角形を1つも持たないか。
    pub fn 空か(&self) -> bool {
        self.メッシュ.is_empty()
    }

    /// egui のメッシュ。
    pub fn mesh(&self) -> &Mesh {
        &self.メッシュ
    }

    /// 図形を使い切って、egui の図形(`Shape::Mesh`)にする。
    pub fn into図形(self) -> Shape {
        Shape::mesh(self.メッシュ)
    }
}

fn to_eguiのずれ(ずれ: ずれ) -> Vec2 {
    Vec2::new(f32::from_f64(ずれ.x()), f32::from_f64(ずれ.y()))
}
