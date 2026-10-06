//! ピクセル読み戻し用のホスト可視バッファ確保と、読み戻し画像への変換。
//! GPU同期(フェンス待機)を伴うためスモーク用途と文書化する。
//! 参照: `_doc/開発スレッド/開発スレッド_2026-07-20_M0実装.md`「判断9」。

mod buffer;
mod read;
mod target;
#[cfg(test)]
mod target_tests;
#[path = "読み戻しの書き込み先の定義.rs"]
mod 読み戻しの書き込み先の定義;
#[path = "読み戻しバッファの置き場の定義.rs"]
mod 読み戻しバッファの置き場の定義;

pub(crate) use read::読み戻し画像の読み出し元;
pub(crate) use target::読み戻し対象;
pub(crate) use 読み戻しの書き込み先の定義::読み戻しの書き込み先;
pub(crate) use 読み戻しバッファの置き場の定義::読み戻しバッファの置き場;
