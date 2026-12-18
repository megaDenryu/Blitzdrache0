//! @explain スワップチェーン生成の内部実装。パラメータ選定は`select`モジュールに委ねる。

use ash::vk;

use super::{select, スワップチェーン};
use crate::error::レンダラーError;
use crate::extent::ウインドウ寸法;
use crate::提示の方式def::提示の方式;

impl スワップチェーン {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn try_new(
        物理デバイス: vk::PhysicalDevice,
        device: &ash::Device,
        surface_loader: &ash::khr::surface::Instance,
        surface: vk::SurfaceKHR,
        swapchain_loader: &ash::khr::swapchain::Device,
        要求寸法: ウインドウ寸法,
        旧スワップチェーン: vk::SwapchainKHR,
        提示の方式: 提示の方式,
    ) -> Result<Self, レンダラーError> {
        // @safety 安全性: 物理デバイス・surfaceはいずれも生成・選定済みで有効。
        let 能力 = unsafe { surface_loader.get_physical_device_surface_capabilities(物理デバイス, surface)? };
        // @safety 安全性: 同上。
        let 形式候補一覧 = unsafe { surface_loader.get_physical_device_surface_formats(物理デバイス, surface)? };
        let 形式 = select::try_形式を選ぶ(&形式候補一覧)?;
        let 寸法 = select::calc寸法(&能力, 要求寸法);
        let 画像数 = select::calc画像数(&能力);
        // @safety 安全性: 同上。
        let 対応する提示モード = unsafe { surface_loader.get_physical_device_surface_present_modes(物理デバイス, surface)? };
        let 提示モード = select::try_提示モードを選ぶ(提示の方式, &対応する提示モード)?;
        // @purpose @explain 読み戻し(判断9)のため、対応していればTRANSFER_SRCを追加する。
        // 非対応環境では`try_一フレーム描画して読み戻す`のコピーコマンドが検証エラーになりうるが、
        // 通常描画(`try_一フレーム描画する`)には影響しない。
        let 読み戻し対応 = 能力.supported_usage_flags.contains(vk::ImageUsageFlags::TRANSFER_SRC);
        let mut 画像用途 = vk::ImageUsageFlags::COLOR_ATTACHMENT;
        if 読み戻し対応 {
            画像用途 |= vk::ImageUsageFlags::TRANSFER_SRC;
        }
        // @explain @purpose 残しておく3Dの絵との行き来(提示画像から写す・提示画像へ複写する・提示画像を消去する)のため、対応していればTRANSFER_DSTも追加する。
        // 非対応環境では、残しておいた絵を使う選択を受けた視点も描き直す(`残しておいた絵の複写に対応`)。用途の追加は描く画素を1つも変えない。
        let 転送先対応 = 能力.supported_usage_flags.contains(vk::ImageUsageFlags::TRANSFER_DST);
        if 転送先対応 {
            画像用途 |= vk::ImageUsageFlags::TRANSFER_DST;
        }

        let create_info = vk::SwapchainCreateInfoKHR::default()
            .surface(surface)
            .min_image_count(画像数)
            .image_format(形式.format)
            .image_color_space(形式.color_space)
            .image_extent(寸法)
            .image_array_layers(1)
            .image_usage(画像用途)
            .image_sharing_mode(vk::SharingMode::EXCLUSIVE)
            .pre_transform(能力.current_transform)
            .composite_alpha(vk::CompositeAlphaFlagsKHR::OPAQUE)
            .present_mode(提示モード)
            .clipped(true)
            .old_swapchain(旧スワップチェーン);

        // @safety 安全性: create_infoはこの関数内で構築した値のみを参照し、surfaceはdevice生成元と
        // 同一インスタンスに属する。
        let handle = unsafe { swapchain_loader.create_swapchain(&create_info, None)? };
        // @safety 安全性: handleは直前に生成済み。
        let 画像一覧 = unsafe { swapchain_loader.get_swapchain_images(handle)? };
        let 画像ビュー一覧 = try_画像ビュー一覧を作る(device, &画像一覧, 形式.format)?;

        Ok(Self {
            handle,
            寸法,
            画像形式: 形式.format,
            読み戻し対応,
            残しておいた絵の複写に対応: 読み戻し対応 && 転送先対応,
            画像一覧,
            画像ビュー一覧,
        })
    }
}

/// @purpose @explain 画像ビューの確保がGPU資源の確保係を通らない唯一の箇所である。スワップチェーンの画像はローダーから借りる画像であり、
/// 確保係が作る所有画像ではない。ビューの生成はスワップチェーンのハンドルと形式と画像一覧を一体で組む局面であるため、
/// 3つを組む同じ型がビューも作る。論理デバイスは`GPUの装置::try_スワップチェーンを作る`の内側に閉じており、呼び出し側は運ばない。
fn try_画像ビュー一覧を作る(device: &ash::Device, 画像一覧: &[vk::Image], 形式: vk::Format) -> Result<Vec<vk::ImageView>, レンダラーError> {
    let 部分範囲 = vk::ImageSubresourceRange::default().aspect_mask(vk::ImageAspectFlags::COLOR).base_mip_level(0).level_count(1).base_array_layer(0).layer_count(1);

    let mut 結果 = Vec::with_capacity(画像一覧.len());
    for &画像 in 画像一覧 {
        let create_info = vk::ImageViewCreateInfo::default().image(画像).view_type(vk::ImageViewType::TYPE_2D).format(形式).subresource_range(部分範囲);
        // @safety 安全性: 画像はこのスワップチェーンから取得済みで、deviceはその生成元と一致する。
        結果.push(unsafe { device.create_image_view(&create_info, None)? });
    }
    Ok(結果)
}
