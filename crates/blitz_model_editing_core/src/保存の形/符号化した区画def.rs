//! @explain @external @coupled @see 符号化した区画: 画像の区画の `Arc` と、その区画の画素を PNG に符号化したバイト列を持つ識別子の付いた塊の組。画像の区画の符号化結果が使い回す単位である。
//! 区画の PNG の符号化と復号(外部のクレート `image` を呼ぶ所)は、このファイルに閉じる。画像の取り込みの復号は `画像の形/画像の復号.rs` が持つ。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断2・判断4。

use std::io::Cursor;
use std::sync::Arc;

use blitz_editor_core::{塊の識別子, 識別子の付いた塊};
use image::codecs::png::{CompressionType, FilterType, PngDecoder, PngEncoder};
use image::{ColorType, ExtendedColorType, ImageDecoder, ImageEncoder};

use super::符号化した区画のparseError;
use crate::{画像の区画, 画像の寸法};

/// @proof @purpose @explain 符号化した区画とは、画像の区画の `Arc` と、その区画の画素を8ビットの RGBA の PNG に符号化したバイト列を持つ識別子の付いた塊の組のことである。
/// `Arc` は、次の保存で今の区画と同じかを比べる対象として持つ。持ち続けることで、古い区画が解放されて同じアドレスに別の区画が作られた結果、同じ区画と誤って判定されるのを防ぐ。
/// 複製は区画も塊もコピーせず、`Arc` の参照カウントを1つずつ増やすだけである。
#[derive(Clone)]
pub(super) struct 符号化した区画 {
    区画: Arc<画像の区画>,
    塊: 識別子の付いた塊,
}

impl 符号化した区画 {
    // @external @explain 区画の画素を、8ビットの RGBA の PNG(圧縮は速さを優先する設定)に符号化し、渡された識別子の塊にする。
    pub(super) fn from区画と識別子(区画: Arc<画像の区画>, 識別子: 塊の識別子) -> Self {
        let 寸法 = 区画.寸法();
        let mut png = Vec::new();
        PngEncoder::new_with_quality(&mut png, CompressionType::Fast, FilterType::Adaptive)
            .write_image(区画.画素(), u32::from(寸法.幅()), u32::from(寸法.高さ()), ExtendedColorType::Rgba8)
            .unwrap_or_else(|理由| panic!("区画の画素は寸法に合う RGBA8 であり、メモリ上へ PNG を書き出せるはずである(書けなかったのはバグである): {理由}"));
        Self {
            区画,
            塊: 識別子の付いた塊::from識別子とバイト列(識別子, png),
        }
    }

    // @explain @external @contract 保存の形から読んだ塊を PNG として読み、その位置の区画が持つべき寸法の区画にする。塊はそのまま持ち、次の保存で使い回す。
    // PNG のヘッダから寸法を読んで確認してから画素を読むので、寸法の違う PNG のために大きなメモリを確保しない。
    pub(super) fn try_from塊と位置の寸法(塊: &識別子の付いた塊, 位置の寸法: 画像の寸法) -> Result<Self, 符号化した区画のparseError> {
        let 復号器 = PngDecoder::new(Cursor::new(塊.バイト列())).map_err(符号化した区画のparseError::from画像の復号の失敗)?;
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
        復号器.read_image(&mut 画素).map_err(符号化した区画のparseError::from画像の復号の失敗)?;
        let 区画 = match 画像の区画::try_from寸法と画素(位置の寸法, 画素.into_boxed_slice()) {
            Ok(区画) => 区画,
            Err(理由) => panic!("位置の区画の寸法(一辺以下)と、その寸法の RGBA8 のバイト数の画素から、区画を作れるはずである(破れたのはバグである): {理由}"),
        };
        Ok(Self { 区画: Arc::new(区画), 塊: 塊.clone() })
    }

    pub(super) fn 区画(&self) -> &Arc<画像の区画> {
        &self.区画
    }

    pub(super) fn 塊(&self) -> &識別子の付いた塊 {
        &self.塊
    }
}
