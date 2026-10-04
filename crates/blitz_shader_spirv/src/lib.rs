//! Slangのシェーダーをビルド時にSPIR-Vへコンパイルし、そのバイト列を公開するクレート。
//!
//! 実行時の処理を持たず、blitz_renderを知らない。バイト列から描画に要るシェーダーを組むのは使う側である。
//! ビルドスクリプトとバイト列を同じクレートに置くのは、`include_bytes!`が読む`OUT_DIR`がクレートごとに分かれるためである。
//! モジュールは、バイト列を使う描画と計算の機能ごとに分ける。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断11」。

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[path = "コンピュートシェーダー.rs"]
mod コンピュートシェーダー;
#[path = "画素段.rs"]
mod 画素段;
#[path = "頂点段.rs"]
mod 頂点段;

pub use コンピュートシェーダー::コンピュートシェーダーのSPIRV;
pub use 画素段::画素段のSPIRV;
pub use 頂点段::頂点段のSPIRV;

#[path = "eguiの描画.rs"]
pub mod eguiの描画;
#[path = "xpbdの並列方式の計測.rs"]
pub mod xpbdの並列方式の計測;
#[path = "クラスタ選別.rs"]
pub mod クラスタ選別;
#[path = "シャドウ.rs"]
pub mod シャドウ;
#[path = "シーン描画.rs"]
pub mod シーン描画;
#[path = "スキニング.rs"]
pub mod スキニング;
#[path = "光のにじみ.rs"]
pub mod 光のにじみ;
#[path = "大気のベイク済み画像.rs"]
pub mod 大気のベイク済み画像;
#[path = "局所可視性.rs"]
pub mod 局所可視性;
#[path = "布.rs"]
pub mod 布;
#[path = "明るさの圧縮.rs"]
pub mod 明るさの圧縮;
#[path = "時間再構成.rs"]
pub mod 時間再構成;
#[path = "派生表現.rs"]
pub mod 派生表現;
#[path = "点光源の影.rs"]
pub mod 点光源の影;
#[path = "空.rs"]
pub mod 空;
#[path = "粒子.rs"]
pub mod 粒子;
#[path = "自動露出.rs"]
pub mod 自動露出;
#[path = "遠方環境.rs"]
pub mod 遠方環境;
