//! 材質特徴集合の生値の回帰テスト。担当するのは、テクスチャの有無から3ビットの生値が確定した値で導かれることである。

use crate::材質特徴集合;

#[test]
fn テクスチャの有無から確定した3ビットを導出する() {
    let 事例一覧: [(bool, bool, bool, u32); 8] = [
        (false, false, false, 0),
        (true, false, false, 1),
        (false, true, false, 2),
        (true, true, false, 3),
        (false, false, true, 4),
        (true, false, true, 5),
        (false, true, true, 6),
        (true, true, true, 7),
    ];
    for (ベースカラー有, 金属粗さ有, 法線有, 期待) in 事例一覧 {
        let 特徴 = 材質特徴集合::fromテクスチャの有無(ベースカラー有, 金属粗さ有, 法線有);
        assert_eq!(特徴.生値(), 期待);
        assert_eq!(特徴.ベースカラーテクスチャ有(), ベースカラー有);
        assert_eq!(特徴.金属粗さテクスチャ有(), 金属粗さ有);
        assert_eq!(特徴.法線テクスチャ有(), 法線有);
    }
}
