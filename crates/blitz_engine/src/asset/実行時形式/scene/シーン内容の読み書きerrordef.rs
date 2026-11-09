//! シーン内容(描画対象・メッシュ・スキン・アニメーション・材質)の読み書きで返す失敗型。
//! 形式の約束を破った失敗は要素ごとの群に分け、他の型の生成が拒んだ失敗は`#[from]`で直下に包む。後者を群の下へ置くと、`?`が2段の変換を要するためである。
//! バイト列の境界の失敗は包んで運ぶ。共通ヘッダーの失敗は含まない。
//! バイト列の失敗は群に持たせず、この列挙の直下にだけ置く。要素ごとの読み書きの関数はバイト列も読み書きするので、群に持たせると同じ失敗が`バイト列(…)`と`メッシュ(バイト列(…))`の2つの形になるためである。

use super::super::バイト列の読み書きerrordef::バイト列の読み書きError;
use super::super::材質割当の確認errordef::材質割当の確認Error;
use crate::asset::instance::インスタンス群の生成Error;
use crate::asset::テクスチャの格納::格納済みテクスチャの生成Error;
use crate::asset::地形詳細段のメッシュ群::地形LODメッシュ群の生成Error;
use crate::asset::{TRSの成分の生成Error, アニメーションクリップの生成Error, ジョイントの生成Error, チャンネルの生成Error, メッシュ頂点属性の生成Error};
use crate::静的物理形状::静的物理形状の生成Error;

#[path = "シーン内容の読み書きerrordef/アニメーションの読み書きerrordef.rs"]
mod アニメーションの読み書きerrordef;
#[path = "シーン内容の読み書きerrordef/スキンの読み書きerrordef.rs"]
mod スキンの読み書きerrordef;
#[path = "シーン内容の読み書きerrordef/メッシュの読み書きerrordef.rs"]
mod メッシュの読み書きerrordef;
#[path = "シーン内容の読み書きerrordef/描画対象の読み書きerrordef.rs"]
mod 描画対象の読み書きerrordef;
#[path = "シーン内容の読み書きerrordef/材質の読み書きerrordef.rs"]
mod 材質の読み書きerrordef;

pub use アニメーションの読み書きerrordef::アニメーションの読み書きError;
pub use スキンの読み書きerrordef::スキンの読み書きError;
pub use メッシュの読み書きerrordef::メッシュの読み書きError;
pub use 描画対象の読み書きerrordef::描画対象の読み書きError;
pub use 材質の読み書きerrordef::材質の読み書きError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum シーン内容の読み書きError {
    #[error(transparent)]
    バイト列(#[from] バイト列の読み書きError),
    #[error(transparent)]
    描画対象(#[from] 描画対象の読み書きError),
    #[error(transparent)]
    メッシュ(#[from] メッシュの読み書きError),
    #[error(transparent)]
    スキン(#[from] スキンの読み書きError),
    #[error(transparent)]
    アニメーション(#[from] アニメーションの読み書きError),
    #[error(transparent)]
    材質(#[from] 材質の読み書きError),
    #[error("地形LODメッシュ群が条件を満たさない: {0}")]
    地形LODメッシュ群不正(#[from] 地形LODメッシュ群の生成Error),
    #[error("インスタンス群が条件を満たさない: {0}")]
    インスタンス群不正(#[from] インスタンス群の生成Error),
    #[error("テクスチャの格納が条件を満たさない: {0}")]
    格納済みテクスチャ不正(#[from] 格納済みテクスチャの生成Error),
    #[error("プリミティブ列と材質集合が条件を満たさない: {0}")]
    材質割当不正(#[from] 材質割当の確認Error),
    #[error("メッシュ頂点属性が条件を満たさない: {0}")]
    メッシュ頂点属性不正(#[from] メッシュ頂点属性の生成Error),
    #[error("静的TRSが条件を満たさない: {0}")]
    静的TRS不正(#[from] TRSの成分の生成Error),
    #[error("キーフレームの値が条件を満たさない: {0}")]
    キーフレームの値が不正(TRSの成分の生成Error),
    #[error("ジョイントが条件を満たさない: {0}")]
    ジョイント不正(#[from] ジョイントの生成Error),
    #[error("アニメーションクリップが条件を満たさない: {0}")]
    アニメーションクリップ不正(#[from] アニメーションクリップの生成Error),
    #[error("アニメーションのチャンネルが条件を満たさない: {0}")]
    チャンネル不正(#[from] チャンネルの生成Error),
    #[error("静的物理形状が条件を満たさない: {0}")]
    静的物理形状不正(#[from] 静的物理形状の生成Error),
}
