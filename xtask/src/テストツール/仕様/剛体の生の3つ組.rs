//! 剛体のモジュール群で単精度の3つ組を宣言していないかの検査が守る仕様。
//! 参照: CLAUDE.md「機械的強制」の剛体のモジュール群での単精度の3つ組の宣言禁止(剛体の状態と接触の判断5)

use std::path::Path;

use crate::conform::剛体の生の3つ組::剛体の単精度3つ組宣言を検査する;

#[test]
fn 剛体のモジュール群で単精度の3つ組を宣言すると違反になりGPUのバイト列化や他のクレートは違反にしない() {
    let 原文 = concat!("let 成分: [f32", "; 3] = [0.0; 3];\n");
    assert_eq!(剛体の単精度3つ組宣言を検査する(Path::new("crates/blitz_sim/src/剛体のxpbd/predictor.rs"), 原文).len(), 1);
    assert_eq!(剛体の単精度3つ組宣言を検査する(Path::new("crates/blitz_sim/src/contact/非貫通.rs"), 原文).len(), 1);
    assert_eq!(剛体の単精度3つ組宣言を検査する(Path::new("crates/blitz_sim/src/剛体の状態と作用.rs"), 原文).len(), 1);
    assert!(剛体の単精度3つ組宣言を検査する(Path::new("crates/blitz_sim/src/gpuレイアウト/rigid.rs"), 原文).is_empty());
    assert!(剛体の単精度3つ組宣言を検査する(Path::new("crates/blitz_collision/src/高さ場/contact/cell.rs"), 原文).is_empty());
    assert!(剛体の単精度3つ組宣言を検査する(Path::new("crates/blitz_sim/src/剛体の状態と作用/body.rs"), "let 位置 = 位置::生成する(x, y, z);\n").is_empty());
}
