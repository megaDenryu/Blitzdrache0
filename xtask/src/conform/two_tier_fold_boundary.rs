//! @contract @purpose 二段の位置の2つの口が、それぞれ呼んでよい境界の外で呼ばれていないかの検査(剛体の状態と接触の判断3の2026-09-08と2026-09-09の実装の細目の機械強制)。
//! 畳む口(和を単精度へ畳む)を呼んでよい境界は、GPU境界(`gpuレイアウト/rigid/`のバイト列化)と、`配置`が持つ描画の変換の生成(`剛体の状態と作用/placement.rs`)の2つである。
//! 読み口(基準原点を選ぶための粗い位置)を呼んでよいのは、衝突の問い合わせの基準原点のモジュール(`contact/衝突の問い合わせの基準原点def.rs`とその子)だけである。
//! それ以外のファイルにどちらかの口の呼び出しが現れたら、CPUの物理の途中で2段を1本の単精度へ落とす経路が入ったことになる。
//! Rustの可視性は先祖のモジュールへしか絞れず、境界が別のモジュールの木にあるため、可視性の代わりにこの検査が限定を課す。
//! 注意: 検出パターンの文字列をこのファイルに連続して書くと自分自身を違反として検出するため、分割リテラルの連結で回避する。

use std::path::Path;

use super::violation::違反;
use super::原文の字句解析::コードだけの行一覧;

// @explain 口1つの文字列と、その口を呼んでよいファイル(リポジトリルートからの相対パス。型の定義とテストを含む)と、違反の文言。
struct 限定する口 {
    文字列: &'static str,
    許可するファイル一覧: &'static [&'static str],
    違反の文言: &'static str,
}

const 畳む口: 限定する口 = 限定する口 {
    文字列: concat!("境界用に", "畳んだ位置"),
    許可するファイル一覧: &[
        "crates/blitz_math/src/frame/two_tier_position.rs",
        "crates/blitz_math/src/テストツール/往復/二段の位置と位置.rs",
        "crates/blitz_sim/src/剛体の状態と作用/placement.rs",
        "crates/blitz_sim/src/gpuレイアウト/rigid/運動状態のバイト列.rs",
        "crates/blitz_sim/src/gpuレイアウト/rigid/前の状態のバイト列.rs",
    ],
    違反の文言: "二段の位置を単精度へ畳む口を境界の外で呼んでいる(2段の意味を保つ演算を使う)",
};

const 読み口: 限定する口 = 限定する口 {
    文字列: concat!("基準原点を選ぶ", "ための粗い位置"),
    許可するファイル一覧: &[
        "crates/blitz_math/src/frame/two_tier_position_algebra.rs",
        "crates/blitz_math/src/テストツール/仕様/二段の位置の生成と繰り上げ.rs",
        "crates/blitz_math/src/テストツール/往復/二段の位置と位置.rs",
        "crates/blitz_sim/src/contact/衝突の問い合わせの基準原点def.rs",
        "crates/blitz_sim/src/contact/衝突の問い合わせの基準原点def/",
    ],
    違反の文言: "二段の位置の粗い位置の読み口を衝突の問い合わせの基準原点の外で呼んでいる(基準原点の型を通す)",
};

impl 限定する口 {
    fn 許可するファイルか(&self, パス: &Path) -> bool {
        let 文字列 = パス.to_string_lossy().replace('\\', "/");
        self.許可するファイル一覧.iter().any(|許可| if 許可.ends_with('/') { 文字列.contains(許可) } else { 文字列.ends_with(許可) })
    }

    fn 検査する(&self, パス: &Path, 内容: &str) -> Vec<違反> {
        if self.許可するファイルか(パス) {
            return Vec::new();
        }
        コードだけの行一覧(内容)
            .iter()
            .enumerate()
            .filter(|(_, 行)| 行.contains(self.文字列))
            .map(|(添字, _)| 違反::行単位(パス.to_path_buf(), 添字 + 1, self.違反の文言.to_string()))
            .collect()
    }
}

pub fn 二段の位置の口を検査する(パス: &Path, 内容: &str) -> Vec<違反> {
    let mut 違反一覧 = 畳む口.検査する(パス, 内容);
    違反一覧.extend(読み口.検査する(パス, 内容));
    違反一覧
}
