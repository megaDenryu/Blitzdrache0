//! @purpose @proof 参照を焼いた条件と、テストが使う媒体の値が同じであることを確認する。これが無いと、別の大気で焼いた期待値と比べて食い違いの原因を見誤る。
//!
//! 等しさで比べるのは、参照データが各パラメータを単精度の値を倍精度にした数として17桁で書いており、倍精度へ厳密に読み戻せるためである。
//! 単精度の定数を倍精度へ広げる変換も丸めを通らないため、同じ値なら2つの倍精度の数はビットまで一致する。

use super::参照との一致test準備::{参照の区間数, 参照レコード一覧};
use super::参照レコードtest準備::参照レコード;
use crate::テストツール::大気test準備;

struct 焼いた条件の見本 {
    名前: &'static str,
    期待値: f64,
}

#[rustfmt::skip]
fn 焼いた条件の見本一覧() -> [焼いた条件の見本; 17] {
    [
        焼いた条件の見本 { 名前: "bottom_radius", 期待値: f64::from(大気test準備::下端半径) },
        焼いた条件の見本 { 名前: "top_radius", 期待値: f64::from(大気test準備::上端半径) },
        焼いた条件の見本 { 名前: "rayleigh_scattering_r", 期待値: f64::from(大気test準備::レイリー散乱係数[0]) },
        焼いた条件の見本 { 名前: "rayleigh_scattering_g", 期待値: f64::from(大気test準備::レイリー散乱係数[1]) },
        焼いた条件の見本 { 名前: "rayleigh_scattering_b", 期待値: f64::from(大気test準備::レイリー散乱係数[2]) },
        焼いた条件の見本 { 名前: "rayleigh_scale_height", 期待値: f64::from(大気test準備::レイリー尺度高度) },
        焼いた条件の見本 { 名前: "mie_scattering", 期待値: f64::from(大気test準備::ミー散乱係数) },
        焼いた条件の見本 { 名前: "mie_extinction", 期待値: f64::from(大気test準備::ミー消散係数) },
        焼いた条件の見本 { 名前: "mie_scale_height", 期待値: f64::from(大気test準備::ミー尺度高度) },
        焼いた条件の見本 { 名前: "absorption_extinction_r", 期待値: f64::from(大気test準備::吸収消散係数[0]) },
        焼いた条件の見本 { 名前: "absorption_extinction_g", 期待値: f64::from(大気test準備::吸収消散係数[1]) },
        焼いた条件の見本 { 名前: "absorption_extinction_b", 期待値: f64::from(大気test準備::吸収消散係数[2]) },
        焼いた条件の見本 { 名前: "absorption_bottom", 期待値: f64::from(大気test準備::吸収下端高度) },
        焼いた条件の見本 { 名前: "absorption_peak", 期待値: f64::from(大気test準備::吸収頂点高度) },
        焼いた条件の見本 { 名前: "absorption_top", 期待値: f64::from(大気test準備::吸収上端高度) },
        焼いた条件の見本 { 名前: "asymmetry", 期待値: f64::from(大気test準備::位相非対称係数) },
        焼いた条件の見本 { 名前: "sample_count", 期待値: f64::from(参照の区間数) },
    ]
}

/// @purpose 参照を焼いた条件と、検査が使う媒体の値が同じであることを確認する。
/// これが無いと、別の大気で焼いた期待値と比べて食い違いの原因を見誤る。
#[test]
fn 焼いた条件が器の媒体と一致する() {
    let 一覧 = 参照レコード一覧();
    let mut 失敗一覧 = Vec::new();
    for 見本 in 焼いた条件の見本一覧() {
        let 焼いた値 = 一覧.iter().find_map(|レコード| match レコード {
            参照レコード::パラメータ { 名前: パラメータ名, 値 } if パラメータ名 == 見本.名前 => Some(*値),
            _ => None,
        });
        if 焼いた値 != Some(見本.期待値) {
            失敗一覧.push(format!("見本「{}」: 焼いた値が{焼いた値:?}で、媒体の値{}と食い違う", 見本.名前, 見本.期待値));
        }
    }
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
