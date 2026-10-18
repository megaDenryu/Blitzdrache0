//! 参照を焼いた条件と、テストが使う媒体の値が同じであることを確かめる。これが無いと、別の大気で焼いた期待値と比べて食い違いの原因を見誤る。

use super::参照との一致test準備::{参照の区間数, 参照レコード一覧};
use super::参照レコードtest準備::参照レコード;
use crate::テストツール::大気test準備;

/// 参照を焼いた条件と、検査が使う媒体の値が同じであることを確かめる。
/// これが無いと、別の大気で焼いた期待値と比べて食い違いの原因を見誤る。
#[test]
fn 焼いた条件が器の媒体と一致する() {
    let 期待 = [
        ("bottom_radius", f64::from(大気test準備::下端半径)),
        ("top_radius", f64::from(大気test準備::上端半径)),
        ("rayleigh_scattering_r", f64::from(大気test準備::レイリー散乱係数[0])),
        ("rayleigh_scattering_g", f64::from(大気test準備::レイリー散乱係数[1])),
        ("rayleigh_scattering_b", f64::from(大気test準備::レイリー散乱係数[2])),
        ("rayleigh_scale_height", f64::from(大気test準備::レイリー尺度高度)),
        ("mie_scattering", f64::from(大気test準備::ミー散乱係数)),
        ("mie_extinction", f64::from(大気test準備::ミー消散係数)),
        ("mie_scale_height", f64::from(大気test準備::ミー尺度高度)),
        ("absorption_extinction_r", f64::from(大気test準備::吸収消散係数[0])),
        ("absorption_extinction_g", f64::from(大気test準備::吸収消散係数[1])),
        ("absorption_extinction_b", f64::from(大気test準備::吸収消散係数[2])),
        ("absorption_bottom", f64::from(大気test準備::吸収下端高度)),
        ("absorption_peak", f64::from(大気test準備::吸収頂点高度)),
        ("absorption_top", f64::from(大気test準備::吸収上端高度)),
        ("asymmetry", f64::from(大気test準備::位相非対称係数)),
        ("sample_count", f64::from(参照の区間数)),
    ];
    let 一覧 = 参照レコード一覧();
    for (名前, 期待値) in 期待 {
        let 焼いた値 = 一覧.iter().find_map(|レコード| match レコード {
            参照レコード::パラメータ { 名前: 記録名, 値 } if 記録名 == 名前 => Some(*値),
            _ => None,
        });
        assert_eq!(焼いた値, Some(期待値), "パラメータ{名前}が食い違う");
    }
}
