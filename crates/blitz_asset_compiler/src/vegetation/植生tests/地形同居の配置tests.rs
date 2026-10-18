//! 地形へ同居させる配置生成の入力の拒否と、地表高さの失敗の伝播の検査。

use blitz_engine::チャンク座標;

use crate::error::アセットのコンパイルError;
use crate::vegetation::地形同居の配置;
use blitz_terrain_bake::地形の焼きError;

/// 座標から一意に決まる検査用の地表高さ。
fn 検査用の高さ(x: f32, z: f32) -> Result<f32, アセットのコンパイルError> {
    Ok(x * 0.25 - z * 0.5)
}

#[test]
fn 個体数0と上限超えを拒否する() {
    let 座標 = チャンク座標::new(0, 0);
    assert!(地形同居の配置::try_calc配置列(座標, 0, 検査用の高さ).is_err());
    assert!(地形同居の配置::try_calc配置列(座標, usize::MAX, 検査用の高さ).is_err());
}

/// 地表高さの取得が失敗したら、その失敗を握り潰さずそのまま返すこと。
#[test]
fn 地表高さの失敗をそのまま返す() {
    let 結果 = 地形同居の配置::try_calc配置列(チャンク座標::new(0, 0), 4, |_, _| Err(アセットのコンパイルError::from(地形の焼きError::地表高さの格子添字が範囲外(0.0))));
    assert!(matches!(結果, Err(アセットのコンパイルError::地形の焼きの失敗(地形の焼きError::地表高さの格子添字が範囲外(_)))));
}
