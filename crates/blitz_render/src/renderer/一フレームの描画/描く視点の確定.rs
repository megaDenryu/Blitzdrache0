//! そのフレームに描く視点を確定する工程。入力の視点ごとの入力の番号を表の位置へ確かめ、視点ごとにシーンを描く矩形を確定し、中間画像をその寸法へ合わせる。
//! 受け取るのはフレーム描画入力、返すのは描く順に並べた`描く視点`の列か、見送る理由である。
//!
//! 番号を先に全部確かめるのは、古い番号や同じ視点の2回目を、フェンスを待つ前に型付きの失敗で返すためである。
//! どれか1つの視点の矩形が提示画像に収まらないフレームは、ほかの視点も描かずに見送る。視点ごとに描くかを分けると、描かなかった視点の残りの絵が古いまま提示画像に残るためである。

use std::ops::ControlFlow;

use super::super::reconstruct::中間画像を合わせた矩形;
use super::super::レンダラー;
use crate::error::{レンダラーError, 視点ごとの描画資源Error};
use crate::フレーム描画入力def::フレーム描画入力;
use crate::フレーム構成def::フレームの処理位置;
use crate::描画結果def::見送り理由;

/// そのフレームに描く1つの視点。表の位置と、中間画像を寸法へ合わせ終えた矩形を持つ。並びの順は入力の視点ごとの入力の順である。
pub(in crate::renderer) struct 描く視点 {
    pub(in crate::renderer) 位置: usize,
    pub(in crate::renderer) 矩形: 中間画像を合わせた矩形,
}

impl レンダラー {
    /// 入力のメインのウインドウの視点ごとの入力の番号を、描く順に表の位置へ確かめる。
    pub(super) fn try_描く視点の位置を集める(&self, 入力: &フレーム描画入力<'_>) -> Result<Vec<usize>, レンダラーError> {
        let ウインドウ = &入力.メインのウインドウ;
        let 視点の数 = ウインドウ.視点の数();
        if 視点の数 > 1 && !self.フレーム構成.含むか(フレームの処理位置::光のにじみと明るさの圧縮) {
            return Err(視点ごとの描画資源Error::複数の視点を描くには後処理が要る { 視点の数 }.into());
        }
        let mut 位置一覧: Vec<usize> = Vec::with_capacity(視点の数);
        for 視点 in ウインドウ.iter視点() {
            let 位置 = self.視点ごとの描画資源の表.try_位置(視点.番号())?;
            if 位置一覧.contains(&位置) {
                return Err(視点ごとの描画資源Error::同じ視点を1フレームに2回描く { 位置 }.into());
            }
            位置一覧.push(位置);
        }
        Ok(位置一覧)
    }

    /// 視点ごとにシーンを描く矩形を確定し、その視点の中間画像を矩形の寸法へ合わせる。どれか1つでも見送るなら、そのフレームを見送る。
    pub(super) fn try_視点ごとの矩形を確定して中間画像を合わせる(&mut self, 入力: &フレーム描画入力<'_>, 位置一覧: &[usize]) -> Result<ControlFlow<見送り理由, Vec<描く視点>>, レンダラーError> {
        let mut 描く視点一覧 = Vec::with_capacity(位置一覧.len());
        for (視点, 位置) in 入力.メインのウインドウ.iter視点().zip(位置一覧) {
            let 確定の結末 = 視点.視点().寸法を決めたシーンを描く場所().try_矩形を確定する(self.メインのウインドウの描画先.寸法(), &self.フレーム構成)?;
            let 矩形 = match self.メインのウインドウの描画先.try_onシーンを描く矩形の確定(確定の結末)? {
                ControlFlow::Continue(矩形) => 矩形,
                ControlFlow::Break(理由) => return Ok(ControlFlow::Break(理由)),
            };
            let 矩形 = self.try_中間画像を矩形の寸法へ合わせる(*位置, 矩形)?;
            描く視点一覧.push(描く視点 { 位置: *位置, 矩形 });
        }
        Ok(ControlFlow::Continue(描く視点一覧))
    }
}
