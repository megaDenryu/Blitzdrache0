//! 画像のバイト列の解決器: 画像の符号化したバイト列を、bufferView・data: の URI・外部の参照のどれかから取る。

use gltf::{Image, image::Source};

use crate::{外部の参照の中身Map, 外部の参照の解決Error, 書かれた参照, 解決したバッファ};

/// 画像のバイト列の解決器とは、解決したバッファと外部の参照の中身の表を持ち、画像の符号化したバイト列を取る値のことである。
pub(crate) struct 画像のバイト列の解決器<'a> {
    バッファ: &'a 解決したバッファ,
    中身map: &'a 外部の参照の中身Map,
}

impl<'a> 画像のバイト列の解決器<'a> {
    /// 解決したバッファと外部の参照の中身の表から作る。
    pub(crate) fn fromバッファと参照の中身(バッファ: &'a 解決したバッファ, 中身map: &'a 外部の参照の中身Map) -> Self {
        Self { バッファ, 中身map }
    }

    /// 画像の符号化したバイト列を取る。bufferView の区間が buffer の外なら断る。
    pub(crate) fn try_解決する(&self, 画像: &Image, 画像名: &str) -> Result<Vec<u8>, 外部の参照の解決Error> {
        match 画像.source() {
            Source::View { view, .. } => {
                let 区間の外 = || 外部の参照の解決Error::画像の区間がbufferの外 { 画像名: 画像名.to_owned() };
                let 始まり = view.offset();
                let 終わり = 始まり.checked_add(view.length()).ok_or_else(区間の外)?;
                let 中身 = self.バッファ.中身(view.buffer().index()).ok_or_else(区間の外)?;
                中身.get(始まり..終わり).map(<[u8]>::to_vec).ok_or_else(区間の外)
            }
            Source::Uri { uri: 表記, .. } => 書かれた参照::from書かれた表記(表記).try_中身を解決する(&format!("画像「{画像名}」"), self.中身map),
        }
    }
}
