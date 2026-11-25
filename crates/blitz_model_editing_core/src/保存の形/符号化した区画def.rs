//! 符号化した区画: 画像の区画の `Arc` と、その区画の画素を PNG に符号化して Base64 にした文字列の組。保存の形が書く区画1つの値であり、符号化した区画Mapが使い回す単位である。
//! 区画の PNG と Base64 の符号化と復号(外部のクレート `image` と `base64` を呼ぶ所)は、このファイルに閉じる。画像の取り込みの復号は `画像の形/画像の復号.rs` が持つ。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断2・判断4。

use std::io::Cursor;
use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use image::codecs::png::{CompressionType, FilterType, PngDecoder, PngEncoder};
use image::{ColorType, ExtendedColorType, ImageDecoder, ImageEncoder};

use super::符号化した区画のparseError;
use crate::{画像の区画, 画像の寸法};

/// 符号化した区画とは、画像の区画の `Arc` と、その区画の画素を8ビットの RGBA の PNG に符号化して Base64 にした文字列の組のことである。
/// `Arc` は、次の保存で今の区画と同じかを比べる相手として持つ。持ち続けるので、古い区画が解放されて同じアドレスに別の区画ができ、同じと誤ることは起きない。
pub(super) struct 符号化した区画 {
    区画: Arc<画像の区画>,
    文字列: String,
}

impl 符号化した区画 {
    // 前に符号化した区画が今の区画と同じ `Arc` なら、それを使い回す。違えば(無ければ)今の区画を符号化する。区画の `Arc` が同じなら中身も同じ、という約束(境目の契約の設計の判断1)に頼る。
    pub(super) fn from前の符号化と今の区画(前の符号化: Option<Self>, 今の区画: &Arc<画像の区画>) -> Self {
        match 前の符号化 {
            Some(前の符号化) if Arc::ptr_eq(&前の符号化.区画, 今の区画) => 前の符号化,
            _ => Self::from区画(Arc::clone(今の区画)),
        }
    }

    // 区画の画素を、8ビットの RGBA の PNG(圧縮は速さを優先する設定)に符号化し、Base64 の文字列にする。
    fn from区画(区画: Arc<画像の区画>) -> Self {
        let 寸法 = 区画.寸法();
        let mut png = Vec::new();
        PngEncoder::new_with_quality(&mut png, CompressionType::Fast, FilterType::Adaptive)
            .write_image(区画.画素(), u32::from(寸法.幅()), u32::from(寸法.高さ()), ExtendedColorType::Rgba8)
            .unwrap_or_else(|理由| panic!("区画の画素は寸法に合う RGBA8 であり、メモリ上の列へ PNG を書けるはずである(書けなかったのはバグである): {理由}"));
        let 文字列 = STANDARD.encode(&png);
        Self { 区画, 文字列 }
    }

    // 保存の形から読んだ文字列を、Base64 と PNG として読み、その位置の区画が持つべき寸法の区画にする。文字列はそのまま持ち、次の保存で使い回す。
    // PNG の頭から寸法を読んで確かめてから画素を読むので、寸法の違う PNG のために大きなメモリを確保しない。
    pub(super) fn try_from文字列と位置の寸法(文字列: String, 位置の寸法: 画像の寸法) -> Result<Self, 符号化した区画のparseError> {
        let png = STANDARD.decode(&文字列).map_err(|理由| 符号化した区画のparseError::Base64として読めない { 説明: 理由.to_string() })?;
        let 復号器 = PngDecoder::new(Cursor::new(png.as_slice())).map_err(to_pngとして読めない)?;
        if 復号器.color_type() != ColorType::Rgba8 {
            return Err(符号化した区画のparseError::画素の形が8ビットのRGBAでない);
        }
        let (読んだ幅, 読んだ高さ) = 復号器.dimensions();
        if (読んだ幅, 読んだ高さ) != (u32::from(位置の寸法.幅()), u32::from(位置の寸法.高さ())) {
            return Err(符号化した区画のparseError::寸法が位置に合わない {
                読んだ幅,
                読んだ高さ,
                位置の幅: 位置の寸法.幅(),
                位置の高さ: 位置の寸法.高さ(),
            });
        }
        let mut 画素 = vec![0_u8; 位置の寸法.calc画素のバイト数()];
        復号器.read_image(&mut 画素).map_err(to_pngとして読めない)?;
        let 区画 = match 画像の区画::try_from寸法と画素(位置の寸法, 画素.into_boxed_slice()) {
            Ok(区画) => 区画,
            Err(理由) => panic!("位置の区画の寸法(一辺以下)と、その寸法の RGBA8 のバイト数の画素から、区画を作れるはずである(破れたのはバグである): {理由}"),
        };
        Ok(Self { 区画: Arc::new(区画), 文字列 })
    }

    pub(super) fn 区画(&self) -> &Arc<画像の区画> {
        &self.区画
    }

    pub(super) fn 文字列(&self) -> &str {
        &self.文字列
    }
}

fn to_pngとして読めない(理由: image::ImageError) -> 符号化した区画のparseError {
    符号化した区画のparseError::PNGとして読めない { 説明: 理由.to_string() }
}
