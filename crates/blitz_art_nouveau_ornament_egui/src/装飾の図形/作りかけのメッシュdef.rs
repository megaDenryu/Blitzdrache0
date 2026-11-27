//! 作りかけのメッシュ。

use egui::emath::Numeric;
use egui::{Mesh, Pos2};

use super::{図形の頂点, 塗る領域, 画素の倍率};

// 作りかけのメッシュとは、装飾の図形を作るあいだ、描く操作の順に三角形を書き足していく egui のメッシュのことである。後に足した三角形が先の三角形の上に重なる。
// 書くたびに書き換えるので、設計解釈マーカーを付けない。
#[derive(Default)]
pub(super) struct 作りかけのメッシュ {
    メッシュ: Mesh,
}

impl 作りかけのメッシュ {
    // 塗る領域の三角形を、切り抜きの凸の多角形で順に切ってから、頂点の色を付けて足す。
    pub(super) fn 塗る領域を足す(&mut self, 領域: &塗る領域, 画素の倍率: &画素の倍率) {
        for 三角形 in 領域.calc三角形List(画素の倍率) {
            if 領域.切る形List().is_empty() {
                self.多角形を足す(&三角形, 領域);
                continue;
            }
            let 切った多角形 = 領域.切る形List().iter().fold(三角形.to_vec(), |多角形, 切る形| 切る形.calc切った多角形(&多角形));
            self.多角形を足す(&切った多角形, 領域);
        }
    }

    pub(super) fn into_mesh(self) -> Mesh {
        self.メッシュ
    }

    // 凸の多角形を、最初の頂点から扇の形の三角形に分けて足す。頂点が3つ未満なら面積が無いので足さない。
    fn 多角形を足す(&mut self, 多角形: &[図形の頂点], 領域: &塗る領域) {
        if 多角形.len() < 3 {
            return;
        }
        let 番号List: Vec<u32> = 多角形.iter().map(|頂点| self.頂点を足す(頂点, 領域)).collect();
        for 隣り合う番号 in 番号List[1..].windows(2) {
            self.メッシュ.add_triangle(番号List[0], 隣り合う番号[0], 隣り合う番号[1]);
        }
    }

    // 頂点を足し、その番号を返す。egui へ渡すときに座標を f32 にする(判断2)。
    fn 頂点を足す(&mut self, 頂点: &図形の頂点, 領域: &塗る領域) -> u32 {
        let Ok(番号) = u32::try_from(self.メッシュ.vertices.len()) else {
            panic!("装飾の図形の頂点の数が u32 の範囲を超えた。egui のメッシュの番号は u32 である");
        };
        let 点 = 頂点.点();
        self.メッシュ.colored_vertex(Pos2::new(f32::from_f64(点.x()), f32::from_f64(点.y())), 領域.calc頂点の色(頂点));
        番号
    }
}
