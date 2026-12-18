//! @explain 仮想リソースのハンドル型2種（画像・バッファ）。

#[path = "handle/バッファハンドルdef.rs"]
mod バッファハンドルdef;
#[path = "handle/画像ハンドルdef.rs"]
mod 画像ハンドルdef;

pub(crate) use バッファハンドルdef::バッファハンドル;
pub(crate) use 画像ハンドルdef::画像ハンドル;
