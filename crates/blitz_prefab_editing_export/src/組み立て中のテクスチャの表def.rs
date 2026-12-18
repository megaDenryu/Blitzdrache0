//! @explain @contract 組み立て中のテクスチャの表: 材質の表を組むときに積む、実行用のプレハブのテクスチャの表。
//! 基本色の画像は、画像の鍵1つにつき1回だけ格納して画像の鍵の順に積み、同じ画像を指す材質はその項目の添字を共有する。材質の値が持つほかのテクスチャは、参照ごとに末尾へ積む(設計書の決め7)。テクスチャの表の添字を作るのは、この型の `push` の1か所だけである。

use std::collections::BTreeMap;

use blitz_engine::テクスチャの格納::格納済みテクスチャ;
use blitz_engine::テクスチャの添字;
use blitz_model_editing_core::画像;

use crate::プレハブの書き出しError;
use crate::基本色の画像の格納::try_基本色の画像を格納する;
use crate::画像の鍵def::画像の鍵;

// @proof @contract 組み立て中のテクスチャの表とは、ここまでに積んだテクスチャの列と、基本色の画像の鍵ごとの項目の添字の組のことである。1回の書き出しの中だけで項目を足していく作業の値なので、設計解釈マーカーを付けない。
#[derive(Default)]
pub(crate) struct 組み立て中のテクスチャの表 {
    テクスチャlist: Vec<格納済みテクスチャ>,
    基本色の添字map: BTreeMap<画像の鍵, テクスチャの添字>,
}

impl 組み立て中のテクスチャの表 {
    // @explain @contract 基本色の画像を、画像の鍵の順に1回ずつ格納して積む。表に既にある画像の鍵の画像は積まない。
    pub(crate) fn try_基本色の画像を足す(&mut self, 画像map: BTreeMap<画像の鍵, &画像>) -> Result<(), プレハブの書き出しError> {
        for (鍵, 画像) in 画像map {
            if self.基本色の添字map.contains_key(&鍵) {
                continue;
            }
            let テクスチャ = try_基本色の画像を格納する(画像).map_err(|理由| プレハブの書き出しError::基本色の画像を格納できない {
                画像: 鍵.画像(), 理由: Box::new(理由)
            })?;
            let 添字 = self.push(テクスチャ);
            self.基本色の添字map.insert(鍵, 添字);
        }
        Ok(())
    }

    // @explain 画像の鍵の基本色の項目の添字。
    pub(crate) fn 基本色の添字(&self, 鍵: 画像の鍵) -> テクスチャの添字 {
        match self.基本色の添字map.get(&鍵) {
            Some(添字) => *添字,
            None => panic!("基本色の画像{:?}は、材質の表を組む前に `try_基本色の画像を足す` で足してあるという前提に違反した", 鍵.画像()),
        }
    }

    // @explain 材質の値が持つテクスチャを、参照ごとに末尾へ積み、その添字を返す。
    pub(crate) fn 参照ごとに足す(&mut self, テクスチャ: 格納済みテクスチャ) -> テクスチャの添字 {
        self.push(テクスチャ)
    }

    // @explain 積んだ順のテクスチャの表。
    pub(crate) fn intoテクスチャlist(self) -> Vec<格納済みテクスチャ> {
        self.テクスチャlist
    }

    fn push(&mut self, テクスチャ: 格納済みテクスチャ) -> テクスチャの添字 {
        let 添字 = テクスチャの添字::new(self.テクスチャlist.len());
        self.テクスチャlist.push(テクスチャ);
        添字
    }
}
