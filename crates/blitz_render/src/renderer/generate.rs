//! レンダラーの生成手順。生成はビルダー`レンダラーの作り方`を通す。インスタンス〜スワップチェーンは`コア資源`、残りの資源は`フレーム資源の組み立て`へ委ねる。

#[path = "generate/assemble.rs"]
mod assemble;
#[path = "generate/コア資源.rs"]
mod コア資源;
#[path = "generate/フレーム資源.rs"]
mod フレーム資源;
#[path = "generate/フレーム資源の組み立て.rs"]
mod フレーム資源の組み立て;
#[path = "generate/レンダラーの作り方def.rs"]
mod レンダラーの作り方def;
#[cfg(test)]
#[path = "generate/レンダラーの生成tests.rs"]
mod レンダラーの生成tests;
#[path = "generate/レンダラーの生成条件def.rs"]
mod レンダラーの生成条件def;
#[path = "generate/空中遠近合成の有無def.rs"]
mod 空中遠近合成の有無def;
#[path = "generate/簡単な描き方の有無def.rs"]
mod 簡単な描き方の有無def;
#[path = "generate/粒子と重ね描きの指定def.rs"]
mod 粒子と重ね描きの指定def;

pub use レンダラーの作り方def::レンダラーの作り方;
pub use レンダラーの生成条件def::レンダラーの生成条件;
pub use 空中遠近合成の有無def::空中遠近合成の有無;
pub use 簡単な描き方の有無def::簡単な描き方の有無;

use crate::error::{レンダラーError, 生成要求不一致Error};
use crate::フレーム構成def::{フレームの処理位置, フレーム構成};

/// 渡した素材が要る処理位置をすべてフレーム構成が含むかを確かめる。素材ごとの有無を真偽の並びで受けないのは、
/// どの真偽がどの素材かを並び順でしか区別できず、取り違えても型が通るためである。
pub(in crate::renderer) fn checkフレーム構成が素材の要る処理位置を持つか(構成: &フレーム構成, 素材が要る処理位置: impl IntoIterator<Item = フレームの処理位置>) -> Result<(), レンダラーError> {
    for 処理位置 in 素材が要る処理位置 {
        if !構成.含むか(処理位置) {
            return Err(生成要求不一致Error::フレーム構成素材不一致(処理位置).into());
        }
    }
    Ok(())
}
