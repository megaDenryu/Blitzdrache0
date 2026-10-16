//! 個体構成要素置き場が固定する不変条件の試験。追加・参照・取り除き・2つ目の追加の拒否・
//! 並べ直しの後の走査がIDの昇順であること・世代の違うIDが不在になることを見る。

use super::個体構成要素の追加Error;
use super::個体構成要素置き場;
use crate::テストツール::見本の個体構成要素test準備::見本の位置;
use crate::本体::個体の識別と生存::ゲーム世界の実行時個体ID;
use crate::本体::個体の識別と生存::生存台帳;

fn 個体を用意する(個体数: usize) -> (生存台帳, Vec<ゲーム世界の実行時個体ID>) {
    let mut 台帳 = 生存台帳::置き場の組のために作る();
    let 個体list = (0..個体数).map(|_| 台帳.実行時個体idを発行する()).collect();
    (台帳, 個体list)
}

#[test]
fn 追加と参照と取り除きが対応する() {
    let (_台帳, 個体list) = 個体を用意する(3);
    let mut 置き場 = 個体構成要素置き場::new();
    assert_eq!(置き場.try_追加する(個体list[1], 見本の位置::new([1.0, 2.0, 3.0])), Ok(()));
    assert_eq!(置き場.find値(個体list[1]), Some(&見本の位置::new([1.0, 2.0, 3.0])));
    assert_eq!(置き場.find値(個体list[0]), None);
    assert!(置き場.find値(個体list[1]).is_some());
    assert_eq!(置き場.件数(), 1);
    assert_eq!(置き場.取り除く(個体list[1]), Some(見本の位置::new([1.0, 2.0, 3.0])));
    assert_eq!(置き場.取り除く(個体list[1]), None);
    assert_eq!(置き場.件数(), 0);
}

#[test]
fn 同じ個体への2つ目の追加は型付きエラーで返る() {
    let (_台帳, 個体list) = 個体を用意する(1);
    let mut 置き場 = 個体構成要素置き場::new();
    assert_eq!(置き場.try_追加する(個体list[0], 見本の位置::new([1.0, 1.0, 1.0])), Ok(()));
    let 結果 = 置き場.try_追加する(個体list[0], 見本の位置::new([2.0, 2.0, 2.0]));
    assert!(matches!(結果, Err(個体構成要素の追加Error::既に同じ型を持っている { 個体, .. }) if 個体 == 個体list[0]));
    assert_eq!(置き場.find値(個体list[0]), Some(&見本の位置::new([1.0, 1.0, 1.0])));
}

#[test]
fn 世代の違う古い個体の値は不在になる() {
    let mut 台帳 = 生存台帳::置き場の組のために作る();
    let 古い個体 = 台帳.実行時個体idを発行する();
    let mut 置き場 = 個体構成要素置き場::new();
    assert_eq!(置き場.try_追加する(古い個体, 見本の位置::new([1.0, 1.0, 1.0])), Ok(()));
    assert_eq!(置き場.取り除く(古い個体), Some(見本の位置::new([1.0, 1.0, 1.0])));
    assert_eq!(台帳.try_個体を破棄する(古い個体), Ok(()));
    let 新しい個体 = 台帳.実行時個体idを発行する();
    assert_eq!(置き場.try_追加する(新しい個体, 見本の位置::new([2.0, 2.0, 2.0])), Ok(()));
    assert_eq!(置き場.find値(古い個体), None);
    assert!(置き場.find値(古い個体).is_none());
}

#[test]
fn 並べ直しの後の走査は実行時個体idの昇順である() {
    let (_台帳, 個体list) = 個体を用意する(5);
    let mut 置き場 = 個体構成要素置き場::new();
    for (番号, 値) in [(4_usize, 4.0), (0, 0.0), (3, 3.0), (1, 1.0), (2, 2.0)] {
        assert_eq!(置き場.try_追加する(個体list[番号], 見本の位置::new([値, 0.0, 0.0])), Ok(()));
    }
    assert_eq!(置き場.取り除く(個体list[3]), Some(見本の位置::new([3.0, 0.0, 0.0])));
    置き場.密な列を添字の昇順へ並べ直す();
    let 走査した個体list: Vec<_> = 置き場.iter実行時個体idの昇順().map(|(個体, 位置)| (個体, 位置.成分の和())).collect();
    assert_eq!(走査した個体list, vec![(個体list[0], 0.0), (個体list[1], 1.0), (個体list[2], 2.0), (個体list[4], 4.0)]);
    for 個体 in [個体list[0], 個体list[1], 個体list[2], 個体list[4]] {
        assert_eq!(置き場.find値(個体).map(見本の位置::成分の和), Some(f64::from(個体.スロットの添字())));
    }
}

#[test]
#[should_panic(expected = "並びが崩れたまま")]
fn 並びが崩れたままの走査は止まる() {
    let (_台帳, 個体list) = 個体を用意する(2);
    let mut 置き場 = 個体構成要素置き場::new();
    assert_eq!(置き場.try_追加する(個体list[1], 見本の位置::new([0.0; 3])), Ok(()));
    assert_eq!(置き場.try_追加する(個体list[0], 見本の位置::new([0.0; 3])), Ok(()));
    let _ = 置き場.iter実行時個体idの昇順().count();
}
