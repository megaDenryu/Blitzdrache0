//! @explain テストの準備は、位置を持つ個体を必要数生成し、反映済みの世界と空の予約とIDを返す。

#![allow(clippy::unwrap_used)]

use super::見本の世界def::見本の世界;
use super::見本の世界の構造変更の予約def::見本の世界の構造変更の予約;
use super::見本の個体構成要素test準備::見本の位置;
use crate::ゲーム世界の実行時個体ID;

pub(crate) fn 位置を持つ世界を用意する(個体数: u32) -> (見本の世界, 見本の世界の構造変更の予約, Vec<ゲーム世界の実行時個体ID>) {
    let mut 世界 = 見本の世界::new();
    let mut 予約 = 見本の世界の構造変更の予約::default();
    let mut 個体list = Vec::new();
    for 番号 in 0..個体数 {
        let 個体 = 予約.生成と破棄.個体の生成を予約する(&mut 世界.生存台帳);
        assert_eq!(予約.位置.try_追加を予約する(&世界.位置, 個体, 見本の位置::new([f64::from(番号), 0.0, 0.0])), Ok(()));
        個体list.push(個体);
    }
    let 結果 = 世界.try_apply構造変更(&mut 予約).unwrap();
    assert_eq!(結果.反映した生成の件数(), 個体list.len());
    assert_eq!(結果.反映した追加の件数(), 個体list.len());
    assert_eq!(結果.捨てた件数(), 0);
    (世界, 予約, 個体list)
}
