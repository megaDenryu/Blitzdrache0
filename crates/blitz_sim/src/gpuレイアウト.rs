//! GPUバッファレイアウト定義(判断52・54): std430前提のバイト列組み立て。
//! blitz_renderのslangシェーダーがこの仕様に合わせて読む(親の実装)。
//! 剛体の4つのバッファの契約(判断22)は`rigid`が持ち、ここから同じ名前で公開する。

#[cfg(test)]
#[path = "gpuレイアウト/gpuレイアウトtests.rs"]
mod gpuレイアウトtests;
#[path = "gpuレイアウト/rigid.rs"]
pub mod rigid;
#[path = "gpuレイアウト/xpbd.rs"]
pub mod xpbd;
#[cfg(test)]
#[path = "gpuレイアウト/拘束グラフの表現tests.rs"]
mod 拘束グラフの表現tests;
#[path = "gpuレイアウト/粒子のバイト列.rs"]
mod 粒子のバイト列;
#[path = "gpuレイアウト/表面流のバイト列.rs"]
mod 表面流のバイト列;
#[cfg(test)]
#[path = "gpuレイアウト/表面流のバイト列tests.rs"]
mod 表面流のバイト列tests;

pub use 粒子のバイト列::to粒子バイト列;
pub use 表面流のバイト列::to表面流バイト列;
