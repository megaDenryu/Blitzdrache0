//! 残しておく色の画像。残しておく3Dの絵のうち、明るさの圧縮の後の色を提示画像と同じ形式で持つ画像と、その画像のビューとメモリである。
//! 用途を転送の書き込み先と転送の読み取り元だけにするのは、この画像を描画の添付にも標本にも使わず、提示画像との複写だけで中身を出し入れするためである。

use ash::vk;

use crate::error::レンダラーError;
use crate::gpuメモリ統計::GPUメモリ用途;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::frame::画像とビュー;
use crate::vulkan::gpuデバイス::GPUデバイス;

/// 残しておく色の画像とは、提示画像と同じ形式の色の画像と、そのビューとメモリの組のことである。
pub(super) struct 残しておく色の画像 {
    画像: vk::Image,
    画像ビュー: vk::ImageView,
    memory: vk::DeviceMemory,
}

impl 残しておく色の画像 {
    /// 途中で失敗したら、そこまでに作ったものを破棄してから返す。
    pub(super) fn try_new(確保係: &GPU資源の確保係<'_>, 範囲: vk::Extent2D, 形式: vk::Format) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let 画像 = try_画像を作る(確保係, 範囲, 形式)?;
        let memory = match 確保係.try_画像へデバイスローカルメモリを結び付ける(画像, GPUメモリ用途::描画画像) {
            Ok(memory) => memory,
            Err(誤り) => {
                // 安全性: 画像はこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_image(画像, None) };
                return Err(誤り);
            }
        };
        let 部分範囲 = vk::ImageSubresourceRange::default().aspect_mask(vk::ImageAspectFlags::COLOR).base_mip_level(0).level_count(1).base_array_layer(0).layer_count(1);
        let 見え方 = vk::ImageViewCreateInfo::default().image(画像).view_type(vk::ImageViewType::TYPE_2D).format(形式).subresource_range(部分範囲);
        match 確保係.try_画像の見え方から画像ビューを確保する(&見え方) {
            Ok(画像ビュー) => Ok(Self { 画像, 画像ビュー, memory }),
            Err(誤り) => {
                // 安全性: 画像はこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_image(画像, None) };
                device.メモリを解放する(memory);
                Err(誤り)
            }
        }
    }

    pub(super) fn to画像とビュー(&self) -> 画像とビュー {
        画像とビュー::new(self.画像, self.画像ビュー)
    }

    pub(super) fn 破棄する(&self, device: &GPUデバイス) {
        // 安全性: 画像・画像ビュー・memoryはSelfが唯一の所有者であり、この画像を使った送信がGPUで終わっていることを呼び出し元が保証する。
        unsafe {
            device.destroy_image_view(self.画像ビュー, None);
            device.destroy_image(self.画像, None);
        }
        device.メモリを解放する(self.memory);
    }
}

fn try_画像を作る(確保係: &GPU資源の確保係<'_>, 範囲: vk::Extent2D, 形式: vk::Format) -> Result<vk::Image, レンダラーError> {
    let 作り方 = vk::ImageCreateInfo::default()
        .image_type(vk::ImageType::TYPE_2D)
        .format(形式)
        .extent(vk::Extent3D {
            width: 範囲.width,
            height: 範囲.height,
            depth: 1,
        })
        .mip_levels(1)
        .array_layers(1)
        .samples(vk::SampleCountFlags::TYPE_1)
        .tiling(vk::ImageTiling::OPTIMAL)
        .usage(vk::ImageUsageFlags::TRANSFER_SRC | vk::ImageUsageFlags::TRANSFER_DST)
        .sharing_mode(vk::SharingMode::EXCLUSIVE)
        .initial_layout(vk::ImageLayout::UNDEFINED);
    確保係.try_画像の作り方から画像を確保する(&作り方)
}
