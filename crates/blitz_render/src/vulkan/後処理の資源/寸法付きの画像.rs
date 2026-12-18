//! @explain @purpose スワップチェーン寸法に連動する2枚の画像(HDR中間画像と光のにじみピラミッド)の生成工程。
//! 受け取るのは寸法、返すのは2枚の画像である。
//!
//! 独立した工程にするのは、生成と寸法追従という呼び出しタイミングの違う2つがこの同じ2枚を作るためである。
//! 片方だけが作り方を変えると、起動直後とリサイズ後で別の資源になる。

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::hdrターゲット::HDRターゲット;
use crate::vulkan::光のにじみピラミッド::光のにじみピラミッド;

/// @explain ピラミッドの生成に失敗したらHDR中間画像を片付ける。
pub(super) fn try_生成する(確保係: &GPU資源の確保係<'_>, 寸法: vk::Extent2D) -> Result<(HDRターゲット, 光のにじみピラミッド), レンダラーError> {
    let device = 確保係.論理デバイス();
    let hdr = HDRターゲット::try_new(確保係, 寸法)?;
    match 光のにじみピラミッド::try_new(確保係, 寸法) {
        Ok(ピラミッド) => Ok((hdr, ピラミッド)),
        Err(エラー) => {
            hdr.破棄する(device);
            Err(エラー)
        }
    }
}
