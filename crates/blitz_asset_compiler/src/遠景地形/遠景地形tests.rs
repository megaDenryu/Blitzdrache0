//! 粗い面の沈みが詳細面との正の隙間を保証する検査。

use blitz_engine::高さ場::{高さ場, 高さ場諸元};
use blitz_math::{メートル, 大域メートル};

use super::{grid, sink, 細分点の走査def, 遠景の沈み統計};

#[test]
fn 平面でも安全幅だけ沈み正の隙間を作る() {
    let 格子 = grid::遠景格子::from試験の高さ7メートルの平面();
    let Ok(走査) = 細分点の走査def::細分点の走査::try_new(&格子) else {
        panic!("細分点の走査を作れなかった");
    };
    let Ok(偏差) = 走査.try_calcセルごとの最大正偏差() else {
        panic!("平面の偏差を求められなかった");
    };
    assert!(偏差.写し().iter().all(|値| *値 == メートル::new(0.0)));
    let 安全幅 = メートル::new(0.10);
    let Ok(沈み) = sink::頂点ごとの沈み::try_calc(&格子, &偏差, 安全幅) else {
        panic!("平面の沈みを求められなかった");
    };
    let Ok(隙間) = 走査.try_沈めた面と詳細面の隙間を調べる(&沈み) else {
        panic!("平面の隙間を調べられなかった");
    };
    let Ok(統計) = 遠景の沈み統計::try_calc(&偏差, &隙間, 安全幅) else {
        panic!("平面の隙間を集計できなかった");
    };
    assert_eq!(統計.正でない隙間数, 0);
    assert!((統計.最小隙間.値() - 0.10).abs() < 1.0e-6);
}

impl grid::遠景格子 {
    fn from試験の高さ7メートルの平面() -> Self {
        let 諸元 = 高さ場諸元::try_new(大域メートル::new(-25.0), 大域メートル::new(-25.0), メートル::new(1.5625), 33, 33);
        let Ok(諸元) = 諸元 else {
            panic!("試験の高さ場諸元が不正");
        };
        let Ok(高さ場) = 高さ場::try_new(諸元, vec![メートル::new(7.0); 33 * 33]) else {
            panic!("試験の高さ場が不正");
        };
        let Ok(格子) = Self::try_from高さ場(高さ場) else {
            panic!("試験の遠景格子が不正");
        };
        格子
    }
}
