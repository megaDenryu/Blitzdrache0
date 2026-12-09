//! 音の世界の出口。担当するのは、OS の音の出口(Windows では WASAPI)を開くことと、混ぜ手を回す専用のスレッドと、主スレッドから声を鳴らす・止める指示を受け取ることである。
//! カタログ・ゲーム・台詞を知らない。cpal を名指すのは、Windows のビルドだけに入る1つのモジュールに限る。
//! 参照: `_doc/設計/声の再生の最小の通しの実装の設計.md` の判断1・判断2・判断7

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[path = "音の世界def.rs"]
mod 音の世界def;
#[path = "音の出口を開けないerror.rs"]
mod 音の出口を開けないerror;

pub use 音の世界def::音の世界;
pub use 音の出口を開けないerror::音の出口を開けないError;
