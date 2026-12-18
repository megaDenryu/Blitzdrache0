//! @explain 作りかけのメッシュ。

use egui::Mesh;

use super::eguiの座標::to_eguiの点;
use super::{ぼかしを付けた台形, メッシュへ足す形, 図形の頂点, 塗る領域, 画素の倍率};

// @explain @purpose 作りかけのメッシュとは、装飾の図形を作るあいだ、描く操作の順に三角形を書き足していく egui のメッシュのことである。後に足した三角形が先の三角形の上に重なる。
// 書くたびに書き換えるので、設計解釈マーカーを付けない。
#[derive(Default)]
pub(super) struct 作りかけのメッシュ {
    メッシュ: Mesh,
}

impl 作りかけのメッシュ {
    // @explain 塗る領域を、頂点の色を付けて足す。切り抜きが無い台形は、台形と左右のぼかしの頂点を共有して足す。切り抜きがあれば、四角形か三角形を1つずつ切り抜きの凸の多角形で順に切ってから足す。
    pub(super) fn 塗る領域を足す(&mut self, 領域: &塗る領域, 画素の倍率: &画素の倍率) {
        match 領域.calcメッシュへ足す形(画素の倍率) {
            メッシュへ足す形::台形に分けた形(形) if 領域.切る形list().is_empty() => {
                for 台形 in 形.台形list() {
                    self.ぼかしを付けた台形を足す(台形, 領域);
                }
                self.多角形listを切り抜いて足す(形.水平なぼかしlist(), 領域);
            }
            メッシュへ足す形::台形に分けた形(形) => self.多角形listを切り抜いて足す(&形.calc四角形list(), 領域),
            メッシュへ足す形::色の境目で切った多角形list(多角形list) => self.多角形listを切り抜いて足す(&多角形list, 領域),
            メッシュへ足す形::細かく分けた三角形list(三角形list) => self.多角形listを切り抜いて足す(&三角形list, 領域),
        }
    }

    pub(super) fn intoメッシュ(self) -> Mesh {
        self.メッシュ
    }

    // @explain 台形の8つの頂点を1回ずつ足し、台形と左右のぼかしの3つの四角形を、最初の頂点から扇の形の三角形に分けて足す。
    fn ぼかしを付けた台形を足す(&mut self, 台形: &ぼかしを付けた台形, 領域: &塗る領域) {
        let 番号list = 台形.calc頂点list().map(|頂点| self.頂点を足す(&頂点, 領域));
        for [甲, 乙, 丙, 丁] in ぼかしを付けた台形::四角形の頂点の番号list() {
            self.メッシュ.add_triangle(番号list[甲], 番号list[乙], 番号list[丙]);
            self.メッシュ.add_triangle(番号list[甲], 番号list[丙], 番号list[丁]);
        }
    }

    // @explain 凸の多角形の列を、切り抜きがあれば切り抜きの凸の多角形で順に切ってから足す。
    fn 多角形listを切り抜いて足す<多角形の頂点list: AsRef<[図形の頂点]>>(&mut self, 多角形list: &[多角形の頂点list], 領域: &塗る領域) {
        for 多角形 in 多角形list.iter().map(AsRef::as_ref) {
            if 領域.切る形list().is_empty() {
                self.多角形を足す(多角形, 領域);
                continue;
            }
            let 切った多角形 = 領域.切る形list().iter().fold(多角形.to_vec(), |多角形, 切る形| 切る形.calc切った多角形(&多角形));
            self.多角形を足す(&切った多角形, 領域);
        }
    }

    // @explain 凸の多角形を、最初の頂点から扇の形の三角形に分けて足す。頂点が3つ未満なら面積が無いので足さない。
    fn 多角形を足す(&mut self, 多角形: &[図形の頂点], 領域: &塗る領域) {
        if 多角形.len() < 3 {
            return;
        }
        let 番号list: Vec<u32> = 多角形.iter().map(|頂点| self.頂点を足す(頂点, 領域)).collect();
        for 隣り合う番号 in 番号list[1..].windows(2) {
            self.メッシュ.add_triangle(番号list[0], 隣り合う番号[0], 隣り合う番号[1]);
        }
    }

    // @explain @see 頂点を足し、その番号を返す。egui へ渡すときに座標を f32 にする(任務Aの設計の判断2)。
    fn 頂点を足す(&mut self, 頂点: &図形の頂点, 領域: &塗る領域) -> u32 {
        let Ok(番号) = u32::try_from(self.メッシュ.vertices.len()) else {
            panic!("装飾の図形の頂点の数が u32 の範囲を超えた。egui のメッシュの番号は u32 である");
        };
        self.メッシュ.colored_vertex(to_eguiの点(頂点.点()), 領域.calc頂点の色(頂点));
        番号
    }
}
