//! 残る入力頂点と辺ごとの切り口を、組み立て器へ渡す順に記録する。
use blitz_design::MEntity;
use blitz_math::{try_to単精度の無次元量, 大域メートル, メートル, ローカル, 位置};
use crate::{位相つきのメッシュ, 元の要素, 割合を付けた番号List, 残す側, 要素の引き継ぎ, 要素の生成操作, 鏡像の設定, 頂点の役, 頂点の由来, 頂点の番号, 頂点の識別子};

pub(super) struct 鏡面で切った頂点 {
    pub(super) 識別子: 頂点の識別子,
    pub(super) 位置: 位置<ローカル>,
    pub(super) 引き継ぎ: 要素の引き継ぎ<頂点の番号>,
    pub(super) 面の上: bool,
}

pub(super) struct 鏡面で切った頂点列 {
    pub(super) 頂点list: Vec<鏡面で切った頂点>,
    pub(super) 残った頂点: Vec<Option<usize>>,
    pub(super) 辺の切り口: Vec<Option<usize>>,
}

impl 鏡像の設定 {
    pub(super) fn calc鏡面で切った頂点(&self, 入力: &位相つきのメッシュ, 操作: 要素の生成操作) -> 鏡面で切った頂点列 {
        let 軸 = self.軸().添字();
        let 面 = self.面の位置();
        let 半幅 = f64::from(self.許容の幅().値()) * 0.5;
        let 向き = match self.残す側() {
            残す側::正の側 => 1.0,
            残す側::負の側 => -1.0,
        };
        let mut 頂点list = Vec::new();
        let mut 距離list = Vec::new();
        let 残った頂点 = 入力.iter頂点の番号と頂点().map(|(番号, 頂点)| {
            let 元 = 頂点.位置();
            let mut 成分 = [元.x(), 元.y(), 元.z()];
            let 距離 = (f64::from(成分[軸].値()) - f64::from(面.値())) * 向き;
            距離list.push(距離);
            if self.鏡の面を超えないか() && 距離 < -半幅 { return None; }
            let 面の上 = 距離.abs() <= 半幅;
            if 面の上 && self.継ぎ目をつなぐか() { 成分[軸] = 面; }
            let 添字 = 頂点list.len();
            頂点list.push(鏡面で切った頂点 {
                識別子: 頂点.識別子().clone(), 位置: 位置::new(成分[0], 成分[1], 成分[2]),
                引き継ぎ: 要素の引き継ぎ::写す(番号), 面の上,
            });
            Some(添字)
        }).collect();
        let 辺の切り口 = 入力.辺list().iter().map(|辺| {
            let (一方, 他方) = (辺.小さい方の端(), 辺.大きい方の端());
            let (a, b) = (距離list[一方.添字()], 距離list[他方.添字()]);
            if !self.鏡の面を超えないか() || !(a.min(b) < -半幅 && a.max(b) > 半幅) { return None; }
            let 和 = a.abs() + b.abs();
            let (一方の割合, 他方の割合) = (b.abs() / 和, a.abs() / 和);
            let p = 入力.頂点(一方).位置();
            let q = 入力.頂点(他方).位置();
            let 混ぜる = |x: メートル, y: メートル| (大域メートル::fromメートル(x) * 一方の割合 + 大域メートル::fromメートル(y) * 他方の割合)
                .try_toメートル().unwrap_or_else(|理由| panic!("両端の間の位置は単精度の範囲内である: {理由}"));
            let mut 成分 = [混ぜる(p.x(), q.x()), 混ぜる(p.y(), q.y()), 混ぜる(p.z(), q.z())];
            成分[軸] = 面;
            // 両端から面までの距離を別々に使い、極端に端に近い交点でも重みを正に保つ。
            let 重み = |割合: f64| try_to単精度の無次元量(割合).unwrap_or_else(|理由| panic!("補間の割合は0から1の範囲内である: {理由}")).max(f32::from_bits(1));
            let 割合 = 割合を付けた番号List::try_from番号と重みの組list(vec![(一方, 重み(一方の割合)), (他方, 重み(他方の割合))])
                .unwrap_or_else(|理由| panic!("交差する辺は正の有限の重みを2つ持つ: {理由}"));
            let 由来 = 頂点の由来::from生成操作と元の要素と役(操作, vec![元の要素::辺(入力.辺の両端(辺))], 頂点の役::鏡の切り口);
            let 添字 = 頂点list.len();
            頂点list.push(鏡面で切った頂点 {
                識別子: 頂点の識別子::from由来(由来), 位置: 位置::new(成分[0], 成分[1], 成分[2]),
                引き継ぎ: 要素の引き継ぎ::割合で混ぜる(割合), 面の上: true,
            });
            Some(添字)
        }).collect();
        鏡面で切った頂点列 { 頂点list, 残った頂点, 辺の切り口 }
    }
}
