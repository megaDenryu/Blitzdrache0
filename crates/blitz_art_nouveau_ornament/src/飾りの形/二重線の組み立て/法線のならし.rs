//! 法線のならし。

use super::輪郭の区間def::刻んだ点;
use crate::幾何::ずれ;

const 向きを使える最小の長さ: f64 = 1e-4;
const 単位にするときの最小の長さ: f64 = 1e-5;

/// @explain @purpose 進む向きの右側を向く単位法線を、前後の点と混ぜてならした列。区間のつなぎ目で内の線がとがらないようにするためである。JS の `calcならした法線list(点list)` に当たる。
pub(super) fn calcならした法線list(点list: &[刻んだ点]) -> Vec<ずれ> {
    let 法線list: Vec<ずれ> = 点list.iter().enumerate().map(|(番号, 点)| calc生の法線(点list, 番号, 点)).collect();
    let 最後の番号 = 法線list.len().saturating_sub(1);
    法線list
        .iter()
        .enumerate()
        .map(|(番号, 法線)| {
            if 番号 == 0 || 番号 == 最後の番号 {
                return *法線;
            }
            let (前, 次) = (法線list[番号 - 1], 法線list[番号 + 1]);
            let x = 前.x() * 0.25 + 法線.x() * 0.5 + 次.x() * 0.25;
            let y = 前.y() * 0.25 + 法線.y() * 0.5 + 次.y() * 0.25;
            let 長さ = x.hypot(y).max(単位にするときの最小の長さ);
            ずれ::from成分(x / 長さ, y / 長さ)
        })
        .collect()
}

fn calc生の法線(点list: &[刻んだ点], 番号: usize, 点: &刻んだ点) -> ずれ {
    let mut 向き = 点.向き;
    if 向き.calc長さ() < 向きを使える最小の長さ {
        let 前 = 点list[番号.saturating_sub(1)].位置;
        let 次 = 点list[(番号 + 1).min(点list.len() - 1)].位置;
        向き = 次 - 前;
    }
    let 長さ = 向き.calc長さ().max(単位にするときの最小の長さ);
    向き.calc直角に回したずれ() / 長さ
}
