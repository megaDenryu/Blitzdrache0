//! 次の提示画像を取得し、取得にかかった区間を時計へ刻む。取得と、取得が報告した陳腐化の反映は`提示`が行う。

use ash::vk;

use super::super::cpu_timing::CPU区間時計;
use super::super::presentation::取得済み提示;
use super::super::レンダラー;
use crate::error::レンダラーError;

/// `cpu区間時計`は、CPU区間を計る3Dの描画だけが渡す。UIだけの描画は時計を持たない。
pub(super) fn try_実行する(レンダラー: &mut レンダラー, 取得セマフォ: vk::Semaphore, cpu区間時計: Option<&mut CPU区間時計>) -> Result<Option<取得済み提示>, レンダラーError> {
    let 取得済み = レンダラー.提示.try_次の画像を取得する(&レンダラー.環境, 取得セマフォ)?;
    if let Some(時計) = cpu区間時計 {
        時計.画像取得を終了する();
    }
    Ok(取得済み)
}
