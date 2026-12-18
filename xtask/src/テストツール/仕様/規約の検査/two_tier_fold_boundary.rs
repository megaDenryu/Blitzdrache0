//! @contract @see 二段の位置の2つの関数が、呼んでよい境界の外で呼ばれると違反になることを確かめる。
//! 参照: `.claude/規約/検査とコード健康診断.md` の「機械的強制（変更禁止の設定）」の二段の位置の和を単精度へ畳む関数と粗い位置を読む関数の呼び出しの限定

use std::path::Path;

use crate::conform::two_tier_fold_boundary::二段の位置の口を検査する;

const 畳む関数の名前: &str = concat!("境界用に", "畳んだ位置");
const 読む関数の名前: &str = concat!("基準原点を選ぶ", "ための粗い位置");

struct 呼び出し場所の見本 {
    名前: &'static str,
    パス: &'static str,
    期待する違反の件数: usize,
}

fn 呼び出しの原文(関数の名前: &str) -> String {
    format!("let 位置 = 配置.重心の位置().{関数の名前}();\n")
}

fn 見本ごとに違反の件数を確かめる(関数の名前: &str, 見本一覧: &[呼び出し場所の見本]) {
    let 原文 = 呼び出しの原文(関数の名前);
    for 見本 in 見本一覧 {
        assert_eq!(二段の位置の口を検査する(Path::new(見本.パス), &原文).len(), 見本.期待する違反の件数, "{}", 見本.名前);
    }
}

#[test]
fn 和を単精度へ畳む関数はgpu境界と配置の描画の変換の生成の外で呼ぶと違反になる() {
    見本ごとに違反の件数を確かめる(
        畳む関数の名前,
        &[
            呼び出し場所の見本 {
                名前: "接触の細分の予測は違反",
                パス: "crates/blitz_sim/src/contact/pipeline/細分の予測.rs",
                期待する違反の件数: 1,
            },
            呼び出し場所の見本 {
                名前: "剛体のxpbdは違反",
                パス: "crates/blitz_sim/src/剛体のxpbd/前の状態def.rs",
                期待する違反の件数: 1,
            },
            呼び出し場所の見本 {
                名前: "配置の描画の変換の生成は許す",
                パス: "crates/blitz_sim/src/剛体の状態と作用/placement.rs",
                期待する違反の件数: 0,
            },
            呼び出し場所の見本 {
                名前: "gpu境界のバイト列化は許す",
                パス: "crates/blitz_sim/src/gpuレイアウト/rigid/運動状態のバイト列.rs",
                期待する違反の件数: 0,
            },
            呼び出し場所の見本 {
                名前: "逆斜線区切りのパスの二段の位置の定義は許す",
                パス: r"crates\blitz_math\src\frame\two_tier_position.rs",
                期待する違反の件数: 0,
            },
        ],
    );
}

#[test]
fn 粗い位置を読む関数は衝突の問い合わせの基準原点のモジュールと型の定義の外で呼ぶと違反になる() {
    見本ごとに違反の件数を確かめる(
        読む関数の名前,
        &[
            呼び出し場所の見本 {
                名前: "接触の細分の予測は違反",
                パス: "crates/blitz_sim/src/contact/pipeline/細分の予測.rs",
                期待する違反の件数: 1,
            },
            呼び出し場所の見本 {
                名前: "配置の描画の変換の生成も違反",
                パス: "crates/blitz_sim/src/剛体の状態と作用/placement.rs",
                期待する違反の件数: 1,
            },
            呼び出し場所の見本 {
                名前: "衝突の問い合わせの基準原点の定義は許す",
                パス: "crates/blitz_sim/src/contact/衝突の問い合わせの基準原点def.rs",
                期待する違反の件数: 0,
            },
            呼び出し場所の見本 {
                名前: "基準原点のモジュールの下のファイルは許す",
                パス: r"crates\blitz_sim\src\contact\衝突の問い合わせの基準原点def\対tests.rs",
                期待する違反の件数: 0,
            },
            呼び出し場所の見本 {
                名前: "二段の位置の代数の定義は許す",
                パス: "crates/blitz_math/src/frame/two_tier_position_algebra.rs",
                期待する違反の件数: 0,
            },
        ],
    );
}
