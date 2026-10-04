//! 世界級の遠景の有無と明示境界を使わない起動引数の組み合わせで、距離区分の割り当てが変わるのは遠景があって明示境界を使う組み合わせだけであり、
//! 影の一辺は確定の前も後も起動引数で上書きした値のまま保たれることを、ゲームの起動の組み立てで確かめる試験。

use blitz_render::cascade::影の一辺解像度;

use super::ゲームの起動の組み立ての定義::ゲームの起動の組み立て;

#[test]
fn 遠景の有無と明示境界を使わない起動引数の組み合わせで距離区分の割り当てだけが変わる() {
    for 世界級の遠景があるか in [false, true] {
        for 明示境界を使わないか in [false, true] {
            let mut 引数: Vec<String> = ["--scene", "terrain_origin", "--shadow-resolution", "512", "--caster-margin", "12", "--max-shadow-distance", "80"]
                .iter()
                .map(|文字列| (*文字列).to_string())
                .collect();
            if 明示境界を使わないか {
                引数.push("--no-explicit-shadow-bands".to_string());
            }
            let mut 組 = ゲームの起動の組み立て::起動引数から組む(&引数);
            let 確定前 = 組.ライティング().多段設定().割り当て();
            let 一辺 = 組.影の一辺解像度();
            組.距離区分の分け方を確定する(世界級の遠景があるか);
            let 確定後 = 組.ライティング().多段設定();
            let 期待する割り当て = if 世界級の遠景があるか && !明示境界を使わないか {
                blitz_appearance::大規模世界の距離区分の割り当てを作る()
            } else {
                確定前
            };
            assert_eq!(format!("{:?}", 確定後.割り当て()), format!("{期待する割り当て:?}"));
            assert_eq!(一辺, 影の一辺解像度::生成する(512).unwrap());
            assert_eq!(組.影の一辺解像度(), 一辺);
            assert_eq!(確定後.解像度(), 一辺);
        }
    }
}
