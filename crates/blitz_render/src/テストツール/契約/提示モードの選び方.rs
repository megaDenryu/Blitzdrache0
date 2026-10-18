//! 提示の方式ごとの提示モードの選び方の回帰テスト。
//! 参照: `crate::vulkan::swapchain::select`

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::swapchain::select::try_提示モードを選ぶ;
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
