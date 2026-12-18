//! @explain 用途(usage)語彙: 画像用途・バッファ用途と、各用途→同期状態の写像。

#[path = "usage/バッファ用途def.rs"]
mod バッファ用途def;
#[path = "usage/バッファ用途の写像.rs"]
pub(crate) mod バッファ用途の写像;
#[path = "usage/画像用途def.rs"]
mod 画像用途def;
#[path = "usage/画像用途の写像.rs"]
pub(crate) mod 画像用途の写像;

pub(crate) use バッファ用途def::バッファ用途;
pub(crate) use 画像用途def::画像用途;
