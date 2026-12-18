//! @contract 箱の塔の決定性の回帰テスト(判断18)。担当するのは、同一入力の2回の実行が全剛体の配置と速度でビット一致することである。

use crate::テストツール::箱の塔の場面test準備::箱の塔の場面を作る;

#[test]
fn 同じ入力の二回の実行が全剛体の配置と速度でビット一致する() {
    let (mut 工程1, mut 台帳1, 箱id一覧, _) = 箱の塔の場面を作る(10, false);
    let (mut 工程2, mut 台帳2, _, _) = 箱の塔の場面を作る(10, false);

    for _ in 0..100 {
        let Ok(()) = 工程1.try_一刻み進める(&mut 台帳1) else {
            panic!();
        };
        let Ok(()) = 工程2.try_一刻み進める(&mut 台帳2) else {
            panic!();
        };
    }

    for &id in &箱id一覧 {
        let Ok(b1) = 台帳1.try_参照する(id) else {
            panic!();
        };
        let Ok(b2) = 台帳2.try_参照する(id) else {
            panic!();
        };
        let p1 = b1.配置().重心の位置().倍精度で評価した位置();
        let p2 = b2.配置().重心の位置().倍精度で評価した位置();
        assert_eq!(p1.x().値().to_bits(), p2.x().値().to_bits());
        assert_eq!(p1.y().値().to_bits(), p2.y().値().to_bits());
        assert_eq!(p1.z().値().to_bits(), p2.z().値().to_bits());
        let (v1, v2) = (b1.try_速度().ok(), b2.try_速度().ok());
        assert_eq!(v1, v2);
    }
}
