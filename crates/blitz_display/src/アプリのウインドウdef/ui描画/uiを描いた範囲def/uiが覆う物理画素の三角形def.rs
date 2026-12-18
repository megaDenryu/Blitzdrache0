//! @explain メッシュの三角形を物理座標で持ち、問い合わせた画素だけを切り抜きの内側で調べる。

use blitz_design::{MValueObject, M不変Data};
use blitz_render::{ウインドウ寸法, 提示画像の中の物理画素の位置};
use egui::{Pos2, Rect, pos2};

use super::{UIが覆う物理画素の矩形, 論理座標の矩形, 論理画素あたりの物理画素数};

/// @explain UIが覆う物理画素の三角形とは、提示画像の物理座標に写した3頂点と、切り抜きの内側で候補になる範囲を持つ値である。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct UIが覆う物理画素の三角形 {
    頂点: [Pos2; 3],
    切り抜いた外接矩形: Rect,
    候補の画素: UIが覆う物理画素の矩形,
}

impl M不変Data for UIが覆う物理画素の三角形 {}
impl MValueObject for UIが覆う物理画素の三角形 {}

impl UIが覆う物理画素の三角形 {
    pub(super) fn from論理座標の頂点(頂点: [Pos2; 3], 切り抜き: Rect, 倍率: 論理画素あたりの物理画素数, ウインドウ: ウインドウ寸法) -> Option<Self> {
        let 外接矩形 = Rect::from_points(&頂点).intersect(切り抜き);
        if !外接矩形.is_positive() {
            return None;
        }
        let 候補の画素 = 論理座標の矩形::try_from_eguiの矩形(外接矩形).ok()?.calcウインドウの中のuiが覆う矩形(倍率, ウインドウ)?;
        let 物理座標 = |点: Pos2| pos2(点.x * 倍率.eguiへ渡す値(), 点.y * 倍率.eguiへ渡す値());
        let mut 頂点 = 頂点.map(物理座標);
        if !頂点.iter().all(|点| 点.x.is_finite() && 点.y.is_finite()) {
            return None;
        }
        let 面積の2倍 = 辺との外積(頂点[0], 頂点[1], (f64::from(頂点[2].x), f64::from(頂点[2].y)));
        if 面積の2倍 == 0.0 {
            return None;
        }
        if 面積の2倍 < 0.0 {
            頂点.swap(1, 2);
        }
        let 切り抜いた外接矩形 = Rect::from_min_max(物理座標(外接矩形.min), 物理座標(外接矩形.max));
        Some(Self {
            頂点, 切り抜いた外接矩形, 候補の画素
        })
    }

    pub(super) fn 含むか(&self, 位置: 提示画像の中の物理画素の位置) -> bool {
        if !self.候補の画素.含むか(位置) {
            return false;
        }
        // @explain 画素の正方形を各辺から半画素広げ、切り抜いた外接矩形と共通部分を取る。座標は f64 で比べる。
        let 左 = f64::from(位置.横()) - 0.5;
        let 上 = f64::from(位置.縦()) - 0.5;
        let 枠 = self.切り抜いた外接矩形;
        let 最小 = (左.max(f64::from(枠.min.x)), 上.max(f64::from(枠.min.y)));
        let 最大 = ((左 + 2.0).min(f64::from(枠.max.x)), (上 + 2.0).min(f64::from(枠.max.y)));
        if 最小.0 >= 最大.0 || 最小.1 >= 最大.1 {
            return false;
        }
        // @explain 水平・垂直の分離は共通部分で調べた。残る3辺は、各辺の内側へ最も遠い角でも外側にあれば分離する。
        let [始点, 次点, 終点] = self.頂点;
        [(始点, 次点), (次点, 終点), (終点, 始点)].into_iter().all(|(始, 終)| {
            let 横 = if 終.y > 始.y { 最小.0 } else { 最大.0 };
            let 縦 = if 終.x > 始.x { 最大.1 } else { 最小.1 };
            辺との外積(始, 終, (横, 縦)) > 0.0
        })
    }
}

fn 辺との外積(始: Pos2, 終: Pos2, 点: (f64, f64)) -> f64 {
    let (始の横, 始の縦) = (f64::from(始.x), f64::from(始.y));
    (f64::from(終.x) - 始の横) * (点.1 - 始の縦) - (f64::from(終.y) - 始の縦) * (点.0 - 始の横)
}
