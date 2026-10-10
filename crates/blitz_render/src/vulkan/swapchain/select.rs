//! スワップチェーン生成前のパラメータ選定: 形式・寸法・画像数・提示モード。

use ash::vk;

use crate::error::レンダラーError;
use crate::extent::ウィンドウ寸法;
use crate::提示の方式の定義::提示の方式;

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
/// 前提: FIFO はどのサーフェスも対応する(Vulkan の仕様が対応を必須と定める)。
pub(super) fn 提示モードを選ぶ(方式: 提示の方式, 対応する提示モード: &[vk::PresentModeKHR]) -> vk::PresentModeKHR {
    match 方式 {
        提示の方式::垂直同期を待つ => vk::PresentModeKHR::FIFO,
        提示の方式::待たずに最新を出す if 対応する提示モード.contains(&vk::PresentModeKHR::MAILBOX) => vk::PresentModeKHR::MAILBOX,
        提示の方式::待たずに最新を出す => vk::PresentModeKHR::FIFO,
    }
}

#[cfg(test)]
mod tests {
    use ash::vk;

    use super::提示モードを選ぶ;
    use crate::提示の方式の定義::提示の方式;

    #[test]
    fn 垂直同期を待つ方式はmailboxに対応していてもfifoを選ぶ() {
        let 対応 = [vk::PresentModeKHR::FIFO, vk::PresentModeKHR::MAILBOX, vk::PresentModeKHR::IMMEDIATE];
        assert_eq!(提示モードを選ぶ(提示の方式::垂直同期を待つ, &対応), vk::PresentModeKHR::FIFO);
    }

    #[test]
    fn 待たずに最新を出す方式はmailboxを選び対応していなければfifoを選ぶ() {
        assert_eq!(提示モードを選ぶ(提示の方式::待たずに最新を出す, &[vk::PresentModeKHR::FIFO, vk::PresentModeKHR::MAILBOX]), vk::PresentModeKHR::MAILBOX);
        assert_eq!(
            提示モードを選ぶ(提示の方式::待たずに最新を出す, &[vk::PresentModeKHR::FIFO, vk::PresentModeKHR::IMMEDIATE]),
            vk::PresentModeKHR::FIFO,
            "MAILBOX が無いのに IMMEDIATE を選んだか FIFO へ戻らなかった"
        );
    }
}
