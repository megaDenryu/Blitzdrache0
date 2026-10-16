//! ピクセル読み戻し用のホスト可視バッファ確保と、読み戻し画像への変換。
//! GPU同期(フェンス待機)を伴うためスモーク用途と文書化する。
//! 参照: `_doc/開発スレッド/開発スレッド_2026-07-20_M0実装.md`「判断9」。

#[path = "readback/buffer.rs"]
mod buffer;
#[path = "readback/read.rs"]
mod read;
#[path = "readback/target.rs"]
mod target;
#[path = "readback/読み戻しの書き込み先def.rs"]
mod 読み戻しの書き込み先def;
#[path = "readback/読み戻しバッファ置き場def.rs"]
mod 読み戻しバッファ置き場def;
#[cfg(test)]
#[path = "readback/読み戻し先tests.rs"]
mod 読み戻し先tests;

pub(crate) use read::読み戻し画像の読み出し元;
pub(crate) use target::{読み戻しの転送元Kind, 読み戻し対象, 読み戻す3Dのパスの画像};
pub(crate) use 読み戻しの書き込み先def::読み戻しの書き込み先;
pub(crate) use 読み戻しバッファ置き場def::読み戻しバッファ置き場;
