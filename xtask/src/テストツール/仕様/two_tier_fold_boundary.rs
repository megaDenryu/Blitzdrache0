//! 二段の位置の2つの口が、呼んでよい境界の外で呼ばれると違反になることを確かめる。
//! 参照: CLAUDE.md「機械的強制」の二段の位置の和を単精度へ畳む口と粗い位置の読み口の呼び出しの限定

use std::path::Path;

use crate::conform::two_tier_fold_boundary::二段の位置の口を検査する;

const 畳む口の文字列: &str = concat!("境界用に", "畳んだ位置");
const 読み口の文字列: &str = concat!("基準原点を選ぶ", "ための粗い位置");

fn 呼び出しの原文(口の文字列: &str) -> String {
    format!("let 位置 = 配置.重心の位置().{口の文字列}();\n")
}

#[test]
fn 和を単精度へ畳む口は_gpu_境界と配置の描画の変換の生成の外で呼ぶと違反になる() {
    let 原文 = 呼び出しの原文(畳む口の文字列);
    assert_eq!(二段の位置の口を検査する(Path::new("crates/blitz_sim/src/contact/pipeline/細分の予測.rs"), &原文).len(), 1);
    assert_eq!(二段の位置の口を検査する(Path::new("crates/blitz_sim/src/剛体のxpbd/前の状態def.rs"), &原文).len(), 1);
    assert!(二段の位置の口を検査する(Path::new("crates/blitz_sim/src/剛体の状態と作用/placement.rs"), &原文).is_empty());
    assert!(二段の位置の口を検査する(Path::new("crates/blitz_sim/src/gpuレイアウト/rigid/運動状態のバイト列.rs"), &原文).is_empty());
    assert!(二段の位置の口を検査する(Path::new(r"crates\blitz_math\src\frame\two_tier_position.rs"), &原文).is_empty());
}

#[test]
fn 粗い位置の読み口は衝突の問い合わせの基準原点のモジュールと型の定義の外で呼ぶと違反になる() {
    let 原文 = 呼び出しの原文(読み口の文字列);
    assert_eq!(二段の位置の口を検査する(Path::new("crates/blitz_sim/src/contact/pipeline/細分の予測.rs"), &原文).len(), 1);
    assert_eq!(二段の位置の口を検査する(Path::new("crates/blitz_sim/src/剛体の状態と作用/placement.rs"), &原文).len(), 1);
    assert!(二段の位置の口を検査する(Path::new("crates/blitz_sim/src/contact/衝突の問い合わせの基準原点def.rs"), &原文).is_empty());
    assert!(二段の位置の口を検査する(Path::new(r"crates\blitz_sim\src\contact\衝突の問い合わせの基準原点def\対tests.rs"), &原文).is_empty());
    assert!(二段の位置の口を検査する(Path::new("crates/blitz_math/src/frame/two_tier_position_algebra.rs"), &原文).is_empty());
}
