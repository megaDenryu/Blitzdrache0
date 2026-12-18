//! @purpose @explain レンダラーの生成手順。シーンも描くレンダラーの生成はビルダー`レンダラーの作り方`を、UIだけを描くレンダラーの生成は`uiだけを描くレンダラーの生成`を通す。
//! どちらも、インスタンス〜スワップチェーンを`コア資源`で、転送環境・フレーム進行・GPU計測・開発用UIを`シーンの側に依らない資源`で作る。シーンも描くレンダラーの生成は、残りの資源を`シーンの資源の組み立て`へ委ねる。

#[path = "generate/assemble.rs"]
mod assemble;
#[path = "generate/uiだけを描くレンダラーの生成.rs"]
mod uiだけを描くレンダラーの生成;
#[path = "generate/コア資源.rs"]
mod コア資源;
#[path = "generate/シーンの側に依らない資源def.rs"]
mod シーンの側に依らない資源def;
#[path = "generate/シーンの資源の組み立て.rs"]
mod シーンの資源の組み立て;
#[path = "generate/パス別gpu計測の指定def.rs"]
mod パス別gpu計測の指定def;
#[path = "generate/レンダラーの作り方def.rs"]
mod レンダラーの作り方def;
#[path = "generate/レンダラーの生成条件def.rs"]
mod レンダラーの生成条件def;
#[path = "generate/空中遠近合成の有無def.rs"]
mod 空中遠近合成の有無def;
#[path = "generate/簡単な描き方の有無def.rs"]
mod 簡単な描き方の有無def;
#[path = "generate/粒子の素材の指定def.rs"]
mod 粒子の素材の指定def;
#[path = "generate/組み立てたシーンの資源def.rs"]
mod 組み立てたシーンの資源def;

pub use レンダラーの作り方def::レンダラーの作り方;
pub use レンダラーの生成条件def::レンダラーの生成条件;
pub use 空中遠近合成の有無def::空中遠近合成の有無;
pub use 簡単な描き方の有無def::簡単な描き方の有無;

use crate::error::{レンダラーError, 生成要求不一致Error};
use crate::フレーム構成def::{フレームの処理位置, フレーム構成};

/// @explain 渡した素材に必要な処理位置をすべてフレーム構成が含むかを確認する。素材ごとの有無をbool値の列で受けないのは、
/// どのbool値がどの素材かを並び順でしか区別できず、取り違えても型検査が通ってしまうためである。
pub(in crate::renderer) fn checkフレーム構成が素材に必要な処理位置を持つか(構成: &フレーム構成, 素材に必要な処理位置: impl IntoIterator<Item = フレームの処理位置>) -> Result<(), レンダラーError> {
    for 処理位置 in 素材に必要な処理位置 {
        if !構成.含むか(処理位置) {
            return Err(生成要求不一致Error::フレーム構成素材不一致(処理位置).into());
        }
    }
    Ok(())
}
