//! スワップチェーン生成前のパラメータ選定: 形式・寸法・画像数・提示モード。

use ash::vk;

use crate::error::レンダラーError;
use crate::extent::ウィンドウ寸法;
use crate::提示の方式def::提示の方式;

pub(super) fn try_形式を選ぶ(候補一覧: &[vk::SurfaceFormatKHR]) -> Result<vk::SurfaceFormatKHR, レンダラーError> {
    let 優先形式 = 候補一覧.iter().find(|形式| 形式.format == vk::Format::B8G8R8A8_SRGB && 形式.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR);
    優先形式.or_else(|| 候補一覧.first()).copied().ok_or(レンダラーError::サーフェス形式なし)
}

pub(super) fn calc寸法(能力: &vk::SurfaceCapabilitiesKHR, 要求寸法: ウィンドウ寸法) -> vk::Extent2D {
    if 能力.current_extent.width != u32::MAX {
        return 能力.current_extent;
    }
    vk::Extent2D {
        width: 要求寸法.幅().clamp(能力.min_image_extent.width, 能力.max_image_extent.width),
        height: 要求寸法.高さ().clamp(能力.min_image_extent.height, 能力.max_image_extent.height),
    }
}

pub(super) fn calc画像数(能力: &vk::SurfaceCapabilitiesKHR) -> u32 {
    let 望ましい数 = 能力.min_image_count + 1;
    if 能力.max_image_count > 0 { 望ましい数.min(能力.max_image_count) } else { 望ましい数 }
}

/// 提示の方式に合う提示モードを選ぶ。待たずに最新を出す方式は MAILBOX を使い、サーフェスが対応していなければ FIFO にする。
/// すぐ出す方式は IMMEDIATE を使い、無ければ MAILBOX を使う。どちらも無ければ FIFO へ戻さずに失敗を返す。FIFO では垂直同期の待ちがフレームのGPU時間に混ざるためである。
/// 前提: FIFO はどのサーフェスも対応する(Vulkan の仕様が対応を必須と定める)。
pub(super) fn try_提示モードを選ぶ(方式: 提示の方式, 対応する提示モード: &[vk::PresentModeKHR]) -> Result<vk::PresentModeKHR, レンダラーError> {
    let 対応するか = |モード: vk::PresentModeKHR| 対応する提示モード.contains(&モード);
    match 方式 {
        提示の方式::垂直同期を待つ => Ok(vk::PresentModeKHR::FIFO),
        提示の方式::待たずに最新を出す if 対応するか(vk::PresentModeKHR::MAILBOX) => Ok(vk::PresentModeKHR::MAILBOX),
        提示の方式::待たずに最新を出す => Ok(vk::PresentModeKHR::FIFO),
        提示の方式::垂直同期を待たずにすぐ出す if 対応するか(vk::PresentModeKHR::IMMEDIATE) => Ok(vk::PresentModeKHR::IMMEDIATE),
        提示の方式::垂直同期を待たずにすぐ出す if 対応するか(vk::PresentModeKHR::MAILBOX) => Ok(vk::PresentModeKHR::MAILBOX),
        提示の方式::垂直同期を待たずにすぐ出す => Err(レンダラーError::垂直同期を待たない提示に対応しない),
    }
}

#[cfg(test)]
mod tests {
    use ash::vk;

    use super::try_提示モードを選ぶ;
    use crate::error::レンダラーError;
    use crate::提示の方式def::提示の方式;

    fn 選んだモード(方式: 提示の方式, 対応: &[vk::PresentModeKHR]) -> Option<vk::PresentModeKHR> {
        try_提示モードを選ぶ(方式, 対応).ok()
    }

    #[test]
    fn 垂直同期を待つ方式はmailboxに対応していてもfifoを選ぶ() {
        let 対応 = [vk::PresentModeKHR::FIFO, vk::PresentModeKHR::MAILBOX, vk::PresentModeKHR::IMMEDIATE];
        assert_eq!(選んだモード(提示の方式::垂直同期を待つ, &対応), Some(vk::PresentModeKHR::FIFO));
    }

    #[test]
    fn 待たずに最新を出す方式はmailboxを選び対応していなければfifoを選ぶ() {
        assert_eq!(選んだモード(提示の方式::待たずに最新を出す, &[vk::PresentModeKHR::FIFO, vk::PresentModeKHR::MAILBOX]), Some(vk::PresentModeKHR::MAILBOX));
        assert_eq!(
            選んだモード(提示の方式::待たずに最新を出す, &[vk::PresentModeKHR::FIFO, vk::PresentModeKHR::IMMEDIATE]),
            Some(vk::PresentModeKHR::FIFO),
            "MAILBOX が無いのに IMMEDIATE を選んだか FIFO へ戻らなかった"
        );
    }

    /// 反証: すぐ出す方式で FIFO を選ぶと、垂直同期の待ちがフレームのGPU時間に足され、16.7ミリ秒の判定が偽の失敗になる。
    #[test]
    fn すぐ出す方式はimmediateを選び無ければmailboxを選び両方無ければ失敗する() {
        let 全部 = [vk::PresentModeKHR::FIFO, vk::PresentModeKHR::MAILBOX, vk::PresentModeKHR::IMMEDIATE];
        assert_eq!(選んだモード(提示の方式::垂直同期を待たずにすぐ出す, &全部), Some(vk::PresentModeKHR::IMMEDIATE));
        assert_eq!(選んだモード(提示の方式::垂直同期を待たずにすぐ出す, &[vk::PresentModeKHR::FIFO, vk::PresentModeKHR::MAILBOX]), Some(vk::PresentModeKHR::MAILBOX));
        let 失敗 = try_提示モードを選ぶ(提示の方式::垂直同期を待たずにすぐ出す, &[vk::PresentModeKHR::FIFO]);
        assert!(matches!(失敗, Err(レンダラーError::垂直同期を待たない提示に対応しない)), "どちらにも対応しないのに失敗を返さなかった: {失敗:?}");
    }
}
