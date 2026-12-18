//! @explain 解決したバッファ: 取り込みが使う buffer の中身を、BIN の塊と data: の URI と外部の参照の表から取り、宣言された長さを確認して持つ。

use std::collections::BTreeSet;

use gltf::{Document, buffer::Source};

use crate::{外部の参照の中身Map, 外部の参照の解決Error, 書かれた参照};

/// @explain 解決したバッファとは、取り込みが使う buffer の中身のことである。使わない buffer の中身は持たない。
#[derive(Debug, Clone)]
pub(crate) struct 解決したバッファ {
    中身list: Vec<Option<Vec<u8>>>,
}

impl 解決したバッファ {
    /// @explain 使う buffer の中身を取って作る。BIN の塊が無いか、参照の中身が無いか、中身が宣言された長さより短ければ断る。
    pub(crate) fn try_解決する(gltf: &Document, 塊: Option<&[u8]>, 使うbufferの番号set: &BTreeSet<usize>, 中身map: &外部の参照の中身Map) -> Result<Self, 外部の参照の解決Error> {
        let mut 中身list: Vec<Option<Vec<u8>>> = vec![None; gltf.buffers().count()];
        for バッファ in gltf.buffers().filter(|バッファ| 使うbufferの番号set.contains(&バッファ.index())) {
            let 番号 = バッファ.index();
            let 中身 = match バッファ.source() {
                Source::Bin => 塊.ok_or(外部の参照の解決Error::BINの塊が無い { buffer番号: 番号 })?.to_vec(),
                Source::Uri(表記) => 書かれた参照::from書かれた表記(表記).try_中身を解決する(&format!("buffer {番号}"), 中身map)?,
            };
            if 中身.len() < バッファ.length() {
                return Err(外部の参照の解決Error::バッファの中身が短い {
                    buffer番号: 番号,
                    宣言した長さ: バッファ.length(),
                    実際の長さ: 中身.len(),
                });
            }
            中身list[番号] = Some(中身);
        }
        Ok(Self { 中身list })
    }

    /// @explain buffer の番号の中身。使わない buffer なら None を返す。
    pub(crate) fn 中身(&self, 番号: usize) -> Option<&[u8]> {
        self.中身list.get(番号)?.as_deref()
    }
}
