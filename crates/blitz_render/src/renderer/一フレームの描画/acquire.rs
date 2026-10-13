//! 描くウインドウのそれぞれから次の提示画像を取得し、取得したときのそのウインドウの提示の寸法と組にして、取得にかかった区間を時計へ刻む。取得と、取得が報告した陳腐化の反映はウインドウの描画先が行う。
//! 取得できなかったウインドウ(作り直しを要するウインドウ)は飛ばし、ほかのウインドウには描く。取得できたウインドウが1つも無いフレームは見送る。
//! 読み戻すフレームはメインのウインドウを描けないなら見送る。メインのウインドウは並びの先頭にあるため、見送るときにほかのウインドウの画像はまだ取得していない。

use std::ops::ControlFlow;

use super::super::presentation::取得済み提示;
use super::super::ウインドウの描画先の表def::ウインドウの在りか;
use super::super::ウインドウの描画先の表def::ウインドウの描画先の表;
use super::super::描画の計測def::CPU区間時計;
use super::描くウインドウdef::{取得したウインドウ, 描くウインドウ};
use crate::error::レンダラーError;
use crate::vulkan::gpuの装置::GPUの装置;
use crate::vulkan::readback::読み戻し対象;
use crate::vulkan::sync::フレームスロット添字;
use crate::描画結果def::見送り理由;

/// `cpu区間時計`は、CPU区間を計る3Dの描画だけが渡す。
pub(super) fn try_ウインドウごとに取得する(
    描画先の表: &mut ウインドウの描画先の表,
    装置: &GPUの装置,
    描くウインドウ一覧: Vec<描くウインドウ>,
    スロット: フレームスロット添字,
    cpu区間時計: Option<&mut CPU区間時計>,
    読み戻し要求: Option<読み戻し対象>,
) -> Result<ControlFlow<見送り理由, Vec<取得したウインドウ>>, レンダラーError> {
    let mut 取得一覧 = Vec::with_capacity(描くウインドウ一覧.len());
    for ウインドウ in 描くウインドウ一覧 {
        match try_実行する(描画先の表, 装置, ウインドウ.在りか, スロット)? {
            Some(取得済み) => {
                let 提示の寸法 = 描画先の表.描画先(ウインドウ.在りか).寸法();
                取得一覧.push(取得したウインドウ {
                    ウインドウ, 取得済み, 提示の寸法
                });
            }
            None if ウインドウ.在りか == ウインドウの在りか::メイン && 読み戻し要求.is_some() => return Ok(ControlFlow::Break(見送り理由::スワップチェーン再構築中)),
            None => {}
        }
    }
    if let Some(時計) = cpu区間時計 {
        時計.画像取得を終了する();
    }
    if 取得一覧.is_empty() {
        return Ok(ControlFlow::Break(見送り理由::スワップチェーン再構築中));
    }
    Ok(ControlFlow::Continue(取得一覧))
}

/// そのウインドウのスワップチェーンから次の画像を、そのウインドウのそのスロットの取得セマフォで取得する。
pub(super) fn try_実行する(
    描画先の表: &mut ウインドウの描画先の表, 装置: &GPUの装置, 在りか: ウインドウの在りか, スロット: フレームスロット添字
) -> Result<Option<取得済み提示>, レンダラーError> {
    描画先の表.描画先mut(在りか).try_次の画像を取得する(装置, スロット)
}
