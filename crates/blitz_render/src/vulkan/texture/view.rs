//! @explain 全縮小段レベルにまたがるテクスチャの画像ビュー。

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;

pub(super) fn try_画像ビューを作る(確保係: &GPU資源の確保係<'_>, image: vk::Image, 縮小段数: u32, 形式: vk::Format) -> Result<vk::ImageView, レンダラーError> {
    let 部分範囲 = vk::ImageSubresourceRange::default()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
        .base_mip_level(0)
        .level_count(縮小段数)
        .base_array_layer(0)
        .layer_count(1);
    let create_info = vk::ImageViewCreateInfo::default().image(image).view_type(vk::ImageViewType::TYPE_2D).format(形式).subresource_range(部分範囲);
    確保係.try_画像の見え方から画像ビューを確保する(&create_info)
}
