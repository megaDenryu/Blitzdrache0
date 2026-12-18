//! @proof @explain 区画の外枠: 本体の区画1つの、種類と内容のバイト列の組。
//! 外枠の種類の番号と内容のバージョンを検査して1回だけ作り、読み手へは検査済みの値で渡す。

use super::シーンのファイルのreadError;
use super::区画kind::区画Kind;
use super::詰めたバージョンdef::詰めたバージョン;

// @proof @contract 区画の外枠とは、このエディターが読める種類と、内容のバイト列の組のことである。内容のバージョンは、その種類が読み書きするバージョンと一致したものだけが外枠になる。
pub(super) struct 区画の外枠<'内容> {
    種類: 区画Kind,
    内容: &'内容 [u8],
}

impl<'内容> 区画の外枠<'内容> {
    // @explain @contract 外枠の種類の番号と内容のバージョンを検査して作る。知らない種類と、その種類が読み書きするバージョンと違う内容は拒む。
    pub(super) fn try_new(種類の番号: u16, 内容のバージョン: 詰めたバージョン, 内容: &'内容 [u8]) -> Result<Self, シーンのファイルのreadError> {
        let 種類 = 区画Kind::try_from番号(種類の番号)?;
        種類.check内容のバージョン(内容のバージョン)?;
        Ok(Self { 種類, 内容 })
    }

    pub(super) fn 種類(&self) -> 区画Kind {
        self.種類
    }

    pub(super) fn 内容(&self) -> &'内容 [u8] {
        self.内容
    }
}
