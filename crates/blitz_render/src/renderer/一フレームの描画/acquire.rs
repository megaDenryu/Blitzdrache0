//! 次の提示画像を取得し、取得にかかった区間を時計へ刻む。取得と、取得が報告した陳腐化の反映はウインドウの描画先が行う。

use super::super::presentation::取得済み提示;
use super::super::レンダラー;
use super::super::描画の計測def::CPU区間時計;
use crate::error::レンダラーError;
use crate::vulkan::sync::フレームスロット添字;

/// `cpu区間時計`は、CPU区間を計る3Dの描画だけが渡す。UIだけの描画は時計を持たない。
pub(super) fn try_実行する(レンダラー: &mut レンダラー, スロット: フレームスロット添字, cpu区間時計: Option<&mut CPU区間時計>) -> Result<Option<取得済み提示>, レンダラーError> {
    let 取得済み = レンダラー.メインのウインドウの描画先.try_次の画像を取得する(&レンダラー.装置, スロット)?;
    if let Some(時計) = cpu区間時計 {
        時計.画像取得を終了する();
    }
    Ok(取得済み)
}
