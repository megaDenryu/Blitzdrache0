//! 音の世界の核。担当するのは、音の波形(標本化周波数・チャンネルの数・16ビットの標本の列)と、WAV のバイト列から音の波形を読むことと、声の混ぜ手(音の出口の形へ波形を書き込む計算)である。
//! OS も機器もカタログもゲームも台詞も知らない。ベイクの側(人物定義の核・書き出し・アセットのコンパイラ)とエンジンの実行時形式は、この核だけを知る。混ぜ手を機器から離すのは、動画のための書き出しで同じ混ぜ手を機器を通さずに使うためである。
//! 参照: `_doc/設計/声の再生の最小の通しの実装の設計.md` の判断1・判断3・判断7

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[path = "wavの中身def.rs"]
mod wavの中身def;
#[path = "wavを読めないerror.rs"]
mod wavを読めないerror;
#[path = "チャンネルの数def.rs"]
mod チャンネルの数def;
#[path = "共有される標本列def.rs"]
mod 共有される標本列def;
#[path = "声の混ぜ手def.rs"]
mod 声の混ぜ手def;
#[path = "標本化周波数def.rs"]
mod 標本化周波数def;
#[path = "音の出口の形def.rs"]
mod 音の出口の形def;
#[path = "音の波形def.rs"]
mod 音の波形def;
#[path = "音の波形の作成error.rs"]
mod 音の波形の作成error;

pub use wavを読めないerror::WAVを読めないError;
pub use チャンネルの数def::チャンネルの数;
pub use 声の混ぜ手def::声の混ぜ手;
pub use 標本化周波数def::標本化周波数;
pub use 音の出口の形def::音の出口の形;
pub use 音の波形def::音の波形;
pub use 音の波形の作成error::音の波形の作成Error;
