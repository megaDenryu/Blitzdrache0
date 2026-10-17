//! 動物のコマンドの試験。置くときの識別子と名前の決め方(「動物」の5)、4つのコマンドの適用と取り消しが元の値へ戻ること、世界の範囲の外と有限でない位置へ置く・動かすことを拒むことを確かめる。
#![allow(clippy::unwrap_used)]

use blitz_design::MEntity;
use blitz_editor_core::編集できるファイル;

use super::super::動物test準備::{applyコマンド, キツネ, キツネを置いたファイル, 位置, 平らなファイル, 拒む};
use crate::配置情報::配置情報;
use crate::{
    三次元の回転, 世界のファイルのコマンドの確認Error, 動物Command, 動物の確認Error, 動物の配置情報置き場, 画面に出す名前, 軸ごとの大きさ, 配置情報のTransform, 配置情報の値の生成Error, 配置情報置き場
};

#[test]
fn 置くと使っていない最小の番号で識別子と名前を決め回転なし大きさ1で置く() {
    let ファイル = キツネを置いたファイル(キツネを置いたファイル(平らなファイル(), 10.0, 20.0), 30.0, 40.0);
    let 並び = ファイル.動物().配置の並び();
    assert_eq!(並び.iter().map(|配置| 配置.識別子().表記().to_owned()).collect::<Vec<_>>(), ["fox_1", "fox_2"]);
    assert_eq!(並び[1].画面に出す名前().表記(), "キツネ 2");
    assert_eq!(並び[1].transform(), 配置情報のTransform::new(位置(30.0, 0.0, 40.0), 三次元の回転::default(), 軸ごとの大きさ::default()));
    let 一匹目 = 並び[0].識別子().clone();
    let (消した, _) = applyコマンド(ファイル, 動物Command::削除する { 識別子: 一匹目 });
    let 次 = 消した.動物().try_calc置く動物の配置(&キツネ(), 位置(50.0, 0.0, 50.0)).unwrap();
    assert_eq!(次.識別子().表記(), "fox_1", "消して空いた最小の番号を使う");
}

#[test]
fn 動物の4つのコマンドの適用と取り消しが元の値へ戻る() {
    let 置く前 = キツネを置いたファイル(平らなファイル(), 10.0, 20.0);
    let 配置 = 置く前.動物().try_calc置く動物の配置(&キツネ(), 位置(60.0, 1.0, 70.0)).unwrap();
    let 識別子 = 配置.識別子().clone();
    let 大きさ = 軸ごとの大きさ::try_from倍率の配列([2.0, 2.0, 2.0]).unwrap();
    let コマンドの並び = [
        動物Command::置く { 配置 },
        動物Command::Transformを置き換える {
            識別子: 識別子.clone(),
            transform: 配置情報のTransform::new(位置(150.0, 0.0, 190.0), 三次元の回転::default(), 大きさ),
        },
        動物Command::名前を置き換える {
            識別子: 識別子.clone(),
            名前: 画面に出す名前::try_new("子ギツネ".to_owned()).unwrap(),
        },
        動物Command::削除する { 識別子 },
    ];
    let 最後 = コマンドの並び.into_iter().fold(置く前.clone(), |前, コマンド| {
        let (後, 材料) = applyコマンド(前.clone(), コマンド);
        assert_ne!(後, 前);
        assert_eq!(後.clone().取り消しの材料で戻す(材料).分解する().0, 前);
        後
    });
    assert_eq!(最後, 置く前, "置いて動かして名前を変えて消すと、置く前と同じ動物の並びになる");
}

#[test]
fn 世界の範囲の外と有限でない位置へ置く動かすことを拒む() {
    let ファイル = キツネを置いたファイル(平らなファイル(), 10.0, 20.0);
    let 識別子 = ファイル.動物().配置の並び()[0].識別子().clone();
    let 外 = 世界のファイルのコマンドの確認Error::動物(動物の確認Error::位置が世界の外);
    let 外の配置 = ファイル.動物().try_calc置く動物の配置(&キツネ(), 位置(200.5, 0.0, 10.0)).unwrap();
    assert_eq!(拒む(&ファイル, 動物Command::置く { 配置: 外の配置 }), 外);
    let transform = |東: f64, 南: f64| 配置情報のTransform::new(位置(東, 0.0, 南), 三次元の回転::default(), 軸ごとの大きさ::default());
    assert_eq!(
        拒む(
            &ファイル,
            動物Command::Transformを置き換える {
                識別子: 識別子.clone(),
                transform: transform(-0.5, 10.0)
            }
        ),
        外
    );
    let 有限でない = 世界のファイルのコマンドの確認Error::動物(動物の確認Error::配置情報の値が不正(配置情報の値の生成Error::位置が有限でない));
    assert_eq!(
        拒む(
            &ファイル,
            動物Command::Transformを置き換える {
                識別子: 識別子.clone(),
                transform: transform(f64::NAN, 10.0)
            }
        ),
        有限でない
    );
    let 置き場 = 動物の配置情報置き場::from世界のファイル(&ファイル);
    assert_eq!(置き場.try_transformを置き換えるコマンドを作る(&識別子, transform(10.0, 250.0)).unwrap_err(), 外, "画面なしの入口も同じ確かめで拒む");
    assert!(置き場.try_transformを置き換えるコマンドを作る(&識別子, transform(200.0, 0.0)).is_ok(), "世界の範囲の端は内側である");
}
