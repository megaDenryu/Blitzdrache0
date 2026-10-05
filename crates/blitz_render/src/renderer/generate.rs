//! レンダラーの生成手順。生成はビルダー`レンダラーの作り方`を通す。インスタンス〜スワップチェーンは`core_setup`、残りの資源は`generate_resources`へ委ねる。

mod assemble;
mod core_setup;
mod frame_resources;
mod generate_resources;
#[cfg(test)]
mod generate_tests;
#[path = "generate/レンダラーの作り方の定義.rs"]
mod レンダラーの作り方の定義;
#[path = "generate/レンダラーの生成条件の定義.rs"]
mod レンダラーの生成条件の定義;
#[path = "generate/空中遠近合成の有無の定義.rs"]
mod 空中遠近合成の有無の定義;
#[path = "generate/起動時に載せる描画シーンの定義.rs"]
mod 起動時に載せる描画シーンの定義;

pub use レンダラーの作り方の定義::レンダラーの作り方;
pub use レンダラーの生成条件の定義::レンダラーの生成条件;
pub use 空中遠近合成の有無の定義::空中遠近合成の有無;
pub use 起動時に載せる描画シーンの定義::起動時に載せる描画シーン;

use crate::error::{レンダラーエラー, 生成要求不一致エラー};
use crate::frame_composition::{フレームの処理位置, フレーム構成};

fn 構成と素材を検査する(構成: &フレーム構成, スキンあり: bool, 布あり: bool, 粒子あり: bool) -> Result<(), レンダラーエラー> {
    let 対応 = [(スキンあり, フレームの処理位置::スキニング), (布あり, フレームの処理位置::布シミュレーション), (粒子あり, フレームの処理位置::粒子)];
    for (素材あり, 処理位置) in 対応 {
        if 素材あり && !構成.含むか(処理位置) {
            return Err(生成要求不一致エラー::フレーム構成素材不一致(処理位置).into());
        }
    }
    Ok(())
}
