//! 重ねている図形。

use blitz_art_nouveau_ornament::幾何::{ずれ, 角};
use egui::emath::{Numeric, Rot2};
use egui::{Mesh, Vec2};

use super::装飾の図形;

/// 重ねている図形とは、奥から手前へ順に装飾の図形を足していく途中の、1つの egui のメッシュのことである。後に足した図形が先の図形の上に重なる。
/// 器官の局所の図形を、揺れた点と向きへ置きながら足せるので、器官ごとに図形を複製して回して動かす費用が無い。足し終えたら `into図形` で装飾の図形にする。
/// 足すたびに書き換えるので、設計解釈マーカーを付けない。
#[derive(Default)]
pub struct 重ねている図形 {
    メッシュ: Mesh,
}

impl 重ねている図形 {
    /// 図形を、そのまま上に重ねる。
    pub fn 足す(&mut self, 図形: &装飾の図形) {
        self.メッシュ.append_ref(図形.mesh());
    }

    /// 図形の頂点を原点の周りに回してから平行移動して、上に重ねる。器官を局所の座標(付け根が原点、伸びる向きが x の正の向き)で作った図形を、付け根の点と伸びる向きへ置くのに使う。足した頂点だけを書き換える。
    pub fn 回して平行移動して足す(&mut self, 図形: &装飾の図形, 回転: 角, 平行移動: ずれ) {
        let 足す前の頂点の数 = self.メッシュ.vertices.len();
        self.メッシュ.append_ref(図形.mesh());
        let 回す = Rot2::from_angle(f32::from_f64(回転.ラジアン()));
        let 動かす = Vec2::new(f32::from_f64(平行移動.x()), f32::from_f64(平行移動.y()));
        for 頂点 in self.メッシュ.vertices.iter_mut().skip(足す前の頂点の数) {
            頂点.pos = (回す * 頂点.pos.to_vec2() + 動かす).to_pos2();
        }
    }

    /// 足し終えた装飾の図形。
    pub fn into図形(self) -> 装飾の図形 {
        装飾の図形::fromメッシュ(self.メッシュ)
    }
}
